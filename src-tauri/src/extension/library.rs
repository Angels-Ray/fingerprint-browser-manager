use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::domain::{ExtensionInfo, ProfileMeta};
use crate::store::fs_store::FsStore;

pub struct ManifestInfo {
    pub name: String,
    pub version: String,
    pub description: String,
}

fn safe_locale(locale: &str) -> Option<&str> {
    if locale.is_empty()
        || locale.starts_with('.')
        || !locale
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
    {
        return None;
    }
    Some(locale)
}

fn locale_candidates(default_locale: Option<&str>) -> Vec<String> {
    let mut locales = Vec::new();
    if let Some(locale) = default_locale.and_then(safe_locale) {
        for candidate in [
            locale.to_string(),
            locale.replace('-', "_"),
            locale.replace('_', "-"),
            locale.to_lowercase(),
        ] {
            if !locales.contains(&candidate) {
                locales.push(candidate);
            }
        }
    }
    for candidate in ["en", "en_US", "en-US"] {
        let candidate = candidate.to_string();
        if !locales.contains(&candidate) {
            locales.push(candidate);
        }
    }
    locales
}

fn find_locale_dir(locales_dir: &Path, locale: &str) -> Option<PathBuf> {
    let direct = locales_dir.join(locale);
    if direct.is_dir() {
        return Some(direct);
    }
    let entries = fs::read_dir(locales_dir).ok()?;
    for entry in entries.flatten() {
        if !entry.path().is_dir() {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(str::to_string) else {
            continue;
        };
        if name.eq_ignore_ascii_case(locale) {
            return Some(entry.path());
        }
    }
    None
}

fn load_messages(dir: &Path, default_locale: Option<&str>) -> HashMap<String, String> {
    let locales_dir = dir.join("_locales");
    for locale in locale_candidates(default_locale) {
        let Some(locale_dir) = find_locale_dir(&locales_dir, &locale) else {
            continue;
        };
        let path = locale_dir.join("messages.json");
        let Ok(bytes) = fs::read(&path) else {
            continue;
        };
        let Ok(value) = serde_json::from_slice::<Value>(&bytes) else {
            continue;
        };
        let Some(object) = value.as_object() else {
            continue;
        };
        let mut messages = HashMap::new();
        for (key, entry) in object {
            if let Some(message) = entry.get("message").and_then(|item| item.as_str()) {
                messages.insert(key.to_lowercase(), message.to_string());
            }
        }
        if !messages.is_empty() {
            return messages;
        }
    }
    HashMap::new()
}

pub fn resolve_i18n_string(input: &str, messages: &HashMap<String, String>) -> String {
    let mut output = String::new();
    let mut rest = input;
    while let Some(start) = rest.find("__MSG_") {
        output.push_str(&rest[..start]);
        let after = &rest[start + 6..];
        if let Some(end) = after.find("__") {
            let key = &after[..end];
            match messages.get(&key.to_lowercase()) {
                Some(value) => output.push_str(value),
                None => output.push_str(&rest[start..start + 6 + end + 2]),
            }
            rest = &after[end + 2..];
        } else {
            output.push_str(&rest[start..]);
            rest = "";
        }
    }
    output.push_str(rest);
    output
}

fn read_manifest(dir: &Path, id: &str) -> Result<ManifestInfo, String> {
    let path = dir.join("manifest.json");
    let bytes = fs::read(&path).map_err(|e| format!("读取 manifest.json 失败：{e}"))?;
    let value: Value =
        serde_json::from_slice(&bytes).map_err(|e| format!("解析 manifest.json 失败：{e}"))?;
    if !value.is_object() {
        return Err("manifest.json 不是对象".to_string());
    }
    let default_locale = value
        .get("default_locale")
        .and_then(|item| item.as_str())
        .map(str::to_string);
    let messages = load_messages(dir, default_locale.as_deref());

    let raw_name = value
        .get("name")
        .and_then(|item| item.as_str())
        .unwrap_or(id);
    let name = resolve_i18n_string(raw_name, &messages);
    let name = if name.trim().is_empty() {
        id.to_string()
    } else {
        name
    };
    let version = value
        .get("version")
        .and_then(|item| item.as_str())
        .unwrap_or("0.0.0")
        .to_string();
    let description = value
        .get("description")
        .and_then(|item| item.as_str())
        .map(|text| resolve_i18n_string(text, &messages))
        .unwrap_or_default();

    Ok(ManifestInfo {
        name,
        version,
        description,
    })
}

pub fn sanitize_id(raw: &str) -> String {
    let mut sanitized = String::new();
    for ch in raw.chars() {
        if ch.is_alphanumeric() || ch == '-' || ch == '_' || ch == '.' {
            sanitized.push(ch);
        } else {
            sanitized.push('_');
        }
    }
    let sanitized: String = sanitized.chars().take(100).collect();
    let sanitized = sanitized
        .trim_matches(|ch: char| ch == '_' || ch == '.')
        .to_string();
    if sanitized.is_empty() || sanitized == "." || sanitized == ".." {
        "extension".to_string()
    } else {
        sanitized
    }
}

pub(crate) fn is_safe_component(id: &str) -> bool {
    !id.is_empty()
        && id != "."
        && id != ".."
        && !id.starts_with('.')
        && !id
            .chars()
            .any(|ch| ch == '/' || ch == '\\' || ch == ',' || ch.is_control())
}

fn default_id_from_path(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(sanitize_id)
        .unwrap_or_else(|| "extension".to_string())
}

fn copy_dir_all(source: &Path, dest: &Path) -> Result<(), String> {
    fs::create_dir_all(dest).map_err(|e| format!("创建目录失败：{e}"))?;
    for entry in fs::read_dir(source).map_err(|e| format!("读取目录失败：{e}"))? {
        let entry = entry.map_err(|e| format!("读取目录项失败：{e}"))?;
        let file_type = entry
            .file_type()
            .map_err(|e| format!("读取目录项类型失败：{e}"))?;
        let target = dest.join(entry.file_name());
        if file_type.is_dir() {
            copy_dir_all(&entry.path(), &target)?;
        } else if file_type.is_file() {
            fs::copy(entry.path(), &target).map_err(|e| format!("复制文件失败：{e}"))?;
        }
    }
    Ok(())
}

fn install_from_source(extensions_dir: &Path, source: &Path, id: &str) -> Result<(), String> {
    if !is_safe_component(id) {
        return Err("扩展 id 不合法".to_string());
    }
    if !source.join("manifest.json").is_file() {
        return Err("扩展目录缺少 manifest.json".to_string());
    }
    fs::create_dir_all(extensions_dir).map_err(|e| format!("创建扩展目录失败：{e}"))?;
    let temp_dir = extensions_dir.join(format!(".tmp-{}", uuid::Uuid::new_v4().simple()));

    let result = (|| -> Result<(), String> {
        copy_dir_all(source, &temp_dir)?;
        read_manifest(&temp_dir, id)?;

        let dest = extensions_dir.join(id);
        let backup = extensions_dir.join(format!(".bak-{}", uuid::Uuid::new_v4().simple()));
        let had_dest = dest.exists();
        if had_dest {
            fs::rename(&dest, &backup).map_err(|e| format!("备份旧扩展失败：{e}"))?;
        }
        match fs::rename(&temp_dir, &dest) {
            Ok(()) => {
                if had_dest {
                    let _ = fs::remove_dir_all(&backup);
                }
                Ok(())
            }
            Err(err) => {
                let restored = !had_dest || fs::rename(&backup, &dest).is_ok();
                if restored {
                    Err(format!("安装扩展失败：{err}"))
                } else {
                    Err(format!(
                        "安装扩展失败：{err}；旧版本保留在 {}",
                        backup.display()
                    ))
                }
            }
        }
    })();

    if result.is_err() {
        let _ = fs::remove_dir_all(&temp_dir);
    }
    result
}

fn read_extension_info(extensions_dir: &Path, id: &str) -> Result<ExtensionInfo, String> {
    let dir = extensions_dir.join(id);
    let manifest = read_manifest(&dir, id)?;
    Ok(ExtensionInfo {
        id: id.to_string(),
        name: manifest.name,
        version: manifest.version,
        description: manifest.description,
        path: dir.to_string_lossy().into_owned(),
        used_by_count: 0,
        used_by_names: Vec::new(),
    })
}

pub fn import_from_dir_at(
    extensions_dir: &Path,
    source_dir: &str,
    id: Option<&str>,
) -> Result<ExtensionInfo, String> {
    let source = PathBuf::from(source_dir.trim());
    if source_dir.trim().is_empty() || !source.is_dir() {
        return Err(format!("扩展目录不存在：{source_dir}"));
    }
    if !source.join("manifest.json").is_file() {
        return Err("扩展目录缺少 manifest.json".to_string());
    }
    fs::create_dir_all(extensions_dir).map_err(|e| format!("创建扩展目录失败：{e}"))?;

    let extensions_root =
        fs::canonicalize(extensions_dir).map_err(|e| format!("解析扩展库路径失败：{e}"))?;
    let canonical_source =
        fs::canonicalize(&source).map_err(|e| format!("解析源目录失败：{e}"))?;
    if canonical_source.starts_with(&extensions_root)
        || extensions_root.starts_with(&canonical_source)
    {
        return Err("源目录与扩展库不能互相包含".to_string());
    }

    let id = match id {
        Some(raw) if !raw.trim().is_empty() => sanitize_id(raw),
        _ => default_id_from_path(&source),
    };

    install_from_source(extensions_dir, &source, &id)?;
    read_extension_info(extensions_dir, &id)
}

pub fn import_from_dir(
    store: &FsStore,
    source_dir: &str,
    id: Option<&str>,
) -> Result<ExtensionInfo, String> {
    import_from_dir_at(&store.extensions_dir(), source_dir, id)
}

pub fn install_zip_bytes_at(
    extensions_dir: &Path,
    zip_bytes: &[u8],
    id: &str,
) -> Result<ExtensionInfo, String> {
    let temp = TempDir::new()?;
    crate::extension::webstore::extract_zip_bytes(zip_bytes, temp.path())?;
    let root = find_manifest_root(temp.path())?;
    install_from_source(extensions_dir, &root, id)?;
    read_extension_info(extensions_dir, id)
}

pub fn install_zip_bytes(
    store: &FsStore,
    zip_bytes: &[u8],
    id: &str,
) -> Result<ExtensionInfo, String> {
    install_zip_bytes_at(&store.extensions_dir(), zip_bytes, id)
}

pub fn import_from_crx_at(
    extensions_dir: &Path,
    path: &str,
    id: Option<&str>,
) -> Result<ExtensionInfo, String> {
    let file = PathBuf::from(path.trim());
    if path.trim().is_empty() || !file.is_file() {
        return Err(format!("扩展文件不存在：{path}"));
    }
    let metadata =
        fs::metadata(&file).map_err(|e| format!("读取扩展文件信息失败：{e}"))?;
    if metadata.len() > crate::extension::webstore::MAX_CRX_BYTES {
        return Err("扩展文件超过 200 MiB".to_string());
    }
    let bytes = fs::read(&file).map_err(|e| format!("读取扩展文件失败：{e}"))?;
    let zip_bytes = crate::extension::webstore::unpack_crx_bytes(&bytes)?;
    let id = match id {
        Some(raw) if !raw.trim().is_empty() => sanitize_id(raw),
        _ => default_id_from_path(&file.with_extension("")),
    };
    install_zip_bytes_at(extensions_dir, &zip_bytes, &id)
}

pub fn import_from_crx(
    store: &FsStore,
    path: &str,
    id: Option<&str>,
) -> Result<ExtensionInfo, String> {
    import_from_crx_at(&store.extensions_dir(), path, id)
}

fn usage_by_extension(
    store: &mut FsStore,
) -> Result<HashMap<String, (usize, Vec<String>)>, String> {
    let index = store.load_index()?;
    let mut usage: HashMap<String, (usize, Vec<String>)> = HashMap::new();
    for entry in index.profiles {
        let Ok(meta) = store.load_meta(&entry.id) else {
            continue;
        };
        let mut seen = HashSet::new();
        for extension in meta.extensions.iter().filter(|item| item.enabled) {
            if !seen.insert(extension.id.clone()) {
                continue;
            }
            let (count, names) = usage
                .entry(extension.id.clone())
                .or_insert_with(|| (0, Vec::new()));
            *count += 1;
            if !names.iter().any(|name| name == &entry.name) {
                names.push(entry.name.clone());
            }
        }
    }
    Ok(usage)
}

pub fn list_extensions(store: &mut FsStore) -> Result<Vec<ExtensionInfo>, String> {
    let usage = usage_by_extension(store)?;
    let mut extensions = Vec::new();
    let entries = match fs::read_dir(store.extensions_dir()) {
        Ok(entries) => entries,
        Err(err) => return Err(format!("读取扩展库失败：{err}")),
    };
    for entry in entries.flatten() {
        let file_type = match entry.file_type() {
            Ok(value) => value,
            Err(_) => continue,
        };
        if !file_type.is_dir() {
            continue;
        }
        let Some(id) = entry.file_name().to_str().map(str::to_string) else {
            continue;
        };
        if !is_safe_component(&id) {
            continue;
        }
        let dir = entry.path();
        let manifest = read_manifest(&dir, &id).unwrap_or(ManifestInfo {
            name: id.clone(),
            version: "0.0.0".to_string(),
            description: String::new(),
        });
        let (used_by_count, used_by_names) = usage
            .get(&id)
            .cloned()
            .unwrap_or_else(|| (0, Vec::new()));
        extensions.push(ExtensionInfo {
            id,
            name: manifest.name,
            version: manifest.version,
            description: manifest.description,
            path: dir.to_string_lossy().into_owned(),
            used_by_count,
            used_by_names,
        });
    }
    extensions.sort_by(|left, right| {
        left.name
            .to_lowercase()
            .cmp(&right.name.to_lowercase())
            .then_with(|| left.id.cmp(&right.id))
    });
    Ok(extensions)
}

pub fn remove_extension(store: &mut FsStore, id: &str) -> Result<(), String> {
    if !is_safe_component(id) {
        return Err("扩展 id 不合法".to_string());
    }

    let index = store.load_index()?;
    let mut changed_metas = Vec::new();
    for entry in index.profiles {
        let Ok(mut meta) = store.load_meta(&entry.id) else {
            continue;
        };
        let before = meta.extensions.len();
        meta.extensions.retain(|item| item.id != id);
        if meta.extensions.len() != before {
            changed_metas.push(meta);
        }
    }
    for meta in &changed_metas {
        store.save_meta(meta)?;
    }

    let dir = store.extensions_dir().join(id);
    match fs::remove_dir_all(&dir) {
        Ok(()) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(format!("删除扩展失败：{err}")),
    }
    Ok(())
}

pub fn missing_extension_ids(store: &FsStore, meta: &ProfileMeta) -> Vec<String> {
    let extensions_dir = store.extensions_dir();
    let mut missing = Vec::new();
    for reference in meta.extensions.iter().filter(|item| item.enabled) {
        if missing.contains(&reference.id) {
            continue;
        }
        let exists = is_safe_component(&reference.id)
            && extensions_dir
                .join(&reference.id)
                .join("manifest.json")
                .is_file();
        if !exists {
            missing.push(reference.id.clone());
        }
    }
    missing
}

pub fn enabled_extension_paths(store: &FsStore, meta: &ProfileMeta) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = meta
        .extensions
        .iter()
        .filter(|item| item.enabled && is_safe_component(&item.id))
        .map(|item| store.extensions_dir().join(&item.id))
        .filter(|path| path.join("manifest.json").is_file())
        .collect();
    paths.sort();
    paths
}

pub(crate) fn find_manifest_root(root: &Path) -> Result<PathBuf, String> {
    if root.join("manifest.json").is_file() {
        return Ok(root.to_path_buf());
    }
    let mut queue = vec![(root.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = queue.pop() {
        if depth >= 3 {
            continue;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut children: Vec<PathBuf> = entries
            .flatten()
            .filter(|entry| entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false))
            .map(|entry| entry.path())
            .collect();
        children.sort();
        for child in children {
            if child.join("manifest.json").is_file() {
                return Ok(child);
            }
            queue.push((child, depth + 1));
        }
    }
    Err("压缩包中未找到 manifest.json".to_string())
}

pub(crate) struct TempDir(PathBuf);

impl TempDir {
    pub(crate) fn new() -> Result<Self, String> {
        let path = std::env::temp_dir().join(format!(
            "fpbm-ext-{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&path).map_err(|e| format!("创建临时目录失败：{e}"))?;
        Ok(Self(path))
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
