export type ToastData = { type: "ok" | "error"; text: string } | null;

export function Toast({ toast }: { toast: ToastData }) {
  if (!toast) return null;
  return <div className={`toast ${toast.type}`}>{toast.text}</div>;
}
