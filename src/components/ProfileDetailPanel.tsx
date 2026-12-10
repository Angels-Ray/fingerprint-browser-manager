import { FormEvent } from "react";
import type { EditForm } from "../lib/form";
import { PLATFORM_OPTIONS } from "../lib/presets";
import type {
  ExtensionInfo,
  ProfileDetail,
  ProfileExtensionRef,
} from "../lib/types";
import { ExtensionPanel } from "./ExtensionPanel";

function platformLabel(p: string) {
  return PLATFORM_OPTIONS.find((x) => x.value === p)?.label ?? p;
}

type Props = {
  detail: ProfileDetail | null;
  editForm: EditForm;
  busy: string | null;
  extensionLibrary: ExtensionInfo[];
  onEditChange: (patch: Partial<EditForm>) => void;
  onStart: () => void;
  onStopClick: () => void;
  onOpenDir: () => void;
  onDeleteClick: () => void;
  onSaveEdit: (e: FormEvent) => void;
  onToggleExtension: (id: string, enabled: boolean) => void;
  onRemoveMissingExtension: (id: string) => void;
  onOpenExtensionLibrary: () => void;
};

export function ProfileDetailPanel({
  detail,
  editForm,
  busy,
  extensionLibrary,
  onEditChange,
  onStart,
  onStopClick,
  onOpenDir,
  onDeleteClick,
  onSaveEdit,
  onToggleExtension,
  onRemoveMissingExtension,
  onOpenExtensionLibrary,
}: Props) {
  if (!detail) {
    return (
      <main className="detail">
        <div className="empty">
          <div style={{ fontSize: 18, color: "var(--text)" }}>还没有选中档案</div>
          <div>从左侧选择，或新建一个用于日常使用的指纹浏览器</div>
        </div>
      </main>
    );
  }

  return (
    <main className="detail">
      <div className="detail-header">
        <div className="detail-title">
          <h1>{detail.name}</h1>
          <div className="badge-row">
            <span className={`badge ${detail.running ? "running" : ""}`}>
              <span className={`status-dot ${detail.running ? "on" : ""}`} />
              {detail.running ? `运行中 · PID ${detail.pid}` : "已停止"}
            </span>
            <span className="badge">{platformLabel(detail.platform)}</span>
            <span className="badge">{detail.timezone}</span>
            <span className="badge">{detail.lang}</span>
          </div>
        </div>
        <div className="detail-actions">
          <button
            className="btn btn-success"
            disabled={!!busy || detail.running}
            onClick={onStart}
          >
            启动
          </button>
          <button
            className="btn"
            disabled={!!busy || !detail.running}
            onClick={onStopClick}
          >
            停止
          </button>
          <button className="btn btn-ghost" disabled={!!busy} onClick={onOpenDir}>
            打开目录
          </button>
          <button
            className="btn btn-danger"
            disabled={!!busy}
            onClick={onDeleteClick}
          >
            删除
          </button>
        </div>
      </div>

      <section className="card">
        <h2>指纹信息（锁定）</h2>
        <div className="grid">
          <div className="field">
            <label>Seed</label>
            <div className="readonly">{detail.seed}</div>
          </div>
          <div className="field">
            <label>平台</label>
            <div className="readonly">{platformLabel(detail.platform)}</div>
          </div>
          <div className="field">
            <label>系统版本</label>
            <div className="readonly">{detail.platform_version}</div>
          </div>
          <div className="field">
            <label>语言</label>
            <div className="readonly">{detail.lang}</div>
          </div>
          <div className="field">
            <label>Accept-Language</label>
            <div className="readonly">{detail.accept_lang}</div>
          </div>
          <div className="field">
            <label>时区</label>
            <div className="readonly">{detail.timezone}</div>
          </div>
          <div className="field">
            <label>CPU 核心</label>
            <div className="readonly">
              {detail.hardware_concurrency ?? "由 seed 决定"}
            </div>
          </div>
          <div className="field full">
            <label>User Data Dir</label>
            <div className="readonly">{detail.user_data_dir}</div>
          </div>
        </div>
      </section>

      <section className="card">
        <h2>使用设置</h2>
        <form className="grid" onSubmit={onSaveEdit}>
          <div className="field">
            <label>名称</label>
            <input
              value={editForm.name}
              onChange={(e) => onEditChange({ name: e.target.value })}
            />
          </div>
          <div className="field">
            <label>代理（可选）</label>
            <input
              placeholder="http://host:port 或 socks5://host:port"
              value={editForm.proxy}
              onChange={(e) => onEditChange({ proxy: e.target.value })}
            />
          </div>
          <div className="field full">
            <label>浏览器版本（UA）</label>
            <input
              placeholder="例如：150.0.7871.186"
              value={editForm.brand_version}
              onChange={(e) => onEditChange({ brand_version: e.target.value })}
            />
            <div className="hint">
              fingerprint-chromium 升级后改成实际版本。重启档案生效。
            </div>
          </div>
          <div className="field full">
            <label>启动主页（可选）</label>
            <input
              placeholder="https://example.com"
              value={editForm.home_url}
              onChange={(e) => onEditChange({ home_url: e.target.value })}
            />
          </div>
          <div className="field full">
            <label>标签（逗号分隔）</label>
            <input
              value={editForm.tags}
              onChange={(e) => onEditChange({ tags: e.target.value })}
            />
          </div>
          <div className="field full">
            <label>备注</label>
            <textarea
              value={editForm.notes}
              onChange={(e) => onEditChange({ notes: e.target.value })}
            />
          </div>
          <div className="field full">
            <button className="btn btn-primary" disabled={!!busy} type="submit">
              保存设置
            </button>
          </div>
        </form>
      </section>

      <ExtensionPanel
        library={extensionLibrary}
        selected={(detail.extensions ?? []) as ProfileExtensionRef[]}
        missing={detail.missing_extensions ?? []}
        running={detail.running}
        busy={busy}
        onToggle={onToggleExtension}
        onRemoveMissing={onRemoveMissingExtension}
        onOpenLibrary={onOpenExtensionLibrary}
      />
    </main>
  );
}
