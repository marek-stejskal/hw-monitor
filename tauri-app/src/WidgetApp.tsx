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

export default function WidgetApp() {
  const { snapshot, currentDevice, setCurrentDevice } = useSnapshot();

  const handleClick = () => {
    invoke("show_window", { label: "main" });
  };

  const handleRightClick = (e: React.MouseEvent) => {
    e.preventDefault();
    invoke("hide_window", { label: "widget" });
  };

  return (
    <div className="widget-container" onClick={handleClick} onContextMenu={handleRightClick}>
      {snapshot.map((d, i) => (
        <div key={i} className="widget-line">
          <span
            className="widget-dot"
            style={{ backgroundColor: statusColor(d.status) }}
          />
          <span className="widget-name">{d.name}</span>
          {d.metrics.length > 0 && (
            <span className="widget-value">
              {d.metrics[0].error
                ? "chyba"
                : `${d.metrics[0].text}${d.metrics[0].unit ? " " + d.metrics[0].unit : ""}`}
            </span>
          )}
        </div>
      ))}
    </div>
  );
}