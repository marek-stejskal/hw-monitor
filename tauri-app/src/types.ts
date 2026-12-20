export interface MetricSnapshot {
  name: string;
  unit: string;
  text: string;
  error: string;
  interval: number;
  history: number[];
}

export interface DeviceSnapshot {
  name: string;
  host: string;
  status: "ok" | "error" | "wait";
  metrics: MetricSnapshot[];
}

export interface OpenRouterInfo {
  ok: boolean;
  error: string;
  hasFree: boolean;
  freeLimit: number;
  freeRemaining: number;
  freeUsed: number;
  creditUnlimited: boolean;
  creditRemaining: number;
  creditLimit: number;
  usageDaily: number;
  updated: string;
}

export interface UpdateInfo {
  currentVersion: string;
  latestVersion: string;
  available: boolean;
  checking: boolean;
  error: string;
}