import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { OpenRouterInfo } from "../types";

export default function OpenRouterPanel() {
  const [info, setInfo] = useState<OpenRouterInfo | null>(null);
  const [key, setKey] = useState("");

  useEffect(() => { loadInfo(); }, []);

  const loadInfo = async () => {
    try { setInfo(await invoke<OpenRouterInfo>("get_openrouter_info")); }
    catch { /* not ready */ }
  };

  const saveKey = async () => {
    if (!key.trim()) return;
    try { await invoke("set_openrouter_key", { key: key.trim() }); setKey(""); loadInfo(); }
    catch (e) { console.error(e); }
  };

  if (!info) return null;

  return (
    <div className="panel openrouter-panel">
      <div className="panel-header">
        <h3>OpenRouter</h3>
        {info.ok && <span className="panel-updated">obnoveno {info.updated}</span>}
      </div>
      {!info.ok && <p className="error-text">{info.error || "API klíč není nastaven"}</p>}
      {info.ok && info.hasFree && (
        <div className="panel-row"><span>Free modely dnes</span><span>{info.freeUsed} / {info.freeLimit} (zbývá {info.freeRemaining})</span></div>
      )}
      {info.ok && (
        <>
          <div className="panel-row">
            <span>Kredit klíče</span>
            <span>{info.creditUnlimited ? "bez limitu" : `zbývá $${info.creditRemaining.toFixed(2)} z $${info.creditLimit.toFixed(2)}`}</span>
          </div>
          <div className="panel-row"><span>Dnes utraceno</span><span>${info.usageDaily.toFixed(3)}</span></div>
        </>
      )}
      <div className="key-input-row">
        <input type="password" placeholder="sk-or-v1-…" value={key} onChange={(e) => setKey(e.target.value)} />
        <button className="btn btn-sm" onClick={saveKey}>Uložit klíč</button>
      </div>
    </div>
  );
}
