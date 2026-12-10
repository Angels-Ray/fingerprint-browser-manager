mod common;

use std::path::PathBuf;

use common::sample_profile;
use fpbm_lib::chrome::args::build_chrome_args;

fn has(args: &[String], value: &str) -> bool {
    args.iter().any(|arg| arg == value)
}

#[test]
fn builds_fingerprint_arguments() {
    let mut profile = sample_profile("p_test");
    profile.hardware_concurrency = Some(8);
    let user_data = PathBuf::from("/tmp/fpbm-user-data");

    let args = build_chrome_args(&profile, &user_data, &[]);

    assert!(has(&args, "--user-data-dir=/tmp/fpbm-user-data"));
    assert!(has(&args, "--fingerprint=123456"));
    assert!(has(&args, "--fingerprint-platform=windows"));
    assert!(has(&args, "--fingerprint-platform-version=10.0.19045.0"));
    assert!(has(&args, "--fingerprint-brand=Chrome"));
    assert!(has(&args, "--fingerprint-brand-version=148.0.7451.844"));
    assert!(has(&args, "--fingerprint-hardware-concurrency=8"));
    assert!(has(&args, "--timezone=Asia/Tokyo"));
    assert!(has(&args, "--lang=ja-JP"));
    assert!(has(&args, "--accept-lang=ja-JP,ja;q=0.9,en;q=0.8"));
}

#[test]
fn proxy_extensions_and_home_url() {
    let mut profile = sample_profile("p_test");
    profile.proxy = "socks5://127.0.0.1:1080".to_string();
    profile.home_url = "https://example.com".to_string();
    let user_data = PathBuf::from("/tmp/fpbm-user-data");
    let extensions = vec![
        PathBuf::from("/extensions/first"),
        PathBuf::from("/extensions/second"),
    ];

    let args = build_chrome_args(&profile, &user_data, &extensions);

    assert!(has(&args, "--proxy-server=socks5://127.0.0.1:1080"));
    assert!(has(&args, "--load-extension=/extensions/first,/extensions/second"));
    assert_eq!(args.last().map(String::as_str), Some("https://example.com"));
}

#[test]
fn drops_unsafe_home_url() {
    let mut profile = sample_profile("p_test");
    profile.home_url = "--user-data-dir=/tmp/shared".to_string();
    let user_data = PathBuf::from("/tmp/fpbm-user-data");

    let args = build_chrome_args(&profile, &user_data, &[]);

    assert!(!args.contains(&"--user-data-dir=/tmp/shared".to_string()));
    assert_eq!(
        args.last().map(String::as_str),
        Some("--no-default-browser-check")
    );
}

#[test]
fn validates_brand_version() {
    use fpbm_lib::domain::normalize_brand_version;

    assert_eq!(
        normalize_brand_version("150.0.7871.186").unwrap(),
        "150.0.7871.186"
    );
    assert_eq!(normalize_brand_version("150").unwrap(), "150");
    assert!(normalize_brand_version("").is_err());
    assert!(normalize_brand_version("150.a").is_err());
    assert!(normalize_brand_version("1.2.3.4.5").is_err());
}

#[test]
fn validates_home_url() {
    use fpbm_lib::domain::{is_safe_home_url, normalize_home_url};

    assert!(is_safe_home_url("https://example.com"));
    assert!(!is_safe_home_url("--remote-debugging-port=9222"));
    assert!(!is_safe_home_url("javascript:alert(1)"));
    assert_eq!(
        normalize_home_url("  https://example.com  ").unwrap(),
        "https://example.com"
    );
    assert!(normalize_home_url("--user-data-dir=/tmp/x").is_err());
}

#[test]
fn omits_optional_arguments() {
    let profile = sample_profile("p_test");
    let user_data = PathBuf::from("/tmp/fpbm-user-data");

    let args = build_chrome_args(&profile, &user_data, &[]);

    assert!(!args.iter().any(|arg| arg.starts_with("--proxy-server")));
    assert!(!args.iter().any(|arg| arg.starts_with("--load-extension")));
    assert!(!args
        .iter()
        .any(|arg| arg.starts_with("--fingerprint-hardware-concurrency")));
    assert!(!args
        .iter()
        .any(|arg| arg.starts_with("--disable-extensions-except")));
    assert_eq!(
        args.last().map(String::as_str),
        Some("--no-default-browser-check")
    );
}
