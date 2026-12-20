import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

interface Props { deviceName: string; onClose: () => void }

export default function AddMetricDialog({ deviceName, onClose }: Props) {
  const [name, setName] = useState("");
  const [command, setCommand] = useState("");
  const [interval, setInterval] = useState(5);
  const [unit, setUnit] = useState("");
  const [regex, setRegex] = useState("");
  const [scale, setScale] = useState(1.0);
  const [decimals, setDecimals] = useState(1);

  const handleAdd = async () => {
    try { await invoke("add_metric", { deviceName, name, command, interval, unit, regex: regex || null, scale, decimals }); onClose(); }
    catch (e) { console.error(e); }
  };

  return (
    <div className="dialog-overlay" onClick={onClose}>
      <div className="dialog" onClick={(e) => e.stopPropagation()}>
        <h2>Přidat metriku k {deviceName}</h2>
        <div className="dialog-body">
          <label>Název<input type="text" placeholder="např. Teplota GPU" value={name} onChange={(e) => setName(e.target.value)} /></label>
          <label>Příkaz<input type="text" placeholder="např. nvidia-smi ..." value={command} onChange={(e) => setCommand(e.target.value)} /></label>
          <div className="dialog-row">
            <label>Interval (s)<input type="number" min={1} value={interval} onChange={(e) => setInterval(Number(e.target.value))} /></label>
            <label>Jednotka<input type="text" placeholder="°C" value={unit} onChange={(e) => setUnit(e.target.value)} /></label>
          </div>
          <div className="dialog-row">
            <label>Regex (nepov.)<input type="text" value={regex} onChange={(e) => setRegex(e.target.value)} /></label>
            <label>Násobitel<input type="number" step={0.001} value={scale} onChange={(e) => setScale(Number(e.target.value))} /></label>
          </div>
          <label>Desetinná místa<input type="number" min={0} max={10} value={decimals} onChange={(e) => setDecimals(Number(e.target.value))} /></label>
        </div>
        <div className="dialog-footer">
          <button className="btn" onClick={onClose}>Zrušit</button>
          <button className="btn btn-primary" onClick={handleAdd}>Přidat</button>
        </div>
      </div>
    </div>
  );
}
