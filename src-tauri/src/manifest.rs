use serde::{Deserialize, Serialize};
use crate::error::{AppError, AppResult};

const MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionManifest { pub latest: Latest, pub versions: Vec<VersionEntry> }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Latest { pub release: String, pub snapshot: String }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionEntry {
    pub id: String, #[serde(rename = "type")] pub version_type: String,
    pub url: String, #[serde(rename = "releaseTime")] pub release_time: String,
}

pub async fn fetch_manifest(client: &reqwest::Client) -> AppResult<VersionManifest> {
    let res = client.get(MANIFEST_URL).send().await?.error_for_status()?;
    Ok(res.json().await?)
}
pub async fn fetch_version(client: &reqwest::Client, url: &str) -> AppResult<serde_json::Value> {
    let res = client.get(url).send().await?.error_for_status()?;
    Ok(res.json().await?)
}
pub fn version_by_id(manifest: &VersionManifest, id: &str) -> AppResult<VersionEntry> {
    manifest.versions.iter().find(|v| v.id == id).cloned()
        .ok_or_else(|| AppError::Msg(format!("Версия {} не найдена", id)))
}

pub fn rules_allow(rules: Option<&Vec<serde_json::Value>>) -> bool {
    let Some(rules) = rules else { return true; };
    if rules.is_empty() { return true; }
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    let mut allowed = false;
    for rule in rules {
        let action = rule.get("action").and_then(|v| v.as_str()).unwrap_or("allow");
        let matches = match rule.get("os") {
            None => true,
            Some(o) => {
                let name_ok = o.get("name").and_then(|v| v.as_str()).map(|n| n == os).unwrap_or(true);
                let arch_ok = o.get("arch").and_then(|v| v.as_str()).map(|a| a == arch).unwrap_or(true);
                name_ok && arch_ok
            }
        };
        if matches { allowed = action == "allow"; }
    }
    allowed
}