mod common;

use std::collections::HashMap;
use std::io::Write;

use common::{sample_profile, TempRoot};
use fpbm_lib::domain::{ExtensionRef, ProfileIndex};
use fpbm_lib::extension::{library, webstore};
use fpbm_lib::store::fs_store::FsStore;

const DEEPL_ID: &str = "cofdbpoegempjloogbagkncekinflcnj";

fn store_in(temp: &TempRoot) -> FsStore {
    FsStore::open_at(temp.path().join("data")).expect("open store")
}

fn make_zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, content) in files {
        writer
            .start_file(
                *name,
                zip::write::SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Deflated),
            )
            .unwrap();
        writer.write_all(content).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

#[test]
fn resolves_i18n_placeholders() {
    let mut messages = HashMap::new();
    messages.insert("appname".to_string(), "真实名称".to_string());

    assert_eq!(
        library::resolve_i18n_string("__MSG_appName__", &messages),
        "真实名称"
    );
    assert_eq!(
        library::resolve_i18n_string("前缀 __MSG_missing__ 后缀", &messages),
        "前缀 __MSG_missing__ 后缀"
    );
}

#[test]
fn sanitizes_extension_ids() {
    assert_eq!(library::sanitize_id("My Extension"), "My_Extension");
    assert_eq!(library::sanitize_id(".."), "extension");
    assert_eq!(library::sanitize_id(",.."), "extension");
    assert_eq!(library::sanitize_id(",."), "extension");
    assert_eq!(library::sanitize_id(" .."), "extension");
    assert_eq!(library::sanitize_id(""), "extension");
}

#[test]
fn parses_store_ids() {
    assert_eq!(webstore::parse_store_id(DEEPL_ID).unwrap(), DEEPL_ID);
    let url = format!(
        "https://chromewebstore.google.com/detail/deepl-translate-and-write/{DEEPL_ID}?hl=zh"
    );
    assert_eq!(webstore::parse_store_id(&url).unwrap(), DEEPL_ID);
    assert!(webstore::parse_store_id("not an id").is_err());
}

#[test]
fn parses_crx3_header() {
    let header = b"header-data";
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"Cr24");
    bytes.extend_from_slice(&3u32.to_le_bytes());
    bytes.extend_from_slice(&(header.len() as u32).to_le_bytes());
    bytes.extend_from_slice(header);
    bytes.extend_from_slice(b"PK\x03\x04zip");

    assert_eq!(
        webstore::crx_zip_offset(&bytes).unwrap(),
        12 + header.len()
    );
    assert_eq!(webstore::unpack_crx_bytes(&bytes).unwrap(), b"PK\x03\x04zip");
}

#[test]
fn parses_crx2_header() {
    let public_key = b"pubkey";
    let signature = b"sig";
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"Cr24");
    bytes.extend_from_slice(&2u32.to_le_bytes());
    bytes.extend_from_slice(&(public_key.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&(signature.len() as u32).to_le_bytes());
    bytes.extend_from_slice(public_key);
    bytes.extend_from_slice(signature);
    bytes.extend_from_slice(b"PK\x03\x04zip");

    assert_eq!(
        webstore::crx_zip_offset(&bytes).unwrap(),
        16 + public_key.len() + signature.len()
    );
}

#[test]
fn accepts_raw_zip_bytes() {
    assert_eq!(webstore::crx_zip_offset(b"PK\x03\x04zip").unwrap(), 0);
    assert!(webstore::crx_zip_offset(b"not a crx").is_err());
}

#[test]
fn installs_zip_with_localized_manifest() {
    let temp = TempRoot::new();
    let store = store_in(&temp);
    let zip_bytes = make_zip(&[
        (
            "manifest.json",
            br#"{"name":"__MSG_appName__","version":"1.2.3","description":"__MSG_appDesc__","default_locale":"en"}"#,
        ),
        (
            "_locales/en/messages.json",
            br#"{"appName":{"message":"Real Name"},"appDesc":{"message":"Real Desc"}}"#,
        ),
        ("background.js", b"console.log(1);"),
    ]);

    let info = library::install_zip_bytes(&store, &zip_bytes, "test_ext").unwrap();

    assert_eq!(info.name, "Real Name");
    assert_eq!(info.version, "1.2.3");
    assert_eq!(info.description, "Real Desc");
    assert!(store.extensions_dir().join("test_ext/manifest.json").is_file());
    assert!(store.extensions_dir().join("test_ext/background.js").is_file());
}

#[test]
fn lists_extensions_with_usage() {
    let temp = TempRoot::new();
    let mut store = store_in(&temp);
    let zip_bytes = make_zip(&[(
        "manifest.json",
        br#"{"name":"Test Extension","version":"1.0.0"}"#,
    )]);
    library::install_zip_bytes(&store, &zip_bytes, "ext_a").unwrap();

    let mut meta = sample_profile("p_a");
    meta.extensions = vec![ExtensionRef {
        id: "ext_a".to_string(),
        enabled: true,
    }];
    store.ensure_profile_dirs("p_a").unwrap();
    store.save_meta(&meta).unwrap();
    let mut index = ProfileIndex::default();
    index.profiles.push(meta.index_entry());
    store.save_index(&index).unwrap();

    let list = library::list_extensions(&mut store).unwrap();
    let extension = list.iter().find(|item| item.id == "ext_a").unwrap();
    assert_eq!(extension.used_by_count, 1);
    assert_eq!(extension.used_by_names, vec!["测试档案".to_string()]);
}

#[test]
fn removes_extension_and_profile_references() {
    let temp = TempRoot::new();
    let mut store = store_in(&temp);
    let zip_bytes = make_zip(&[(
        "manifest.json",
        br#"{"name":"Test Extension","version":"1.0.0"}"#,
    )]);
    library::install_zip_bytes(&store, &zip_bytes, "ext_a").unwrap();

    let mut meta = sample_profile("p_a");
    meta.extensions = vec![ExtensionRef {
        id: "ext_a".to_string(),
        enabled: true,
    }];
    store.ensure_profile_dirs("p_a").unwrap();
    store.save_meta(&meta).unwrap();
    let mut index = ProfileIndex::default();
    index.profiles.push(meta.index_entry());
    store.save_index(&index).unwrap();

    library::remove_extension(&mut store, "ext_a").unwrap();

    assert!(store.load_meta("p_a").unwrap().extensions.is_empty());
    assert!(!store.extensions_dir().join("ext_a").exists());
}

#[test]
fn rejects_unsafe_install_id() {
    let temp = TempRoot::new();
    let store = store_in(&temp);
    let zip_bytes = make_zip(&[(
        "manifest.json",
        br#"{"name":"Test","version":"1.0.0"}"#,
    )]);

    let error = library::install_zip_bytes(&store, &zip_bytes, "..").unwrap_err();

    assert!(error.contains("不合法"));
    assert!(store.root().exists());
    assert!(store.extensions_dir().exists());
}

#[test]
fn rejects_invalid_manifest_without_installing() {
    let temp = TempRoot::new();
    let store = store_in(&temp);
    let zip_bytes = make_zip(&[("manifest.json", b"not json")]);

    let error = library::install_zip_bytes(&store, &zip_bytes, "bad_ext").unwrap_err();

    assert!(error.contains("解析 manifest.json"));
    assert!(!store.extensions_dir().join("bad_ext").exists());
}

#[test]
fn keeps_existing_extension_when_reimport_is_invalid() {
    let temp = TempRoot::new();
    let store = store_in(&temp);
    let good = make_zip(&[(
        "manifest.json",
        br#"{"name":"Good","version":"1.0.0"}"#,
    )]);
    library::install_zip_bytes(&store, &good, "ext_a").unwrap();

    let bad = make_zip(&[("manifest.json", b"not json")]);
    assert!(library::install_zip_bytes(&store, &bad, "ext_a").is_err());

    let manifest =
        std::fs::read(store.extensions_dir().join("ext_a/manifest.json")).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&manifest).unwrap();
    assert_eq!(value["name"], "Good");
}

#[test]
fn rejects_import_that_contains_extension_library() {
    let temp = TempRoot::new();
    let store = store_in(&temp);
    std::fs::write(
        temp.path().join("manifest.json"),
        br#"{"name":"Test","version":"1.0.0"}"#,
    )
    .unwrap();

    let error = library::import_from_dir(
        &store,
        temp.path().to_str().unwrap(),
        None,
    )
    .unwrap_err();

    assert!(error.contains("互相包含"));
}

#[test]
fn counts_same_named_profiles() {
    let temp = TempRoot::new();
    let mut store = store_in(&temp);
    let zip_bytes = make_zip(&[(
        "manifest.json",
        br#"{"name":"Test Extension","version":"1.0.0"}"#,
    )]);
    library::install_zip_bytes(&store, &zip_bytes, "ext_a").unwrap();

    let mut index = ProfileIndex::default();
    for id in ["p_a", "p_b"] {
        let mut meta = sample_profile(id);
        meta.extensions = vec![ExtensionRef {
            id: "ext_a".to_string(),
            enabled: true,
        }];
        store.ensure_profile_dirs(id).unwrap();
        store.save_meta(&meta).unwrap();
        index.profiles.push(meta.index_entry());
    }
    store.save_index(&index).unwrap();

    let list = library::list_extensions(&mut store).unwrap();
    let extension = list.iter().find(|item| item.id == "ext_a").unwrap();
    assert_eq!(extension.used_by_count, 2);
    assert_eq!(extension.used_by_names, vec!["测试档案".to_string()]);
}

#[test]
fn lists_manually_placed_ids_with_spaces() {
    let temp = TempRoot::new();
    let mut store = store_in(&temp);
    let dir = store.extensions_dir().join("my ext");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("manifest.json"),
        br#"{"name":"Space Extension","version":"1.0.0"}"#,
    )
    .unwrap();

    let list = library::list_extensions(&mut store).unwrap();
    assert!(list.iter().any(|item| item.id == "my ext"));
}

#[test]
fn reports_missing_enabled_extensions() {
    let temp = TempRoot::new();
    let store = store_in(&temp);
    let dir = store.extensions_dir().join("ext_present");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("manifest.json"),
        br#"{"name":"Present","version":"1.0.0"}"#,
    )
    .unwrap();

    let mut meta = sample_profile("p_a");
    meta.extensions = vec![
        ExtensionRef {
            id: "ext_present".to_string(),
            enabled: true,
        },
        ExtensionRef {
            id: "ext_missing".to_string(),
            enabled: true,
        },
        ExtensionRef {
            id: "ext_disabled".to_string(),
            enabled: false,
        },
    ];

    let missing = library::missing_extension_ids(&store, &meta);
    assert_eq!(missing, vec!["ext_missing".to_string()]);
}

#[test]
fn resolves_only_enabled_existing_extensions() {
    let temp = TempRoot::new();
    let store = store_in(&temp);
    for id in ["ext_on", "ext_off"] {
        let dir = store.extensions_dir().join(id);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("manifest.json"), br#"{"name":"x","version":"1"}"#).unwrap();
    }

    let mut meta = sample_profile("p_a");
    meta.extensions = vec![
        ExtensionRef {
            id: "ext_on".to_string(),
            enabled: true,
        },
        ExtensionRef {
            id: "ext_off".to_string(),
            enabled: false,
        },
    ];

    let paths = library::enabled_extension_paths(&store, &meta);
    assert_eq!(paths, vec![store.extensions_dir().join("ext_on")]);
}
