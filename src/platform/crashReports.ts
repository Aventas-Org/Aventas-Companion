import { invoke } from '@tauri-apps/api/core';

export interface CrashReport {
  name: string;
  saved_at: number;
  text: string;
}

let lastMessage = '';

/** Saves a UI error as a local report. Repeats of the same error are skipped. */
export function reportUiError(error: unknown, extra?: string): void {
  const err = error instanceof Error ? error : new Error(String(error));
  const message = `${err.name}: ${err.message}`;
  if (message === lastMessage) return;
  lastMessage = message;
  const stack = [err.stack, extra].filter(Boolean).join('\n\n');
  invoke('record_ui_error', { message, stack }).catch(() => {
    /* browser preview */
  });
}

/** Catches errors that never reach a React error boundary. */
export function watchUnhandledErrors(): void {
  window.addEventListener('error', (event) => reportUiError(event.error ?? event.message));
  window.addEventListener('unhandledrejection', (event) => reportUiError(event.reason));
}

export async function listCrashReports(): Promise<CrashReport[]> {
  try {
    return await invoke<CrashReport[]>('crash_reports');
  } catch {
    return [];
  }
}

export async function clearCrashReports(): Promise<void> {
  try {
    await invoke('clear_crash_reports');
  } catch {
    /* browser preview */
  }
}
