import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import StripApp from "./StripApp";
import WidgetApp from "./WidgetApp";
import "./index.css";

// Determine which window we are in by checking the window label
// Tauri injects the label via __TAURI__ or we can use URL params
let WindowComponent = App;

// @ts-ignore - Tauri injects this in v2
const tauriWindow = (window as any).__TAURI__?.window;
if (tauriWindow) {
  const label = tauriWindow.getCurrent().label;
  if (label === "strip") {
    WindowComponent = StripApp;
  } else if (label === "widget") {
    WindowComponent = WidgetApp;
  }
} else {
  // Fallback: check URL hash for dev/testing
  const hash = window.location.hash;
  if (hash === "#strip") WindowComponent = StripApp;
  else if (hash === "#widget") WindowComponent = WidgetApp;
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <WindowComponent />
  </React.StrictMode>,
);