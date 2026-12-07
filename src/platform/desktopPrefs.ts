import { invoke } from '@tauri-apps/api/core';
import { disable, enable, isEnabled } from '@tauri-apps/plugin-autostart';

const PREFS_KEY = 'aventas.prefs';

/** Reads one boolean from the Settings page's saved preferences. */
export function storedPref(key: string, fallback: boolean): boolean {
  try {
    const value = (JSON.parse(localStorage.getItem(PREFS_KEY) ?? '{}') as Record<string, unknown>)[
      key
    ];
    return typeof value === 'boolean' ? value : fallback;
  } catch {
    return fallback;
  }
}

/** Closing the main window hides it to the tray unless this is turned off. */
export async function applyCloseToTray(enabled: boolean): Promise<void> {
  try {
    await invoke('set_close_to_tray', { enabled });
  } catch {
    /* browser preview */
  }
}

/** Windows' own startup entry is the source of truth, not local storage. */
export async function readLaunchOnStartup(): Promise<boolean | null> {
  try {
    return await isEnabled();
  } catch {
    return null;
  }
}

export async function applyLaunchOnStartup(enabled: boolean): Promise<boolean | null> {
  try {
    if (enabled) await enable();
    else await disable();
    return await isEnabled();
  } catch {
    return null;
  }
}

/** Saves one preference where the Settings page will find it. */
export function setStoredPref(key: string, value: boolean): void {
  try {
    const prefs = JSON.parse(localStorage.getItem(PREFS_KEY) ?? '{}') as Record<string, unknown>;
    localStorage.setItem(PREFS_KEY, JSON.stringify({ ...prefs, [key]: value }));
  } catch {
    /* storage unavailable */
  }
}
