import { useMemo } from "react";
import type { ExtensionInfo, ProfileExtensionRef } from "../lib/types";

type Props = {
  library: ExtensionInfo[];
  selected: ProfileExtensionRef[];
  missing: string[];
  running: boolean;
  busy: string | null;
  onToggle: (id: string, enabled: boolean) => void;
  onRemoveMissing: (id: string) => void;
  onOpenLibrary: () => void;
};

export function ExtensionPanel({
  library,
  selected,
  missing,
  running,
  busy,
  onToggle,
  onRemoveMissing,
  onOpenLibrary,
}: Props) {
  const enabledMap = useMemo(() => {
    const m = new Map<string, boolean>();
    for (const r of selected) m.set(r.id, r.enabled);
    return m;
  }, [selected]);

  const blocked = !!busy;

  return (
    <section className="card">
      <h2>本档案扩展</h2>
      <div className="hint" style={{ marginBottom: 12 }}>
        从扩展库勾选本档案需要的扩展。启动时自动加载；变更后需重新启动才生效。
        {running ? " 当前正在运行：勾选会保存，下次启动应用。" : null}
      </div>

      <div className="inline-row" style={{ marginBottom: 14 }}>
        <button
          type="button"
          className="btn btn-ghost"
          disabled={blocked}
          onClick={onOpenLibrary}
        >
          管理扩展库…
        </button>
      </div>

      {missing.length > 0 ? (
        <div className="ext-list" style={{ marginBottom: 14 }}>
          {missing.map((id) => (
            <div className="ext-row" key={id}>
              <span className="ext-meta">
                <strong>{id}</strong>
                <span className="ext-sub">扩展库中已不存在，启动时会被跳过</span>
              </span>
              <button
                type="button"
                className="btn btn-danger"
                disabled={blocked}
                onClick={() => onRemoveMissing(id)}
              >
                移除引用
              </button>
            </div>
          ))}
        </div>
      ) : null}

      {library.length === 0 ? (
        <div className="hint">
          扩展库为空。请先打开「扩展库」导入解压目录，再回来勾选。
        </div>
      ) : (
        <div className="ext-list">
          {library.map((ext) => {
            const on = enabledMap.get(ext.id) === true;
            return (
              <div className="ext-row" key={ext.id}>
                <label className="ext-toggle">
                  <input
                    type="checkbox"
                    checked={on}
                    disabled={blocked}
                    onChange={(e) => onToggle(ext.id, e.target.checked)}
                  />
                  <span className="ext-meta">
                    <strong>{ext.name}</strong>
                    <span className="ext-sub">
                      v{ext.version}
                      {ext.description ? ` · ${ext.description}` : ""}
                    </span>
                  </span>
                </label>
              </div>
            );
          })}
        </div>
      )}
    </section>
  );
}
