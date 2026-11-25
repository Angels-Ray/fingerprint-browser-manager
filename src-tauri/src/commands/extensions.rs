use tauri::State;

use super::{lock_store, write_extension_lock};
use crate::domain::{
    ExtensionInfo, ImportExtensionFromCrxRequest, ImportExtensionFromStoreRequest,
    ImportExtensionRequest,
};
use crate::extension::{library, webstore};
use crate::paths;
use crate::AppState;

#[tauri::command]
pub async fn list_extensions(state: State<'_, AppState>) -> Result<Vec<ExtensionInfo>, String> {
    let store = state.store.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut store = lock_store(&store)?;
        library::list_extensions(&mut store)
    })
    .await
    .map_err(|e| format!("读取扩展库失败：{e}"))?
}

#[tauri::command]
pub async fn import_extension(
    state: State<'_, AppState>,
    req: ImportExtensionRequest,
) -> Result<ExtensionInfo, String> {
    let store = state.store.clone();
    let extension_lock = state.extension_lock.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let extensions_dir = {
            let store = lock_store(&store)?;
            store.extensions_dir()
        };
        let _guard = write_extension_lock(&extension_lock);
        library::import_from_dir_at(&extensions_dir, &req.source_dir, req.id.as_deref())
    })
    .await
    .map_err(|e| format!("导入扩展失败：{e}"))?
}

#[tauri::command]
pub async fn import_extension_from_crx(
    state: State<'_, AppState>,
    req: ImportExtensionFromCrxRequest,
) -> Result<ExtensionInfo, String> {
    let store = state.store.clone();
    let extension_lock = state.extension_lock.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let extensions_dir = {
            let store = lock_store(&store)?;
            store.extensions_dir()
        };
        let _guard = write_extension_lock(&extension_lock);
        library::import_from_crx_at(&extensions_dir, &req.path, req.id.as_deref())
    })
    .await
    .map_err(|e| format!("导入 CRX 失败：{e}"))?
}

#[tauri::command]
pub async fn import_extension_from_store(
    state: State<'_, AppState>,
    req: ImportExtensionFromStoreRequest,
) -> Result<ExtensionInfo, String> {
    let store = state.store.clone();
    let extension_lock = state.extension_lock.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let id = webstore::parse_store_id(&req.url_or_id)?;
        let chrome_path = {
            let mut store = lock_store(&store)?;
            let config = store.load_config()?;
            paths::resolve_chrome(&config).ok()
        };
        let zip_bytes = webstore::download_zip_bytes(&id, chrome_path.as_deref())?;
        let extensions_dir = {
            let store = lock_store(&store)?;
            store.extensions_dir()
        };
        let _guard = write_extension_lock(&extension_lock);
        library::install_zip_bytes_at(&extensions_dir, &zip_bytes, &id)
    })
    .await
    .map_err(|e| format!("下载扩展失败：{e}"))?
}

#[tauri::command]
pub async fn remove_extension(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let store = state.store.clone();
    let extension_lock = state.extension_lock.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = write_extension_lock(&extension_lock);
        let mut store = lock_store(&store)?;
        library::remove_extension(&mut store, &id)
    })
    .await
    .map_err(|e| format!("删除扩展失败：{e}"))?
}
