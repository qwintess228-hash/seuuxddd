use serde::{Deserialize, Serialize};
use crate::error::AppResult;
use crate::paths;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub game_version: String,
    pub loader: String,
    #[serde(default)] pub loader_version: Option<String>,
    #[serde(default)] pub java_path: Option<String>,
    #[serde(default = "default_memory")] pub memory_mb: u32,
    #[serde(default)] pub jvm_args: String,
    #[serde(default)] pub created_at: String,
    #[serde(default)] pub background: Option<String>,
    #[serde(default)] pub accent: Option<String>,
    #[serde(default)] pub installed_version_id: Option<String>,
}
fn default_memory() -> u32 { 4096 }

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Accounts { pub accounts: Vec<Account> }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: String, pub username: String, pub kind: String,
    #[serde(default)] pub uuid: Option<String>,
    #[serde(default)] pub access_token: Option<String>,
    #[serde(default)] pub refresh_token: Option<String>,
    #[serde(default)] pub expires_at: Option<i64>,
    #[serde(default)] pub skin_path: Option<String>,
    #[serde(default)] pub server_url: Option<String>,
    #[serde(default)] pub auth_server: Option<String>,
}

pub fn load() -> Vec<Profile> {
    std::fs::read_to_string(paths::profiles_file()).ok()
        .and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}
pub fn save(profiles: &[Profile]) -> AppResult<()> {
    paths::ensure_root()?;
    std::fs::write(paths::profiles_file(), serde_json::to_string_pretty(profiles)?)?;
    Ok(())
}
pub fn ensure_dirs(id: &str) -> AppResult<()> {
    std::fs::create_dir_all(paths::profile_game_dir(id))?;
    std::fs::create_dir_all(paths::profile_mods_dir(id))?;
    Ok(())
}
pub fn load_accounts() -> Vec<Account> {
    std::fs::read_to_string(paths::accounts_file()).ok()
        .and_then(|s| serde_json::from_str::<Accounts>(&s).ok()).map(|a| a.accounts).unwrap_or_default()
}
pub fn save_accounts(accounts: &[Account]) -> AppResult<()> {
    paths::ensure_root()?;
    std::fs::write(paths::accounts_file(), serde_json::to_string_pretty(&Accounts { accounts: accounts.to_vec() })?)?;
    Ok(())
}