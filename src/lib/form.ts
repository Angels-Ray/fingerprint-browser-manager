import { defaultLocaleForPlatform, randomSeed } from "./presets";
import type { CreateProfileRequest, Platform } from "./types";

export type CreateForm = CreateProfileRequest & { seed_text: string };

export type EditForm = {
  name: string;
  brand_version: string;
  proxy: string;
  home_url: string;
  notes: string;
  tags: string;
};

export const emptyCreate = (platform: Platform = "windows"): CreateForm => {
  const locale = defaultLocaleForPlatform(platform);
  return {
    name: "",
    platform,
    seed: randomSeed(),
    seed_text: "",
    timezone: locale.timezone,
    lang: locale.lang,
    proxy: "",
    home_url: "",
    notes: "",
    tags: [],
    start_after_create: false,
  };
};

export function editFormFromDetail(d: {
  name: string;
  brand_version: string;
  proxy: string;
  home_url: string;
  notes: string;
  tags: string[];
}): EditForm {
  return {
    name: d.name,
    brand_version: d.brand_version,
    proxy: d.proxy,
    home_url: d.home_url,
    notes: d.notes,
    tags: d.tags.join(", "),
  };
}

export function parseTags(raw: string): string[] {
  return raw
    .split(",")
    .map((x) => x.trim())
    .filter(Boolean);
}
