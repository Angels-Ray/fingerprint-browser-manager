mod common;

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

use common::TempRoot;
use fpbm_lib::chrome::{launcher, process};

#[cfg(unix)]
#[test]
fn detects_current_process() {
    assert!(process::is_alive(std::process::id()));
    assert!(!process::is_alive(0));
}

#[cfg(target_os = "linux")]
fn real_fingerprint_chrome() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("FPBM_CHROME_PATH") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    let home = std::env::var_os("HOME")?;
    let path = PathBuf::from(home).join("Application/fingerprint-chromium/chrome");
    if path.is_file() {
        Some(path)
    } else {
        None
    }
}

#[cfg(target_os = "linux")]
#[test]
fn starts_and_stops_real_fingerprint_chromium() {
    let Some(chrome) = real_fingerprint_chrome() else {
        return;
    };
    let temp = TempRoot::new();
    let dir = temp.path().join("user-data");
    std::fs::create_dir_all(&dir).unwrap();
    let args = vec![
        format!("--user-data-dir={}", dir.display()),
        "--headless=new".to_string(),
        "--disable-gpu".to_string(),
        "--fingerprint=1".to_string(),
        "--no-first-run".to_string(),
        "--no-default-browser-check".to_string(),
        "about:blank".to_string(),
    ];

    let pid = launcher::spawn(&chrome, &args).expect("spawn chrome");
    let proc_start = process::start_time(pid);
    assert!(process::pid_is_expected(pid, &dir, proc_start));
    assert!(process::find_pids_by_user_data_dir(&dir).contains(&pid));

    launcher::stop(Some(pid), &dir, proc_start).expect("stop chrome");
    assert!(!process::is_alive(pid));
}

#[cfg(target_os = "linux")]
#[test]
fn finds_and_stops_process_by_user_data_dir() {
    let temp = TempRoot::new();
    let dir = temp.path().join("user-data");
    std::fs::create_dir_all(&dir).unwrap();

    let mut command = Command::new("sh");
    command
        .arg("-c")
        .arg("sleep 30")
        .arg("sh")
        .arg(format!("--user-data-dir={}", dir.display()))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = command.spawn().unwrap();
    std::thread::sleep(Duration::from_millis(100));
    let pid = child.id();

    assert!(process::is_alive(pid));
    assert!(process::pid_matches_user_data_dir(pid, &dir));
    assert!(process::find_pids_by_user_data_dir(&dir).contains(&pid));

    launcher::stop(Some(pid), &dir, None).unwrap();
    let _ = child.wait();

    assert!(!process::is_alive(pid));
}

#[cfg(target_os = "linux")]
#[test]
fn stops_process_that_ignores_sigterm() {
    let temp = TempRoot::new();
    let dir = temp.path().join("user-data");
    std::fs::create_dir_all(&dir).unwrap();

    let mut command = Command::new("sh");
    command
        .arg("-c")
        .arg("trap '' TERM; sleep 30")
        .arg("sh")
        .arg(format!("--user-data-dir={}", dir.display()))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = command.spawn().unwrap();
    std::thread::sleep(Duration::from_millis(100));
    let pid = child.id();

    launcher::stop(Some(pid), &dir, None).unwrap();
    let _ = child.wait();

    assert!(!process::is_alive(pid));
}

#[cfg(target_os = "linux")]
#[test]
fn kills_group_child_after_leader_exits() {
    let temp = TempRoot::new();
    let dir = temp.path().join("user-data");
    std::fs::create_dir_all(&dir).unwrap();
    let child_pid_file = temp.path().join("child.pid");

    let mut command = Command::new("sh");
    command
        .arg("-c")
        .arg(format!(
            "(trap '' TERM; exec sleep 30) & echo $! > '{}'; sleep 30",
            child_pid_file.display()
        ))
        .arg("sh")
        .arg(format!("--user-data-dir={}", dir.display()))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = command.spawn().unwrap();
    let leader = child.id();

    let mut group_child = None;
    for _ in 0..50 {
        if let Ok(text) = std::fs::read_to_string(&child_pid_file) {
            if let Ok(pid) = text.trim().parse::<u32>() {
                group_child = Some(pid);
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let group_child = group_child.expect("group child pid");
    assert!(process::is_alive(group_child));
    assert!(!process::find_pids_by_user_data_dir(&dir).contains(&group_child));

    launcher::stop(Some(leader), &dir, None).unwrap();
    let _ = child.wait();

    assert!(!process::is_alive(leader));
    assert!(!process::is_alive(group_child));
}

#[cfg(target_os = "linux")]
#[test]
fn stops_process_when_pid_is_unknown() {
    let temp = TempRoot::new();
    let dir = temp.path().join("user-data");
    std::fs::create_dir_all(&dir).unwrap();

    let mut command = Command::new("sh");
    command
        .arg("-c")
        .arg("sleep 30")
        .arg("sh")
        .arg(format!("--user-data-dir={}", dir.display()))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = command.spawn().unwrap();
    std::thread::sleep(Duration::from_millis(100));
    let pid = child.id();

    launcher::stop(None, &dir, None).unwrap();
    let _ = child.wait();

    assert!(!process::is_alive(pid));
}
