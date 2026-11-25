use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::process;

pub fn spawn(chrome: &Path, args: &[String]) -> Result<u32, String> {
    let mut command = Command::new(chrome);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }

    let mut child = command
        .spawn()
        .map_err(|e| format!("启动 Chrome 失败：{e}"))?;
    let pid = child.id();

    std::thread::sleep(Duration::from_millis(150));
    match child.try_wait() {
        Ok(Some(status)) => Err(format!("Chrome 启动后立即退出（{status}）")),
        _ => {
            if let Err(err) = std::thread::Builder::new()
                .name("fpbm-reaper".to_string())
                .spawn(move || {
                    let _ = child.wait();
                })
            {
                process::terminate(pid);
                process::kill_force(pid);
                return Err(format!("创建进程回收线程失败：{err}"));
            }
            Ok(pid)
        }
    }
}

pub fn stop(
    known_pid: Option<u32>,
    user_data_dir: &Path,
    proc_start: Option<u64>,
) -> Result<(), String> {
    let mut targets = Vec::new();
    if let Some(pid) = known_pid {
        if process::pid_is_expected(pid, user_data_dir, proc_start) {
            targets.push(pid);
        }
    }
    for pid in process::find_pids_by_user_data_dir(user_data_dir) {
        if !targets.contains(&pid) {
            targets.push(pid);
        }
    }
    if targets.is_empty() {
        return Ok(());
    }

    for pid in &targets {
        process::terminate(*pid);
    }
    wait_all(&targets, 350);

    // Signal the original process groups even if their leaders already exited:
    // the group can outlive the leader and still contain children.
    for pid in &targets {
        process::kill_force(*pid);
    }
    let mut alive: Vec<u32> = targets
        .iter()
        .copied()
        .filter(|pid| process::is_alive(*pid))
        .collect();
    for pid in process::find_pids_by_user_data_dir(user_data_dir) {
        if !alive.contains(&pid) {
            alive.push(pid);
        }
    }
    for pid in &alive {
        if !targets.contains(pid) {
            process::kill_force(*pid);
        }
    }
    if !alive.is_empty() {
        wait_all(&alive, 200);
    }

    let mut still: Vec<u32> = alive
        .iter()
        .copied()
        .filter(|pid| process::is_alive(*pid))
        .collect();
    for pid in process::find_pids_by_user_data_dir(user_data_dir) {
        if !still.contains(&pid) {
            still.push(pid);
        }
    }
    if still.is_empty() {
        Ok(())
    } else {
        Err(format!("进程未能停止：{still:?}"))
    }
}

fn wait_all(pids: &[u32], millis: u64) {
    let deadline = Instant::now() + Duration::from_millis(millis);
    while Instant::now() < deadline {
        if pids.iter().all(|pid| !process::is_alive(*pid)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}
