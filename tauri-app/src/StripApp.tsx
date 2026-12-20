import { useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useSnapshot } from "./hooks/useSnapshot";
import "./index.css";

function statusColor(status: string): string {
  switch (status) {
    case "ok": return "var(--ok)";
    case "error": return "var(--bad)";
    default: return "var(--warn)";
  }
}

export default function StripApp() {
  const { snapshot, currentDevice, setCurrentDevice } = useSnapshot();

  const handleClick = (index: number) => {
    setCurrentDevice(index);
    invoke("show_window", { label: "main" });
  };

  return (
    <div className="strip-container">
      <div className="strip-header">
        <span className="strip-title">Monitor</span>
        <span
          className="strip-close"
          onClick={() => invoke("hide_window", { label: "strip" })}
        >
          ×
        </span>
      </div>
      <div className="strip-devices">
        {snapshot.map((d, di) => (
          <div
            key={di}
            className="strip-device"
            onClick={() => handleClick(di)}
          >
            <div className="strip-device-header">
              <span
                className="strip-dot"
                style={{ backgroundColor: statusColor(d.status) }}
              />
              <span className="strip-device-name">{d.name}</span>
            </div>
            {d.metrics.map((m, mi) => (
              <div key={mi} className="strip-metric" onClick={() => handleClick(di)}>
                <span className="strip-metric-name">{m.name}</span>
                <span
                  className={`strip-metric-value ${m.error ? "error" : ""}`}
                >
                  {m.error ? "chyba" : `${m.text}${m.unit ? " " + m.unit : ""}`}
                </span>
              </div>
            ))}
          </div>
        ))}
      </div>
      <div className="strip-footer">
        <span className="strip-footer-text">Hardware Monitor</span>
      </div>
    </div>
  );
}