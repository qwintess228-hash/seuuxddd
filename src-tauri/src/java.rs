use std::path::{Path, PathBuf};
use std::process::Command;
use crate::error::{AppError, AppResult};
use crate::paths;

pub fn detect() -> Option<String> {
    if let Ok(home) = std::env::var("JAVA_HOME") {
        let exe = Path::new(&home).join("bin").join(if cfg!(windows) { "java.exe" } else { "java" });
        if exe.exists() { return Some(exe.to_string_lossy().to_string()); }
    }
    let output = Command::new(if cfg!(windows) { "where" } else { "which" }).arg("java").output().ok()?;
    if !output.status.success() { return None; }
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines().next().map(|s| s.trim().to_string())
}

pub fn major_version(java: &str) -> Option<u32> {
    let output = Command::new(java).arg("-version").output().ok()?;
    let text = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    let marker = "version \"";
    let start = text.find(marker)? + marker.len();
    let digits: String = text[start..].chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

pub async fn ensure_java(client: &reqwest::Client, feature: u32) -> AppResult<PathBuf> {
    let dir = paths::java_dir().join(format!("temurin-{}", feature));
    let exe = dir.join("bin").join(if cfg!(windows) { "java.exe" } else { "java" });
    if exe.exists() { return Ok(exe); }
    std::fs::create_dir_all(&dir)?;

    let os = if cfg!(windows) { "windows" } else if cfg!(target_os = "macos") { "mac" } else { "linux" };
    let arch = if cfg!(target_arch = "aarch64") { "aarch64" } else { "x64" };
    let api = format!(
        "https://api.adoptium.net/v3/assets/latest/{}/hotspot?architecture={}&image_type=jdk&os={}&vendor=eclipse",
        feature, arch, os
    );
    let res: serde_json::Value = client.get(api).send().await?.error_for_status()?.json().await?;
    let link = res.as_array().and_then(|a| a.first())
        .and_then(|v| v.pointer("/binary/package/link")).and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Msg("Adoptium не вернул ссылку на JDK".into()))?;
    let archive = dir.join("jdk.zip");
    crate::downloader::download(client, link, &archive, None).await?;

    let file = std::fs::File::open(&archive)?;
    let mut zip = zip::ZipArchive::new(file)?;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        let name = entry.mangled_name();
        let rel: PathBuf = name.components().skip(1).collect();
        if rel.as_os_str().is_empty() { continue; }
        let out = dir.join(&rel);
        if entry.is_dir() { std::fs::create_dir_all(&out)?; }
        else {
            if let Some(p) = out.parent() { std::fs::create_dir_all(p)?; }
            let mut f = std::fs::File::create(&out)?;
            std::io::copy(&mut entry, &mut f)?;
        }
    }
    let _ = std::fs::remove_file(&archive);
    if exe.exists() { Ok(exe) } else { Err(AppError::Msg("Не удалось распаковать JDK".into())) }
}

pub fn required_feature(mc_version: &str) -> u32 {
    let parts: Vec<u32> = mc_version.split('.').filter_map(|p| p.parse().ok()).collect();
    let minor = parts.get(1).copied().unwrap_or(0);
    let patch = parts.get(2).copied().unwrap_or(0);
    if minor >= 21 || (minor == 20 && patch >= 5) { 21 }
    else if minor >= 18 || (minor == 17 && patch >= 1) { 17 }
    else { 8 }
}
