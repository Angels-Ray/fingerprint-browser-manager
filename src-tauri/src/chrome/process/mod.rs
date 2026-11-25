#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::{
    find_pids_by_user_data_dir, is_alive, kill_force, pid_is_expected,
    pid_matches_user_data_dir, start_time, terminate,
};

#[cfg(all(unix, not(target_os = "linux")))]
mod non_linux;
#[cfg(all(unix, not(target_os = "linux")))]
pub use non_linux::{
    find_pids_by_user_data_dir, is_alive, kill_force, pid_is_expected,
    pid_matches_user_data_dir, start_time, terminate,
};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{
    find_pids_by_user_data_dir, is_alive, kill_force, pid_is_expected,
    pid_matches_user_data_dir, start_time, terminate,
};
