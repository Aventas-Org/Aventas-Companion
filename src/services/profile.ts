import { useSyncExternalStore } from 'react';

export type ProfileRole = 'Duelist' | 'Controller' | 'Initiator' | 'Sentinel';

export interface PlayerProfile {
  displayName: string;
  riotIdName: string;
  riotIdTagline: string;
  region: string;
  bio: string;
  role: ProfileRole;
  favoriteAgent: string;
  favoriteMap: string;
  showcaseRank: string;
  targetRank: string;
  cardAccent: string;
  showRankOnCard: boolean;
  showBioOnCard: boolean;
}

const STORAGE_KEY = 'aventas.profile.v2';
const LEGACY_SESSION_KEY = 'aventas.profile.v1';
const HEX_COLOR_RE = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i;
const VALID_ROLES: readonly ProfileRole[] = ['Duelist', 'Controller', 'Initiator', 'Sentinel'];

export const DEFAULT_PROFILE: PlayerProfile = {
  displayName: '',
  riotIdName: '',
  riotIdTagline: '',
  region: '',
  bio: '',
  role: 'Duelist',
  favoriteAgent: 'Jett',
  favoriteMap: 'Ascent',
  showcaseRank: 'Diamond 2',
  targetRank: 'Immortal 1',
  cardAccent: '#38BDF8',
  showRankOnCard: true,
  showBioOnCard: true,
};

function isValidRole(value: unknown): value is ProfileRole {
  return typeof value === 'string' && (VALID_ROLES as readonly string[]).includes(value);
}

export function isValidHexColor(value: unknown): value is string {
  return typeof value === 'string' && HEX_COLOR_RE.test(value.trim());
}

function sanitizeProfile(raw: unknown, fallback: PlayerProfile = DEFAULT_PROFILE): PlayerProfile {
  if (!raw || typeof raw !== 'object') return { ...fallback };
  const input = raw as Partial<Record<keyof PlayerProfile, unknown>>;

  const strOr = (val: unknown, fb: string) => (typeof val === 'string' ? val : fb);
  const nonEmptyOr = (val: unknown, fb: string) =>
    typeof val === 'string' && val.trim() ? val.trim() : fb;

  return {
    displayName: strOr(input.displayName, fallback.displayName),
    riotIdName: strOr(input.riotIdName, fallback.riotIdName),
    riotIdTagline: strOr(input.riotIdTagline, fallback.riotIdTagline),
    region: strOr(input.region, fallback.region),
    bio: strOr(input.bio, fallback.bio),
    role: isValidRole(input.role) ? input.role : fallback.role,
    favoriteAgent: nonEmptyOr(input.favoriteAgent, fallback.favoriteAgent),
    favoriteMap: nonEmptyOr(input.favoriteMap, fallback.favoriteMap),
    showcaseRank: nonEmptyOr(input.showcaseRank, fallback.showcaseRank),
    targetRank: nonEmptyOr(input.targetRank, fallback.targetRank),
    cardAccent: isValidHexColor(input.cardAccent) ? input.cardAccent.trim() : fallback.cardAccent,
    showRankOnCard:
      typeof input.showRankOnCard === 'boolean' ? input.showRankOnCard : fallback.showRankOnCard,
    showBioOnCard:
      typeof input.showBioOnCard === 'boolean' ? input.showBioOnCard : fallback.showBioOnCard,
  };
}

function writeStorage(profile: PlayerProfile): void {
  if (typeof window === 'undefined') return;
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(profile));
  } catch {
    // Storage may be disabled in restricted contexts.
  }
}

function readStorage(): PlayerProfile {
  if (typeof window === 'undefined') return { ...DEFAULT_PROFILE };
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (raw) {
      return sanitizeProfile(JSON.parse(raw));
    }

    const legacyRaw = window.sessionStorage.getItem(LEGACY_SESSION_KEY);
    if (legacyRaw) {
      const legacy = JSON.parse(legacyRaw) as Partial<{
        riotIdName: unknown;
        riotIdTagline: unknown;
        region: unknown;
      }>;
      const migrated = sanitizeProfile({
        riotIdName: typeof legacy.riotIdName === 'string' ? legacy.riotIdName : '',
        riotIdTagline: typeof legacy.riotIdTagline === 'string' ? legacy.riotIdTagline : '',
        region: typeof legacy.region === 'string' ? legacy.region : '',
      });
      writeStorage(migrated);
      try {
        window.sessionStorage.removeItem(LEGACY_SESSION_KEY);
      } catch {
        // Ignore sessionStorage removal errors.
      }
      return migrated;
    }
  } catch {
    // Corrupt or unavailable storage must never crash the app.
  }
  return { ...DEFAULT_PROFILE };
}

let currentProfile: PlayerProfile = readStorage();
const listeners = new Set<() => void>();

function emit(): void {
  listeners.forEach((listener) => listener());
}

if (typeof window !== 'undefined') {
  const syncFromStorage = (event?: StorageEvent) => {
    if (event && event.key !== null && event.key !== STORAGE_KEY) return;
    const next = readStorage();
    if (JSON.stringify(next) === JSON.stringify(currentProfile)) return;
    currentProfile = next;
    emit();
  };
  window.addEventListener('storage', syncFromStorage);
}

/** Stable snapshot for `useSyncExternalStore`. */
export function getProfile(): PlayerProfile {
  return currentProfile;
}

export function subscribeProfile(cb: () => void): () => void {
  listeners.add(cb);
  return () => listeners.delete(cb);
}

export function saveProfile(patch: Partial<PlayerProfile>): PlayerProfile {
  const next = sanitizeProfile({ ...currentProfile, ...patch }, currentProfile);
  currentProfile = next;
  writeStorage(next);
  emit();
  return currentProfile;
}

export function resetProfile(): PlayerProfile {
  currentProfile = { ...DEFAULT_PROFILE };
  if (typeof window !== 'undefined') {
    try {
      window.localStorage.removeItem(STORAGE_KEY);
    } catch {
      // Ignore storage errors.
    }
  }
  emit();
  return currentProfile;
}

export function useProfile(): PlayerProfile {
  return useSyncExternalStore(subscribeProfile, getProfile, () => DEFAULT_PROFILE);
}
