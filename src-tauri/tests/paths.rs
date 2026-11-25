mod common;

use std::fs;

use common::TempRoot;
use fpbm_lib::domain::AppConfig;
use fpbm_lib::paths;

#[cfg(unix)]
fn make_executable(path: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    let mut permissions = fs::metadata(path).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).unwrap();
}

#[test]
fn probes_chrome_file() {
    let temp = TempRoot::new();
    let chrome = temp.path().join("chrome");
    fs::write(&chrome, b"#!/bin/sh\n").unwrap();
    #[cfg(unix)]
    make_executable(&chrome);

    assert!(paths::probe_chrome(chrome.to_str().unwrap()));
    assert!(!paths::probe_chrome(""));
    assert!(!paths::probe_chrome(
        temp.path().join("missing").to_str().unwrap()
    ));
}

#[cfg(unix)]
#[test]
fn rejects_non_executable_file() {
    let temp = TempRoot::new();
    let chrome = temp.path().join("chrome");
    fs::write(&chrome, b"#!/bin/sh\n").unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = fs::metadata(&chrome).unwrap().permissions();
        permissions.set_mode(0o644);
        fs::set_permissions(&chrome, permissions).unwrap();
    }

    assert!(!paths::probe_chrome(chrome.to_str().unwrap()));
}

#[test]
fn resolves_configured_chrome() {
    let temp = TempRoot::new();
    let chrome = temp.path().join("chrome");
    fs::write(&chrome, b"#!/bin/sh\n").unwrap();
    #[cfg(unix)]
    make_executable(&chrome);

    let config = AppConfig {
        chrome_path: chrome.to_string_lossy().into_owned(),
        ..AppConfig::default()
    };
    assert_eq!(paths::resolve_chrome(&config).unwrap(), chrome);

    let missing = AppConfig {
        chrome_path: "/definitely/missing/fpbm-chrome".to_string(),
        ..AppConfig::default()
    };
    assert!(paths::resolve_chrome(&missing).is_err());
}

#[cfg(unix)]
#[test]
fn resolve_rejects_non_executable_chrome() {
    let temp = TempRoot::new();
    let chrome = temp.path().join("chrome");
    fs::write(&chrome, b"#!/bin/sh\n").unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = fs::metadata(&chrome).unwrap().permissions();
        permissions.set_mode(0o644);
        fs::set_permissions(&chrome, permissions).unwrap();
    }

    let config = AppConfig {
        chrome_path: chrome.to_string_lossy().into_owned(),
        ..AppConfig::default()
    };
    assert!(paths::resolve_chrome(&config).is_err());
}
