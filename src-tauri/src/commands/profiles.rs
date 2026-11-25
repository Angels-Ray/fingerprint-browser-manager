use std::sync::RwLock;

use tauri::State;

use super::{lock_lifecycle, lock_store, read_extension_lock, SharedStore};
use crate::chrome::{args, launcher, process};
use crate::domain::*;
use crate::paths;
use crate::store::fs_store::FsStore;
use crate::AppState;

fn runtime_status(store: &mut FsStore, id: &str) -> (bool, Option<u32>) {
    let Some(run) = store.read_run(id) else {
        return (false, None);
    };
    let Ok(user_data_dir) = store.user_data_dir(id) else {
        return (false, None);
    };
    if process::pid_is_expected(run.pid, &user_data_dir, run.proc_start) {
        (true, Some(run.pid))
    } else {
        let _ = store.clear_run(id);
        (false, None)
    }
}

fn detail_from(store: &mut FsStore, meta: ProfileMeta) -> Result<ProfileDetail, String> {
    let (running, pid) = runtime_status(store, &meta.id);
    let user_data_dir = store.user_data_dir(&meta.id)?;
    let missing_extensions =
        crate::extension::library::missing_extension_ids(store, &meta);
    Ok(ProfileDetail {
        meta,
        running,
        pid,
        user_data_dir: user_data_dir.to_string_lossy().into_owned(),
        missing_extensions,
    })
}

fn sort_index(index: &mut ProfileIndex) {
    index.profiles.sort_by(|left, right| {
        let left_time = chrono::DateTime::parse_from_rfc3339(&left.updated_at).ok();
        let right_time = chrono::DateTime::parse_from_rfc3339(&right.updated_at).ok();
        match (left_time, right_time) {
            (Some(left_time), Some(right_time)) => right_time.cmp(&left_time),
            _ => right.updated_at.cmp(&left.updated_at),
        }
        .then_with(|| left.id.cmp(&right.id))
    });
}

fn random_seed() -> u32 {
    let bytes = uuid::Uuid::new_v4();
    let value = u32::from_le_bytes([
        bytes.as_bytes()[0],
        bytes.as_bytes()[1],
        bytes.as_bytes()[2],
        bytes.as_bytes()[3],
    ]);
    value % 1_000_000
}

fn build_meta(req: &CreateProfileRequest) -> Result<ProfileMeta, String> {
    let name = req.name.trim();
    if name.is_empty() {
        return Err("请填写档案名称".to_string());
    }
    let platform = req.platform.trim();
    if !valid_platform(platform) {
        return Err("平台必须是 windows / macos / linux".to_string());
    }
    let timezone = req.timezone.trim();
    if timezone.is_empty() {
        return Err("请填写时区".to_string());
    }
    let lang = req.lang.trim();
    if lang.is_empty() {
        return Err("请填写语言".to_string());
    }
    if matches!(req.hardware_concurrency, Some(0)) {
        return Err("CPU 核心数必须大于 0".to_string());
    }
    let seed = match req.seed {
        Some(value) if (0..=u32::MAX as i64).contains(&value) => value as u32,
        Some(_) => return Err("Seed 必须在 0 到 4294967295 之间".to_string()),
        None => random_seed(),
    };
    let home_url = normalize_home_url(req.home_url.as_deref().unwrap_or(""))?;

    let platform_version = req
        .platform_version
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| default_platform_version(platform).to_string());
    let brand_version = req
        .brand_version
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| default_brand_version(platform).to_string());
    let accept_lang = req
        .accept_lang
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| default_accept_lang(lang));
    let tags = req
        .tags
        .clone()
        .unwrap_or_default()
        .into_iter()
        .map(|tag| tag.trim().to_string())
        .filter(|tag| !tag.is_empty())
        .collect();

    let now = now_rfc3339();
    Ok(ProfileMeta {
        id: format!("p_{}", uuid::Uuid::new_v4().simple()),
        name: name.to_string(),
        seed,
        platform: platform.to_string(),
        platform_version,
        brand: "Chrome".to_string(),
        brand_version,
        timezone: timezone.to_string(),
        lang: lang.to_string(),
        accept_lang,
        hardware_concurrency: req.hardware_concurrency,
        proxy: req.proxy.clone().unwrap_or_default().trim().to_string(),
        home_url,
        notes: req.notes.clone().unwrap_or_default(),
        tags,
        extensions: Vec::new(),
        locked_fingerprint: true,
        created_at: now.clone(),
        updated_at: now,
    })
}

fn run_start(
    store_arc: &SharedStore,
    id: &str,
    extension_lock: &RwLock<()>,
) -> Result<ProfileDetail, String> {
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (store_arc, id, extension_lock);
        return Err("当前版本仅支持 Linux".to_string());
    }
    let _extension_guard = read_extension_lock(extension_lock);

    let (meta, chrome_path, extension_paths, user_data_dir) = {
        let mut store = lock_store(store_arc)?;
        let meta = store.load_meta(id)?;
        let config = store.load_config()?;
        let chrome_path = paths::resolve_chrome(&config)?;
        let extension_paths = crate::extension::library::enabled_extension_paths(&store, &meta);
        if extension_paths
            .iter()
            .any(|path| path.to_string_lossy().contains(','))
        {
            return Err("扩展路径包含逗号，Chrome 无法加载".to_string());
        }
        let user_data_dir = store.ensure_profile_dirs(id)?;
        (meta, chrome_path, extension_paths, user_data_dir)
    };

    let known_run = {
        let store = lock_store(store_arc)?;
        store.read_run(id)
    };
    if let Some(run) = &known_run {
        if process::pid_is_expected(run.pid, &user_data_dir, run.proc_start) {
            return Err(format!("档案已在运行（PID {}）", run.pid));
        }
    }

    let existing = process::find_pids_by_user_data_dir(&user_data_dir);
    if let Some(pid) = existing.first().copied() {
        let proc_start = process::start_time(pid);
        let store = lock_store(store_arc)?;
        let _ = store.write_run(id, pid, proc_start);
        return Err(format!("档案已在运行（PID {pid}）"));
    }

    let chrome_args = args::build_chrome_args(&meta, &user_data_dir, &extension_paths);
    let pid = launcher::spawn(&chrome_path, &chrome_args)?;
    let proc_start = process::start_time(pid);

    let mut store = lock_store(store_arc)?;
    if let Err(err) = store.write_run(id, pid, proc_start) {
        process::terminate(pid);
        process::kill_force(pid);
        return Err(format!(
            "浏览器已启动但写入运行状态失败，已终止进程 {pid}：{err}"
        ));
    }
    if !process::is_alive(pid) {
        let _ = store.clear_run(id);
        return Err(format!("Chrome 启动后立即退出（PID {pid}）"));
    }
    if !process::pid_is_expected(pid, &user_data_dir, proc_start) {
        process::terminate(pid);
        process::kill_force(pid);
        let _ = store.clear_run(id);
        return Err(format!("Chrome 进程身份不匹配，已终止（PID {pid}）"));
    }
    detail_from(&mut store, meta)
}

fn run_stop(store_arc: &SharedStore, id: &str) -> Result<ProfileDetail, String> {
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (store_arc, id);
        return Err("当前版本仅支持 Linux".to_string());
    }

    let (meta, user_data_dir) = {
        let store = lock_store(store_arc)?;
        let meta = store.load_meta(id)?;
        let user_data_dir = store.ensure_profile_dirs(id)?;
        (meta, user_data_dir)
    };

    let known_run = {
        let store = lock_store(store_arc)?;
        store.read_run(id)
    };
    let known_pid = known_run.as_ref().map(|run| run.pid);
    let proc_start = known_run.as_ref().and_then(|run| run.proc_start);
    launcher::stop(known_pid, &user_data_dir, proc_start)?;

    let mut store = lock_store(store_arc)?;
    store.clear_run(id)?;
    detail_from(&mut store, meta)
}

fn normalize_extensions(items: Vec<ExtensionRef>) -> Vec<ExtensionRef> {
    let mut result: Vec<ExtensionRef> = Vec::new();
    for item in items {
        if !crate::extension::library::is_safe_component(&item.id) {
            continue;
        }
        if let Some(existing) = result.iter_mut().find(|entry| entry.id == item.id) {
            *existing = item;
        } else {
            result.push(item);
        }
    }
    result
}

#[tauri::command]
pub async fn list_profiles(state: State<'_, AppState>) -> Result<Vec<ProfileSummary>, String> {
    let store = state.store.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut store = lock_store(&store)?;
        let mut index = store.load_index()?;
        sort_index(&mut index);
        let mut summaries = Vec::with_capacity(index.profiles.len());
        for entry in &index.profiles {
            let (running, pid) = runtime_status(&mut store, &entry.id);
            summaries.push(ProfileSummary {
                id: entry.id.clone(),
                name: entry.name.clone(),
                platform: entry.platform.clone(),
                seed: entry.seed,
                timezone: entry.timezone.clone(),
                lang: entry.lang.clone(),
                updated_at: entry.updated_at.clone(),
                running,
                pid,
            });
        }
        Ok(summaries)
    })
    .await
    .map_err(|e| format!("读取档案列表失败：{e}"))?
}

#[tauri::command]
pub async fn list_run_states(state: State<'_, AppState>) -> Result<Vec<RunSnapshot>, String> {
    let store = state.store.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut store = lock_store(&store)?;
        let index = store.load_index()?;
        let mut snapshots = Vec::with_capacity(index.profiles.len());
        for entry in &index.profiles {
            let (running, pid) = runtime_status(&mut store, &entry.id);
            snapshots.push(RunSnapshot {
                id: entry.id.clone(),
                running,
                pid,
            });
        }
        Ok(snapshots)
    })
    .await
    .map_err(|e| format!("读取运行状态失败：{e}"))?
}

#[tauri::command]
pub async fn get_profile(
    state: State<'_, AppState>,
    id: String,
) -> Result<ProfileDetail, String> {
    let store = state.store.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut store = lock_store(&store)?;
        let meta = store.load_meta(&id)?;
        detail_from(&mut store, meta)
    })
    .await
    .map_err(|e| format!("读取档案失败：{e}"))?
}

#[tauri::command]
pub async fn create_profile(
    state: State<'_, AppState>,
    req: CreateProfileRequest,
) -> Result<CreateProfileResult, String> {
    let store = state.store.clone();
    let locks = state.locks.clone();
    let extension_lock = state.extension_lock.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let start_after = req.start_after_create.unwrap_or(false);
        let meta = build_meta(&req)?;
        let profile_lock = locks.for_profile(&meta.id);
        let _guard = lock_lifecycle(&profile_lock)?;
        {
            let mut store = lock_store(&store)?;
            store.ensure_profile_dirs(&meta.id)?;
            store.save_meta(&meta)?;
            if let Err(err) = store.upsert_index_entry(meta.index_entry()) {
                if let Ok(dir) = store.profile_dir(&meta.id) {
                    let _ = std::fs::remove_dir_all(dir);
                }
                return Err(err);
            }
        }
        if start_after {
            match run_start(&store, &meta.id, &extension_lock) {
                Ok(detail) => Ok(CreateProfileResult {
                    profile: detail,
                    started: true,
                }),
                Err(err) => Err(format!("档案已创建，但启动失败：{err}")),
            }
        } else {
            let mut store = lock_store(&store)?;
            let detail = detail_from(&mut store, meta)?;
            Ok(CreateProfileResult {
                profile: detail,
                started: false,
            })
        }
    })
    .await
    .map_err(|e| format!("创建任务失败：{e}"))?
}

#[tauri::command(async)]
pub fn update_profile(
    state: State<'_, AppState>,
    id: String,
    req: UpdateProfileRequest,
) -> Result<ProfileDetail, String> {
    let mut store = lock_store(&state.store)?;
    let old_meta = store.load_meta(&id)?;
    let mut meta = old_meta.clone();

    if let Some(name) = req.name {
        let name = name.trim();
        if name.is_empty() {
            return Err("档案名称不能为空".to_string());
        }
        meta.name = name.to_string();
    }
    if let Some(proxy) = req.proxy {
        meta.proxy = proxy.trim().to_string();
    }
    if let Some(home_url) = req.home_url {
        meta.home_url = normalize_home_url(&home_url)?;
    }
    if let Some(notes) = req.notes {
        meta.notes = notes;
    }
    if let Some(tags) = req.tags {
        meta.tags = tags
            .into_iter()
            .map(|tag| tag.trim().to_string())
            .filter(|tag| !tag.is_empty())
            .collect();
    }
    if let Some(extensions) = req.extensions {
        meta.extensions = normalize_extensions(extensions);
    }


    meta.updated_at = now_rfc3339();
    store.save_meta(&meta)?;
    if let Err(err) = store.upsert_index_entry(meta.index_entry()) {
        let _ = store.save_meta(&old_meta);
        return Err(err);
    }
    detail_from(&mut store, meta)
}

#[tauri::command]
pub async fn delete_profile(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let store = state.store.clone();
    let locks = state.locks.clone();
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (&store, &id, &locks);
            return Err("当前版本仅支持 Linux".to_string());
        }
        let profile_lock = locks.for_profile(&id);
        let _guard = lock_lifecycle(&profile_lock)?;
        let (dir, root) = {
            let mut store = lock_store(&store)?;
            let (running, _) = runtime_status(&mut store, &id);
            if running {
                return Err("档案正在运行，请先停止".to_string());
            }
            let user_data_dir = store.user_data_dir(&id)?;
            if !process::find_pids_by_user_data_dir(&user_data_dir).is_empty() {
                return Err("档案正在运行，请先停止".to_string());
            }
            let root = store.root().to_path_buf();
            (store.detach_profile(&id)?, root)
        };
        if let Some(dir) = dir {
            if let Err(err) = std::fs::remove_dir_all(&dir) {
                let trash_dir = root.join(".trash");
                let _ = std::fs::create_dir_all(&trash_dir);
                let target = trash_dir.join(format!(
                    "{id}-{}",
                    uuid::Uuid::new_v4().simple()
                ));
                if std::fs::rename(&dir, &target).is_ok() {
                    return Err(format!(
                        "删除目录失败，已移入 {}：{err}",
                        target.display()
                    ));
                }
                return Err(format!("删除目录失败（{}）：{err}", dir.display()));
            }
        }
        Ok(())
    })
    .await
    .map_err(|e| format!("删除任务失败：{e}"))?
}

#[tauri::command]
pub async fn start_profile(
    state: State<'_, AppState>,
    id: String,
) -> Result<ProfileDetail, String> {
    let store = state.store.clone();
    let locks = state.locks.clone();
    let extension_lock = state.extension_lock.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let profile_lock = locks.for_profile(&id);
        let _guard = lock_lifecycle(&profile_lock)?;
        run_start(&store, &id, &extension_lock)
    })
    .await
    .map_err(|e| format!("启动任务失败：{e}"))?
}

#[tauri::command]
pub async fn stop_profile(
    state: State<'_, AppState>,
    id: String,
) -> Result<ProfileDetail, String> {
    let store = state.store.clone();
    let locks = state.locks.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let profile_lock = locks.for_profile(&id);
        let _guard = lock_lifecycle(&profile_lock)?;
        run_stop(&store, &id)
    })
    .await
    .map_err(|e| format!("停止任务失败：{e}"))?
}

#[tauri::command(async)]
pub fn open_profile_dir(state: State<'_, AppState>, id: String) -> Result<String, String> {
    let store = lock_store(&state.store)?;
    store.load_meta(&id)?;
    let user_data_dir = store.ensure_profile_dirs(&id)?;
    Ok(user_data_dir.to_string_lossy().into_owned())
}
