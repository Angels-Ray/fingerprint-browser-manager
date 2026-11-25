import type { Platform } from "./types";

export interface LocalePreset {
  timezone: string;
  lang: string;
  label: string;
}

export const PLATFORM_OPTIONS: { value: Platform; label: string }[] = [
  { value: "windows", label: "Windows" },
  { value: "macos", label: "macOS" },
  { value: "linux", label: "Linux" },
];

export const LOCALE_PRESETS: LocalePreset[] = [
  { timezone: "America/New_York", lang: "en-US", label: "美东 · en-US" },
  { timezone: "America/Los_Angeles", lang: "en-US", label: "美西 · en-US" },
  { timezone: "Asia/Shanghai", lang: "zh-CN", label: "上海 · zh-CN" },
  { timezone: "Asia/Tokyo", lang: "ja-JP", label: "东京 · ja-JP" },
  { timezone: "Asia/Seoul", lang: "ko-KR", label: "首尔 · ko-KR" },
  { timezone: "Asia/Singapore", lang: "en-SG", label: "新加坡 · en-SG" },
  { timezone: "Europe/Paris", lang: "fr-FR", label: "巴黎 · fr-FR" },
  { timezone: "UTC", lang: "en-US", label: "UTC · en-US" },
];

export function defaultLocaleForPlatform(platform: Platform): LocalePreset {
  switch (platform) {
    case "macos":
      return LOCALE_PRESETS[1];
    case "linux":
      return LOCALE_PRESETS[7];
    default:
      return LOCALE_PRESETS[0];
  }
}

export function randomSeed(): number {
  return Math.floor(Math.random() * 1_000_000);
}
