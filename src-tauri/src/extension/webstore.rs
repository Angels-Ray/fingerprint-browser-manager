use std::fs;
use std::io::{Cursor, Read};
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use crate::domain::ExtensionInfo;
use crate::store::fs_store::FsStore;

pub(crate) const MAX_CRX_BYTES: u64 = 200 * 1024 * 1024;
const MAX_ZIP_ENTRIES: usize = 10_000;
const MAX_EXTRACTED_BYTES: u64 = 512 * 1024 * 1024;

fn is_extension_id(value: &str) -> bool {
    value.len() == 32
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphabetic() && ('a'..='p').contains(&ch.to_ascii_lowercase()))
}

pub fn parse_store_id(input: &str) -> Result<String, String> {
    let trimmed = input.trim();
    if is_extension_id(trimmed) {
        return Ok(trimmed.to_ascii_lowercase());
    }
    for segment in trimmed.split(|ch: char| {
        matches!(
            ch,
            '/' | '?' | '&' | '=' | '#' | ';' | ',' | '"' | '\'' | '<' | '>'
        )
    }) {
        let segment = segment.trim();
        if is_extension_id(segment) {
            return Ok(segment.to_ascii_lowercase());
        }
    }
    Err("无法从输入中识别扩展 id".to_string())
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, String> {
    let slice = bytes
        .get(offset..offset + 4)
        .ok_or_else(|| "CRX 文件头不完整".to_string())?;
    let array: [u8; 4] = slice
        .try_into()
        .map_err(|_| "CRX 文件头不完整".to_string())?;
    Ok(u32::from_le_bytes(array))
}

pub fn crx_zip_offset(bytes: &[u8]) -> Result<usize, String> {
    if bytes.starts_with(b"PK\x03\x04") {
        return Ok(0);
    }
    if bytes.len() < 12 || &bytes[0..4] != b"Cr24" {
        return Err("不是有效的 CRX/ZIP 文件".to_string());
    }
    let version = read_u32(bytes, 4)?;
    let header_len = match version {
        2 => 16u64 + read_u32(bytes, 8)? as u64 + read_u32(bytes, 12)? as u64,
        3 => 12u64 + read_u32(bytes, 8)? as u64,
        _ => return Err(format!("不支持的 CRX 版本：{version}")),
    };
    let offset = usize::try_from(header_len).map_err(|_| "CRX 文件头过大".to_string())?;
    if offset >= bytes.len() {
        return Err("CRX 文件不完整".to_string());
    }
    if !bytes[offset..].starts_with(b"PK") {
        return Err("CRX 中未找到 ZIP 数据".to_string());
    }
    Ok(offset)
}

pub fn unpack_crx_bytes(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let offset = crx_zip_offset(bytes)?;
    Ok(bytes[offset..].to_vec())
}

pub(crate) fn extract_zip_bytes(zip_bytes: &[u8], dest: &Path) -> Result<(), String> {
    let cursor = Cursor::new(zip_bytes);
    let mut archive =
        zip::ZipArchive::new(cursor).map_err(|e| format!("解压扩展失败：{e}"))?;
    if archive.len() > MAX_ZIP_ENTRIES {
        return Err(format!("扩展条目过多：{}", archive.len()));
    }
    let mut total: u64 = 0;
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|e| format!("读取压缩条目失败：{e}"))?;
        let Some(relative) = entry.enclosed_name() else {
            continue;
        };
        let output = dest.join(relative);
        if entry.is_dir() {
            fs::create_dir_all(&output).map_err(|e| format!("创建目录失败：{e}"))?;
        } else {
            if total.saturating_add(entry.size()) > MAX_EXTRACTED_BYTES {
                return Err("扩展解压后超过 512 MiB".to_string());
            }
            if let Some(parent) = output.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("创建目录失败：{e}"))?;
            }
            let mut file =
                fs::File::create(&output).map_err(|e| format!("创建文件失败：{e}"))?;
            let copied = std::io::copy(&mut entry, &mut file)
                .map_err(|e| format!("写入文件失败：{e}"))?;
            total = total.saturating_add(copied);
            if total > MAX_EXTRACTED_BYTES {
                return Err("扩展解压后超过 512 MiB".to_string());
            }
        }
    }
    Ok(())
}

fn version_token(text: &str) -> Option<String> {
    text.split_whitespace().find_map(|token| {
        let token = token.trim_matches(|ch: char| !ch.is_ascii_digit() && ch != '.');
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() >= 2
            && parts
                .iter()
                .all(|part| !part.is_empty() && part.chars().all(|ch| ch.is_ascii_digit()))
        {
            Some(token.to_string())
        } else {
            None
        }
    })
}

fn chrome_prodversion(chrome_path: Option<&Path>) -> String {
    if let Some(path) = chrome_path {
        if let Ok(output) = Command::new(path).arg("--version").output() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            if let Some(version) = version_token(&stdout).or_else(|| version_token(&stderr)) {
                return version;
            }
        }
    }
    "148.0.7778.215".to_string()
}

#[cfg(windows)]
const UA_PLATFORM: &str = "Windows NT 10.0; Win64; x64";
#[cfg(not(windows))]
const UA_PLATFORM: &str = "X11; Linux x86_64";

fn download_crx(id: &str, prodversion: &str) -> Result<Vec<u8>, String> {
    let url = format!(
        "https://clients2.google.com/service/update2/crx?response=redirect&prodversion={prodversion}&acceptformat=crx2,crx3&x=id%3D{id}%26uc"
    );
    let user_agent = format!(
        "Mozilla/5.0 ({UA_PLATFORM}) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{prodversion} Safari/537.36"
    );
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(300))
        .redirects(10)
        .build();
    let response = agent
        .get(&url)
        .set("User-Agent", &user_agent)
        .call()
        .map_err(|e| format!("下载扩展失败：{e}"))?;
    let mut bytes = Vec::new();
    response
        .into_reader()
        .take(MAX_CRX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("读取扩展内容失败：{e}"))?;
    if bytes.len() as u64 > MAX_CRX_BYTES {
        return Err("扩展文件超过 200 MiB".to_string());
    }
    if bytes.is_empty() {
        return Err("下载到的扩展为空".to_string());
    }
    Ok(bytes)
}

pub fn download_zip_bytes(id: &str, chrome_path: Option<&Path>) -> Result<Vec<u8>, String> {
    let prodversion = chrome_prodversion(chrome_path);
    let bytes = download_crx(id, &prodversion)?;
    unpack_crx_bytes(&bytes)
}

pub fn import_from_store(
    store: &FsStore,
    url_or_id: &str,
    chrome_path: Option<&Path>,
) -> Result<ExtensionInfo, String> {
    let id = parse_store_id(url_or_id)?;
    let zip_bytes = download_zip_bytes(&id, chrome_path)?;
    crate::extension::library::install_zip_bytes(store, &zip_bytes, &id)
}
