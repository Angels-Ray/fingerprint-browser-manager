use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::domain::AppConfig;

pub fn data_dir() -> Result<PathBuf, String> {
    #[cfg(windows)]
    {
        if let Some(local) = env::var_os("LOCALAPPDATA").filter(|value| !value.is_empty()) {
            return Ok(PathBuf::from(local).join("fpbm"));
        }
        let profile = env::var_os("USERPROFILE")
            .filter(|value| !value.is_empty())
            .ok_or_else(|| "无法确定用户主目录".to_string())?;
        Ok(PathBuf::from(profile)
            .join("AppData")
            .join("Local")
            .join("fpbm"))
    }

    #[cfg(not(windows))]
    {
        if let Some(xdg) = env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
            let path = PathBuf::from(xdg);
            if path.is_absolute() {
                return Ok(path.join("fpbm"));
            }
        }
        let home = env::var_os("HOME").ok_or_else(|| "无法确定用户主目录".to_string())?;
        Ok(PathBuf::from(home).join(".local/share/fpbm"))
    }
}

fn home_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        env::var_os("USERPROFILE")
            .filter(|value| !value.is_empty())
            .or_else(|| env::var_os("HOME").filter(|value| !value.is_empty()))
            .map(PathBuf::from)
    }

    #[cfg(not(windows))]
    {
        env::var_os("HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    }
}

pub fn chrome_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(path) = env::var_os("FPBM_CHROME_PATH").filter(|v| !v.is_empty()) {
        candidates.push(PathBuf::from(path));
    }

    #[cfg(windows)]
    {
        if let Some(home) = home_dir() {
            candidates.push(
                home.join("Application")
                    .join("fingerprint-chromium")
                    .join("chrome.exe"),
            );
        }
        if let Some(local) = env::var_os("LOCALAPPDATA").filter(|value| !value.is_empty()) {
            let local = PathBuf::from(local);
            candidates.push(local.join("fingerprint-chromium").join("chrome.exe"));
            candidates.push(
                local
                    .join("Programs")
                    .join("fingerprint-chromium")
                    .join("chrome.exe"),
            );
            candidates.push(
                local
                    .join("Google")
                    .join("Chrome")
                    .join("Application")
                    .join("chrome.exe"),
            );
            candidates.push(
                local
                    .join("Chromium")
                    .join("Application")
                    .join("chrome.exe"),
            );
        }
        for variable in ["PROGRAMFILES", "PROGRAMFILES(X86)"] {
            if let Some(root) = env::var_os(variable).filter(|value| !value.is_empty()) {
                let root = PathBuf::from(root);
                candidates.push(
                    root.join("Google")
                        .join("Chrome")
                        .join("Application")
                        .join("chrome.exe"),
                );
                candidates.push(root.join("Chromium").join("Application").join("chrome.exe"));
            }
        }
    }

    #[cfg(not(windows))]
    {
        if let Some(home) = home_dir() {
            candidates.push(home.join("Application/fingerprint-chromium/chrome"));
        }
        for path in [
            "/opt/google/chrome/chrome",
            "/usr/bin/google-chrome",
            "/usr/bin/google-chrome-stable",
            "/usr/bin/chromium",
            "/usr/bin/chromium-browser",
            "/snap/bin/chromium",
        ] {
            candidates.push(PathBuf::from(path));
        }
    }

    candidates
}

pub fn is_executable_file(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if meta.permissions().mode() & 0o111 == 0 {
            return false;
        }
    }
    true
}

pub fn suggested_chrome_path() -> String {
    let candidates = chrome_candidates();
    candidates
        .iter()
        .find(|path| is_executable_file(path))
        .or_else(|| candidates.first())
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn probe_chrome(path: &str) -> bool {
    let trimmed = path.trim();
    !trimmed.is_empty() && is_executable_file(Path::new(trimmed))
}

pub fn resolve_chrome(config: &AppConfig) -> Result<PathBuf, String> {
    let configured = config.chrome_path.trim();
    if !configured.is_empty() {
        let path = PathBuf::from(configured);
        if is_executable_file(&path) {
            return Ok(path);
        }
        return Err(format!("Chrome 路径不存在或不可执行：{configured}"));
    }
    if let Some(path) = chrome_candidates()
        .into_iter()
        .find(|path| is_executable_file(path))
    {
        return Ok(path);
    }
    Err("未找到 Chrome，请在设置中填写路径".to_string())
}
