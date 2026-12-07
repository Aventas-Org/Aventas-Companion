/**
 * Safe localStorage helpers for exporting user data, clearing the asset cache,
 * and resetting all local companion data.
 */

const ASSET_CACHE_KEY = 'aventas.valorant-assets.v3';
const LEGACY_ASSET_CACHE_KEY = 'aventas.valorant-assets.v2';
const ASSET_CACHE_KEYS = [LEGACY_ASSET_CACHE_KEY, ASSET_CACHE_KEY] as const;

const KNOWN_USER_KEYS = [
  'aventas.checkins',
  'aventas.theme',
  'aventas.theme.v1',
  'aventas.profile.v2',
  'aventas.prefs',
  'aventas.grind.mode',
  'aventas.grind.seen',
] as const;

function getStorage(): Storage | null {
  try {
    return typeof globalThis !== 'undefined' && globalThis.localStorage
      ? globalThis.localStorage
      : null;
  } catch {
    return null;
  }
}

function parseStoredValue(raw: string): unknown {
  try {
    return JSON.parse(raw);
  } catch {
    return raw;
  }
}

/**
 * Exports all Aventas Companion local user data (`aventas.checkins`,
 * `aventas.theme`, `aventas.prefs`, and any other `aventas.*` user keys,
 * excluding the CDN asset cache) as a formatted JSON string.
 */
export function exportLocalCompanionData(): string {
  const data: Record<string, unknown> = {};
  try {
    const storage = getStorage();
    if (storage) {
      const keys = new Set<string>(KNOWN_USER_KEYS);
      for (let i = 0; i < storage.length; i += 1) {
        const key = storage.key(i);
        if (
          key &&
          key.startsWith('aventas.') &&
          key !== ASSET_CACHE_KEY &&
          key !== LEGACY_ASSET_CACHE_KEY
        ) {
          keys.add(key);
        }
      }

      for (const key of Array.from(keys).sort()) {
        const raw = storage.getItem(key);
        if (raw !== null) {
          data[key] = parseStoredValue(raw);
        }
      }
    }
  } catch {
    // Ignore storage access errors and return a safe payload.
  }

  return JSON.stringify(
    {
      exportedAt: new Date().toISOString(),
      data,
    },
    null,
    2,
  );
}

/**
 * Removes the cached VALORANT asset index (`aventas.valorant-assets.v2` and `v3`).
 */
export function clearAssetCache(): void {
  try {
    const storage = getStorage();
    for (const key of ASSET_CACHE_KEYS) {
      storage?.removeItem(key);
    }
  } catch {
    // Ignore storage access errors.
  }
}

/**
 * Removes all Aventas Companion local data (`aventas.*` keys, including the
 * asset cache) from `localStorage`.
 */
export function resetAllLocalData(): void {
  try {
    const storage = getStorage();
    if (!storage) return;

    const keysToRemove = new Set<string>([...KNOWN_USER_KEYS, ...ASSET_CACHE_KEYS]);
    for (let i = 0; i < storage.length; i += 1) {
      const key = storage.key(i);
      if (key && key.startsWith('aventas.')) {
        keysToRemove.add(key);
      }
    }

    for (const key of keysToRemove) {
      storage.removeItem(key);
    }
  } catch {
    // Ignore storage access errors.
  }
}
