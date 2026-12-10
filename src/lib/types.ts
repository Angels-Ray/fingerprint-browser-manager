export type Platform = "windows" | "macos" | "linux";

export interface AppConfig {
  chrome_path: string;
  default_platform: string;
  theme: string;
}

export interface ProfileSummary {
  id: string;
  name: string;
  platform: string;
  seed: number;
  timezone: string;
  lang: string;
  updated_at: string;
  running: boolean;
  pid: number | null;
}

/** 轮询用轻量运行快照 */
export interface RunSnapshot {
  id: string;
  running: boolean;
  pid: number | null;
}

export interface ProfileExtensionRef {
  id: string;
  enabled: boolean;
}

export interface ExtensionInfo {
  id: string;
  name: string;
  version: string;
  description: string;
  path: string;
  used_by_count: number;
  used_by_names: string[];
}

export interface ProfileMeta {
  id: string;
  name: string;
  seed: number;
  platform: string;
  platform_version: string;
  brand: string;
  brand_version: string;
  timezone: string;
  lang: string;
  accept_lang: string;
  hardware_concurrency: number | null;
  proxy: string;
  home_url: string;
  notes: string;
  tags: string[];
  extensions: ProfileExtensionRef[];
  locked_fingerprint: boolean;
  created_at: string;
  updated_at: string;
}

export interface ProfileDetail extends ProfileMeta {
  running: boolean;
  pid: number | null;
  user_data_dir: string;
  missing_extensions: string[];
}

export interface CreateProfileRequest {
  name: string;
  platform: string;
  seed?: number | null;
  platform_version?: string | null;
  brand_version?: string | null;
  timezone: string;
  lang: string;
  accept_lang?: string | null;
  hardware_concurrency?: number | null;
  proxy?: string | null;
  home_url?: string | null;
  notes?: string | null;
  tags?: string[] | null;
  start_after_create?: boolean | null;
}

export interface UpdateProfileRequest {
  name?: string | null;
  brand_version?: string | null;
  proxy?: string | null;
  home_url?: string | null;
  notes?: string | null;
  tags?: string[] | null;
  extensions?: ProfileExtensionRef[] | null;
}

export interface ImportExtensionRequest {
  source_dir: string;
  id?: string | null;
}

export interface ImportExtensionFromStoreRequest {
  url_or_id: string;
}

export interface ImportExtensionFromCrxRequest {
  path: string;
  id?: string | null;
}

export interface CreateProfileResult {
  profile: ProfileDetail;
  started: boolean;
}

export type FilterKind = "all" | "running" | "stopped";
