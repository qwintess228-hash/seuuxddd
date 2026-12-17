use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use crate::downloader;
use crate::error::{AppError, AppResult};
use crate::paths;
use crate::profiles::Account;

const MS_CLIENT_ID: &str = "00000000402b5328";
const DEVICE_CODE_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode";
const TOKEN_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
const SCOPE: &str = "XboxLive.signin offline_access";

#[derive(Debug, Clone, Serialize)]
pub struct DeviceCodeInfo {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: u64,
    pub message: String,
}

#[derive(Debug, Deserialize)]
struct MsTokenResponse {
    access_token: Option<String>,
    refresh_token: Option<String>,
    expires_in: Option<i64>,
    error: Option<String>,
}

pub async fn begin_microsoft(client: &reqwest::Client) -> AppResult<DeviceCodeInfo> {
    let res = client.post(DEVICE_CODE_URL)
        .form(&[("client_id", MS_CLIENT_ID), ("scope", SCOPE)])
        .send().await?;
    let status = res.status();
    let value: serde_json::Value = res.json().await?;
    if !status.is_success() {
        return Err(AppError::Msg(value.get("error_description").and_then(|v| v.as_str()).unwrap_or("Не удалось начать вход Microsoft").into()));
    }
    Ok(DeviceCodeInfo {
        device_code: value.get("device_code").and_then(|v| v.as_str()).unwrap_or_default().into(),
        user_code: value.get("user_code").and_then(|v| v.as_str()).unwrap_or_default().into(),
        verification_uri: value.get("verification_uri").and_then(|v| v.as_str()).unwrap_or("https://microsoft.com/link").into(),
        expires_in: value.get("expires_in").and_then(|v| v.as_u64()).unwrap_or(900),
        interval: value.get("interval").and_then(|v| v.as_u64()).unwrap_or(5),
        message: value.get("message").and_then(|v| v.as_str()).unwrap_or_default().into(),
    })
}

pub async fn poll_microsoft(client: &reqwest::Client, device_code: &str) -> AppResult<Option<Account>> {
    let res = client.post(TOKEN_URL)
        .form(&[
            ("client_id", MS_CLIENT_ID),
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ("device_code", device_code),
        ]).send().await?;
    let status = res.status();
    let token: MsTokenResponse = res.json().await?;
    if !status.is_success() {
        return match token.error.as_deref() {
            Some("authorization_pending") | Some("slow_down") => Ok(None),
            Some("expired_token") => Err(AppError::Msg("Код устройства истёк. Начните вход заново.".into())),
            Some("authorization_declined") => Err(AppError::Msg("Вход отклонён пользователем.".into())),
            Some(other) => Err(AppError::Msg(format!("Microsoft OAuth: {}", other))),
            None => Err(AppError::Msg("Microsoft OAuth вернул неизвестную ошибку".into())),
        };
    }
    let access = token.access_token.ok_or_else(|| AppError::Msg("Нет access_token".into()))?;
    let refresh = token.refresh_token.unwrap_or_default();
    let expires_in = token.expires_in.unwrap_or(3600);
    Ok(Some(login_minecraft(client, &access, &refresh, expires_in).await?))
}

pub async fn refresh_microsoft(client: &reqwest::Client, refresh_token: &str) -> AppResult<Account> {
    let res = client.post(TOKEN_URL)
        .form(&[
            ("client_id", MS_CLIENT_ID),
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
            ("scope", SCOPE),
        ]).send().await?;
    let status = res.status();
    let token: MsTokenResponse = res.json().await?;
    if !status.is_success() {
        return Err(AppError::Msg(token.error.unwrap_or_else(|| "Не удалось обновить Microsoft токен".into())));
    }
    let access = token.access_token.ok_or_else(|| AppError::Msg("Нет access_token при обновлении".into()))?;
    let refresh = token.refresh_token.unwrap_or_else(|| refresh_token.to_string());
    let expires_in = token.expires_in.unwrap_or(3600);
    login_minecraft(client, &access, &refresh, expires_in).await
}

async fn login_minecraft(client: &reqwest::Client, ms_access: &str, refresh_token: &str, ms_expires: i64) -> AppResult<Account> {
    let xbl: serde_json::Value = client.post("https://user.auth.xboxlive.com/user/authenticate")
        .json(&serde_json::json!({
            "Properties": {
                "AuthMethod": "RPS",
                "SiteName": "user.auth.xboxlive.com",
                "RpsTicket": format!("d={}", ms_access)
            },
            "RelyingParty": "http://auth.xboxlive.com",
            "TokenType": "JWT"
        })).send().await?.error_for_status()?.json().await?;
    let xbl_token = xbl.get("Token").and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Msg("Xbox Live не вернул Token".into()))?;
    let uhs = xbl.pointer("/DisplayClaims/xui/0/uhs").and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Msg("Xbox Live не вернул uhs".into()))?;

    let xsts_res = client.post("https://xsts.auth.xboxlive.com/xsts/authorize")
        .json(&serde_json::json!({
            "Properties": { "SandboxId": "RETAIL", "UserTokens": [xbl_token] },
            "RelyingParty": "rp://api.minecraftservices.com/",
            "TokenType": "JWT"
        })).send().await?;
    let xsts_status = xsts_res.status();
    let xsts: serde_json::Value = xsts_res.json().await?;
    if !xsts_status.is_success() {
        let xerr = xsts.get("XErr").and_then(|v| v.as_i64()).unwrap_or(0);
        let msg = match xerr {
            2148916233 => "У аккаунта Microsoft нет профиля Xbox. Создайте его на xbox.com.",
            2148916235 => "Xbox Live недоступен в вашем регионе.",
            2148916238 => "Аккаунт ребёнка должен быть добавлен в семейную группу.",
            _ => "XSTS-авторизация не удалась.",
        };
        return Err(AppError::Msg(msg.into()));
    }
    let xsts_token = xsts.get("Token").and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Msg("XSTS не вернул Token".into()))?;

    let mc: serde_json::Value = client.post("https://api.minecraftservices.com/authentication/login_with_xbox")
        .json(&serde_json::json!({ "identityToken": format!("XBL3.0 x={};{}", uhs, xsts_token) }))
        .send().await?.error_for_status()?.json().await?;
    let mc_token = mc.get("access_token").and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Msg("Minecraft Services не вернул access_token".into()))?;
    let mc_expires = mc.get("expires_in").and_then(|v| v.as_i64()).unwrap_or(86400);

    let profile_res = client.get("https://api.minecraftservices.com/minecraft/profile")
        .bearer_auth(mc_token).send().await?;
    if profile_res.status().as_u16() == 404 {
        return Err(AppError::Msg("На этом аккаунте нет купленной Minecraft: Java Edition.".into()));
    }
    let profile: serde_json::Value = profile_res.error_for_status()?.json().await?;
    let uuid = profile.get("id").and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let name = profile.get("name").and_then(|v| v.as_str()).unwrap_or("Player").to_string();

    Ok(Account {
        id: uuid.clone(), username: name, kind: "microsoft".into(),
        uuid: Some(uuid), access_token: Some(mc_token.to_string()),
        refresh_token: Some(refresh_token.to_string()),
        expires_at: Some(chrono::Utc::now().timestamp() + mc_expires.min(ms_expires)),
        skin_path: None, server_url: None, auth_server: None,
    })
}

pub async fn yggdrasil_login(
    client: &reqwest::Client, server_url: &str, username: &str, password: &str,
) -> AppResult<Account> {
    let root = server_url.trim_end_matches('/');
    let auth_server = if root.contains("ely.by") {
        "https://authserver.ely.by".to_string()
    } else if root.ends_with("/authserver") {
        root.to_string()
    } else {
        format!("{}/authserver", root)
    };
    let client_token = uuid::Uuid::new_v4().to_string();
    let res = client.post(format!("{}/authenticate", auth_server))
        .json(&serde_json::json!({
            "username": username, "password": password,
            "clientToken": client_token, "requestUser": true
        })).send().await?;
    let status = res.status();
    let value: serde_json::Value = res.json().await?;
    if !status.is_success() {
        let reason = value.get("errorMessage").and_then(|v| v.as_str()).unwrap_or("Неверный логин или пароль");
        return Err(AppError::Msg(reason.to_string()));
    }
    let token = value.get("accessToken").and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Msg("Сервер не вернул accessToken".into()))?;
    let selected = value.get("selectedProfile");
    let uuid = selected.and_then(|p| p.get("id")).and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let name = selected.and_then(|p| p.get("name")).and_then(|v| v.as_str()).unwrap_or(username).to_string();

    Ok(Account {
        id: uuid.clone(), username: name, kind: "yggdrasil".into(),
        uuid: Some(uuid), access_token: Some(token.to_string()),
        refresh_token: None, expires_at: None, skin_path: None,
        server_url: Some(root.to_string()), auth_server: Some(auth_server),
    })
}

pub async fn ensure_authlib_injector(client: &reqwest::Client) -> AppResult<PathBuf> {
    let jar = paths::root().join("authlib-injector.jar");
    if jar.exists() { return Ok(jar); }
    std::fs::create_dir_all(paths::root())?;
    let release: serde_json::Value = client.get("https://api.github.com/repos/yushijinhun/authlib-injector/releases/latest")
        .header("User-Agent", "seuuxd launcher/0.1.0")
        .send().await?.error_for_status()?.json().await?;
    let url = release.get("assets").and_then(|v| v.as_array()).and_then(|assets| {
        assets.iter().find_map(|a| {
            let name = a.get("name").and_then(|v| v.as_str()).unwrap_or_default();
            if name.ends_with(".jar") { a.get("browser_download_url").and_then(|v| v.as_str()) } else { None }
        })
    }).ok_or_else(|| AppError::Msg("Не найден authlib-injector.jar в релизе".into()))?;
    downloader::download(client, url, &jar, None).await?;
    Ok(jar)
}