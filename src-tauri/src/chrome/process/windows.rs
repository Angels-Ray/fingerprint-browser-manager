use std::path::Path;

pub fn is_alive(_pid: u32) -> bool {
    false
}

pub fn pid_matches_user_data_dir(_pid: u32, _dir: &Path) -> bool {
    false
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

pub fn terminate(_pid: u32) {}

pub fn kill_force(_pid: u32) {}
