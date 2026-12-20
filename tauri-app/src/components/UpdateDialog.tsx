import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { UpdateInfo } from "../types";

interface Props { onClose: () => void }

export default function UpdateDialog({ onClose }: Props) {
  const [info, setInfo] = useState<UpdateInfo | null>(null);
  const [updating, setUpdating] = useState(false);

  useEffect(() => { check(); }, []);

  const check = async () => {
    try { setInfo(await invoke<UpdateInfo>("check_update")); }
    catch { setInfo({ currentVersion: "0.1.0", latestVersion: "", available: false, checking: false, error: "Nelze zjistit" }); }
  };

  const doUpdate = async () => {
    setUpdating(true);
    try { await invoke("perform_update"); setInfo((p) => p ? { ...p, available: false } : p); }
    catch (e) { console.error(e); }
    finally { setUpdating(false); }
  };

  return (
    <div className="dialog-overlay" onClick={onClose}>
      <div className="dialog" onClick={(e) => e.stopPropagation()}>
        <h2>Aktualizace</h2>
        <div className="dialog-body">
          <div className="info-row"><span>Nainstalovaná:</span><strong>{info?.currentVersion || "—"}</strong></div>
          <div className="info-row"><span>Nejnovější:</span><strong>{info?.latestVersion || "—"}</strong></div>
          {info?.available && <p className="update-available">Nová verze je k dispozici!</p>}
          {info?.checking && <p>Kontroluji...</p>}
          {info?.error && <p className="error-text">{info.error}</p>}
          <button className="btn" onClick={check}>Zkontrolovat aktualizace</button>
          <button className="btn btn-primary" disabled={!info?.available || updating} onClick={doUpdate}>
            {updating ? "Stahuji..." : "Stáhnout a nainstalovat"}
          </button>
        </div>
        <div className="dialog-footer"><button className="btn" onClick={onClose}>Zavřít</button></div>
      </div>
    </div>
  );
}
