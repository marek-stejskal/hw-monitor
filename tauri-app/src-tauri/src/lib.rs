use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::{Manager, State, WebviewUrl, WebviewWindowBuilder};

mod platform;

// ─── Data types ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Metric {
    pub name: String,
    pub command: String,
    pub interval: f64,
    pub unit: String,
    pub regex: Option<String>,
    pub scale: f64,
    pub decimals: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub name: String,
    pub kind: String,
    pub host: String,
    pub user: String,
    pub port: u16,
    pub key_file: Option<String>,
    pub metrics: Vec<Metric>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub devices: Vec<Device>,
    pub openrouter_refresh: f64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            devices: vec![Device {
                name: "Tento počítač".into(),
                kind: "local".into(),
                host: "localhost".into(),
                user: "".into(),
                port: 22,
                key_file: None,
                metrics: vec![
                    Metric { name: "Zátěž CPU".into(), command: "psutil:cpu_percent".into(), interval: 1.0, unit: "%".into(), regex: None, scale: 1.0, decimals: 0 },
                    Metric { name: "Teplota GPU".into(), command: "nvidia-smi --query-gpu=temperature.gpu --format=csv,noheader".into(), interval: 2.0, unit: "°C".into(), regex: None, scale: 1.0, decimals: 0 },
                    Metric { name: "RAM".into(), command: "free | awk '/^Mem:/ {printf \"%.1f\", $3/$2*100}'".into(), interval: 5.0, unit: "%".into(), regex: None, scale: 1.0, decimals: 1 },
                    Metric { name: "Disk /".into(), command: "df --output=pcent / | tail -n 1".into(), interval: 60.0, unit: "%".into(), regex: None, scale: 1.0, decimals: 0 },
                ],
            }],
            openrouter_refresh: 120.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricSnapshot {
    pub name: String,
    pub unit: String,
    pub text: String,
    pub error: String,
    pub interval: f64,
    pub history: Vec<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceSnapshot {
    pub name: String,
    pub host: String,
    pub status: String,
    pub metrics: Vec<MetricSnapshot>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenRouterInfo {
    pub ok: bool,
    pub error: String,
    #[serde(rename = "hasFree")]
    pub has_free: bool,
    #[serde(rename = "freeLimit")]
    pub free_limit: u32,
    #[serde(rename = "freeRemaining")]
    pub free_remaining: u32,
    #[serde(rename = "freeUsed")]
    pub free_used: u32,
    #[serde(rename = "creditUnlimited")]
    pub credit_unlimited: bool,
    #[serde(rename = "creditRemaining")]
    pub credit_remaining: f64,
    #[serde(rename = "creditLimit")]
    pub credit_limit: f64,
    #[serde(rename = "usageDaily")]
    pub usage_daily: f64,
    pub updated: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {
    #[serde(rename = "currentVersion")]
    pub current_version: String,
    #[serde(rename = "latestVersion")]
    pub latest_version: String,
    pub available: bool,
    pub checking: bool,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredDevice {
    pub hostname: String,
    pub ip: String,
    pub user: String,
    pub port: u16,
    pub via: String,
    pub kind: String,
}

// ─── App State ───────────────────────────────────────────────────────────────

pub struct AppState {
    pub config: Mutex<Config>,
    pub snapshot: Mutex<Vec<DeviceSnapshot>>,
}

// ─── Window Commands ─────────────────────────────────────────────────────────

#[tauri::command]
fn show_window(app: tauri::AppHandle, label: String) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(&label) {
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;

        // Pokud je to strip window, provedeme dockování
        if label == "strip" {
            dock_strip(&app);
        }
    }
    Ok(())
}

#[tauri::command]
fn hide_window(app: tauri::AppHandle, label: String) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(&label) {
        // Při skrývání strip window odebereme strut
        if label == "strip" {
            platform::DockHandle::new().undock();
        }
        window.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn toggle_window(app: tauri::AppHandle, label: String) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(&label) {
        if window.is_visible().map_err(|e| e.to_string())? {
            if label == "strip" {
                platform::DockHandle::new().undock();
            }
            window.hide().map_err(|e| e.to_string())?;
        } else {
            window.show().map_err(|e| e.to_string())?;
            window.set_focus().map_err(|e| e.to_string())?;
            if label == "strip" {
                dock_strip(&app);
            }
        }
    }
    Ok(())
}

#[tauri::command]
fn is_window_visible(app: tauri::AppHandle, label: String) -> Result<bool, String> {
    if let Some(window) = app.get_webview_window(&label) {
        window.is_visible().map_err(|e| e.to_string())
    } else {
        Ok(false)
    }
}

fn dock_strip(app: &tauri::AppHandle) {
    #[cfg(target_os = "linux")]
    {
        if let Some(strip) = app.get_webview_window("strip") {
            if let Ok(hwnd) = strip.hwnd() {
                // Posuneme okno na správnou pozici
                let screen = match strip.current_monitor() {
                    Ok(Some(m)) => m,
                    _ => return,
                };
                let size = screen.size();
                let width = 220;
                let x = (size.width as i32) - width;
                let _ = strip.set_position(tauri::PhysicalPosition::new(x, 0));
                let _ = strip.set_size(tauri::PhysicalSize::new(width as u32, size.height as u32));

                // Nastavíme X11 DOCK strut
                platform::x11_impl::set_strut(hwnd as u32);
            }
        }
    }
    #[cfg(target_os = "windows")]
    {
        platform::DockHandle::new().dock();
    }
}

// ─── Existing Commands ───────────────────────────────────────────────────────

#[tauri::command]
fn get_snapshot(state: State<AppState>) -> Result<Vec<DeviceSnapshot>, String> {
    state.snapshot.lock().map(|s| s.clone()).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_openrouter_info() -> OpenRouterInfo {
    OpenRouterInfo {
        ok: false, error: "API klíč není nastaven".into(), has_free: false,
        free_limit: 0, free_remaining: 0, free_used: 0,
        credit_unlimited: false, credit_remaining: 0.0, credit_limit: 0.0,
        usage_daily: 0.0, updated: "".into(),
    }
}

#[tauri::command]
fn set_openrouter_key(key: String) -> Result<(), String> {
    log::info!("OpenRouter key saved (length: {})", key.len());
    Ok(())
}

#[tauri::command]
fn add_device(name: String, host: String, user: String, port: u16, key_file: Option<String>, state: State<AppState>) -> Result<(), String> {
    let mut config = state.config.lock().map_err(|e| e.to_string())?;
    config.devices.push(Device {
        name: if name.trim().is_empty() { host.clone() } else { name },
        kind: "ssh".into(), host, user, port, key_file,
        metrics: vec![
            Metric { name: "Teplota CPU".into(), command: "cat /sys/class/thermal/thermal_zone0/temp".into(), interval: 2.0, unit: "°C".into(), regex: None, scale: 0.001, decimals: 1 },
            Metric { name: "Zátěž (1 min)".into(), command: "cat /proc/loadavg".into(), interval: 2.0, unit: "".into(), regex: None, scale: 1.0, decimals: 2 },
            Metric { name: "RAM".into(), command: "free | awk '/^Mem:/ {printf \"%.1f\", $3/$2*100}'".into(), interval: 5.0, unit: "%".into(), regex: None, scale: 1.0, decimals: 1 },
            Metric { name: "Disk /".into(), command: "df --output=pcent / | tail -n 1".into(), interval: 60.0, unit: "%".into(), regex: None, scale: 1.0, decimals: 0 },
        ],
    });
    Ok(())
}

#[tauri::command]
fn remove_device(index: usize, state: State<AppState>) -> Result<(), String> {
    state.config.lock().map_err(|e| e.to_string())?.devices.remove(index);
    Ok(())
}

#[tauri::command]
fn add_metric(device_name: String, name: String, command: String, interval: f64, unit: String, regex: Option<String>, scale: f64, decimals: u32, state: State<AppState>) -> Result<(), String> {
    if let Some(dev) = state.config.lock().map_err(|e| e.to_string())?.devices.iter_mut().find(|d| d.name == device_name) {
        dev.metrics.push(Metric { name, command, interval, unit, regex, scale, decimals });
    }
    Ok(())
}

#[tauri::command]
fn check_update() -> UpdateInfo {
    UpdateInfo { current_version: env!("CARGO_PKG_VERSION").to_string(), latest_version: "".into(), available: false, checking: false, error: "Není implementováno".into() }
}

#[tauri::command]
fn test_ssh_connection(host: String, user: String, port: u16, _key_file: Option<String>) -> Result<String, String> {
    Ok(format!("Test SSH na {}@{}:{} – není implementován", user, host, port))
}

#[tauri::command]
fn discover_devices() -> Vec<DiscoveredDevice> { vec![] }

#[tauri::command]
fn reload_config(state: State<AppState>) -> Result<(), String> {
    *state.config.lock().map_err(|e| e.to_string())? = Config::default();
    Ok(())
}

// ─── Run ────────────────────────────────────────────────────────────────────

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let config = Config::default();
    let snapshot = vec![DeviceSnapshot {
        name: "Tento počítač".into(),
        host: "localhost".into(),
        status: "ok".into(),
        metrics: vec![
            MetricSnapshot { name: "Zátěž CPU".into(), unit: "%".into(), text: "23.5".into(), error: "".into(), interval: 1.0, history: vec![20.0, 22.0, 25.0, 23.0, 24.0, 23.5] },
            MetricSnapshot { name: "Teplota GPU".into(), unit: "°C".into(), text: "45".into(), error: "".into(), interval: 2.0, history: vec![44.0, 45.0, 46.0, 45.0, 44.0, 45.0] },
            MetricSnapshot { name: "RAM".into(), unit: "%".into(), text: "62.4".into(), error: "".into(), interval: 5.0, history: vec![60.0, 61.0, 62.0, 62.4] },
            MetricSnapshot { name: "Disk /".into(), unit: "%".into(), text: "45".into(), error: "".into(), interval: 60.0, history: vec![45.0, 45.0, 44.0, 45.0] },
        ],
    }];

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .manage(AppState {
            config: Mutex::new(config),
            snapshot: Mutex::new(snapshot),
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            get_openrouter_info,
            set_openrouter_key,
            add_device,
            remove_device,
            add_metric,
            check_update,
            test_ssh_connection,
            discover_devices,
            reload_config,
            show_window,
            hide_window,
            toggle_window,
            is_window_visible,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}