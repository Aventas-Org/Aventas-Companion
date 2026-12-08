import { useCallback, useEffect, useState } from 'react';

export const OVERLAY_PREFS_STORAGE_KEY = 'aventas.overlay.v1';
const OVERLAY_PREFS_EVENT = 'aventas:overlay-prefs-updated';

export type OverlayLayout = 'compact' | 'expanded';
export type OverlayCorner = 'top-left' | 'top-right' | 'bottom-left' | 'bottom-right';

export interface OverlayPrefs {
  showKD: boolean;
  showACS: boolean;
  showHS: boolean;
  showRR: boolean;
  showSessionWL: boolean;
  layout: OverlayLayout;
  corner: OverlayCorner;
  opacity: number;
}

export const DEFAULT_OVERLAY_PREFS: OverlayPrefs = {
  showKD: true,
  showACS: true,
  showHS: true,
  showRR: true,
  showSessionWL: true,
  layout: 'expanded',
  corner: 'bottom-left',
  opacity: 90,
};

const VALID_LAYOUTS: readonly OverlayLayout[] = ['compact', 'expanded'];
const VALID_CORNERS: readonly OverlayCorner[] = [
  'top-left',
  'top-right',
  'bottom-left',
  'bottom-right',
];

export function clampOverlayOpacity(value: unknown): number {
  if (typeof value !== 'number' || !Number.isFinite(value)) {
    return DEFAULT_OVERLAY_PREFS.opacity;
  }
  return Math.min(100, Math.max(40, Math.round(value)));
}

export function sanitizeOverlayPrefs(raw: unknown): OverlayPrefs {
  if (!raw || typeof raw !== 'object') {
    return { ...DEFAULT_OVERLAY_PREFS };
  }
  const record = raw as Record<string, unknown>;
  return {
    showKD: typeof record.showKD === 'boolean' ? record.showKD : DEFAULT_OVERLAY_PREFS.showKD,
    showACS: typeof record.showACS === 'boolean' ? record.showACS : DEFAULT_OVERLAY_PREFS.showACS,
    showHS: typeof record.showHS === 'boolean' ? record.showHS : DEFAULT_OVERLAY_PREFS.showHS,
    showRR: typeof record.showRR === 'boolean' ? record.showRR : DEFAULT_OVERLAY_PREFS.showRR,
    showSessionWL:
      typeof record.showSessionWL === 'boolean'
        ? record.showSessionWL
        : DEFAULT_OVERLAY_PREFS.showSessionWL,
    layout: VALID_LAYOUTS.includes(record.layout as OverlayLayout)
      ? (record.layout as OverlayLayout)
      : DEFAULT_OVERLAY_PREFS.layout,
    corner: VALID_CORNERS.includes(record.corner as OverlayCorner)
      ? (record.corner as OverlayCorner)
      : DEFAULT_OVERLAY_PREFS.corner,
    opacity: clampOverlayOpacity(record.opacity),
  };
}

export function loadOverlayPrefs(): OverlayPrefs {
  try {
    if (typeof localStorage === 'undefined') {
      return { ...DEFAULT_OVERLAY_PREFS };
    }
    const raw = localStorage.getItem(OVERLAY_PREFS_STORAGE_KEY);
    if (!raw) return { ...DEFAULT_OVERLAY_PREFS };
    return sanitizeOverlayPrefs(JSON.parse(raw));
  } catch {
    return { ...DEFAULT_OVERLAY_PREFS };
  }
}

export function saveOverlayPrefs(prefs: OverlayPrefs): void {
  try {
    if (typeof localStorage === 'undefined') return;
    localStorage.setItem(OVERLAY_PREFS_STORAGE_KEY, JSON.stringify(prefs));
  } catch {
    /* storage unavailable */
  }
}

function broadcastPrefsUpdate() {
  try {
    if (typeof window !== 'undefined') {
      window.dispatchEvent(new Event(OVERLAY_PREFS_EVENT));
    }
  } catch {
    /* ignore */
  }
}

export interface OverlayPrefsStore {
  prefs: OverlayPrefs;
  updatePrefs: (patch: Partial<OverlayPrefs>) => void;
  resetPrefs: () => void;
}

export function useOverlayPrefs(): OverlayPrefsStore {
  const [prefs, setPrefs] = useState<OverlayPrefs>(() => loadOverlayPrefs());

  useEffect(() => {
    const syncFromStorage = () => {
      setPrefs(loadOverlayPrefs());
    };
    const onStorage = (event: StorageEvent) => {
      if (event.key === null || event.key === OVERLAY_PREFS_STORAGE_KEY) {
        syncFromStorage();
      }
    };
    window.addEventListener(OVERLAY_PREFS_EVENT, syncFromStorage);
    window.addEventListener('storage', onStorage);
    return () => {
      window.removeEventListener(OVERLAY_PREFS_EVENT, syncFromStorage);
      window.removeEventListener('storage', onStorage);
    };
  }, []);

  const updatePrefs = useCallback((patch: Partial<OverlayPrefs>) => {
    setPrefs((prev) => {
      const next = sanitizeOverlayPrefs({ ...prev, ...patch });
      saveOverlayPrefs(next);
      broadcastPrefsUpdate();
      return next;
    });
  }, []);

  const resetPrefs = useCallback(() => {
    const next = { ...DEFAULT_OVERLAY_PREFS };
    saveOverlayPrefs(next);
    setPrefs(next);
    broadcastPrefsUpdate();
  }, []);

  return { prefs, updatePrefs, resetPrefs };
}
