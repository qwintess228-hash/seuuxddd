mod auth;
mod commands;
mod config;
mod crash;
mod downloader;
mod error;
mod java;
mod launch;
mod loaders;
mod manifest;
mod modrinth;
mod paths;
mod profiles;
mod startup;
mod theme;

use commands::AppState;

pub fn run() {
    startup::install_panic_hook();
    startup::log("=== seuuxd launcher startup ===");
    startup::log(&format!("exe: {:?}", std::env::current_exe()));
    startup::log(&format!("version: {}", env!("CARGO_PKG_VERSION")));

    let result = tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(AppState::new())
        .setup(|_app| {
            startup::log("setup: creating data directories");
            paths::ensure_root()?;
            startup::log("setup: completed");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::save_settings,
            commands::list_profiles,
            commands::create_profile,
            commands::update_profile,
            commands::delete_profile,
            commands::list_minecraft_versions,
            commands::list_accounts,
            commands::add_offline_account,
            commands::install_version,
            commands::launch_game,
            commands::analyze_last_crash,
            commands::search_mods,
            commands::install_mod,
            commands::system_info,
            commands::open_profile_folder,
            commands::export_ltheme,
            commands::import_ltheme,
            commands::get_loader_versions,
            commands::install_loader,
            commands::begin_microsoft_login,
            commands::poll_microsoft_login,
            commands::refresh_account,
            commands::login_yggdrasil,
            commands::update_account_skin,
            commands::set_active_account,
            commands::remove_account,
        ])
        .run(tauri::generate_context!());

    match result {
        Ok(()) => startup::log("clean exit"),
        Err(error) => {
            startup::fatal(&format!("Tauri runtime error: {:?}", error));
            std::process::exit(1);
        }
    }
}