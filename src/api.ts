import { invoke } from "@tauri-apps/api/core";
import type { Account, LaunchResult, Profile, Settings, VersionSummary } from "./types";

export const api = {
  getSettings: () => invoke<Settings>("get_settings"),
  saveSettings: (settings: Settings) => invoke<void>("save_settings", { settings }),
  listProfiles: () => invoke<Profile[]>("list_profiles"),
  createProfile: (profile: Profile) => invoke<Profile>("create_profile", { profile }),
  updateProfile: (profile: Profile) => invoke<Profile>("update_profile", { profile }),
  deleteProfile: (id: string) => invoke<void>("delete_profile", { id }),
  listVersions: () => invoke<VersionSummary[]>("list_minecraft_versions"),
  listAccounts: () => invoke<Account[]>("list_accounts"),
  addOfflineAccount: (username: string) => invoke<Account>("add_offline_account", { username }),
  launch: (profileId: string) => invoke<LaunchResult>("launch_game", { profileId }),
  installVersion: (versionId: string) => invoke<void>("install_version", { versionId }),
  analyzeCrash: (profileId: string) => invoke<string[]>("analyze_last_crash", { profileId }),
  searchMods: (query: string, version: string, loader: string) => invoke<any[]>("search_mods", { query, version, loader }),
  installMod: (projectId: string, versionId: string, profileId: string) => invoke<void>("install_mod", { projectId, versionId, profileId }),
  systemInfo: () => invoke<any>("system_info"),
  openFolder: (profileId: string) => invoke<void>("open_profile_folder", { profileId }),
  exportTheme: (path: string, settings: Settings, css: string) =>
    invoke<void>("export_ltheme", { path, settings, css }),
  importTheme: (path: string) => invoke<{ settings: Settings; css: string }>("import_ltheme", { path }),
  loaderVersions: (gameVersion: string, loader: string) =>
    invoke<{ version: string; stable: boolean }[]>("get_loader_versions", { gameVersion, loader }),
  installLoader: (profileId: string, gameVersion: string, loader: string, loaderVersion: string) =>
    invoke<string>("install_loader", { profileId, gameVersion, loader, loaderVersion }),
  beginMicrosoftLogin: () => invoke<any>("begin_microsoft_login"),
  pollMicrosoftLogin: (deviceCode: string) => invoke<any | null>("poll_microsoft_login", { deviceCode }),
  refreshAccount: (accountId: string) => invoke<any>("refresh_account", { accountId }),
  loginYggdrasil: (serverUrl: string, username: string, password: string) =>
    invoke<any>("login_yggdrasil", { serverUrl, username, password }),
  updateAccountSkin: (accountId: string, skinPath: string) =>
    invoke<any>("update_account_skin", { accountId, skinPath }),
  setActiveAccount: (accountId: string) => invoke<void>("set_active_account", { accountId }),
  removeAccount: (accountId: string) => invoke<void>("remove_account", { accountId }),
};