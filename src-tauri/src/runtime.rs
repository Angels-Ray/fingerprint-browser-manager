use crate::chrome::process;
use crate::store::fs_store::FsStore;

pub fn reconcile_running_profiles(store: &mut FsStore) {
    #[cfg(not(target_os = "linux"))]
    {
        let _ = store;
        return;
    }

    let Ok(index) = store.load_index() else {
        return;
    };
    for entry in index.profiles {
        let Ok(user_data_dir) = store.user_data_dir(&entry.id) else {
            continue;
        };
        if let Some(run) = store.read_run(&entry.id) {
            if process::pid_is_expected(run.pid, &user_data_dir, run.proc_start) {
                continue;
            }
        }
        if let Some(pid) = process::find_pids_by_user_data_dir(&user_data_dir)
            .first()
            .copied()
        {
            let proc_start = process::start_time(pid);
            let _ = store.write_run(&entry.id, pid, proc_start);
        } else {
            let _ = store.clear_run(&entry.id);
        }
    }
}
