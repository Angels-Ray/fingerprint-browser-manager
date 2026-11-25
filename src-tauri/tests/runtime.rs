mod common;

use std::process::{Command, Stdio};
use std::time::Duration;

use common::{sample_profile, TempRoot};
use fpbm_lib::chrome::process;
use fpbm_lib::store::fs_store::FsStore;

#[cfg(target_os = "linux")]
#[test]
fn adopts_externally_started_process_at_startup() {
    let temp = TempRoot::new();
    let mut store = FsStore::open_at(temp.path().join("data")).unwrap();
    let profile = sample_profile("p_a");
    store.ensure_profile_dirs("p_a").unwrap();
    store.save_meta(&profile).unwrap();
    let dir = store.user_data_dir("p_a").unwrap();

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

    fpbm_lib::runtime::reconcile_running_profiles(&mut store);

    let run = store.read_run("p_a").expect("adopted run state");
    assert_eq!(run.pid, pid);
    assert!(run.proc_start.is_some());

    process::kill_force(pid);
    let _ = child.wait();
}
