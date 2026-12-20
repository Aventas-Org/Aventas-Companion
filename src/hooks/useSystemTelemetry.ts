import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { summarizeConnection } from '../services/connectionDiagnostics.mjs';

const DEFAULT_SYSTEM_INTERVAL_MS = 5000;
const DEFAULT_PROBE_INTERVAL_MS = 10_000;
const MAX_HISTORY = 24;

export interface SystemMetricsSnapshot {
  cpuPercent: number | null;
  memoryPercent: number;
  totalMemoryBytes: number;
  usedMemoryBytes: number;
}

export interface SystemTelemetrySample {
  timestamp: number;
  cpuPercent: number | null;
  memoryPercent: number;
}

export interface ConnectionProbeSample {
  timestamp: number;
  rttMs: number | null;
}

export interface UseSystemTelemetryOptions {
  /** Enable periodic `probe_aventas_connection` polling (default: false). */
  probeConnection?: boolean;
  /** System metrics polling interval in ms (default: 5000). */
  systemIntervalMs?: number;
  /** Connection probe polling interval in ms when `probeConnection` is true (default: 10000). */
  probeIntervalMs?: number;
}

export type TelemetryAvailability = 'browser' | 'loading' | 'ready' | 'unavailable';

export interface SystemTelemetryState {
  /** Whether the Tauri desktop runtime is available. */
  isTauri: boolean;
  /** Overall system telemetry availability state. */
  status: TelemetryAvailability;
  /** Latest CPU usage percentage (0-100), or null on first sample / unavailable. */
  cpuPercent: number | null;
  /** Latest RAM usage percentage (0-100), or null when unavailable. */
  memoryPercent: number | null;
  /** Total physical memory in bytes, or null when unavailable. */
  totalMemoryBytes: number | null;
  /** Used physical memory in bytes, or null when unavailable. */
  usedMemoryBytes: number | null;
  /** Timestamp (ms) of last successful system metrics read. */
  lastSystemUpdate: number | null;
  /** Rolling history of system metrics samples (up to 24 points) for sparklines. */
  systemHistory: SystemTelemetrySample[];
  /** Latest Aventas HTTPS RTT in ms, or null if not probed / last failed. */
  rttMs: number | null;
  /** Median Aventas RTT in ms across recent probe history. */
  medianRttMs: number | null;
  /** Average consecutive variation (jitter) in ms across recent probe history. */
  jitterMs: number | null;
  /** Failure rate (0-1) across recent probe history, or null if no probes yet. */
  failureRate: number | null;
  /** Total probe attempts in rolling history. */
  probeAttempts: number;
  /** Rolling history of connection probe samples (up to 24 points) for sparklines. */
  latencyHistory: ConnectionProbeSample[];
  /** Whether a connection probe is currently in flight. */
  probing: boolean;
  /** Trigger a single on-demand `probe_aventas_connection` call. */
  probeNow: () => Promise<number | null>;
  /** Record an externally collected probe sample (e.g. from burst diagnostics). */
  recordProbeSample: (rttMs: number | null) => void;
  /** Clear recorded probe history. */
  clearProbeHistory: () => void;
}

interface InternalStore {
  status: TelemetryAvailability;
  cpuPercent: number | null;
  memoryPercent: number | null;
  totalMemoryBytes: number | null;
  usedMemoryBytes: number | null;
  lastSystemUpdate: number | null;
  systemHistory: SystemTelemetrySample[];
  rttMs: number | null;
  medianRttMs: number | null;
  jitterMs: number | null;
  failureRate: number | null;
  probeAttempts: number;
  latencyHistory: ConnectionProbeSample[];
  probing: boolean;
}

interface Subscriber {
  notify: () => void;
  probeConnection: boolean;
  systemIntervalMs: number;
  probeIntervalMs: number;
}

function hasTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

function isPageHidden(): boolean {
  return typeof document !== 'undefined' && document.hidden;
}

function createInitialStore(): InternalStore {
  return {
    status: hasTauriRuntime() ? 'loading' : 'browser',
    cpuPercent: null,
    memoryPercent: null,
    totalMemoryBytes: null,
    usedMemoryBytes: null,
    lastSystemUpdate: null,
    systemHistory: [],
    rttMs: null,
    medianRttMs: null,
    jitterMs: null,
    failureRate: null,
    probeAttempts: 0,
    latencyHistory: [],
    probing: false,
  };
}

let store: InternalStore = createInitialStore();
const subscribers = new Set<Subscriber>();
let systemTimer: number | null = null;
let probeTimer: number | null = null;
let systemInFlight = false;
let probeInFlight = false;
let visibilityAttached = false;

function emit() {
  for (const sub of subscribers) {
    sub.notify();
  }
}

function updateProbeSummaries(history: ConnectionProbeSample[]) {
  const summary = summarizeConnection(history.map((item) => item.rttMs));
  const latest = history.length > 0 ? history[history.length - 1].rttMs : null;
  store = {
    ...store,
    latencyHistory: history,
    rttMs: latest,
    medianRttMs: summary.medianMs,
    jitterMs: summary.variationMs,
    failureRate: summary.attempts > 0 ? summary.failures / summary.attempts : null,
    probeAttempts: summary.attempts,
  };
}

export function recordProbeSample(rttMs: number | null): void {
  const normalized =
    typeof rttMs === 'number' && Number.isFinite(rttMs) && rttMs >= 0 ? rttMs : null;
  const next = [...store.latencyHistory, { timestamp: Date.now(), rttMs: normalized }].slice(
    -MAX_HISTORY,
  );
  updateProbeSummaries(next);
  emit();
}

export function clearProbeHistory(): void {
  updateProbeSummaries([]);
  emit();
}

async function sampleSystemMetrics(): Promise<void> {
  if (!hasTauriRuntime() || systemInFlight || isPageHidden()) return;
  systemInFlight = true;
  try {
    const response = await invoke<SystemMetricsSnapshot>('read_system_metrics');
    const cpu =
      typeof response.cpuPercent === 'number' && Number.isFinite(response.cpuPercent)
        ? Math.max(0, Math.min(100, response.cpuPercent))
        : null;
    const memory =
      typeof response.memoryPercent === 'number' && Number.isFinite(response.memoryPercent)
        ? Math.max(0, Math.min(100, response.memoryPercent))
        : 0;
    const now = Date.now();
    store = {
      ...store,
      status: 'ready',
      cpuPercent: cpu,
      memoryPercent: memory,
      totalMemoryBytes:
        typeof response.totalMemoryBytes === 'number' ? response.totalMemoryBytes : null,
      usedMemoryBytes:
        typeof response.usedMemoryBytes === 'number' ? response.usedMemoryBytes : null,
      lastSystemUpdate: now,
      systemHistory: [
        ...store.systemHistory,
        { timestamp: now, cpuPercent: cpu, memoryPercent: memory },
      ].slice(-MAX_HISTORY),
    };
  } catch {
    store = {
      ...store,
      status: 'unavailable',
      cpuPercent: null,
      memoryPercent: null,
      totalMemoryBytes: null,
      usedMemoryBytes: null,
    };
  } finally {
    systemInFlight = false;
    emit();
  }
}

export async function probeAventasNow(): Promise<number | null> {
  if (!hasTauriRuntime() || probeInFlight) return null;
  probeInFlight = true;
  store = { ...store, probing: true };
  emit();

  let result: number | null = null;
  try {
    const value = await invoke<number>('probe_aventas_connection');
    if (typeof value === 'number' && Number.isFinite(value) && value >= 0) {
      result = value;
    }
  } catch {
    result = null;
  } finally {
    probeInFlight = false;
    store = { ...store, probing: false };
    recordProbeSample(result);
  }
  return result;
}

function clearTimers() {
  if (systemTimer !== null) {
    window.clearInterval(systemTimer);
    systemTimer = null;
  }
  if (probeTimer !== null) {
    window.clearInterval(probeTimer);
    probeTimer = null;
  }
}

function syncScheduler() {
  clearTimers();

  if (!hasTauriRuntime() || subscribers.size === 0 || isPageHidden()) {
    return;
  }

  let minSystemInterval = DEFAULT_SYSTEM_INTERVAL_MS;
  let anyProbe = false;
  let minProbeInterval = DEFAULT_PROBE_INTERVAL_MS;

  for (const sub of subscribers) {
    if (sub.systemIntervalMs < minSystemInterval) {
      minSystemInterval = sub.systemIntervalMs;
    }
    if (sub.probeConnection) {
      anyProbe = true;
      if (sub.probeIntervalMs < minProbeInterval) {
        minProbeInterval = sub.probeIntervalMs;
      }
    }
  }

  systemTimer = window.setInterval(() => {
    void sampleSystemMetrics();
  }, minSystemInterval);

  if (anyProbe) {
    probeTimer = window.setInterval(() => {
      if (!isPageHidden()) {
        void probeAventasNow();
      }
    }, minProbeInterval);
  }
}

function onVisibilityChange() {
  if (isPageHidden()) {
    clearTimers();
  } else {
    void sampleSystemMetrics();
    for (const sub of subscribers) {
      if (sub.probeConnection) {
        void probeAventasNow();
        break;
      }
    }
    syncScheduler();
  }
}

function attachVisibilityListener() {
  if (visibilityAttached || typeof document === 'undefined') return;
  document.addEventListener('visibilitychange', onVisibilityChange);
  visibilityAttached = true;
}

function detachVisibilityListenerIfIdle() {
  if (!visibilityAttached || subscribers.size > 0 || typeof document === 'undefined') return;
  document.removeEventListener('visibilitychange', onVisibilityChange);
  visibilityAttached = false;
}

/**
 * Shared hook polling `read_system_metrics` (when `'__TAURI_INTERNALS__' in window`,
 * pausing when `document.hidden`) and optional periodic `probe_aventas_connection`.
 * Returns a clean browser-safe / unavailable state outside the Tauri desktop runtime.
 */
export function useSystemTelemetry(options: UseSystemTelemetryOptions = {}): SystemTelemetryState {
  const probeConnection = options.probeConnection ?? false;
  const systemIntervalMs = Math.max(1000, options.systemIntervalMs ?? DEFAULT_SYSTEM_INTERVAL_MS);
  const probeIntervalMs = Math.max(2000, options.probeIntervalMs ?? DEFAULT_PROBE_INTERVAL_MS);

  const [, setTick] = useState(0);

  useEffect(() => {
    const tauri = hasTauriRuntime();
    if (!tauri && store.status !== 'browser') {
      store = { ...store, status: 'browser' };
    } else if (tauri && store.status === 'browser') {
      store = { ...store, status: 'loading' };
    }

    const subscriber: Subscriber = {
      notify: () => setTick((t) => t + 1),
      probeConnection,
      systemIntervalMs,
      probeIntervalMs,
    };

    const isFirstSubscriber = subscribers.size === 0;
    subscribers.add(subscriber);
    attachVisibilityListener();

    if (tauri && !isPageHidden()) {
      if (isFirstSubscriber || store.lastSystemUpdate === null) {
        void sampleSystemMetrics();
      }
      if (probeConnection && store.probeAttempts === 0) {
        void probeAventasNow();
      }
    }

    syncScheduler();

    return () => {
      subscribers.delete(subscriber);
      syncScheduler();
      detachVisibilityListenerIfIdle();
    };
  }, [probeConnection, systemIntervalMs, probeIntervalMs]);

  return {
    isTauri: hasTauriRuntime(),
    status: store.status,
    cpuPercent: store.cpuPercent,
    memoryPercent: store.memoryPercent,
    totalMemoryBytes: store.totalMemoryBytes,
    usedMemoryBytes: store.usedMemoryBytes,
    lastSystemUpdate: store.lastSystemUpdate,
    systemHistory: store.systemHistory,
    rttMs: store.rttMs,
    medianRttMs: store.medianRttMs,
    jitterMs: store.jitterMs,
    failureRate: store.failureRate,
    probeAttempts: store.probeAttempts,
    latencyHistory: store.latencyHistory,
    probing: store.probing,
    probeNow: probeAventasNow,
    recordProbeSample,
    clearProbeHistory,
  };
}
