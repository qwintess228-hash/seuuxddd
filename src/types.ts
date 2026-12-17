export interface Profile {
  id: string; name: string; game_version: string; loader: string;
  loader_version?: string | null; java_path?: string | null;
  memory_mb: number; jvm_args: string; created_at: string;
  background?: string | null; accent?: string | null;
  installed_version_id?: string | null;
}
export interface Settings {
  theme: string; language: string; accent: string; background: string;
  background_type: string; blur: number; brightness: number; sfx: boolean;
  java_path: string; memory_mb: number; close_on_launch: boolean;
  background_volume: number; particle_effect: string; vignette: boolean;
  custom_css: string; sfx_volume: number; active_account_id: string;
  server_ip: string; server_port: number;
}
export interface Account {
  id: string; username: string; kind: string; uuid?: string | null;
  access_token?: string | null; refresh_token?: string | null; expires_at?: number | null;
  skin_path?: string | null; server_url?: string | null; auth_server?: string | null;
}
export interface VersionSummary { id: string; version_type: string; url: string; release_time: string; }
export interface LaunchResult { pid: number; profile_id: string; }