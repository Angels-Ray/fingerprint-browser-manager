use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use nix::sys::signal::{kill, killpg, Signal};
use nix::unistd::Pid;

fn normalized(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn paths_equal(left: &Path, right: &Path) -> bool {
    normalized(left) == normalized(right)
}

fn contains_subslice(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && haystack.windows(needle.len()).any(|window| window == needle)
}

fn user_data_needles(target: &Path) -> Vec<Vec<u8>> {
    let mut needles = Vec::new();
    let mut raw = b"--user-data-dir=".to_vec();
    raw.extend_from_slice(target.as_os_str().as_bytes());
    needles.push(raw);

    let canonical = normalized(target);
    if canonical != target {
        let mut canonical_needle = b"--user-data-dir=".to_vec();
        canonical_needle.extend_from_slice(canonical.as_os_str().as_bytes());
        if !needles.contains(&canonical_needle) {
            needles.push(canonical_needle);
        }
    }
    needles
}

fn arg_matches(arg: &[u8], needles: &[Vec<u8>]) -> bool {
    needles.iter().any(|needle| contains_subslice(arg, needle))
}

pub(crate) fn cmdline_matches_user_data_dir(bytes: &[u8], dir: &Path) -> bool {
    if bytes.is_empty() {
        return false;
    }
    let args: Vec<&[u8]> = bytes
        .split(|byte| *byte == 0)
        .filter(|arg| !arg.is_empty())
        .collect();
    let needles = user_data_needles(dir);
    for (index, arg) in args.iter().enumerate() {
        if arg_matches(arg, &needles) {
            return true;
        }
        if *arg == b"--user-data-dir" {
            if let Some(value) = args.get(index + 1) {
                if paths_equal(Path::new(std::ffi::OsStr::from_bytes(value)), dir) {
                    return true;
                }
            }
        }
    }
    false
}

pub fn start_time(pid: u32) -> Option<u64> {
    if pid == 0 {
        return None;
    }
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let rest = stat.rfind(')').map(|index| &stat[index + 1..])?;
    rest.split_whitespace().nth(19)?.parse::<u64>().ok()
}

pub fn pid_is_expected(pid: u32, dir: &Path, proc_start: Option<u64>) -> bool {
    if !is_alive(pid) {
        return false;
    }
    if let Some(expected) = proc_start {
        return start_time(pid) == Some(expected);
    }
    pid_matches_user_data_dir(pid, dir)
}

pub fn is_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    let proc_dir = format!("/proc/{pid}");
    if !Path::new(&proc_dir).exists() {
        return false;
    }
    let Ok(stat) = fs::read_to_string(format!("{proc_dir}/stat")) else {
        return false;
    };
    let Some(rest) = stat.rfind(')').map(|index| &stat[index + 1..]) else {
        return true;
    };
    let state = rest.trim_start().chars().next();
    !matches!(state, Some('Z') | Some('X'))
}

pub fn pid_matches_user_data_dir(pid: u32, dir: &Path) -> bool {
    let Ok(bytes) = fs::read(format!("/proc/{pid}/cmdline")) else {
        return false;
    };
    cmdline_matches_user_data_dir(&bytes, dir)
}

pub fn find_pids_by_user_data_dir(dir: &Path) -> Vec<u32> {
    let mut pids = Vec::new();
    let Ok(entries) = fs::read_dir("/proc") else {
        return pids;
    };
    let self_pid = std::process::id();
    for entry in entries.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|name| name.parse::<u32>().ok())
        else {
            continue;
        };
        if pid == self_pid {
            continue;
        }
        if pid_matches_user_data_dir(pid, dir) {
            pids.push(pid);
        }
    }
    pids.sort_unstable();
    pids
}

fn signal_group(pid: u32, signal: Signal) {
    let nix_pid = Pid::from_raw(pid as i32);
    if killpg(nix_pid, signal).is_err() {
        let _ = kill(nix_pid, signal);
    }
}

pub fn terminate(pid: u32) {
    if pid != 0 {
        signal_group(pid, Signal::SIGTERM);
    }
}

pub fn kill_force(pid: u32) {
    if pid != 0 {
        signal_group(pid, Signal::SIGKILL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_separate_cmdline_args() {
        let bytes = b"/usr/bin/chrome\0--user-data-dir=/tmp/fpbm\0about:blank\0";
        assert!(cmdline_matches_user_data_dir(bytes, Path::new("/tmp/fpbm")));
    }

    #[test]
    fn matches_flattened_cmdline() {
        let bytes =
            b"/home/u/chrome --headless --user-data-dir=/tmp/fpbm --fingerprint=1 about:blank\0";
        assert!(cmdline_matches_user_data_dir(bytes, Path::new("/tmp/fpbm")));
    }

    #[test]
    fn matches_split_flag_and_value() {
        let bytes = b"/usr/bin/chrome\0--user-data-dir\0/tmp/fpbm\0";
        assert!(cmdline_matches_user_data_dir(bytes, Path::new("/tmp/fpbm")));
    }

    #[test]
    fn rejects_other_paths() {
        assert!(!cmdline_matches_user_data_dir(
            b"/usr/bin/chrome --user-data-dir=/tmp/other\0",
            Path::new("/tmp/fpbm")
        ));
        assert!(!cmdline_matches_user_data_dir(b"", Path::new("/tmp/fpbm")));
    }

    #[test]
    fn finds_process_start_time() {
        let pid = std::process::id();
        let started = start_time(pid).expect("start time");
        assert_eq!(start_time(pid), Some(started));
        assert!(pid_is_expected(pid, Path::new("/nonexistent"), Some(started)));
        assert!(!pid_is_expected(
            pid,
            Path::new("/nonexistent"),
            Some(started + 1)
        ));
    }
}
