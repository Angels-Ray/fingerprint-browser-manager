type Tone = "default" | "danger";

type Props = {
  title: string;
  message: string;
  confirmLabel: string;
  cancelLabel?: string;
  tone?: Tone;
  busy?: string | null;
  onClose: () => void;
  onConfirm: () => void;
};

export function ConfirmModal({
  title,
  message,
  confirmLabel,
  cancelLabel = "取消",
  tone = "default",
  busy = null,
  onClose,
  onConfirm,
}: Props) {
  const confirmClass = tone === "danger" ? "btn btn-danger" : "btn btn-primary";
  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="modal" onClick={(e) => e.stopPropagation()}>
        <h2>{title}</h2>
        <div className="hint">{message}</div>
        <div className="modal-actions">
          <button className="btn btn-ghost" disabled={!!busy} onClick={onClose}>
            {cancelLabel}
          </button>
          <button
            className={confirmClass}
            disabled={!!busy}
            onClick={onConfirm}
            autoFocus
          >
            {confirmLabel}
          </button>
        </div>
      </div>
    </div>
  );
}
