mod common;

use std::fs;
use std::time::Duration;

use common::{sample_profile, TempRoot};
use fpbm_lib::domain::{AppConfig, ProfileIndex};
use fpbm_lib::store::fs_store::FsStore;

fn open(temp: &TempRoot) -> FsStore {
    FsStore::open_at(temp.path().join("data")).expect("open store")
}

#[test]
fn profile_meta_roundtrip() {
    let temp = TempRoot::new();
    let store = open(&temp);
    let profile = sample_profile("p_abc");

    store.ensure_profile_dirs("p_abc").unwrap();
    store.save_meta(&profile).unwrap();

    assert!(store.user_data_dir("p_abc").unwrap().is_dir());
    assert_eq!(store.load_meta("p_abc").unwrap(), profile);
    assert!(store.load_meta("p_missing").is_err());
}

#[test]
fn index_cache_reloads_when_file_changes() {
    let temp = TempRoot::new();
    let mut store = open(&temp);
    let mut index = ProfileIndex::default();
    index.profiles.push(sample_profile("p_a").index_entry());
    store.save_index(&index).unwrap();

    assert_eq!(store.load_index().unwrap(), index);
    assert_eq!(store.load_index().unwrap(), index);

    std::thread::sleep(Duration::from_millis(20));
    let mut changed = index.clone();
    changed.profiles[0].name = "改名后的档案".to_string();
    fs::write(
        store.index_path(),
        serde_json::to_vec_pretty(&changed).unwrap(),
    )
    .unwrap();

    assert_eq!(store.load_index().unwrap(), changed);
}

#[test]
fn config_cache_updates_on_write() {
    let temp = TempRoot::new();
    let mut store = open(&temp);
    let config = AppConfig {
        chrome_path: "/tmp/chrome".to_string(),
        default_platform: "macos".to_string(),
        theme: "light".to_string(),
    };

    store.save_config(&config).unwrap();
    assert_eq!(store.load_config().unwrap(), config);
}

#[test]
fn run_state_roundtrip() {
    let temp = TempRoot::new();
    let store = open(&temp);
    store.ensure_profile_dirs("p_a").unwrap();

    store.write_run("p_a", 4321, None).unwrap();
    let run = store.read_run("p_a").expect("run state");
    assert_eq!(run.pid, 4321);
    assert!(!run.started_at.is_empty());

    store.clear_run("p_a").unwrap();
    assert!(store.read_run("p_a").is_none());
}

#[test]
fn removes_profile_directory_and_index_entry() {
    let temp = TempRoot::new();
    let mut store = open(&temp);
    let profile = sample_profile("p_a");

    store.ensure_profile_dirs("p_a").unwrap();
    store.save_meta(&profile).unwrap();
    let mut index = ProfileIndex::default();
    index.profiles.push(profile.index_entry());
    store.save_index(&index).unwrap();

    store.remove_profile("p_a").unwrap();

    assert!(store.load_index().unwrap().profiles.is_empty());
    assert!(!store.profile_dir("p_a").unwrap().exists());
    assert!(store.remove_profile("p_a").is_err());
}

#[test]
fn rebuilds_missing_index_from_meta_files() {
    let temp = TempRoot::new();
    let mut store = open(&temp);
    let profile = sample_profile("p_a");
    store.ensure_profile_dirs("p_a").unwrap();
    store.save_meta(&profile).unwrap();

    assert!(!store.index_path().exists());
    let index = store.load_index().unwrap();

    assert_eq!(index.profiles.len(), 1);
    assert_eq!(index.profiles[0].id, "p_a");
}

#[test]
fn rebuilds_corrupt_index_from_meta_files() {
    let temp = TempRoot::new();
    let mut store = open(&temp);
    let profile = sample_profile("p_a");
    store.ensure_profile_dirs("p_a").unwrap();
    store.save_meta(&profile).unwrap();
    fs::write(store.index_path(), b"not json").unwrap();

    let index = store.load_index().unwrap();

    assert_eq!(index.profiles.len(), 1);
    assert_eq!(index.profiles[0].id, "p_a");
}

#[test]
fn corrupt_index_without_meta_files_is_error() {
    let temp = TempRoot::new();
    let mut store = open(&temp);
    fs::write(store.index_path(), b"not json").unwrap();

    assert!(store.load_index().is_err());
}

#[test]
fn rejects_newer_index_version() {
    let temp = TempRoot::new();
    let mut store = open(&temp);
    fs::write(store.index_path(), br#"{"version":99,"profiles":[]}"#).unwrap();

    assert!(store.load_index().is_err());
}

#[test]
fn cleans_trash_on_open() {
    let temp = TempRoot::new();
    let root = temp.path().join("data");
    std::fs::create_dir_all(root.join(".trash/leftover")).unwrap();

    let _store = FsStore::open_at(root.clone()).unwrap();

    assert!(!root.join(".trash").exists());
}

#[test]
fn rejects_unsafe_profile_id() {
    let temp = TempRoot::new();
    let store = open(&temp);
    assert!(store.profile_dir("../escape").is_err());
    assert!(store.user_data_dir("a/b").is_err());
}
