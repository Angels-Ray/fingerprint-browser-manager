import { invoke } from "@tauri-apps/api/core";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import type {
  AppConfig,
  CreateProfileRequest,
  CreateProfileResult,
  ExtensionInfo,
  ImportExtensionFromCrxRequest,
  ImportExtensionFromStoreRequest,
  ImportExtensionRequest,
  ProfileDetail,
  ProfileSummary,
  RunSnapshot,
  UpdateProfileRequest,
} from "./types";

export const api = {
  listProfiles: () => invoke<ProfileSummary[]>("list_profiles"),
  listRunStates: () => invoke<RunSnapshot[]>("list_run_states"),
  getProfile: (id: string) => invoke<ProfileDetail>("get_profile", { id }),
  createProfile: (req: CreateProfileRequest) =>
    invoke<CreateProfileResult>("create_profile", { req }),
  updateProfile: (id: string, req: UpdateProfileRequest) =>
    invoke<ProfileDetail>("update_profile", { id, req }),
  deleteProfile: (id: string) => invoke<void>("delete_profile", { id }),
  startProfile: (id: string) => invoke<ProfileDetail>("start_profile", { id }),
  stopProfile: (id: string) => invoke<ProfileDetail>("stop_profile", { id }),
  getAppConfig: () => invoke<AppConfig>("get_app_config"),
  updateAppConfig: (config: AppConfig) =>
    invoke<AppConfig>("update_app_config", { config }),
  probeChrome: (path: string) => invoke<boolean>("probe_chrome", { path }),
  suggestedChromePath: () => invoke<string>("suggested_chrome_path"),
  listExtensions: () => invoke<ExtensionInfo[]>("list_extensions"),
  importExtension: (req: ImportExtensionRequest) =>
    invoke<ExtensionInfo>("import_extension", { req }),
  importExtensionFromStore: (req: ImportExtensionFromStoreRequest) =>
    invoke<ExtensionInfo>("import_extension_from_store", { req }),
  importExtensionFromCrx: (req: ImportExtensionFromCrxRequest) =>
    invoke<ExtensionInfo>("import_extension_from_crx", { req }),
  removeExtension: (id: string) => invoke<void>("remove_extension", { id }),
  openProfileDir: async (id: string) => {
    const dir = await invoke<string>("open_profile_dir", { id });
    await revealItemInDir(dir);
    return dir;
  },
};
