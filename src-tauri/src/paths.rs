use std::path::PathBuf;

pub fn root() -> PathBuf {
    dirs::data_dir().unwrap_or_else(|| PathBuf::from(".")).join("seuuxd launcher")
}
pub fn ensure_root() -> std::io::Result<PathBuf> {
    let p = root(); std::fs::create_dir_all(&p)?; Ok(p)
}
pub fn profiles_file() -> PathBuf { root().join("profiles.json") }
pub fn settings_file() -> PathBuf { root().join("settings.json") }
pub fn accounts_file() -> PathBuf { root().join("accounts.json") }
pub fn shared_store() -> PathBuf { root().join("shared_store") }
pub fn libraries_dir() -> PathBuf { shared_store().join("libraries") }
pub fn assets_dir() -> PathBuf { shared_store().join("assets") }
pub fn versions_dir() -> PathBuf { root().join("versions") }
pub fn java_dir() -> PathBuf { root().join("java") }
pub fn profile_dir(id: &str) -> PathBuf { root().join("profiles").join(id) }
pub fn profile_game_dir(id: &str) -> PathBuf { profile_dir(id).join(".minecraft") }
pub fn profile_mods_dir(id: &str) -> PathBuf { profile_game_dir(id).join("mods") }