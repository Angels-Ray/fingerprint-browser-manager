import {
  FormEvent,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { CreateModal } from "./components/CreateModal";
import { DeleteModal } from "./components/DeleteModal";
import { ExtensionsModal } from "./components/ExtensionsModal";
import { StopModal } from "./components/StopModal";
import { ProfileDetailPanel } from "./components/ProfileDetailPanel";
import { ProfileList } from "./components/ProfileList";
import { SettingsModal } from "./components/SettingsModal";
import { Toast, type ToastData } from "./components/Toast";
import { api } from "./lib/api";
import {
  editFormFromDetail,
  emptyCreate,
  parseTags,
  type CreateForm,
  type EditForm,
} from "./lib/form";
import { randomSeed } from "./lib/presets";
import type {
  AppConfig,
  CreateProfileRequest,
  ExtensionInfo,
  FilterKind,
  Platform,
  ProfileDetail,
  ProfileExtensionRef,
  ProfileSummary,
  RunSnapshot,
} from "./lib/types";
import "./App.css";

/** 列表无实质变化时复用旧引用，避免每 2s 重渲染。 */
function sameProfileList(a: ProfileSummary[], b: ProfileSummary[]): boolean {
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) {
    const x = a[i];
    const y = b[i];
    if (
      x.id !== y.id ||
      x.running !== y.running ||
      x.pid !== y.pid ||
      x.name !== y.name ||
      x.updated_at !== y.updated_at ||
      x.platform !== y.platform ||
      x.seed !== y.seed ||
      x.timezone !== y.timezone ||
      x.lang !== y.lang
    ) {
      return false;
    }
  }
  return true;
}

/** 快照能否直接 merge 进当前列表（id 集合一致）。 */
function canMergeRunStates(
  profiles: ProfileSummary[],
  snaps: RunSnapshot[],
): boolean {
  if (profiles.length !== snaps.length) return false;
  const ids = new Set(snaps.map((s) => s.id));
  if (ids.size !== snaps.length) return false;
  return profiles.every((p) => ids.has(p.id));
}

/** 只更新 running/pid；无变化返回原数组引用。 */
function mergeRunStates(
  profiles: ProfileSummary[],
  snaps: RunSnapshot[],
): ProfileSummary[] {
  const map = new Map(snaps.map((s) => [s.id, s]));
  let changed = false;
  const next = profiles.map((p) => {
    const s = map.get(p.id);
    if (!s) {
      changed = true;
      return p;
    }
    if (p.running === s.running && p.pid === s.pid) return p;
    changed = true;
    return { ...p, running: s.running, pid: s.pid };
  });
  return changed ? next : profiles;
}

function defaultCreatePlatform(config: AppConfig | null): Platform {
  if (config?.default_platform === "macos" || config?.default_platform === "linux") {
    return config.default_platform;
  }
  return "windows";
}

function App() {
  const [profiles, setProfiles] = useState<ProfileSummary[]>([]);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [detail, setDetail] = useState<ProfileDetail | null>(null);
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [suggestedChrome, setSuggestedChrome] = useState("");
  const [filter, setFilter] = useState<FilterKind>("all");
  const [query, setQuery] = useState("");
  const [busy, setBusy] = useState<string | null>(null);
  const [toast, setToast] = useState<ToastData>(null);
  const [showCreate, setShowCreate] = useState(false);
  const [showSettings, setShowSettings] = useState(false);
  const [showExtensions, setShowExtensions] = useState(false);
  const [showDelete, setShowDelete] = useState(false);
  const [showStop, setShowStop] = useState(false);
  const [createForm, setCreateForm] = useState<CreateForm>(emptyCreate);
  const [editForm, setEditForm] = useState<EditForm>({
    name: "",
    brand_version: "",
    proxy: "",
    home_url: "",
    notes: "",
    tags: "",
  });
  const [settingsForm, setSettingsForm] = useState({ chrome_path: "" });
  const [extensionLibrary, setExtensionLibrary] = useState<ExtensionInfo[]>(
    [],
  );

  const selectedIdRef = useRef<string | null>(null);
  const detailRef = useRef<ProfileDetail | null>(null);
  const profilesRef = useRef<ProfileSummary[]>([]);
  const loadDetailRef = useRef<(id: string) => Promise<ProfileDetail>>(
    async (id: string) => api.getProfile(id),
  );
  const pollTickRef = useRef(0);

  const showToast = useCallback((type: "ok" | "error", text: string) => {
    setToast({ type, text });
    window.setTimeout(() => setToast(null), 3200);
  }, []);

  const selectId = useCallback((id: string | null) => {
    selectedIdRef.current = id;
    setSelectedId(id);
  }, []);

  const applyList = useCallback((list: ProfileSummary[]) => {
    const prev = profilesRef.current;
    const next = sameProfileList(prev, list) ? prev : list;
    profilesRef.current = next;
    setProfiles(next);
    return next;
  }, []);

  const refreshList = useCallback(async () => {
    const list = await api.listProfiles();
    return applyList(list);
  }, [applyList]);

  const loadDetail = useCallback(async (id: string) => {
    const d = await api.getProfile(id);
    if (selectedIdRef.current === id) {
      setDetail(d);
      setEditForm(editFormFromDetail(d));
    }
    return d;
  }, []);

  useEffect(() => {
    selectedIdRef.current = selectedId;
  }, [selectedId]);

  useEffect(() => {
    detailRef.current = detail;
  }, [detail]);

  useEffect(() => {
    loadDetailRef.current = loadDetail;
  }, [loadDetail]);

  const refreshExtensions = useCallback(async () => {
    const list = await api.listExtensions();
    setExtensionLibrary(list);
    return list;
  }, []);

  const bootstrap = useCallback(async () => {
    try {
      const [list, cfg, suggested, exts] = await Promise.all([
        api.listProfiles(),
        api.getAppConfig(),
        api.suggestedChromePath().catch(() => ""),
        api.listExtensions().catch(() => [] as ExtensionInfo[]),
      ]);
      applyList(list);
      setConfig(cfg);
      setSuggestedChrome(suggested);
      setExtensionLibrary(exts);
      setSettingsForm({
        chrome_path: cfg.chrome_path,
      });
      if (list.length > 0) {
        const first = list[0].id;
        selectId(first);
        await loadDetail(first);
      }
    } catch (e) {
      showToast("error", String(e));
    }
  }, [applyList, loadDetail, showToast]);

  useEffect(() => {
    bootstrap();
  }, [bootstrap]);

  // 稳定 interval：轻量 list_run_states + merge；结构变化才全量 list。
  useEffect(() => {
    const timer = window.setInterval(async () => {
      pollTickRef.current += 1;
      // 隐藏时约 6s 一轮（每 3 个 tick）
      if (document.hidden && pollTickRef.current % 3 !== 0) {
        return;
      }
      try {
        const snaps = await api.listRunStates();
        const prev = profilesRef.current;
        let list = prev;

        if (!canMergeRunStates(prev, snaps)) {
          list = await api.listProfiles();
          applyList(list);
        } else {
          const merged = mergeRunStates(prev, snaps);
          if (merged !== prev) {
            profilesRef.current = merged;
            setProfiles(merged);
          }
          list = merged;
        }

        const sid = selectedIdRef.current;
        const det = detailRef.current;
        if (sid) {
          const item = list.find((p) => p.id === sid);
          if (item && det && item.running !== det.running) {
            await loadDetailRef.current(sid);
          }
        }
      } catch {
        // ignore polling errors
      }
    }, 2000);
    return () => window.clearInterval(timer);
  }, [applyList]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return profiles.filter((p) => {
      if (filter === "running" && !p.running) return false;
      if (filter === "stopped" && p.running) return false;
      if (!q) return true;
      return (
        p.name.toLowerCase().includes(q) ||
        p.timezone.toLowerCase().includes(q) ||
        p.lang.toLowerCase().includes(q) ||
        String(p.seed).includes(q) ||
        p.platform.toLowerCase().includes(q)
      );
    });
  }, [profiles, filter, query]);

  const runningCount = useMemo(
    () => profiles.reduce((n, p) => n + (p.running ? 1 : 0), 0),
    [profiles],
  );

  async function selectProfile(id: string) {
    selectId(id);
    try {
      await loadDetail(id);
    } catch (e) {
      showToast("error", String(e));
    }
  }

  async function onCreate(startAfter: boolean) {
    try {
      setBusy("create");
      const seedText = createForm.seed_text.trim();
      let seed: number;
      if (seedText === "") {
        seed = createForm.seed ?? randomSeed();
      } else if (!/^\d+$/.test(seedText)) {
        throw new Error("Seed 必须是 0 到 4294967295 的整数");
      } else {
        seed = Number.parseInt(seedText, 10);
      }
      if (!Number.isSafeInteger(seed) || seed < 0 || seed > 0xffffffff) {
        throw new Error("Seed 必须是 0 到 4294967295 的整数");
      }
      const req: CreateProfileRequest = {
        name: createForm.name.trim(),
        platform: createForm.platform,
        seed,
        timezone: createForm.timezone,
        lang: createForm.lang,
        proxy: createForm.proxy || "",
        home_url: createForm.home_url || "",
        notes: createForm.notes || "",
        tags: [],
        start_after_create: false,
      };
      if (!req.name) throw new Error("请填写档案名称");
      const result = await api.createProfile(req);
      await refreshList();
      selectId(result.profile.id);
      setDetail(result.profile);
      setEditForm(editFormFromDetail(result.profile));
      setShowCreate(false);
      setCreateForm(emptyCreate(defaultCreatePlatform(config)));
      if (startAfter) {
        try {
          const d = await api.startProfile(result.profile.id);
          if (selectedIdRef.current === result.profile.id) {
            setDetail(d);
          }
          showToast("ok", "已创建并启动");
        } catch (e) {
          showToast("error", `档案已创建，但启动失败：${e}`);
          try {
            await loadDetail(result.profile.id);
          } catch {
            // ignore detail reload errors
          }
        }
        try {
          await refreshList();
        } catch {
          // ignore list refresh errors
        }
      } else {
        showToast("ok", "档案已创建");
      }
    } catch (e) {
      showToast("error", String(e));
    } finally {
      setBusy(null);
    }
  }

  async function onStart() {
    const id = detail?.id;
    if (!id) return;
    try {
      setBusy("start");
      const d = await api.startProfile(id);
      if (selectedIdRef.current === id) {
        setDetail(d);
      }
      await refreshList();
      showToast("ok", "浏览器已启动");
    } catch (e) {
      showToast("error", String(e));
    } finally {
      setBusy(null);
    }
  }

  async function onStop() {
    const id = detail?.id;
    if (!id) return;
    setShowStop(false);
    // 乐观更新：立刻反映「已停止」，避免等待后端时主界面像卡住
    setDetail((d) =>
      d && d.id === id ? { ...d, running: false, pid: null } : d,
    );
    setProfiles((prev) => {
      const next = prev.map((p) =>
        p.id === id ? { ...p, running: false, pid: null } : p,
      );
      profilesRef.current = next;
      return next;
    });
    try {
      setBusy("stop");
      const d = await api.stopProfile(id);
      if (selectedIdRef.current === id) {
        setDetail(d);
      }
      await refreshList();
      showToast("ok", "浏览器已停止");
    } catch (e) {
      try {
        await refreshList();
        if (selectedIdRef.current === id) {
          await loadDetail(id);
        }
      } catch {
        // ignore rollback errors
      }
      showToast("error", String(e));
    } finally {
      setBusy(null);
    }
  }

  async function onSaveEdit(e: FormEvent) {
    e.preventDefault();
    const id = detail?.id;
    if (!id) return;
    try {
      setBusy("save");
      const d = await api.updateProfile(id, {
        name: editForm.name,
        brand_version: editForm.brand_version,
        proxy: editForm.proxy,
        home_url: editForm.home_url,
        notes: editForm.notes,
        tags: parseTags(editForm.tags),
      });
      if (selectedIdRef.current === id) {
        setDetail(d);
      }
      await refreshList();
      showToast("ok", "已保存");
    } catch (err) {
      showToast("error", String(err));
    } finally {
      setBusy(null);
    }
  }

  async function onDelete() {
    const id = detail?.id;
    if (!id) return;
    setShowDelete(false);
    try {
      setBusy("delete");
      if (detail?.running) {
        await api.stopProfile(id);
      }
      await api.deleteProfile(id);
      const list = await refreshList();
      const selectedStillExists = list.some(
        (profile) => profile.id === selectedIdRef.current,
      );
      if (!selectedStillExists) {
        if (list.length > 0) {
          selectId(list[0].id);
          await loadDetail(list[0].id);
        } else {
          selectId(null);
          setDetail(null);
        }
      } else if (detail?.id === id && selectedIdRef.current) {
        await loadDetail(selectedIdRef.current);
      }
      showToast("ok", "档案已删除");
    } catch (e) {
      showToast("error", String(e));
    } finally {
      setBusy(null);
    }
  }

  async function onOpenDir() {
    const id = detail?.id;
    if (!id) return;
    try {
      await api.openProfileDir(id);
    } catch (e) {
      showToast("error", String(e));
    }
  }

  async function onToggleExtension(extId: string, enabled: boolean) {
    if (!detail) return;
    const id = detail.id;
    const current = detail.extensions ?? [];
    let next: ProfileExtensionRef[];
    const idx = current.findIndex((e) => e.id === extId);
    if (idx >= 0) {
      next = current.map((e, i) => (i === idx ? { ...e, enabled } : e));
      if (!enabled) {
        // 关闭即从档案列表移除，避免堆积无效引用
        next = next.filter((e) => e.id !== extId);
      }
    } else if (enabled) {
      next = [...current, { id: extId, enabled: true }];
    } else {
      return;
    }
    try {
      setBusy("ext");
      const d = await api.updateProfile(id, { extensions: next });
      if (selectedIdRef.current === id) {
        setDetail(d);
      }
      showToast(
        "ok",
        d.running ? "已保存，重新启动后生效" : "扩展设置已保存",
      );
    } catch (e) {
      showToast("error", String(e));
    } finally {
      setBusy(null);
    }
  }

  async function onRemoveMissingExtension(extId: string) {
    const id = detail?.id;
    if (!id) return;
    const next = (detail?.extensions ?? []).filter((ext) => ext.id !== extId);
    try {
      setBusy("ext");
      const d = await api.updateProfile(id, { extensions: next });
      if (selectedIdRef.current === id) {
        setDetail(d);
      }
      showToast("ok", "已移除缺失的扩展引用");
    } catch (e) {
      showToast("error", String(e));
    } finally {
      setBusy(null);
    }
  }

  /** 扩展库：仅导入到全局库，不自动绑档案。 */
  async function onLibraryImport(sourceDir: string) {
    const dir = sourceDir.trim();
    if (!dir) return;
    try {
      setBusy("ext-import");
      const info = await api.importExtension({
        source_dir: dir,
        id: null,
      });
      await refreshExtensions();
      showToast("ok", `已入库「${info.name}」，可在档案中勾选`);
    } catch (e) {
      showToast("error", String(e));
    } finally {
      setBusy(null);
    }
  }

  async function onLibraryImportStore(urlOrId: string) {
    const v = urlOrId.trim();
    if (!v) return;
    try {
      setBusy("ext-store");
      const info = await api.importExtensionFromStore({ url_or_id: v });
      await refreshExtensions();
      showToast("ok", `已从商店入库「${info.name}」，可在档案中勾选`);
    } catch (e) {
      showToast("error", String(e));
    } finally {
      setBusy(null);
    }
  }

  async function onLibraryImportCrx(path: string) {
    const p = path.trim();
    if (!p) return;
    try {
      setBusy("ext-crx");
      const info = await api.importExtensionFromCrx({ path: p, id: null });
      await refreshExtensions();
      showToast("ok", `已从 CRX 入库「${info.name}」，可在档案中勾选`);
    } catch (e) {
      showToast("error", String(e));
    } finally {
      setBusy(null);
    }
  }

  async function onLibraryRemove(extId: string) {
    try {
      setBusy("ext-remove");
      await api.removeExtension(extId);
      await refreshExtensions();
      const currentId = selectedIdRef.current;
      if (currentId) {
        await loadDetail(currentId);
      }
      showToast("ok", "已从扩展库删除");
    } catch (e) {
      showToast("error", String(e));
    } finally {
      setBusy(null);
    }
  }

  async function onLibraryRefresh() {
    try {
      setBusy("ext-refresh");
      await refreshExtensions();
    } catch (e) {
      showToast("error", String(e));
    } finally {
      setBusy(null);
    }
  }

  async function openExtensionLibrary() {
    setShowExtensions(true);
    try {
      await refreshExtensions();
    } catch (e) {
      showToast("error", String(e));
    }
  }

  async function onSaveSettings(e: FormEvent) {
    e.preventDefault();
    try {
      setBusy("settings");
      const path = settingsForm.chrome_path.trim();
      if (path) {
        const exists = await api.probeChrome(path);
        if (!exists) {
          throw new Error("Chrome 路径不存在或不可执行");
        }
      }
      const cfg = await api.updateAppConfig({
        chrome_path: path,
        default_platform: config?.default_platform ?? "windows",
        theme: config?.theme ?? "dark",
      });
      setConfig(cfg);
      setShowSettings(false);
      showToast("ok", "设置已保存");
    } catch (err) {
      showToast("error", String(err));
    } finally {
      setBusy(null);
    }
  }

  return (
    <div className="app-shell">
      <header className="topbar">
        <div className="brand">
          <strong>指纹浏览器管理器</strong>
        </div>
        <input
          className="search"
          placeholder="搜索名称 / 时区 / 语言 / seed"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
        <div className="top-actions">
          <button
            className="btn btn-ghost"
            onClick={() => {
              void openExtensionLibrary();
            }}
          >
            扩展库
          </button>
          <button className="btn btn-ghost" onClick={() => setShowSettings(true)}>
            设置
          </button>
          <button
            className="btn btn-primary"
            onClick={() => {
              setCreateForm(emptyCreate(defaultCreatePlatform(config)));
              setShowCreate(true);
            }}
          >
            + 新建档案
          </button>
        </div>
      </header>

      <div className="main">
        <ProfileList
          profiles={filtered}
          selectedId={selectedId}
          filter={filter}
          onFilter={setFilter}
          onSelect={selectProfile}
        />
        <ProfileDetailPanel
          detail={detail}
          editForm={editForm}
          busy={busy}
          extensionLibrary={extensionLibrary}
          onEditChange={(patch) => setEditForm((s) => ({ ...s, ...patch }))}
          onStart={onStart}
          onStopClick={() => setShowStop(true)}
          onOpenDir={onOpenDir}
          onDeleteClick={() => setShowDelete(true)}
          onSaveEdit={onSaveEdit}
          onToggleExtension={onToggleExtension}
          onRemoveMissingExtension={onRemoveMissingExtension}
          onOpenExtensionLibrary={() => {
            void openExtensionLibrary();
          }}
        />
      </div>

      <footer className="footer">
        <div>
          Chrome: <code>{config?.chrome_path || suggestedChrome || "-"}</code>
        </div>
        <div>
          档案 {profiles.length} · 运行中 {runningCount}
        </div>
      </footer>

      <Toast toast={toast} />

      {showCreate && (
        <CreateModal
          form={createForm}
          busy={busy}
          onChange={setCreateForm}
          onClose={() => setShowCreate(false)}
          onCreate={onCreate}
        />
      )}

      {showSettings && (
        <SettingsModal
          chromePath={settingsForm.chrome_path}
          suggestedPath={suggestedChrome}
          busy={busy}
          onChromePathChange={(chrome_path) => setSettingsForm({ chrome_path })}
          onClose={() => setShowSettings(false)}
          onSave={onSaveSettings}
        />
      )}

      {showExtensions && (
        <ExtensionsModal
          library={extensionLibrary}
          busy={busy}
          onClose={() => setShowExtensions(false)}
          onImportDir={onLibraryImport}
          onImportCrx={onLibraryImportCrx}
          onImportStore={onLibraryImportStore}
          onRemove={onLibraryRemove}
          onRefresh={() => {
            void onLibraryRefresh();
          }}
        />
      )}

      {showStop && detail && (
        <StopModal
          name={detail.name}
          pid={detail.pid}
          busy={busy}
          onClose={() => setShowStop(false)}
          onConfirm={onStop}
        />
      )}

      {showDelete && detail && (
        <DeleteModal
          name={detail.name}
          running={detail.running}
          busy={busy}
          onClose={() => setShowDelete(false)}
          onConfirm={onDelete}
        />
      )}
    </div>
  );
}

export default App;
