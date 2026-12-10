use serde::{Deserialize, Serialize};

pub const INDEX_VERSION: u32 = 1;

pub fn now_rfc3339() -> String {
    chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Nanos, false)
}

fn default_true() -> bool {
    true
}

fn default_brand() -> String {
    "Chrome".to_string()
}

fn default_platform() -> String {
    "windows".to_string()
}

fn default_theme() -> String {
    "dark".to_string()
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ExtensionRef {
    pub id: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ProfileMeta {
    pub id: String,
    pub name: String,
    pub seed: u32,
    pub platform: String,
    #[serde(default)]
    pub platform_version: String,
    #[serde(default = "default_brand")]
    pub brand: String,
    #[serde(default)]
    pub brand_version: String,
    #[serde(default)]
    pub timezone: String,
    #[serde(default)]
    pub lang: String,
    #[serde(default)]
    pub accept_lang: String,
    #[serde(default)]
    pub hardware_concurrency: Option<u32>,
    #[serde(default)]
    pub proxy: String,
    #[serde(default)]
    pub home_url: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub extensions: Vec<ExtensionRef>,
    #[serde(default = "default_true")]
    pub locked_fingerprint: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl ProfileMeta {
    pub fn index_entry(&self) -> ProfileIndexEntry {
        ProfileIndexEntry {
            id: self.id.clone(),
            name: self.name.clone(),
            platform: self.platform.clone(),
            seed: self.seed,
            timezone: self.timezone.clone(),
            lang: self.lang.clone(),
            updated_at: self.updated_at.clone(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ProfileIndexEntry {
    pub id: String,
    pub name: String,
    pub platform: String,
    pub seed: u32,
    pub timezone: String,
    pub lang: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ProfileIndex {
    #[serde(default = "default_index_version")]
    pub version: u32,
    #[serde(default)]
    pub profiles: Vec<ProfileIndexEntry>,
}

fn default_index_version() -> u32 {
    INDEX_VERSION
}

impl Default for ProfileIndex {
    fn default() -> Self {
        Self {
            version: INDEX_VERSION,
            profiles: Vec::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct RunState {
    pub pid: u32,
    #[serde(default)]
    pub proc_start: Option<u64>,
    #[serde(default)]
    pub started_at: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AppConfig {
    #[serde(default)]
    pub chrome_path: String,
    #[serde(default = "default_platform")]
    pub default_platform: String,
    #[serde(default = "default_theme")]
    pub theme: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            chrome_path: String::new(),
            default_platform: default_platform(),
            theme: default_theme(),
        }
    }
}

#[derive(Serialize, Clone, Debug)]
pub struct ProfileDetail {
    #[serde(flatten)]
    pub meta: ProfileMeta,
    pub running: bool,
    pub pid: Option<u32>,
    pub user_data_dir: String,
    #[serde(default)]
    pub missing_extensions: Vec<String>,
}

#[derive(Serialize, Clone, Debug)]
pub struct ProfileSummary {
    pub id: String,
    pub name: String,
    pub platform: String,
    pub seed: u32,
    pub timezone: String,
    pub lang: String,
    pub updated_at: String,
    pub running: bool,
    pub pid: Option<u32>,
}

#[derive(Serialize, Clone, Debug)]
pub struct RunSnapshot {
    pub id: String,
    pub running: bool,
    pub pid: Option<u32>,
}

#[derive(Serialize, Clone, Debug)]
pub struct ExtensionInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub path: String,
    pub used_by_count: usize,
    pub used_by_names: Vec<String>,
}

#[derive(Serialize, Clone, Debug)]
pub struct CreateProfileResult {
    pub profile: ProfileDetail,
    pub started: bool,
}

#[derive(Deserialize, Debug)]
pub struct CreateProfileRequest {
    pub name: String,
    pub platform: String,
    #[serde(default)]
    pub seed: Option<i64>,
    #[serde(default)]
    pub platform_version: Option<String>,
    #[serde(default)]
    pub brand_version: Option<String>,
    pub timezone: String,
    pub lang: String,
    #[serde(default)]
    pub accept_lang: Option<String>,
    #[serde(default)]
    pub hardware_concurrency: Option<u32>,
    #[serde(default)]
    pub proxy: Option<String>,
    #[serde(default)]
    pub home_url: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub start_after_create: Option<bool>,
}

#[derive(Deserialize, Debug)]
pub struct UpdateProfileRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub brand_version: Option<String>,
    #[serde(default)]
    pub proxy: Option<String>,
    #[serde(default)]
    pub home_url: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub extensions: Option<Vec<ExtensionRef>>,
}

#[derive(Deserialize, Debug)]
pub struct ImportExtensionRequest {
    pub source_dir: String,
    #[serde(default)]
    pub id: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct ImportExtensionFromStoreRequest {
    pub url_or_id: String,
}

#[derive(Deserialize, Debug)]
pub struct ImportExtensionFromCrxRequest {
    pub path: String,
    #[serde(default)]
    pub id: Option<String>,
}

pub fn default_platform_version(platform: &str) -> &'static str {
    match platform {
        "windows" => "10.0.19045.0",
        "macos" => "15.2.0",
        _ => "6.8.0",
    }
}

pub fn default_brand_version(platform: &str) -> &'static str {
    match platform {
        "windows" => "148.0.7451.844",
        "macos" => "148.0.1396.25",
        _ => "148.0.7778.215",
    }
}

pub fn normalize_brand_version(raw: &str) -> Result<String, String> {
    let value = raw.trim();
    if value.is_empty() {
        return Err("浏览器版本不能为空".to_string());
    }
    let parts: Vec<&str> = value.split('.').collect();
    let valid = (1..=4).contains(&parts.len())
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.chars().all(|ch| ch.is_ascii_digit()));
    if !valid {
        return Err("浏览器版本只能由 1 到 4 段数字组成，例如 150.0.7871.186".to_string());
    }
    Ok(value.to_string())
}

pub fn default_accept_lang(lang: &str) -> String {
    match lang {
        "zh-CN" => "zh-CN,zh;q=0.9,en;q=0.8".to_string(),
        "ja-JP" => "ja-JP,ja;q=0.9,en;q=0.8".to_string(),
        "ko-KR" => "ko-KR,ko;q=0.9,en;q=0.8".to_string(),
        "en-SG" => "en-SG,en;q=0.9,zh;q=0.7".to_string(),
        "en-US" => "en-US,en;q=0.9".to_string(),
        "fr-FR" => "fr-FR,fr;q=0.9,en;q=0.8".to_string(),
        other => {
            let primary = other.split('-').next().unwrap_or(other);
            if primary.eq_ignore_ascii_case("en") {
                format!("{other},en;q=0.9")
            } else {
                format!("{other},{primary};q=0.9,en;q=0.8")
            }
        }
    }
}

pub fn valid_platform(platform: &str) -> bool {
    matches!(platform, "windows" | "macos" | "linux")
}

pub fn is_safe_home_url(value: &str) -> bool {
    let value = value.trim();
    if value.is_empty() || value.starts_with('-') {
        return false;
    }
    let lower = value.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

pub fn normalize_home_url(raw: &str) -> Result<String, String> {
    let value = raw.trim();
    if value.is_empty() {
        return Ok(String::new());
    }
    if !is_safe_home_url(value) {
        return Err("主页只支持 http:// 或 https://，且不能以 - 开头".to_string());
    }
    Ok(value.to_string())
}
