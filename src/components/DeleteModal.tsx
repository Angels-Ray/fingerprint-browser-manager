import { ConfirmModal } from "./ConfirmModal";

type Props = {
  name: string;
  running?: boolean;
  busy: string | null;
  onClose: () => void;
  onConfirm: () => void;
};

export function DeleteModal({ name, running = false, busy, onClose, onConfirm }: Props) {
  const extra = running
    ? "该档案当前正在运行，确认后会先停止浏览器再删除。"
    : "";
  return (
    <ConfirmModal
      title="删除档案"
      message={`将永久删除「${name}」的 Cookie、登录态与本地数据，且不可恢复。${extra ? ` ${extra}` : ""}`}
      confirmLabel="确认删除"
      tone="danger"
      busy={busy}
      onClose={onClose}
      onConfirm={onConfirm}
    />
  );
}
