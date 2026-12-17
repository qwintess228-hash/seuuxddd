use std::path::Path;
use serde::{Deserialize, Serialize};
use crate::error::{AppError, AppResult};
use crate::paths;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ModHit {
    pub project_id: String, pub title: String, pub description: String,
    #[serde(default)] pub icon_url: String,
    #[serde(default)] pub versions: Vec<ModVersion>,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ModVersion { pub id: String, #[serde(default)] pub version_number: String }

const API: &str = "https://api.modrinth.com/v2";

pub async fn search(client: &reqwest::Client, query: &str, version: &str, loader: &str) -> AppResult<Vec<ModHit>> {
    let facets = format!(r#"[["versions:{}"],["categories:{}"]]"#, version, loader);
    let res = client.get(format!("{}/search", API))
        .query(&[("query", query), ("limit", "30"), ("facets", facets.as_str())])
        .header("User-Agent", "seuuxd launcher/0.1.0")
        .send().await?.error_for_status()?;
    let value: serde_json::Value = res.json().await?;
    let mut out = Vec::new();
    if let Some(hits) = value.get("hits").and_then(|v| v.as_array()) {
        for hit in hits {
            let project_id = hit.get("project_id").and_then(|v| v.as_str()).unwrap_or_default().to_string();
            let title = hit.get("title").and_then(|v| v.as_str()).unwrap_or_default().to_string();
            let description = hit.get("description").and_then(|v| v.as_str()).unwrap_or_default().to_string();
            let icon_url = hit.get("icon_url").and_then(|v| v.as_str()).unwrap_or_default().to_string();
            let versions = fetch_versions(client, &project_id, version, loader).await.unwrap_or_default();
            out.push(ModHit { project_id, title, description, icon_url, versions });
        }
    }
    Ok(out)
}

pub async fn fetch_versions(client: &reqwest::Client, project_id: &str, version: &str, loader: &str) -> AppResult<Vec<ModVersion>> {
    let res = client.get(format!("{}/project/{}/version", API, project_id))
        .query(&[("game_versions", format!(r#"["{}"]"#, version)), ("loaders", format!(r#"["{}"]"#, loader))])
        .header("User-Agent", "seuuxd launcher/0.1.0")
        .send().await?.error_for_status()?;
    let arr: Vec<serde_json::Value> = res.json().await?;
    Ok(arr.into_iter().map(|v| ModVersion {
        id: v.get("id").and_then(|x| x.as_str()).unwrap_or_default().into(),
        version_number: v.get("version_number").and_then(|x| x.as_str()).unwrap_or_default().into(),
    }).collect())
}

pub async fn install(client: &reqwest::Client, project_id: &str, version_id: &str, profile_id: &str) -> AppResult<()> {
    let mut queue: Vec<(String, String)> = vec![(project_id.to_string(), version_id.to_string())];
    let mut seen = std::collections::HashSet::new();
    while let Some((pid, vid)) = queue.pop() {
        if !seen.insert(vid.clone()) { continue; }
        let value = download_version(client, &vid, profile_id).await?;
        if let Some(deps) = value.get("dependencies").and_then(|v| v.as_array()) {
            for dep in deps {
                if dep.get("dependency_type").and_then(|v| v.as_str()) != Some("required") { continue; }
                let Some(dep_project) = dep.get("project_id").and_then(|v| v.as_str()) else { continue; };
                if dep_project == pid { continue; }
                let versions = fetch_versions(client, dep_project, "1.21.4", "fabric").await.unwrap_or_default();
                if let Some(v) = versions.first() { queue.push((dep_project.to_string(), v.id.clone())); }
            }
        }
    }
    Ok(())
}

async fn download_version(client: &reqwest::Client, version_id: &str, profile_id: &str) -> AppResult<serde_json::Value> {
    let res = client.get(format!("{}/version/{}", API, version_id))
        .header("User-Agent", "seuuxd launcher/0.1.0").send().await?.error_for_status()?;
    let value: serde_json::Value = res.json().await?;
    let files = value.get("files").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let mods = paths::profile_mods_dir(profile_id);
    std::fs::create_dir_all(&mods)?;
    for file in files {
        if file.get("primary").and_then(|v| v.as_bool()) == Some(false) { continue; }
        let url = file.get("url").and_then(|v| v.as_str()).unwrap_or_default();
        let filename = file.get("filename").and_then(|v| v.as_str()).unwrap_or("mod.jar");
        let hashes = file.get("hashes").and_then(|v| v.get("sha1")).and_then(|v| v.as_str());
        crate::downloader::download(client, url, &mods.join(filename), hashes).await?;
    }
    Ok(value)
}

pub async fn import_mrpack(client: &reqwest::Client, archive: &Path, profile_id: &str) -> AppResult<()> {
    let file = std::fs::File::open(archive)?;
    let mut zip = zip::ZipArchive::new(file)?;
    let mut index = String::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        if entry.name() == "modrinth.index.json" {
            use std::io::Read;
            entry.read_to_string(&mut index)?;
            break;
        }
    }
    if index.is_empty() { return Err(AppError::Msg("В архиве нет modrinth.index.json".into())); }
    let value: serde_json::Value = serde_json::from_str(&index)?;
    if let Some(files) = value.get("files").and_then(|v| v.as_array()) {
        for f in files {
            let url = f.get("downloads").and_then(|d| d.as_array()).and_then(|a| a.first()).and_then(|v| v.as_str()).unwrap_or_default();
            let path = f.get("path").and_then(|v| v.as_str()).unwrap_or("mods/mod.jar");
            let dest = paths::profile_game_dir(profile_id).join(path);
            let sha = f.pointer("/hashes/sha1").and_then(|v| v.as_str());
            crate::downloader::download(client, url, &dest, sha).await?;
        }
    }
    Ok(())
}