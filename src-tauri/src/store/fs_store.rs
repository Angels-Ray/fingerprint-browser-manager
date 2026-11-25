use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use serde::Serialize;

use crate::domain::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CacheKey {
    modified: SystemTime,
    len: u64,
    #[cfg(unix)]
    ctime: i64,
    #[cfg(unix)]
    ctime_nsec: i64,
}

struct Cached<T> {
    key: Option<CacheKey>,
    value: T,
}

pub struct FsStore {
    root: PathBuf,
    index_cache: Option<Cached<ProfileIndex>>,
    config_cache: Option<Cached<AppConfig>>,
}

fn cache_key(path: &Path) -> Option<CacheKey> {
    let meta = fs::metadata(path).ok()?;
    let modified = meta.modified().ok()?;
    Some(CacheKey {
        modified,
        len: meta.len(),
        #[cfg(unix)]
        ctime: meta.ctime(),
        #[cfg(unix)]
        ctime_nsec: meta.ctime_nsec(),
    })
}

fn validate_id(id: &str) -> Result<(), String> {
    if id.is_empty()
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err("档案 id 不合法".to_string());
    }
    Ok(())
}

impl FsStore {
    pub fn open() -> Result<Self, String> {
        Self::open_at(crate::paths::data_dir()?)
    }

    pub fn open_at(root: PathBuf) -> Result<Self, String> {
        fs::create_dir_all(root.join("profiles"))
            .map_err(|e| format!("创建档案目录失败：{e}"))?;
        fs::create_dir_all(root.join("extensions"))
            .map_err(|e| format!("创建扩展目录失败：{e}"))?;
        let _ = fs::remove_dir_all(root.join(".trash"));
        Ok(Self {
            root,
            index_cache: None,
            config_cache: None,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn profiles_dir(&self) -> PathBuf {
        self.root.join("profiles")
    }

    pub fn extensions_dir(&self) -> PathBuf {
        self.root.join("extensions")
    }

    pub fn index_path(&self) -> PathBuf {
        self.root.join("profiles.json")
    }

    pub fn config_path(&self) -> PathBuf {
        self.root.join("config.json")
    }

    pub fn profile_dir(&self, id: &str) -> Result<PathBuf, String> {
        validate_id(id)?;
        Ok(self.profiles_dir().join(id))
    }

    pub fn meta_path(&self, id: &str) -> Result<PathBuf, String> {
        Ok(self.profile_dir(id)?.join("meta.json"))
    }

    pub fn run_path(&self, id: &str) -> Result<PathBuf, String> {
        Ok(self.profile_dir(id)?.join("run.json"))
    }

    pub fn user_data_dir(&self, id: &str) -> Result<PathBuf, String> {
        Ok(self.profile_dir(id)?.join("user-data"))
    }

    pub fn ensure_profile_dirs(&self, id: &str) -> Result<PathBuf, String> {
        let user_data_dir = self.user_data_dir(id)?;
        fs::create_dir_all(&user_data_dir).map_err(|e| format!("创建档案目录失败：{e}"))?;
        Ok(user_data_dir)
    }

    pub fn load_index(&mut self) -> Result<ProfileIndex, String> {
        let path = self.index_path();
        let key = cache_key(&path);
        if let Some(cached) = &self.index_cache {
            if cached.key == key {
                return Ok(cached.value.clone());
            }
        }
        let index = match fs::read(&path) {
            Ok(bytes) => match serde_json::from_slice::<ProfileIndex>(&bytes) {
                Ok(index) => {
                    if index.version > INDEX_VERSION {
                        return Err(format!(
                            "档案索引版本过新（{} > {}）",
                            index.version, INDEX_VERSION
                        ));
                    }
                    index
                }
                Err(err) => {
                    let rebuilt = self.scan_index_from_metas()?;
                    if rebuilt.profiles.is_empty() {
                        return Err(format!(
                            "解析档案索引失败（{}）：{err}",
                            path.display()
                        ));
                    }
                    self.index_cache = Some(Cached {
                        key,
                        value: rebuilt.clone(),
                    });
                    return Ok(rebuilt);
                }
            },
            Err(err) if err.kind() == ErrorKind::NotFound => {
                let rebuilt = self.scan_index_from_metas()?;
                if !rebuilt.profiles.is_empty() {
                    self.index_cache = Some(Cached {
                        key,
                        value: rebuilt.clone(),
                    });
                    return Ok(rebuilt);
                }
                ProfileIndex::default()
            }
            Err(err) => return Err(format!("读取档案索引失败：{err}")),
        };
        self.index_cache = Some(Cached {
            key,
            value: index.clone(),
        });
        Ok(index)
    }

    fn scan_index_from_metas(&self) -> Result<ProfileIndex, String> {
        let mut profiles = Vec::new();
        let entries = match fs::read_dir(self.profiles_dir()) {
            Ok(entries) => entries,
            Err(err) if err.kind() == ErrorKind::NotFound => {
                return Ok(ProfileIndex::default());
            }
            Err(err) => return Err(format!("读取档案目录失败：{err}")),
        };
        for entry in entries.flatten() {
            let is_dir = entry
                .file_type()
                .map(|kind| kind.is_dir())
                .unwrap_or(false);
            if !is_dir {
                continue;
            }
            let Some(name) = entry.file_name().to_str().map(str::to_string) else {
                continue;
            };
            if validate_id(&name).is_err() {
                continue;
            }
            let meta_path = entry.path().join("meta.json");
            let Ok(bytes) = fs::read(&meta_path) else {
                continue;
            };
            let Ok(meta) = serde_json::from_slice::<ProfileMeta>(&bytes) else {
                continue;
            };
            if meta.id != name {
                continue;
            }
            profiles.push(meta.index_entry());
        }
        Ok(ProfileIndex {
            version: INDEX_VERSION,
            profiles,
        })
    }

    pub fn save_index(&mut self, index: &ProfileIndex) -> Result<(), String> {
        let path = self.index_path();
        write_json_atomic(&path, index)?;
        self.index_cache = Some(Cached {
            key: cache_key(&path),
            value: index.clone(),
        });
        Ok(())
    }

    pub fn upsert_index_entry(&mut self, entry: ProfileIndexEntry) -> Result<(), String> {
        let mut index = self.load_index()?;
        if let Some(slot) = index.profiles.iter_mut().find(|p| p.id == entry.id) {
            *slot = entry;
        } else {
            index.profiles.push(entry);
        }
        self.save_index(&index)
    }

    pub fn load_config(&mut self) -> Result<AppConfig, String> {
        let path = self.config_path();
        let key = cache_key(&path);
        if let Some(cached) = &self.config_cache {
            if cached.key == key {
                return Ok(cached.value.clone());
            }
        }
        let config = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| format!("解析配置文件失败（{}）：{e}", path.display()))?,
            Err(err) if err.kind() == ErrorKind::NotFound => AppConfig::default(),
            Err(err) => return Err(format!("读取配置文件失败：{err}")),
        };
        self.config_cache = Some(Cached {
            key,
            value: config.clone(),
        });
        Ok(config)
    }

    pub fn save_config(&mut self, config: &AppConfig) -> Result<(), String> {
        let path = self.config_path();
        write_json_atomic(&path, config)?;
        self.config_cache = Some(Cached {
            key: cache_key(&path),
            value: config.clone(),
        });
        Ok(())
    }

    pub fn load_meta(&self, id: &str) -> Result<ProfileMeta, String> {
        let path = self.meta_path(id)?;
        match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| format!("解析档案失败（{}）：{e}", path.display())),
            Err(err) if err.kind() == ErrorKind::NotFound => Err(format!("档案不存在：{id}")),
            Err(err) => Err(format!("读取档案失败：{err}")),
        }
    }

    pub fn save_meta(&self, meta: &ProfileMeta) -> Result<(), String> {
        let path = self.meta_path(&meta.id)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("创建档案目录失败：{e}"))?;
        }
        write_json_atomic(&path, meta)
    }

    pub fn read_run(&self, id: &str) -> Option<RunState> {
        let path = self.run_path(id).ok()?;
        let bytes = fs::read(path).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    pub fn write_run(&self, id: &str, pid: u32, proc_start: Option<u64>) -> Result<(), String> {
        let path = self.run_path(id)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("创建运行状态目录失败：{e}"))?;
        }
        write_json_atomic(
            &path,
            &RunState {
                pid,
                proc_start,
                started_at: now_rfc3339(),
            },
        )
    }

    pub fn clear_run(&self, id: &str) -> Result<(), String> {
        let path = self.run_path(id)?;
        match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
            Err(err) => Err(format!("清理运行状态失败：{err}")),
        }
    }

    pub fn detach_profile(&mut self, id: &str) -> Result<Option<PathBuf>, String> {
        validate_id(id)?;
        let dir = self.profiles_dir().join(id);
        let mut index = self.load_index()?;
        let in_index = index.profiles.iter().any(|p| p.id == id);
        if !in_index && !dir.exists() {
            return Err(format!("档案不存在：{id}"));
        }
        index.profiles.retain(|p| p.id != id);
        self.save_index(&index)?;
        Ok(if dir.exists() { Some(dir) } else { None })
    }

    pub fn remove_profile(&mut self, id: &str) -> Result<(), String> {
        if let Some(dir) = self.detach_profile(id)? {
            fs::remove_dir_all(&dir).map_err(|e| {
                format!("档案已从列表移除，但删除目录失败（{}）：{e}", dir.display())
            })?;
        }
        Ok(())
    }
}

fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建目录失败：{e}"))?;
    }
    let bytes =
        serde_json::to_vec_pretty(value).map_err(|e| format!("序列化 JSON 失败：{e}"))?;
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("data.json");
    let tmp = path.with_file_name(format!(
        ".{file_name}.tmp-{}",
        uuid::Uuid::new_v4().simple()
    ));
    let result = (|| -> std::io::Result<()> {
        let mut file = File::create(&tmp)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        fs::rename(&tmp, path)?;
        #[cfg(unix)]
        if let Some(parent) = path.parent() {
            if let Ok(dir) = File::open(parent) {
                let _ = dir.sync_all();
            }
        }
        Ok(())
    })();
    if let Err(err) = result {
        let _ = fs::remove_file(&tmp);
        return Err(format!("写入文件失败（{}）：{err}", path.display()));
    }
    Ok(())
}
