import { FormEvent, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import type { ExtensionInfo } from "../lib/types";
import { ConfirmModal } from "./ConfirmModal";

type Props = {
  library: ExtensionInfo[];
  busy: string | null;
  onClose: () => void;
  onImportDir: (sourceDir: string) => void;
  onImportCrx: (path: string) => void;
  onImportStore: (urlOrId: string) => void;
  onRemove: (id: string) => void;
  onRefresh: () => void;
};

export function ExtensionsModal({
  library,
  busy,
  onClose,
  onImportDir,
  onImportCrx,
  onImportStore,
  onRemove,
  onRefresh,
}: Props) {
  const [picking, setPicking] = useState(false);
  const [storeInput, setStoreInput] = useState("");
  const [pendingDelete, setPendingDelete] = useState<ExtensionInfo | null>(
    null,
  );

  async function pickAndImport() {
    if (busy || picking) return;
    try {
      setPicking(true);
      const selectedPath = await open({
        directory: true,
        multiple: false,
        title: "选择已解压的扩展文件夹（需含 manifest.json）",
      });
      if (selectedPath == null) return;
      const dir = Array.isArray(selectedPath) ? selectedPath[0] : selectedPath;
      if (!dir) return;
      onImportDir(dir);
    } catch (e) {
      window.alert(`无法打开文件夹选择：${e}`);
    } finally {
      setPicking(false);
    }
  }

  async function pickAndImportCrx() {
    if (busy || picking) return;
    try {
      setPicking(true);
      const selectedPath = await open({
        multiple: false,
        title: "选择本地 .crx 或扩展 zip",
        filters: [
          { name: "Chrome 扩展", extensions: ["crx", "zip"] },
          { name: "全部文件", extensions: ["*"] },
        ],
      });
      if (selectedPath == null) return;
      const file = Array.isArray(selectedPath)
        ? selectedPath[0]
        : selectedPath;
      if (!file) return;
      onImportCrx(file);
    } catch (e) {
      window.alert(`无法打开文件选择：${e}`);
    } finally {
      setPicking(false);
    }
  }

  function submitStore(e: FormEvent) {
    e.preventDefault();
    const v = storeInput.trim();
    if (!v || busy) return;
    onImportStore(v);
  }

  const blocked = !!busy || picking;

  return (
    <>
      <div className="modal-backdrop" onClick={onClose}>
        <div
          className="modal modal-wide"
          onClick={(e) => e.stopPropagation()}
        >
          <h2>扩展库</h2>
          <div className="hint">
            全局共享：导入一次，各档案自行勾选。启动时用{" "}
            <code>--load-extension</code>
            加载。删除会解除所有档案绑定。
          </div>

          <div className="inline-row" style={{ margin: "12px 0 10px" }}>
            <button
              type="button"
              className="btn btn-primary"
              disabled={blocked}
              onClick={pickAndImport}
            >
              {picking ? "选择中…" : "导入文件夹"}
            </button>
            <button
              type="button"
              className="btn btn-primary"
              disabled={blocked}
              onClick={pickAndImportCrx}
            >
              {busy === "ext-crx" ? "解压中…" : "导入 CRX"}
            </button>
            <button
              type="button"
              className="btn btn-ghost"
              disabled={blocked}
              onClick={onRefresh}
            >
              刷新
            </button>
            <span className="hint" style={{ marginLeft: "auto" }}>
              共 {library.length} 个
            </span>
          </div>

          <form className="store-import" onSubmit={submitStore}>
            <div className="field full" style={{ marginBottom: 0 }}>
              <label>从 Chrome 网上应用店导入</label>
              <div className="inline-row">
                <input
                  placeholder="粘贴商店链接或 32 位扩展 id"
                  value={storeInput}
                  disabled={blocked}
                  onChange={(e) => setStoreInput(e.target.value)}
                />
                <button
                  type="submit"
                  className="btn btn-primary"
                  disabled={blocked || !storeInput.trim()}
                >
                  {busy === "ext-store" ? "下载中…" : "下载入库"}
                </button>
              </div>
            </div>
            <div className="hint" style={{ marginTop: 6 }}>
              非官方通道：下载 CRX 并解压到本地库。需能访问 Google；失败时可改用导入文件夹。
            </div>
          </form>

          {library.length === 0 ? (
            <div className="hint" style={{ marginTop: 14 }}>
              库为空。可导入解压目录、本地 CRX，或粘贴商店链接下载。
            </div>
          ) : (
            <div className="ext-list ext-list-scroll" style={{ marginTop: 14 }}>
              {library.map((ext) => {
                const usage =
                  ext.used_by_count > 0
                    ? `被 ${ext.used_by_count} 个档案使用${
                        ext.used_by_names?.length
                          ? `：${ext.used_by_names.join("、")}${
                              ext.used_by_count > ext.used_by_names.length
                                ? "…"
                                : ""
                            }`
                          : ""
                      }`
                    : "未被任何档案使用";
                return (
                  <div className="ext-row" key={ext.id}>
                    <div className="ext-meta" style={{ flex: 1, minWidth: 0 }}>
                      <strong>{ext.name}</strong>
                      <span className="ext-sub">
                        v{ext.version}
                        {ext.description ? ` · ${ext.description}` : ""}
                      </span>
                      <span className="ext-sub">{usage}</span>
                    </div>
                    <button
                      type="button"
                      className="btn btn-danger"
                      disabled={blocked}
                      onClick={() => setPendingDelete(ext)}
                    >
                      删除
                    </button>
                  </div>
                );
              })}
            </div>
          )}

          <div className="modal-actions">
            <button
              type="button"
              className="btn btn-ghost"
              disabled={blocked}
              onClick={onClose}
            >
              关闭
            </button>
          </div>
        </div>
      </div>

      {pendingDelete && (
        <ConfirmModal
          title="从扩展库删除"
          message={`确定删除「${pendingDelete.name}」吗？将从全局库移除，并解除所有档案中的勾选。`}
          confirmLabel="确认删除"
          tone="danger"
          busy={busy}
          onClose={() => setPendingDelete(null)}
          onConfirm={() => {
            const id = pendingDelete.id;
            setPendingDelete(null);
            onRemove(id);
          }}
        />
      )}
    </>
  );
}
