use std::io::{Read, Write};
use serde::{Deserialize, Serialize};
use crate::config::Settings;
use crate::error::{AppError, AppResult};
use crate::paths;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeBundle { pub settings: Settings, pub css: String }

pub fn export(path: &str, settings: &Settings, css: &str) -> AppResult<()> {
    let file = std::fs::File::create(path)?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("theme.json", options)?;
    let bundle = ThemeBundle { settings: settings.clone(), css: css.to_string() };
    zip.write_all(serde_json::to_string_pretty(&bundle)?.as_bytes())?;

    let bg = settings.background.trim();
    if !bg.is_empty() && !bg.starts_with("http") && std::path::Path::new(bg).exists() {
        let ext = std::path::Path::new(bg).extension().and_then(|e| e.to_str()).unwrap_or("bin");
        zip.start_file(format!("background.{}", ext), options)?;
        let bytes = std::fs::read(bg)?;
        zip.write_all(&bytes)?;
    }
    zip.finish()?;
    Ok(())
}

pub fn import(path: &str) -> AppResult<ThemeBundle> {
    let file = std::fs::File::open(path)?;
    let mut zip = zip::ZipArchive::new(file)?;
    let mut bundle: Option<ThemeBundle> = None;
    let mut background: Option<(String, Vec<u8>)> = None;

    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        let name = entry.name().to_string();
        if name == "theme.json" {
            let mut text = String::new();
            entry.read_to_string(&mut text)?;
            bundle = Some(serde_json::from_str(&text)?);
        } else if name.starts_with("background.") {
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes)?;
            background = Some((name, bytes));
        }
    }
    let mut bundle = bundle.ok_or_else(|| AppError::Msg("В .ltheme отсутствует theme.json".into()))?;

    if let Some((name, bytes)) = background {
        let dir = paths::root().join("themes");
        std::fs::create_dir_all(&dir)?;
        let ext = std::path::Path::new(&name).extension().and_then(|e| e.to_str()).unwrap_or("bin");
        let dest = dir.join(format!("{}.{}", uuid::Uuid::new_v4(), ext));
        std::fs::write(&dest, bytes)?;
        bundle.settings.background = dest.to_string_lossy().to_string();
        bundle.settings.background_type = if ext == "mp4" || ext == "webm" { "video".into() } else { "image".into() };
    }
    Ok(bundle)
}
