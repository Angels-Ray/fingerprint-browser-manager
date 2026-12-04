use std::ffi::OsStr;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const USER_DATA_FLAG: &str = "--user-data-dir=";
const USER_DATA_SWITCH: &str = "--user-data-dir";

fn normalized_path_text(value: &str) -> String {
    let value = value.trim().trim_matches('"');
    let mut text = value.replace('/', "\\");
    while text.len() > 3 && text.ends_with('\\') {
        text.pop();
    }
    text.to_lowercase()
}

fn cmdline_matches<I>(args: I, dir: &Path) -> bool
where
    I: IntoIterator,
    I::Item: AsRef<OsStr>,
{
    let expected = normalized_path_text(&dir.to_string_lossy());
    let mut want_value = false;
    for arg in args {
        let text = arg.as_ref().to_string_lossy();
        let arg = text.trim();
        if want_value {
            if normalized_path_text(arg) == expected {
                return true;
            }
            want_value = false;
        }
        if let Some(value) = arg.strip_prefix(USER_DATA_FLAG) {
            if normalized_path_text(value) == expected {
                return true;
            }
        } else if arg.eq_ignore_ascii_case(USER_DATA_SWITCH) {
            want_value = true;
        }
    }
    false
}

pub fn is_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    let pid = Pid::from_u32(pid);
    let Ok(mut system) = System::new() else {
        return false;
    };
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing(),
    );
    system.process(pid).is_some()
}

pub fn pid_matches_user_data_dir(pid: u32, dir: &Path) -> bool {
    if pid == 0 {
        return false;
    }
    let pid = Pid::from_u32(pid);
    let Ok(mut system) = System::new() else {
        return false;
    };
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always),
    );
    let Some(process) = system.process(pid) else {
        return false;
    };
    cmdline_matches(process.cmd(), dir)
}

pub fn start_time(pid: u32) -> Option<u64> {
    if pid == 0 {
        return None;
    }
    let pid = Pid::from_u32(pid);
    let Ok(mut system) = System::new() else {
        return None;
    };
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing(),
    );
    let started = system.process(pid)?.start_time();
    (started > 0).then_some(started)
}

pub fn pid_is_expected(pid: u32, dir: &Path, proc_start: Option<u64>) -> bool {
    if pid == 0 {
        return false;
    }
    let pid = Pid::from_u32(pid);
    let refresh_kind = if proc_start.is_some() {
        ProcessRefreshKind::nothing()
    } else {
        ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always)
    };
    let Ok(mut system) = System::new() else {
        return false;
    };
    system.refresh_processes_specifics(ProcessesToUpdate::Some(&[pid]), true, refresh_kind);
    let Some(process) = system.process(pid) else {
        return false;
    };
    match proc_start {
        Some(expected) => process.start_time() == expected,
        None => cmdline_matches(process.cmd(), dir),
    }
}

pub fn find_pids_by_user_data_dir(dir: &Path) -> Vec<u32> {
    let Ok(mut system) = System::new() else {
        return Vec::new();
    };
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always),
    );
    let self_pid = std::process::id();
    let mut pids: Vec<u32> = system
        .processes()
        .iter()
        .filter(|(pid, process)| pid.as_u32() != self_pid && cmdline_matches(process.cmd(), dir))
        .map(|(pid, _)| pid.as_u32())
        .collect();
    pids.sort_unstable();
    pids
}

fn taskkill_path() -> PathBuf {
    std::env::var_os("SystemRoot")
        .map(|root| PathBuf::from(root).join("System32").join("taskkill.exe"))
        .unwrap_or_else(|| PathBuf::from("taskkill.exe"))
}

fn taskkill(pid: u32, force: bool) {
    if pid == 0 {
        return;
    }
    let pid_text = pid.to_string();
    let mut command = Command::new(taskkill_path());
    command.args(["/PID", pid_text.as_str(), "/T"]);
    if force {
        command.arg("/F");
    }
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW);
    let _ = command.status();
}

pub fn terminate(pid: u32) {
    taskkill(pid, false);
}

pub fn kill_force(pid: u32) {
    taskkill(pid, true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_user_data_dir_value() {
        assert!(cmdline_matches(
            [
                r"C:\fpbm\chrome.exe",
                r"--user-data-dir=C:\Users\me\AppData\Local\fpbm\profiles\p_1\user-data",
            ],
            Path::new(r"C:\Users\me\AppData\Local\fpbm\profiles\p_1\user-data"),
        ));
    }

    #[test]
    fn matches_ignoring_case_and_separator() {
        assert!(cmdline_matches(
            [r"--user-data-dir=c:/users/me/fpbm/"],
            Path::new(r"C:\Users\me\fpbm"),
        ));
    }

    #[test]
    fn matches_split_switch_and_value() {
        assert!(cmdline_matches(
            [r"--user-data-dir", r"C:\Users\me\fpbm"],
            Path::new(r"C:\Users\me\fpbm"),
        ));
    }

    #[test]
    fn rejects_other_paths() {
        assert!(!cmdline_matches(
            [r"--user-data-dir=C:\Users\me\other"],
            Path::new(r"C:\Users\me\fpbm"),
        ));
    }
}
