use std::path::{Path, PathBuf};
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};
use tauri::{AppHandle, Emitter};
use crate::downloader;
use crate::error::{AppError, AppResult};
use crate::manifest::{self, rules_allow};
use crate::paths;
use crate::profiles::{Account, Profile};

pub async fn install_version(client: &reqwest::Client, version_id: &str) -> AppResult<PathBuf> {
    let mf = manifest::fetch_manifest(client).await?;
    let entry = manifest::version_by_id(&mf, version_id)?;
    let json = manifest::fetch_version(client, &entry.url).await?;
    let vdir = paths::versions_dir().join(version_id);
    std::fs::create_dir_all(&vdir)?;
    let json_path = vdir.join(format!("{}.json", version_id));
    std::fs::write(&json_path, serde_json::to_string_pretty(&json)?)?;

    let client_jar = vdir.join("client.jar");
    if let Some(dl) = json.pointer("/downloads/client") {
        let url = dl.get("url").and_then(|v| v.as_str()).unwrap_or_default();
        let sha = dl.get("sha1").and_then(|v| v.as_str());
        downloader::download(client, url, &client_jar, sha).await?;
    }

    if let Some(libs) = json.get("libraries").and_then(|v| v.as_array()) {
        for lib in libs {
            if !rules_allow(lib.get("rules").and_then(|r| r.as_array())) { continue; }
            if let Some(art) = lib.pointer("/downloads/artifact") {
                if let (Some(url), Some(path)) = (art.get("url").and_then(|v| v.as_str()), art.get("path").and_then(|v| v.as_str())) {
                    let sha = art.get("sha1").and_then(|v| v.as_str());
                    downloader::download(client, url, &paths::libraries_dir().join(path), sha).await?;
                }
            }
            let natives_key = if cfg!(windows) { "natives-windows" }
                else if cfg!(target_os = "macos") { "natives-macos" } else { "natives-linux" };
            if let Some(native) = lib.pointer(&format!("/downloads/classifiers/{}", natives_key)) {
                if let (Some(url), Some(path)) = (native.get("url").and_then(|v| v.as_str()), native.get("path").and_then(|v| v.as_str())) {
                    let sha = native.get("sha1").and_then(|v| v.as_str());
                    downloader::download(client, url, &paths::libraries_dir().join(path), sha).await?;
                }
            }
        }
    }

    if let Some(asset_index) = json.get("assetIndex") {
        let id = asset_index.get("id").and_then(|v| v.as_str()).unwrap_or(version_id);
        let url = asset_index.get("url").and_then(|v| v.as_str()).unwrap_or_default();
        let sha = asset_index.get("sha1").and_then(|v| v.as_str());
        let index_path = paths::assets_dir().join("indexes").join(format!("{}.json", id));
        downloader::download(client, url, &index_path, sha).await?;
        if let Ok(content) = std::fs::read_to_string(&index_path) {
            if let Ok(index) = serde_json::from_str::<serde_json::Value>(&content) {
                if let Some(objects) = index.get("objects").and_then(|v| v.as_object()) {
                    for (_name, obj) in objects {
                        let hash = obj.get("hash").and_then(|v| v.as_str()).unwrap_or_default();
                        if hash.len() < 2 { continue; }
                        let dest = paths::assets_dir().join("objects").join(&hash[..2]).join(hash);
                        let url = format!("https://resources.download.minecraft.net/{}/{}", &hash[..2], hash);
                        downloader::download(client, &url, &dest, Some(hash)).await?;
                    }
                }
            }
        }
    }
    Ok(json_path)
}

fn substitute(template: &str, vars: &[(String, String)]) -> String {
    let mut out = template.to_string();
    for (k, v) in vars { out = out.replace(&format!("${{{}}}", k), v); }
    out
}

fn argument_list(value: Option<&serde_json::Value>, vars: &[(String, String)]) -> Vec<String> {
    let mut out = Vec::new();
    let Some(arr) = value.and_then(|v| v.as_array()) else { return out; };
    for item in arr {
        if let Some(s) = item.as_str() { out.push(substitute(s, vars)); }
        else if item.get("value").is_some() && rules_allow(item.get("rules").and_then(|r| r.as_array())) {
            match item.get("value") {
                Some(serde_json::Value::String(s)) => out.push(substitute(s, vars)),
                Some(serde_json::Value::Array(a)) => for s in a {
                    if let Some(s) = s.as_str() { out.push(substitute(s, vars)); }
                },
                _ => {}
            }
        }
    }
    out
}

fn extract_natives(version_json: &serde_json::Value, dest: &Path) -> AppResult<()> {
    let Some(libs) = version_json.get("libraries").and_then(|v| v.as_array()) else { return Ok(()); };
    let key = if cfg!(windows) { "natives-windows" } else if cfg!(target_os = "macos") { "natives-macos" } else { "natives-linux" };
    std::fs::create_dir_all(dest)?;
    for lib in libs {
        if !rules_allow(lib.get("rules").and_then(|r| r.as_array())) { continue; }
        let Some(path) = lib.pointer(&format!("/downloads/classifiers/{}/path", key)).and_then(|v| v.as_str()) else { continue; };
        let jar = paths::libraries_dir().join(path);
        if !jar.exists() { continue; }
        let file = std::fs::File::open(&jar)?;
        let mut archive = zip::ZipArchive::new(file)?;
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i)?;
            let name = entry.mangled_name();
            if name.to_string_lossy().starts_with("META-INF") { continue; }
            if let Some(file_name) = name.file_name() {
                let out = dest.join(file_name);
                let mut f = std::fs::File::create(&out)?;
                std::io::copy(&mut entry, &mut f)?;
            }
        }
    }
    Ok(())
}


pub fn resolved_version_id(profile: &Profile) -> String {
    profile.installed_version_id.clone()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| profile.game_version.clone())
}

fn read_version_json(id: &str) -> AppResult<serde_json::Value> {
    let global = paths::versions_dir().join(id).join(format!("{}.json", id));
    let content = std::fs::read_to_string(&global)
        .map_err(|_| AppError::Msg(format!("Профиль версии {} не установлен", id)))?;
    Ok(serde_json::from_str(&content)?)
}

fn merge_version(parent: &serde_json::Value, child: &serde_json::Value) -> serde_json::Value {
    let mut merged = parent.clone();
    let Some(child_obj) = child.as_object() else { return parent.clone(); };
    let Some(merged_obj) = merged.as_object_mut() else { return child.clone(); };
    for (key, value) in child_obj {
        match key.as_str() {
            "libraries" => {
                let mut libs = merged_obj.get("libraries").and_then(|v| v.as_array()).cloned().unwrap_or_default();
                if let Some(extra) = value.as_array() {
                    for lib in extra {
                        let name = lib.get("name").and_then(|v| v.as_str());
                        if let Some(name) = name {
                            libs.retain(|existing| existing.get("name").and_then(|v| v.as_str()) != Some(name));
                        }
                        libs.push(lib.clone());
                    }
                }
                merged_obj.insert("libraries".into(), serde_json::Value::Array(libs));
            }
            "arguments" => {
                let mut args = merged_obj.get("arguments").cloned().unwrap_or_else(|| serde_json::json!({}));
                if let (Some(target), Some(extra)) = (args.as_object_mut(), value.as_object()) {
                    for (kind, list) in extra {
                        let mut combined = target.get(kind).and_then(|v| v.as_array()).cloned().unwrap_or_default();
                        if let Some(items) = list.as_array() { combined.extend(items.iter().cloned()); }
                        target.insert(kind.clone(), serde_json::Value::Array(combined));
                    }
                }
                merged_obj.insert("arguments".into(), args);
            }
            "inheritsFrom" => {}
            _ => { merged_obj.insert(key.clone(), value.clone()); }
        }
    }
    merged
}

fn load_merged(id: &str) -> AppResult<serde_json::Value> {
    let raw = read_version_json(id)?;
    if let Some(parent_id) = raw.get("inheritsFrom").and_then(|v| v.as_str()) {
        let parent = load_merged(parent_id)?;
        Ok(merge_version(&parent, &raw))
    } else { Ok(raw) }
}

pub async fn launch(
    app: AppHandle, client: &reqwest::Client, profile: &Profile, account: &Account,
    java: &Path, server_ip: &str, server_port: u16,
) -> AppResult<u32> {
    let version_id = resolved_version_id(profile);
    let json_path = paths::versions_dir().join(&version_id).join(format!("{}.json", version_id));
    if !json_path.exists() {
        return Err(AppError::Msg(format!(
            "Версия {} не установлена. Установите загрузчик {} в настройках сборки.",
            version_id, profile.loader
        )));
    }
    let client_jar = paths::versions_dir().join(&profile.game_version).join("client.jar");
    if !client_jar.exists() { install_version(client, &profile.game_version).await?; }
    let version_json = load_merged(&version_id)?;

    let game_dir = paths::profile_game_dir(&profile.id);
    std::fs::create_dir_all(&game_dir)?;
    let natives = paths::profile_dir(&profile.id).join("natives");
    extract_natives(&version_json, &natives)?;

    let mut classpath: Vec<String> = Vec::new();
    if let Some(libs) = version_json.get("libraries").and_then(|v| v.as_array()) {
        for lib in libs {
            if !rules_allow(lib.get("rules").and_then(|r| r.as_array())) { continue; }
            if let Some(path) = lib.pointer("/downloads/artifact/path").and_then(|v| v.as_str()) {
                classpath.push(paths::libraries_dir().join(path).to_string_lossy().to_string());
            }
        }
    }
    classpath.push(paths::versions_dir().join(&profile.game_version).join("client.jar").to_string_lossy().to_string());
    let sep = if cfg!(windows) { ";" } else { ":" };
    let classpath_str = classpath.join(sep);

    let asset_index = version_json.pointer("/assetIndex/id").and_then(|v| v.as_str()).unwrap_or("legacy").to_string();
    let version_type = version_json.get("type").and_then(|v| v.as_str()).unwrap_or("release").to_string();
    let uuid = account.uuid.clone().unwrap_or_else(|| "00000000000000000000000000000000".into());
    let token = account.access_token.clone().unwrap_or_else(|| "0".into());
    let vars = vec![
        ("auth_player_name".into(), account.username.clone()),
        ("version_name".into(), profile.game_version.clone()),
        ("game_directory".into(), game_dir.to_string_lossy().to_string()),
        ("assets_root".into(), paths::assets_dir().to_string_lossy().to_string()),
        ("assets_index_name".into(), asset_index),
        ("auth_uuid".into(), uuid),
        ("auth_access_token".into(), token),
        ("user_type".into(), if account.kind == "microsoft" { "msa".to_string() } else { "legacy".to_string() }),
        ("version_type".into(), version_type),
        ("natives_directory".into(), natives.to_string_lossy().to_string()),
        ("launcher_name".into(), "seuuxd launcher".into()),
        ("launcher_version".into(), "0.1.0".into()),
        ("classpath".into(), classpath_str.clone()),
        ("user_properties".into(), "{}".into()),
        ("game_assets".into(), paths::assets_dir().to_string_lossy().to_string()),
    ];

    let mut args: Vec<String> = Vec::new();
    args.push(format!("-Xmx{}M", profile.memory_mb));
    args.push(format!("-Xms{}M", (profile.memory_mb / 2).max(512)));
    args.push("-Dfile.encoding=UTF-8".into());
    if !profile.jvm_args.trim().is_empty() { args.extend(profile.jvm_args.split_whitespace().map(String::from)); }
    if account.kind == "yggdrasil" {
        if let Some(server) = &account.server_url {
            let injector = crate::auth::ensure_authlib_injector(client).await?;
            args.push(format!("-javaagent:{}={}", injector.to_string_lossy(), server));
        }
    }
    if let Some(jvm) = version_json.pointer("/arguments/jvm") {
        args.extend(argument_list(Some(jvm), &vars));
    } else {
        args.push(format!("-Djava.library.path={}", natives.to_string_lossy()));
        args.push("-cp".into()); args.push(classpath_str.clone());
    }
    if let Some(main) = version_json.get("mainClass").and_then(|v| v.as_str()) { args.push(main.into()); }
    if let Some(game) = version_json.pointer("/arguments/game") {
        args.extend(argument_list(Some(game), &vars));
    } else if let Some(legacy) = version_json.get("minecraftArguments").and_then(|v| v.as_str()) {
        args.extend(legacy.split_whitespace().map(|s| substitute(s, &vars)));
    }
    if !server_ip.trim().is_empty() {
        args.push("--server".into());
        args.push(server_ip.trim().to_string());
        args.push("--port".into());
        args.push(server_port.to_string());
    }

    let mut child = tokio::process::Command::new(java)
        .args(&args).current_dir(&game_dir)
        .stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn()?;
    let pid = child.id().unwrap_or(0);
    if let Some(stdout) = child.stdout.take() {
        let app2 = app.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(stdout).lines();
            while let Ok(Some(line)) = lines.next_line().await { let _ = app2.emit("game-log", line); }
        });
    }
    if let Some(stderr) = child.stderr.take() {
        let app3 = app.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = lines.next_line().await { let _ = app3.emit("game-log", format!("[stderr] {}", line)); }
        });
    }
    tokio::spawn(async move { let _ = child.wait().await; });
    Ok(pid)
}

pub fn resolve_java(profile: &Profile) -> AppResult<PathBuf> {
    if let Some(custom) = &profile.java_path {
        let p = PathBuf::from(custom);
        if p.exists() { return Ok(p); }
    }
    crate::java::detect().map(PathBuf::from).ok_or_else(|| AppError::Msg("Java не найдена. Установите JDK или укажите путь.".into()))
}