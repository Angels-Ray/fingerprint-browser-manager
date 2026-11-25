import { ConfirmModal } from "./ConfirmModal";

type Props = {
  name: string;
  pid: number | null;
  busy: string | null;
  onClose: () => void;
  onConfirm: () => void;
};

export function StopModal({ name, pid, busy, onClose, onConfirm }: Props) {
  const pidText = pid != null ? `（PID ${pid}）` : "";
  return (
    <ConfirmModal
      title="停止浏览器"
      message={`确定停止「${name}」${pidText}吗？未保存的页面内容可能会丢失。`}
      confirmLabel="确认停止"
      tone="default"
      busy={busy}
      onClose={onClose}
      onConfirm={onConfirm}
    />
  );
}
