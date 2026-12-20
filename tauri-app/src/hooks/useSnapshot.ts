import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { DeviceSnapshot } from "../types";

export function useSnapshot() {
  const [snapshot, setSnapshot] = useState<DeviceSnapshot[]>([]);
  const [currentDevice, setCurrentDevice] = useState(0);

  useEffect(() => {
    loadSnapshot();
    const interval = setInterval(loadSnapshot, 2000);
    return () => clearInterval(interval);
  }, []);

  const loadSnapshot = async () => {
    try {
      const snap = await invoke<DeviceSnapshot[]>("get_snapshot");
      setSnapshot(snap);
    } catch (e) {
      console.error("Failed to load snapshot:", e);
    }
  };

  return { snapshot, currentDevice, setCurrentDevice };
}
