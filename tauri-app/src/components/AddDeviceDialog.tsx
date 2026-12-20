import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

interface Props { onClose: () => void }

export default function AddDeviceDialog({ onClose }: Props) {
  const [name, setName] = useState("");
  const [host, setHost] = useState("");
  const [user, setUser] = useState("pi");
  const [port, setPort] = useState(22);
  const [keyFile, setKeyFile] = useState("");
  const [testing, setTesting] = useState(false);
  const [testResult, setTestResult] = useState("");

  const handleAdd = async () => {
    try { await invoke("add_device", { name: name || host, host, user, port, keyFile: keyFile || null }); onClose(); }
    catch (e) { console.error(e); }
  };

  const handleTest = async () => {
    setTesting(true); setTestResult("");
    try { const r = await invoke<string>("test_ssh_connection", { host, user, port, keyFile: keyFile || null }); setTestResult(r); }
    catch (e) { setTestResult(String(e)); }
    finally { setTesting(false); }
  };

  return (
    <div className="dialog-overlay" onClick={onClose}>
      <div className="dialog" onClick={(e) => e.stopPropagation()}>
        <h2>Přidat zařízení</h2>
        <div className="dialog-body">
          <label>Název<input type="text" placeholder="např. domácí server" value={name} onChange={(e) => setName(e.target.value)} /></label>
          <label>Hostitel (IP nebo hostname)<input type="text" placeholder="např. 100.x.x.x" value={host} onChange={(e) => setHost(e.target.value)} /></label>
          <div className="dialog-row">
            <label>Uživatel<input type="text" value={user} onChange={(e) => setUser(e.target.value)} /></label>
            <label>Port<input type="number" min={1} max={65535} value={port} onChange={(e) => setPort(Number(e.target.value))} /></label>
          </div>
          <label>SSH klíč (nepovinné)<input type="text" placeholder="~/.ssh/id_ed25519" value={keyFile} onChange={(e) => setKeyFile(e.target.value)} /></label>
          <button className="btn" disabled={!host || testing} onClick={handleTest}>{testing ? "Testuji..." : "Otestovat SSH spojení"}</button>
          {testResult && <p className={`test-result ${testResult.includes("ok") ? "ok" : "error"}`}>{testResult}</p>}
        </div>
        <div className="dialog-footer">
          <button className="btn" onClick={onClose}>Zrušit</button>
          <button className="btn btn-primary" onClick={handleAdd}>Přidat</button>
        </div>
      </div>
    </div>
  );
}
