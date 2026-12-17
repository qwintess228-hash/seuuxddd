use std::sync::Mutex;
use tauri::{AppHandle, State};
use crate::config::{self, Settings};
use crate::crash;
use crate::error::{AppError, AppResult};
use crate::java;
use crate::launch;
use crate::manifest::{self, VersionEntry};
use crate::modrinth;
use crate::paths;
use crate::profiles::{self, Account, Profile};
use crate::theme;
use crate::loaders;
use crate::auth;

pub struct AppState {
    pub client: reqwest::Client,
    pub settings: Mutex<Settings>,
    pub profiles: Mutex<Vec<Profile>>,
    pub accounts: Mutex<Vec<Account>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::builder()
                .user_agent("seuuxd launcher/0.1.0")
                .build().unwrap_or_else(|_| reqwest::Client::new()),
            settings: Mutex::new(config::load()),
            profiles: Mutex::new(profiles::load()),
            accounts: Mutex::new(profiles::load_accounts()),
        }
    }
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Settings { state.settings.lock().unwrap().clone() }

#[tauri::command]
pub fn save_settings(state: State<'_, AppState>, settings: Settings) -> AppResult<()> {
    config::save(&settings)?;
    *state.settings.lock().unwrap() = settings;
    Ok(())
}

#[tauri::command]
pub fn list_profiles(state: State<'_, AppState>) -> Vec<Profile> { state.profiles.lock().unwrap().clone() }

#[tauri::command]
pub fn create_profile(state: State<'_, AppState>, profile: Profile) -> AppResult<Profile> {
    profiles::ensure_dirs(&profile.id)?;
    let mut list = state.profiles.lock().unwrap();
    list.push(profile.clone());
    profiles::save(&list)?;
    Ok(profile)
}

#[tauri::command]
pub fn update_profile(state: State<'_, AppState>, profile: Profile) -> AppResult<Profile> {
    let mut list = state.profiles.lock().unwrap();
    if let Some(item) = list.iter_mut().find(|p| p.id == profile.id) { *item = profile.clone(); }
    else { return Err(AppError::Msg("Профиль не найден".into())); }
    profiles::save(&list)?;
    Ok(profile)
}

#[tauri::command]
pub fn delete_profile(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let mut list = state.profiles.lock().unwrap();
    list.retain(|p| p.id != id);
    profiles::save(&list)?;
    Ok(())
}

#[tauri::command]
pub async fn list_minecraft_versions(state: State<'_, AppState>) -> AppResult<Vec<VersionEntry>> {
    Ok(manifest::fetch_manifest(&state.client).await?.versions)
}

#[tauri::command]
pub fn list_accounts(state: State<'_, AppState>) -> Vec<Account> { state.accounts.lock().unwrap().clone() }

#[tauri::command]
pub fn add_offline_account(state: State<'_, AppState>, username: String) -> AppResult<Account> {
    let account = Account {
        id: uuid::Uuid::new_v4().to_string(), username,
        kind: "offline".into(), uuid: None, access_token: None,
        refresh_token: None, expires_at: None, skin_path: None,
        server_url: None, auth_server: None,
    };
    let mut list = state.accounts.lock().unwrap();
    list.push(account.clone());
    profiles::save_accounts(&list)?;
    Ok(account)
}

#[tauri::command]
pub async fn install_version(state: State<'_, AppState>, version_id: String) -> AppResult<()> {
    launch::install_version(&state.client, &version_id).await?;
    Ok(())
}

#[tauri::command]
pub async fn launch_game(app: AppHandle, state: State<'_, AppState>, profile_id: String) -> AppResult<serde_json::Value> {
    let profile = state.profiles.lock().unwrap().iter().find(|p| p.id == profile_id).cloned()
        .ok_or_else(|| AppError::Msg("Профиль не найден".into()))?;
    let active_id = state.settings.lock().unwrap().active_account_id.clone();
    let mut account = {
        let accounts = state.accounts.lock().unwrap();
        accounts.iter().find(|a| a.id == active_id).or_else(|| accounts.first()).cloned()
    }.unwrap_or(Account {
        id: "offline".into(), username: "Player".into(), kind: "offline".into(),
        uuid: None, access_token: None, refresh_token: None, expires_at: None,
        skin_path: None, server_url: None, auth_server: None,
    });
    if account.kind == "microsoft"
        && account.expires_at.map(|t| t <= chrono::Utc::now().timestamp()).unwrap_or(false)
    {
        if let Some(refresh) = account.refresh_token.clone() {
            account = auth::refresh_microsoft(&state.client, &refresh).await?;
            upsert_account(&state, account.clone())?;
        }
    }
    let java_path = launch::resolve_java(&profile)?;
    let (server_ip, server_port) = {
        let settings = state.settings.lock().unwrap();
        (settings.server_ip.clone(), settings.server_port)
    };
    let pid = launch::launch(app, &state.client, &profile, &account, &java_path, &server_ip, server_port).await?;
    Ok(serde_json::json!({ "pid": pid, "profileId": profile.id }))
}

#[tauri::command]
pub fn analyze_last_crash(profile_id: String) -> Vec<String> { crash::analyze(&profile_id) }

#[tauri::command]
pub async fn search_mods(state: State<'_, AppState>, query: String, version: String, loader: String) -> AppResult<Vec<modrinth::ModHit>> {
    modrinth::search(&state.client, &query, &version, &loader).await
}

#[tauri::command]
pub async fn install_mod(state: State<'_, AppState>, project_id: String, version_id: String, profile_id: String) -> AppResult<()> {
    modrinth::install(&state.client, &project_id, &version_id, &profile_id).await
}

#[tauri::command]
pub fn system_info() -> serde_json::Value {
    use sysinfo::System;
    let mut sys = System::new_all();
    sys.refresh_all();
    let cpu = sys.cpus().first().map(|c| c.brand().to_string()).unwrap_or_default();
    serde_json::json!({
        "cpu": cpu,
        "cores": sys.cpus().len(),
        "memory_total_mb": sys.total_memory() / 1024 / 1024,
        "memory_available_mb": sys.available_memory() / 1024 / 1024,
        "os": System::name().unwrap_or_default(),
        "arch": std::env::consts::ARCH,
        "java": java::detect()
    })
}

#[tauri::command]
pub fn open_profile_folder(profile_id: String) -> AppResult<()> {
    let dir = paths::profile_game_dir(&profile_id);
    std::fs::create_dir_all(&dir)?;
    open::that(dir).map_err(|e| AppError::Msg(e.to_string()))?;
    Ok(())
}

#[tauri::command]
pub fn export_ltheme(path: String, settings: Settings, css: String) -> AppResult<()> {
    theme::export(&path, &settings, &css)
}

#[tauri::command]
pub fn import_ltheme(path: String) -> AppResult<theme::ThemeBundle> {
    theme::import(&path)
}


#[tauri::command]
pub async fn get_loader_versions(state: State<'_, AppState>, game_version: String, loader: String) -> AppResult<Vec<loaders::LoaderVersion>> {
    loaders::versions(&state.client, &game_version, &loader).await
}

#[tauri::command]
pub async fn install_loader(
    state: State<'_, AppState>, profile_id: String, game_version: String,
    loader: String, loader_version: String,
) -> AppResult<String> {
    launch::install_version(&state.client, &game_version).await?;
    let feature = java::required_feature(&game_version);
    let java_path = match java::detect() {
        Some(path) if java::major_version(&path).unwrap_or(0) >= feature => std::path::PathBuf::from(path),
        _ => java::ensure_java(&state.client, feature).await?,
    };
    let installed = loaders::install(
        &state.client, &java_path, &game_version, &loader, &loader_version, &profile_id
    ).await?;
    let mut profiles = state.profiles.lock().unwrap();
    if let Some(profile) = profiles.iter_mut().find(|p| p.id == profile_id) {
        profile.loader_version = Some(loader_version);
        profile.installed_version_id = Some(installed.clone());
        profiles::save(&profiles)?;
    }
    Ok(installed)
}


fn upsert_account(state: &AppState, account: Account) -> AppResult<Account> {
    let mut list = state.accounts.lock().unwrap();
    if let Some(existing) = list.iter_mut().find(|a| a.id == account.id) { *existing = account.clone(); }
    else { list.push(account.clone()); }
    profiles::save_accounts(&list)?;
    Ok(account)
}

#[tauri::command]
pub async fn begin_microsoft_login(state: State<'_, AppState>) -> AppResult<auth::DeviceCodeInfo> {
    auth::begin_microsoft(&state.client).await
}

#[tauri::command]
pub async fn poll_microsoft_login(state: State<'_, AppState>, device_code: String) -> AppResult<Option<Account>> {
    let result = auth::poll_microsoft(&state.client, &device_code).await?;
    if let Some(account) = &result {
        upsert_account(&state, account.clone())?;
        let mut settings = state.settings.lock().unwrap();
        settings.active_account_id = account.id.clone();
        config::save(&settings)?;
    }
    Ok(result)
}

#[tauri::command]
pub async fn refresh_account(state: State<'_, AppState>, account_id: String) -> AppResult<Account> {
    let account = state.accounts.lock().unwrap().iter().find(|a| a.id == account_id).cloned()
        .ok_or_else(|| AppError::Msg("Аккаунт не найден".into()))?;
    let refresh = account.refresh_token.ok_or_else(|| AppError::Msg("Нет refresh_token".into()))?;
    let updated = auth::refresh_microsoft(&state.client, &refresh).await?;
    upsert_account(&state, updated)
}

#[tauri::command]
pub async fn login_yggdrasil(state: State<'_, AppState>, server_url: String, username: String, password: String) -> AppResult<Account> {
    let account = auth::yggdrasil_login(&state.client, &server_url, &username, &password).await?;
    upsert_account(&state, account.clone())?;
    let mut settings = state.settings.lock().unwrap();
    settings.active_account_id = account.id.clone();
    config::save(&settings)?;
    Ok(account)
}

#[tauri::command]
pub fn update_account_skin(state: State<'_, AppState>, account_id: String, skin_path: String) -> AppResult<Account> {
    let mut list = state.accounts.lock().unwrap();
    let account = list.iter_mut().find(|a| a.id == account_id)
        .ok_or_else(|| AppError::Msg("Аккаунт не найден".into()))?;
    account.skin_path = Some(skin_path);
    let result = account.clone();
    profiles::save_accounts(&list)?;
    Ok(result)
}

#[tauri::command]
pub fn set_active_account(state: State<'_, AppState>, account_id: String) -> AppResult<()> {
    let mut settings = state.settings.lock().unwrap();
    settings.active_account_id = account_id;
    config::save(&settings)?;
    Ok(())
}

#[tauri::command]
pub fn remove_account(state: State<'_, AppState>, account_id: String) -> AppResult<()> {
    let mut list = state.accounts.lock().unwrap();
    list.retain(|a| a.id != account_id);
    profiles::save_accounts(&list)?;
    let mut settings = state.settings.lock().unwrap();
    if settings.active_account_id == account_id { settings.active_account_id.clear(); }
    config::save(&settings)?;
    Ok(())
}
