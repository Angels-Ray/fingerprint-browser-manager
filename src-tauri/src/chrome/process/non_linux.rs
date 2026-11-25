use std::path::Path;

use nix::sys::signal::{kill, Signal};
use nix::unistd::Pid;

pub fn is_alive(pid: u32) -> bool {
    pid != 0 && kill(Pid::from_raw(pid as i32), None).is_ok()
}

pub fn pid_matches_user_data_dir(_pid: u32, _dir: &Path) -> bool {
    true
}

pub fn start_time(_pid: u32) -> Option<u64> {
    None
}

pub fn pid_is_expected(pid: u32, dir: &Path, _proc_start: Option<u64>) -> bool {
    pid_matches_user_data_dir(pid, dir)
}

pub fn find_pids_by_user_data_dir(_dir: &Path) -> Vec<u32> {
    Vec::new()
}

pub fn terminate(pid: u32) {
    if pid != 0 {
        let _ = kill(Pid::from_raw(pid as i32), Signal::SIGTERM);
    }
}

pub fn kill_force(pid: u32) {
    if pid != 0 {
        let _ = kill(Pid::from_raw(pid as i32), Signal::SIGKILL);
    }
}
