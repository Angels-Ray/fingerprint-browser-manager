pub mod chrome;
mod commands;
pub mod domain;
pub mod extension;
pub mod paths;
pub mod runtime;
pub mod store;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};

use store::fs_store::FsStore;
use tauri::Manager;

pub struct ProfileLocks {
    locks: Mutex<HashMap<String, Arc<Mutex<()>>>>,
}

impl ProfileLocks {
    fn new() -> Self {
        Self {
            locks: Mutex::new(HashMap::new()),
        }
    }

    pub fn for_profile(&self, id: &str) -> Arc<Mutex<()>> {
        let mut locks = self
            .locks
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        locks
            .entry(id.to_string())
            .or_insert_with(|| Arc::new(Mutex::new(())))
            .clone()
    }
}

pub struct AppState {
    pub store: Arc<Mutex<FsStore>>,
    pub locks: Arc<ProfileLocks>,
    pub extension_lock: Arc<RwLock<()>>,
}

impl AppState {
    fn new() -> Result<Self, String> {
        let mut store = FsStore::open()?;
        runtime::reconcile_running_profiles(&mut store);
        Ok(Self {
            store: Arc::new(Mutex::new(store)),
            locks: Arc::new(ProfileLocks::new()),
            extension_lock: Arc::new(RwLock::new(())),
        })
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let state = match AppState::new() {
        Ok(state) => state,
        Err(err) => {
            eprintln!("初始化数据目录失败：{err}");
            std::process::exit(1);
        }
    };
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            commands::profiles::list_profiles,
            commands::profiles::list_run_states,
            commands::profiles::get_profile,
            commands::profiles::create_profile,
            commands::profiles::update_profile,
            commands::profiles::delete_profile,
            commands::profiles::start_profile,
            commands::profiles::stop_profile,
            commands::profiles::open_profile_dir,
            commands::config::get_app_config,
            commands::config::update_app_config,
            commands::config::probe_chrome,
            commands::config::suggested_chrome_path,
            commands::extensions::list_extensions,
            commands::extensions::import_extension,
            commands::extensions::import_extension_from_store,
            commands::extensions::import_extension_from_crx,
            commands::extensions::remove_extension,
        ])
        .run(tauri::generate_context!())
        .expect("运行应用失败");
}
