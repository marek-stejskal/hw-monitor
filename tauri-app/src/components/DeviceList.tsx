import type { DeviceSnapshot } from "../types";

interface Props {
  devices: DeviceSnapshot[];
  currentIndex: number;
  onSelect: (index: number) => void;
}

function statusColor(status: string): string {
  switch (status) {
    case "ok": return "var(--ok)";
    case "error": return "var(--bad)";
    default: return "var(--warn)";
  }
}

export default function DeviceList({ devices, currentIndex, onSelect }: Props) {
  return (
    <div className="device-list">
      {devices.map((d, i) => (
        <div
          key={i}
          className={`device-item ${i === currentIndex ? "active" : ""}`}
          onClick={() => onSelect(i)}
        >
          <span className="device-dot" style={{ backgroundColor: statusColor(d.status) }} />
          <div className="device-info">
            <span className="device-name">{d.name}</span>
            <span className="device-host">{d.host}</span>
          </div>
        </div>
      ))}
    </div>
  );
}
