// @ts-check
/**
 * Official VALORANT agent and rank artwork, loaded at runtime.
 *
 * Images are Riot Games' own assets, served by the community valorant-api.com
 * CDN and used under Riot's "Legal Jibber Jabber" fan-content policy. Nothing
 * is copied into this repository: the app stores only the URLs, caches the
 * index for a week and falls back to its own original glyphs when offline.
 *
 * Shared verbatim by Aventas Companion and the website tracker.
 */

export const ASSET_CDN = 'https://media.valorant-api.com';
const CACHE_KEY = 'aventas.valorant-assets.v2';
const CACHE_MS = 7 * 86_400_000;

/** @param {unknown} v */
const s = (v) => (typeof v === 'string' && v ? v : null);
/** @param {string|null|undefined} name */
export const assetKey = (name) => (name ?? '').toLowerCase().replace(/[^a-z0-9]/g, '');
/** Only accept https URLs on the asset CDN, so a bad index can never point images elsewhere. */
const cdn = (/** @type {unknown} */ v) => {
  const u = s(v);
  return u && u.startsWith(ASSET_CDN + '/') ? u : null;
};

/**
 * Builds a compact index from the raw `/v1/agents` and `/v1/competitivetiers` payloads.
 * @param {unknown} agentsPayload
 * @param {unknown} tiersPayload
 * @param {unknown} [mapsPayload] `/v1/maps`, optional
 */
export function buildAssetIndex(agentsPayload, tiersPayload, mapsPayload) {
  /** @type {Record<string, { name: string, icon: string|null, small: string|null, portrait: string|null, background: string|null, gradient: string[], role: string|null, roleIcon: string|null }>} */
  const agents = {};
  const agentRows = /** @type {any} */ (agentsPayload)?.data;
  if (Array.isArray(agentRows))
    for (const a of agentRows) {
      const name = s(a?.displayName);
      if (!name || a?.isPlayableCharacter === false) continue;
      agents[assetKey(name)] = {
        name,
        icon: cdn(a.displayIcon),
        small: cdn(a.displayIconSmall),
        portrait: cdn(a.fullPortrait ?? a.fullPortraitV2),
        background: cdn(a.background),
        gradient: Array.isArray(a.backgroundGradientColors)
          ? a.backgroundGradientColors
              .filter(
                (/** @type {unknown} */ c) => typeof c === 'string' && /^[0-9a-f]{8}$/i.test(c),
              )
              .map((/** @type {string} */ c) => '#' + c)
          : [],
        role: s(a.role?.displayName),
        roleIcon: cdn(a.role?.displayIcon),
      };
    }
  /** @type {Record<string, { name: string, icon: string|null, color: string|null }>} */
  const tiers = {};
  const episodes = /** @type {any} */ (tiersPayload)?.data;
  const latest = Array.isArray(episodes) ? episodes[episodes.length - 1] : null;
  if (Array.isArray(latest?.tiers))
    for (const t of latest.tiers) {
      const name = s(t?.tierName);
      if (!name || /unused|unranked/i.test(name)) continue;
      const color = s(t.color);
      tiers[assetKey(name)] = {
        name,
        icon: cdn(t.largeIcon ?? t.smallIcon),
        color: color && /^[0-9a-f]{8}$/i.test(color) ? '#' + color.slice(0, 6) : null,
      };
    }
  /** @type {Record<string, { name: string, banner: string|null, splash: string|null, minimap: string, callouts: Array<{ regionName?: string, superRegionName?: string, location?: { x: number, y: number } }> }>} */
  const maps = {};
  const mapRows = /** @type {any} */ (mapsPayload)?.data;
  if (Array.isArray(mapRows))
    for (const m of mapRows) {
      const name = s(m?.displayName);
      if (!name || !m?.listViewIcon) continue;
      maps[assetKey(name)] = {
        name,
        banner: cdn(m.listViewIcon),
        splash: cdn(m.splash),
        minimap: cdn(m.displayIcon) ?? '',
        callouts: Array.isArray(m.callouts) ? m.callouts : [],
      };
    }
  return { agents, tiers, maps, fetchedAt: 0 };
}

/** @typedef {ReturnType<typeof buildAssetIndex>} AssetIndex */

/** @param {AssetIndex|null} index @param {string|null|undefined} agent */
export function agentArt(index, agent) {
  return index?.agents[assetKey(agent)] ?? null;
}

/** @param {AssetIndex|null} index @param {{ tier: string, division: number, radiant?: boolean }|null|undefined} rank */
export function rankArt(index, rank) {
  if (!index || !rank) return null;
  const key =
    rank.radiant || /radiant/i.test(rank.tier)
      ? 'radiant'
      : assetKey(rank.tier + ' ' + rank.division);
  return index.tiers[key] ?? null;
}

/** @param {AssetIndex|null} index @param {string|null|undefined} map */
export function mapArt(index, map) {
  return index?.maps?.[assetKey(map)] ?? null;
}

/** @param {AssetIndex|null} index @param {string} role */
export function roleArt(index, role) {
  if (!index) return null;
  for (const a of Object.values(index.agents)) if (a.role === role && a.roleIcon) return a.roleIcon;
  return null;
}

/**
 * Loads the index with a week-long localStorage cache.
 * @param {(path: '/v1/agents' | '/v1/competitivetiers' | '/v1/maps') => Promise<unknown>} fetchJson
 * @param {number} now
 * @returns {Promise<AssetIndex|null>}
 */
export async function loadAssetIndex(fetchJson, now) {
  /** @type {AssetIndex|null} */
  let cached = null;
  try {
    cached = JSON.parse(globalThis.localStorage?.getItem(CACHE_KEY) ?? 'null');
  } catch {
    cached = null;
  }
  if (cached && now - cached.fetchedAt < CACHE_MS && Object.keys(cached.agents ?? {}).length)
    return cached;
  try {
    const [agents, tiers, maps] = await Promise.all([
      fetchJson('/v1/agents'),
      fetchJson('/v1/competitivetiers'),
      fetchJson('/v1/maps').catch(() => null),
    ]);
    const index = { ...buildAssetIndex(agents, tiers, maps), fetchedAt: now };
    if (!Object.keys(index.agents).length) return cached;
    try {
      globalThis.localStorage?.setItem(CACHE_KEY, JSON.stringify(index));
    } catch {
      /* storage full or blocked */
    }
    return index;
  } catch {
    return cached; // offline: stale art beats no art; null falls back to original glyphs
  }
}
