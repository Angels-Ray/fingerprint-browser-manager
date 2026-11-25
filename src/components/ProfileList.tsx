import { PLATFORM_OPTIONS } from "../lib/presets";
import type { FilterKind, ProfileSummary } from "../lib/types";

function platformLabel(p: string) {
  return PLATFORM_OPTIONS.find((x) => x.value === p)?.label ?? p;
}

type Props = {
  profiles: ProfileSummary[];
  selectedId: string | null;
  filter: FilterKind;
  onFilter: (f: FilterKind) => void;
  onSelect: (id: string) => void;
};

export function ProfileList({
  profiles,
  selectedId,
  filter,
  onFilter,
  onSelect,
}: Props) {
  return (
    <aside className="sidebar">
      <div className="filters">
        {(
          [
            ["all", "全部"],
            ["running", "运行中"],
            ["stopped", "已停止"],
          ] as const
        ).map(([key, label]) => (
          <button
            key={key}
            className={`chip ${filter === key ? "active" : ""}`}
            onClick={() => onFilter(key)}
          >
            {label}
          </button>
        ))}
      </div>
      <div className="profile-list">
        {profiles.length === 0 ? (
          <div className="empty" style={{ minHeight: 240 }}>
            <div>暂无档案</div>
            <div>点击右上角新建一个长期指纹</div>
          </div>
        ) : (
          profiles.map((p) => (
            <button
              key={p.id}
              className={`profile-item ${selectedId === p.id ? "active" : ""}`}
              onClick={() => onSelect(p.id)}
            >
              <div className="profile-item-top">
                <strong>{p.name}</strong>
                <span className={`status-dot ${p.running ? "on" : ""}`} />
              </div>
              <div className="profile-item-meta">
                {platformLabel(p.platform)} · {p.timezone} · seed {p.seed}
              </div>
            </button>
          ))
        )}
      </div>
    </aside>
  );
}
