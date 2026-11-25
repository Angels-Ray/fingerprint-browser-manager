#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};

pub struct TempRoot(PathBuf);

impl TempRoot {
    pub fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "fpbm-test-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&path).expect("create temp root");
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn sample_profile(id: &str) -> fpbm_lib::domain::ProfileMeta {
    fpbm_lib::domain::ProfileMeta {
        id: id.to_string(),
        name: "测试档案".to_string(),
        seed: 123456,
        platform: "windows".to_string(),
        platform_version: "10.0.19045.0".to_string(),
        brand: "Chrome".to_string(),
        brand_version: "148.0.7451.844".to_string(),
        timezone: "Asia/Tokyo".to_string(),
        lang: "ja-JP".to_string(),
        accept_lang: "ja-JP,ja;q=0.9,en;q=0.8".to_string(),
        hardware_concurrency: None,
        proxy: String::new(),
        home_url: String::new(),
        notes: String::new(),
        tags: Vec::new(),
        extensions: Vec::new(),
        locked_fingerprint: true,
        created_at: "2026-07-28T21:06:01.000000000+08:00".to_string(),
        updated_at: "2026-07-28T21:06:01.000000000+08:00".to_string(),
    }
}
