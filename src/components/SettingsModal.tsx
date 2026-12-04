import { FormEvent } from "react";

type Props = {
  chromePath: string;
  suggestedPath: string;
  busy: string | null;
  onChromePathChange: (value: string) => void;
  onClose: () => void;
  onSave: (e: FormEvent) => void;
};

export function SettingsModal({
  chromePath,
  suggestedPath,
  busy,
  onChromePathChange,
  onClose,
  onSave,
}: Props) {
  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="modal" onClick={(e) => e.stopPropagation()}>
        <h2>设置</h2>
        <div className="hint">
          优先使用本机 fingerprint-chromium。也可设环境变量{" "}
          <code>FPBM_CHROME_PATH</code>。
        </div>
        <form onSubmit={onSave}>
          <div className="field full">
            <label>Chrome 路径（留空自动探测）</label>
            <input
              placeholder={suggestedPath || "例如：fingerprint-chromium 的 chrome 可执行文件路径"}
              value={chromePath}
              onChange={(e) => onChromePathChange(e.target.value)}
            />
          </div>
          {!chromePath && suggestedPath ? (
            <div className="hint">建议路径：{suggestedPath}</div>
          ) : null}
          <div className="modal-actions">
            <button type="button" className="btn btn-ghost" onClick={onClose}>
              取消
            </button>
            <button className="btn btn-primary" disabled={!!busy} type="submit">
              保存
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
