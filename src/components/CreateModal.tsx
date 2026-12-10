import type { CreateForm } from "../lib/form";
import {
  defaultLocaleForPlatform,
  LOCALE_PRESETS,
  PLATFORM_OPTIONS,
  randomSeed,
} from "../lib/presets";
import type { Platform } from "../lib/types";

type Props = {
  form: CreateForm;
  busy: string | null;
  onChange: (next: CreateForm | ((prev: CreateForm) => CreateForm)) => void;
  onClose: () => void;
  onCreate: (startAfter: boolean) => void;
};

export function CreateModal({ form, busy, onChange, onClose, onCreate }: Props) {
  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="modal" onClick={(e) => e.stopPropagation()}>
        <h2>新建指纹档案</h2>
        <div className="hint">
          创建后 seed / 平台 / 语言时区锁定，保证长期指纹稳定。浏览器版本可在详情页调整。
        </div>

        <div className="section-title">基本</div>
        <div className="grid">
          <div className="field full">
            <label>名称 *</label>
            <input
              autoFocus
              placeholder="例如：美区日常"
              value={form.name}
              onChange={(e) => onChange({ ...form, name: e.target.value })}
            />
          </div>
        </div>

        <div className="section-title">系统与指纹</div>
        <div className="grid">
          <div className="field">
            <label>平台 *</label>
            <select
              value={form.platform}
              onChange={(e) => {
                const platform = e.target.value as Platform;
                const locale = defaultLocaleForPlatform(platform);
                onChange({
                  ...form,
                  platform,
                  timezone: locale.timezone,
                  lang: locale.lang,
                });
              }}
            >
              {PLATFORM_OPTIONS.map((p) => (
                <option key={p.value} value={p.value}>
                  {p.label}
                </option>
              ))}
            </select>
          </div>
          <div className="field">
            <label>Seed</label>
            <div className="inline-row">
              <input
                placeholder={`随机 ${form.seed ?? ""}`}
                value={form.seed_text}
                onChange={(e) => onChange({ ...form, seed_text: e.target.value })}
              />
              <button
                className="btn"
                type="button"
                onClick={() =>
                  onChange({
                    ...form,
                    seed: randomSeed(),
                    seed_text: "",
                  })
                }
              >
                随机
              </button>
            </div>
          </div>
        </div>

        <div className="section-title">地区语言</div>
        <div className="grid">
          <div className="field full">
            <label>常用组合</label>
            <select
              value={`${form.timezone}|${form.lang}`}
              onChange={(e) => {
                const [timezone, lang] = e.target.value.split("|");
                onChange({ ...form, timezone, lang });
              }}
            >
              {LOCALE_PRESETS.map((p) => (
                <option key={p.label} value={`${p.timezone}|${p.lang}`}>
                  {p.label}
                </option>
              ))}
            </select>
          </div>
          <div className="field">
            <label>时区 *</label>
            <input
              value={form.timezone}
              onChange={(e) => onChange({ ...form, timezone: e.target.value })}
            />
          </div>
          <div className="field">
            <label>语言 *</label>
            <input
              value={form.lang}
              onChange={(e) => onChange({ ...form, lang: e.target.value })}
            />
          </div>
        </div>

        <div className="section-title">网络与备注</div>
        <div className="grid">
          <div className="field full">
            <label>代理（可选）</label>
            <input
              placeholder="http://host:port"
              value={form.proxy ?? ""}
              onChange={(e) => onChange({ ...form, proxy: e.target.value })}
            />
          </div>
          <div className="field full">
            <label>启动主页（可选）</label>
            <input
              value={form.home_url ?? ""}
              onChange={(e) => onChange({ ...form, home_url: e.target.value })}
            />
          </div>
          <div className="field full">
            <label>备注</label>
            <textarea
              value={form.notes ?? ""}
              onChange={(e) => onChange({ ...form, notes: e.target.value })}
            />
          </div>
        </div>

        <div className="modal-actions">
          <button className="btn btn-ghost" onClick={onClose}>
            取消
          </button>
          <button className="btn" disabled={!!busy} onClick={() => onCreate(false)}>
            仅创建
          </button>
          <button
            className="btn btn-primary"
            disabled={!!busy}
            onClick={() => onCreate(true)}
          >
            创建并启动
          </button>
        </div>
      </div>
    </div>
  );
}
