use tauri::State;

use super::lock_store;
use crate::domain::{valid_platform, AppConfig};
use crate::paths;
use crate::AppState;

#[tauri::command]
pub fn get_app_config(state: State<'_, AppState>) -> Result<AppConfig, String> {
    let mut store = lock_store(&state.store)?;
    store.load_config()
}

#[tauri::command]
pub fn update_app_config(
    state: State<'_, AppState>,
    mut config: AppConfig,
) -> Result<AppConfig, String> {
    config.chrome_path = config.chrome_path.trim().to_string();
    if !config.chrome_path.is_empty() && !paths::probe_chrome(&config.chrome_path) {
        return Err("Chrome 路径不存在或不可执行".to_string());
    }
    config.default_platform = config.default_platform.trim().to_string();
    if !valid_platform(&config.default_platform) {
        return Err("默认平台不合法".to_string());
    }
    config.theme = config.theme.trim().to_string();
    if config.theme.is_empty() {
        config.theme = "dark".to_string();
    }

    let mut store = lock_store(&state.store)?;
    store.save_config(&config)?;
    Ok(config)
}

#[tauri::command]
pub fn probe_chrome(path: String) -> bool {
    paths::probe_chrome(&path)
}

#[tauri::command]
pub fn suggested_chrome_path() -> String {
    paths::suggested_chrome_path()
}
