import { useState } from "react";
import DeviceList from "./components/DeviceList";
import MetricTile from "./components/MetricTile";
import AddDeviceDialog from "./components/AddDeviceDialog";
import AddMetricDialog from "./components/AddMetricDialog";
import UpdateDialog from "./components/UpdateDialog";
import OpenRouterPanel from "./components/OpenRouterPanel";
import { useSnapshot } from "./hooks/useSnapshot";
import { invoke } from "@tauri-apps/api/core";
import "./index.css";

function App() {
  const { snapshot, currentDevice, setCurrentDevice } = useSnapshot();
  const snap = snapshot;
  const dev = snap.length > currentDevice ? snap[currentDevice] : null;

  const [addDeviceOpen, setAddDeviceOpen] = useState(false);
  const [addMetricOpen, setAddMetricOpen] = useState(false);
  const [updateOpen, setUpdateOpen] = useState(false);
  const [stripVisible, setStripVisible] = useState(false);
  const [widgetVisible, setWidgetVisible] = useState(false);

  const handleDiscover = async () => {
    try { await invoke("discover_devices"); }
    catch (e) { console.error("Discovery failed:", e); }
  };

  const handleReload = async () => {
    try { await invoke("reload_config"); }
    catch (e) { console.error("Reload failed:", e); }
  };

  const toggleStrip = async () => {
    await invoke("toggle_window", { label: "strip" });
    setStripVisible(!stripVisible);
  };

  const toggleWidget = async () => {
    await invoke("toggle_window", { label: "widget" });
    setWidgetVisible(!widgetVisible);
  };

  return (
    <div className="app-layout">
      {/* Header with window toggles */}
      <header className="app-header">
        <span className="app-title">Hardware Monitor</span>
        <div className="header-actions">
          <button
            className={`btn btn-sm ${stripVisible ? "active" : ""}`}
            onClick={toggleStrip}
          >
            Úzký pruh
          </button>
          <button
            className={`btn btn-sm ${widgetVisible ? "active" : ""}`}
            onClick={toggleWidget}
          >
            Widget
          </button>
        </div>
      </header>

      <div className="app-body">
        <aside className="sidebar">
          <DeviceList devices={snap} currentIndex={currentDevice} onSelect={setCurrentDevice} />
          <div className="sidebar-actions">
            <button className="btn" onClick={() => setAddDeviceOpen(true)}>➕ Přidat zařízení</button>
            <button className="btn" onClick={handleDiscover}>🔍 Detekovat zařízení</button>
            <button className="btn" disabled={!dev} onClick={() => setAddMetricOpen(true)}>📊 Přidat metriku</button>
          </div>
        </aside>
        <main className="main-content">
          {dev ? (
            <>
              <div className="device-header">
                <h1>{dev.name}</h1>
                <span className={`status-badge ${dev.status}`}>
                  {dev.status === "ok" ? "Online" : dev.status === "error" ? "Chyba" : "Čekám"}
                </span>
              </div>
              <div className="metrics-grid">
                {dev.metrics.map((m, i) => (<MetricTile key={i} metric={m} />))}
              </div>
              <OpenRouterPanel />
            </>
          ) : (
            <div className="empty-state">
              <p>Žádné zařízení v konfiguraci</p>
              <button className="btn" onClick={() => setAddDeviceOpen(true)}>➕ Přidat zařízení</button>
            </div>
          )}
        </main>
      </div>

      {addDeviceOpen && <AddDeviceDialog onClose={() => setAddDeviceOpen(false)} />}
      {addMetricOpen && dev && <AddMetricDialog deviceName={dev.name} onClose={() => setAddMetricOpen(false)} />}
      {updateOpen && <UpdateDialog onClose={() => setUpdateOpen(false)} />}

      <footer className="app-footer">
        <button className="btn btn-sm">Otevřít konfiguraci</button>
        <button className="btn btn-sm" onClick={handleReload}>Načíst znovu</button>
        <button className="btn btn-sm" onClick={() => setUpdateOpen(true)}>🔄 Aktualizace</button>
      </footer>
    </div>
  );
}

export default App;