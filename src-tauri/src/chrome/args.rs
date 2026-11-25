use std::path::{Path, PathBuf};

use crate::domain::ProfileMeta;

pub fn build_chrome_args(
    profile: &ProfileMeta,
    user_data_dir: &Path,
    extension_paths: &[PathBuf],
) -> Vec<String> {
    let mut args = Vec::new();

    args.push(format!("--user-data-dir={}", user_data_dir.display()));
    args.push(format!("--fingerprint={}", profile.seed));
    args.push(format!("--fingerprint-platform={}", profile.platform));
    if !profile.platform_version.is_empty() {
        args.push(format!(
            "--fingerprint-platform-version={}",
            profile.platform_version
        ));
    }
    if !profile.brand.is_empty() {
        args.push(format!("--fingerprint-brand={}", profile.brand));
    }
    if !profile.brand_version.is_empty() {
        args.push(format!(
            "--fingerprint-brand-version={}",
            profile.brand_version
        ));
    }
    if let Some(cores) = profile.hardware_concurrency {
        args.push(format!("--fingerprint-hardware-concurrency={cores}"));
    }
    if !profile.timezone.is_empty() {
        args.push(format!("--timezone={}", profile.timezone));
    }
    if !profile.lang.is_empty() {
        args.push(format!("--lang={}", profile.lang));
    }
    if !profile.accept_lang.is_empty() {
        args.push(format!("--accept-lang={}", profile.accept_lang));
    }
    let proxy = profile.proxy.trim();
    if !proxy.is_empty() {
        args.push(format!("--proxy-server={proxy}"));
    }
    if !extension_paths.is_empty() {
        let joined = extension_paths
            .iter()
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>()
            .join(",");
        args.push(format!("--load-extension={joined}"));
    }

    args.push("--no-first-run".to_string());
    args.push("--no-default-browser-check".to_string());

    let home_url = profile.home_url.trim();
    if crate::domain::is_safe_home_url(home_url) {
        args.push(home_url.to_string());
    }

    args
}
