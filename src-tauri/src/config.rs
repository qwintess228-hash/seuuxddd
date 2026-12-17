use serde::{Deserialize, Serialize};
use crate::error::AppResult;
use crate::paths;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: String,
    pub language: String,
    pub accent: String,
    pub background: String,
    pub background_type: String,
    pub blur: u32,
    pub brightness: u32,
    pub sfx: bool,
    pub java_path: String,
    pub memory_mb: u32,
    pub close_on_launch: bool,
    pub background_volume: u32,
    pub particle_effect: String,
    pub vignette: bool,
    pub custom_css: String,
    pub sfx_volume: u32,
    pub active_account_id: String,
    pub server_ip: String,
    pub server_port: u16,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "dark".into(), language: "ru".into(), accent: "#6366f1".into(),
            background: String::new(), background_type: "none".into(), blur: 0,
            brightness: 100, sfx: true, java_path: String::new(),
            memory_mb: 4096, close_on_launch: false,
            background_volume: 30, particle_effect: "snow".into(),
            vignette: true, custom_css: String::new(), sfx_volume: 45,
            active_account_id: String::new(),
            server_ip: String::new(), server_port: 25565,
        }
    }
}

pub fn load() -> Settings {
    std::fs::read_to_string(paths::settings_file())
        .ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}
pub fn save(settings: &Settings) -> AppResult<()> {
    paths::ensure_root()?;
    std::fs::write(paths::settings_file(), serde_json::to_string_pretty(settings)?)?;
    Ok(())
}