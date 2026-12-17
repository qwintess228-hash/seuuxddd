use std::path::{Path, PathBuf};
use std::process::Stdio;
use serde::{Deserialize, Serialize};
use crate::downloader;
use crate::error::{AppError, AppResult};
use crate::manifest::rules_allow;
use crate::paths;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoaderVersion { pub version: String, pub stable: bool }

const FABRIC: &str = "https://meta.fabricmc.net/v2";
const QUILT: &str = "https://meta.quiltmc.org/v3";
const FORGE_MAVEN: &str = "https://maven.minecraftforge.net/net/minecraftforge/forge";
const NEO_MAVEN: &str = "https://maven.neoforged.net";

pub async fn versions(client: &reqwest::Client, game: &str, loader: &str) -> AppResult<Vec<LoaderVersion>> {
    match loader {
        "fabric" => fabric_versions(client, game).await,
        "quilt" => quilt_versions(client, game).await,
        "forge" => forge_versions(client, game).await,
        "neoforge" => neoforge_versions(client, game).await,
        "vanilla" => Ok(vec![]),
        other => Err(AppError::Msg(format!("Неизвестный загрузчик: {}", other))),
    }
}

async fn fabric_versions(client: &reqwest::Client, game: &str) -> AppResult<Vec<LoaderVersion>> {
    let url = format!("{}/versions/loader/{}", FABRIC, game);
    let value: serde_json::Value = client.get(url).send().await?.error_for_status()?.json().await?;
    Ok(parse_loader_array(&value))
}

async fn quilt_versions(client: &reqwest::Client, game: &str) -> AppResult<Vec<LoaderVersion>> {
    let url = format!("{}/versions/loader/{}", QUILT, game);
    let value: serde_json::Value = client.get(url).send().await?.error_for_status()?.json().await?;
    Ok(parse_loader_array(&value))
}

fn parse_loader_array(value: &serde_json::Value) -> Vec<LoaderVersion> {
    value.as_array().into_iter().flatten().filter_map(|item| {
        let loader = item.get("loader")?;
        Some(LoaderVersion {
            version: loader.get("version")?.as_str()?.to_string(),
            stable: loader.get("stable").and_then(|v| v.as_bool()).unwrap_or(true),
        })
    }).collect()
}

async fn forge_versions(client: &reqwest::Client, game: &str) -> AppResult<Vec<LoaderVersion>> {
    let url = format!("{}/promotions_slim.json", FORGE_MAVEN);
    let value: serde_json::Value = client.get(url).send().await?.error_for_status()?.json().await?;
    let Some(promos) = value.get("promos").and_then(|v| v.as_object()) else { return Ok(vec![]); };
    let mut out = Vec::new();
    for (key, version) in promos {
        let Some(rest) = key.strip_prefix(&format!("{}-", game)) else { continue; };
        if rest != "latest" && rest != "recommended" { continue; }
        let Some(version) = version.as_str() else { continue; };
        if out.iter().any(|v: &LoaderVersion| v.version == version) { continue; }
        out.push(LoaderVersion { version: version.to_string(), stable: rest == "recommended" });
    }
    out.sort_by(|a, b| b.stable.cmp(&a.stable));
    Ok(out)
}

async fn neoforge_versions(client: &reqwest::Client, game: &str) -> AppResult<Vec<LoaderVersion>> {
    let parts: Vec<u32> = game.split('.').filter_map(|p| p.parse().ok()).collect();
    if parts.len() < 2 { return Ok(vec![]); }
    if game == "1.20.1" {
        let url = format!("{}/api/maven/versions/releases/net/neoforged/forge", NEO_MAVEN);
        let value: serde_json::Value = client.get(url).send().await?.error_for_status()?.json().await?;
        return Ok(value.get("versions").and_then(|v| v.as_array()).into_iter().flatten()
            .filter_map(|v| v.as_str()).filter(|v| !v.contains('-') || v.starts_with("1.20.1"))
            .map(|v| LoaderVersion { version: v.to_string(), stable: true }).collect());
    }
    let prefix = format!("{}.{}", parts[1], parts.get(2).copied().unwrap_or(0));
    let url = format!("{}/api/maven/versions/releases/net/neoforged/neoforge", NEO_MAVEN);
    let value: serde_json::Value = client.get(url).send().await?.error_for_status()?.json().await?;
    let mut out = Vec::new();
    for version in value.get("versions").and_then(|v| v.as_array()).into_iter().flatten() {
        let Some(s) = version.as_str() else { continue; };
        if s.starts_with(&format!("{}.", prefix)) {
            out.push(LoaderVersion { version: s.to_string(), stable: true });
        }
    }
    Ok(out)
}

pub async fn install(
    client: &reqwest::Client, java: &Path, game: &str, loader: &str, loader_version: &str, profile_id: &str,
) -> AppResult<String> {
    match loader {
        "fabric" => install_meta_loader(client, game, loader_version, "fabric-loader").await,
        "quilt" => install_meta_loader(client, game, loader_version, "quilt-loader").await,
        "forge" => install_forge(client, java, game, loader_version, profile_id).await,
        "neoforge" => install_neoforge(client, java, game, loader_version, profile_id).await,
        "vanilla" => {
            crate::launch::install_version(client, game).await?;
            Ok(game.to_string())
        }
        other => Err(AppError::Msg(format!("Неизвестный загрузчик: {}", other))),
    }
}

async fn install_meta_loader(client: &reqwest::Client, game: &str, loader_version: &str, kind: &str) -> AppResult<String> {
    let url = if kind == "fabric-loader" {
        format!("{}/versions/loader/{}/{}/profile/json", FABRIC, game, loader_version)
    } else {
        format!("{}/versions/loader/{}/{}/profile/json", QUILT, game, loader_version)
    };
    let json: serde_json::Value = client.get(url).send().await?.error_for_status()?.json().await?;
    let id = json.get("id").and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Msg("Meta API не вернул id профиля".into()))?.to_string();
    let dir = paths::versions_dir().join(&id);
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join(format!("{}.json", id)), serde_json::to_string_pretty(&json)?)?;
    download_libraries(client, &json).await?;
    Ok(id)
}

async fn install_forge(
    client: &reqwest::Client, java: &Path, game: &str, forge_version: &str, profile_id: &str,
) -> AppResult<String> {
    let full = format!("{}-{}", game, forge_version);
    let url = format!("{}/{}/forge-{}-installer.jar", FORGE_MAVEN, full, full);
    let installer = paths::root().join("cache").join(format!("forge-{}-installer.jar", full));
    downloader::download(client, &url, &installer, None).await?;
    let game_dir = prepare_install_dir(profile_id)?;
    run_installer(java, &installer, &game_dir).await?;
    let installed = find_installed_version(&game_dir, "forge", game)?;
    move_installed(client, &game_dir, &installed).await
}

async fn install_neoforge(
    client: &reqwest::Client, java: &Path, game: &str, version: &str, profile_id: &str,
) -> AppResult<String> {
    let (group, artifact) = if game == "1.20.1" {
        ("net/neoforged/forge", "forge")
    } else {
        ("net/neoforged/neoforge", "neoforge")
    };
    let file_version = if game == "1.20.1" && !version.starts_with("1.20.1-") {
        format!("1.20.1-{}", version)
    } else { version.to_string() };
    let url = format!("{}/releases/{}/{}/{}-{}-installer.jar", NEO_MAVEN, group, file_version, artifact, file_version);
    let installer = paths::root().join("cache").join(format!("{}-{}-installer.jar", artifact, file_version));
    downloader::download(client, &url, &installer, None).await?;
    let game_dir = prepare_install_dir(profile_id)?;
    run_installer(java, &installer, &game_dir).await?;
    let installed = find_installed_version(&game_dir, "neoforge", game)?;
    move_installed(client, &game_dir, &installed).await
}

fn prepare_install_dir(profile_id: &str) -> AppResult<PathBuf> {
    let dir = paths::profile_game_dir(profile_id);
    std::fs::create_dir_all(&dir)?;
    let profiles = serde_json::json!({ "profiles": {}, "settings": {}, "version": 3 });
    std::fs::write(dir.join("launcher_profiles.json"), serde_json::to_string_pretty(&profiles)?)?;
    Ok(dir)
}

async fn run_installer(java: &Path, installer: &Path, game_dir: &Path) -> AppResult<()> {
    let output = tokio::process::Command::new(java)
        .arg("-jar").arg(installer).arg("--installClient").arg(game_dir)
        .current_dir(game_dir)
        .stdout(Stdio::piped()).stderr(Stdio::piped())
        .output().await?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(AppError::Msg(format!(
            "Установщик завершился с ошибкой: {}", if stderr.trim().is_empty() { stdout } else { stderr }
        )));
    }
    Ok(())
}

fn find_installed_version(game_dir: &Path, loader: &str, game: &str) -> AppResult<String> {
    let dir = game_dir.join("versions");
    let entries = std::fs::read_dir(&dir)?;
    let mut candidates: Vec<String> = Vec::new();
    for entry in entries.flatten() {
        if !entry.path().is_dir() { continue; }
        let name = entry.file_name().to_string_lossy().to_string();
        let name_l = name.to_lowercase();
        let matches_game = name.contains(game) || (loader == "neoforge" && game != "1.20.1" && name_l.starts_with("neoforge-"));
        if name_l.contains(loader) && matches_game { candidates.push(name); }
    }
    candidates.sort();
    candidates.pop().ok_or_else(|| AppError::Msg(format!("Установщик {} не создал профиль версии", loader)))
}

async fn move_installed(client: &reqwest::Client, game_dir: &Path, installed: &str) -> AppResult<String> {
    let source = game_dir.join("versions").join(installed);
    let target = paths::versions_dir().join(installed);
    copy_dir_all(&source, &target)?;
    let libs_source = game_dir.join("libraries");
    if libs_source.exists() { copy_dir_all(&libs_source, &paths::libraries_dir())?; }
    let json_path = target.join(format!("{}.json", installed));
    if json_path.exists() {
        let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&json_path)?)?;
        download_libraries(client, &json).await?;
    }
    Ok(installed.to_string())
}

fn copy_dir_all(source: &Path, target: &Path) -> AppResult<()> {
    std::fs::create_dir_all(target)?;
    for entry in std::fs::read_dir(source)? {
        let entry = entry?;
        let dest = target.join(entry.file_name());
        if entry.file_type()?.is_dir() { copy_dir_all(&entry.path(), &dest)?; }
        else { std::fs::copy(entry.path(), dest)?; }
    }
    Ok(())
}

pub async fn download_libraries(client: &reqwest::Client, json: &serde_json::Value) -> AppResult<()> {
    let Some(libs) = json.get("libraries").and_then(|v| v.as_array()) else { return Ok(()); };
    for lib in libs {
        if !rules_allow(lib.get("rules").and_then(|r| r.as_array())) { continue; }
        if let Some(artifact) = lib.pointer("/downloads/artifact") {
            if let (Some(url), Some(path)) = (artifact.get("url").and_then(|v| v.as_str()), artifact.get("path").and_then(|v| v.as_str())) {
                let sha = artifact.get("sha1").and_then(|v| v.as_str());
                downloader::download(client, url, &paths::libraries_dir().join(path), sha).await?;
            }
            continue;
        }
        let Some(name) = lib.get("name").and_then(|v| v.as_str()) else { continue; };
        let Some(rel) = maven_path(name) else { continue; };
        let base = lib.get("url").and_then(|v| v.as_str()).unwrap_or("https://libraries.minecraft.net/");
        let url = format!("{}{}", base.trim_end_matches('/'), format!("/{}", rel));
        downloader::download(client, &url, &paths::libraries_dir().join(&rel), None).await?;
    }
    Ok(())
}

pub fn maven_path(name: &str) -> Option<String> {
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() < 3 { return None; }
    let group = parts[0].replace('.', "/");
    let artifact = parts[1];
    let version = parts[2];
    let classifier = parts.get(3).map(|c| format!("-{}", c)).unwrap_or_default();
    Some(format!("{}/{}/{}/{}-{}{}.jar", group, artifact, version, artifact, version, classifier))
}