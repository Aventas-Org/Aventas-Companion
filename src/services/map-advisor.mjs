// @ts-check
/**
 * Pure Riot-ToS-safe Map Advisor.
 *
 * Computes top recommended agents for a given map strictly from the player's
 * own historical match records (no enemy lookup, no external scraping, no
 * automated client actions).
 */

import { agentRole, canonicalAgent } from './grind.mjs';
import { mapLabel } from './live-sync.mjs';

/** Standard competitive/unrated Valorant map pool (alphabetical). */
export const COMPETITIVE_MAPS = [
  'Abyss',
  'Ascent',
  'Bind',
  'Breeze',
  'Corrode',
  'Fracture',
  'Haven',
  'Icebox',
  'Lotus',
  'Pearl',
  'Split',
  'Sunset',
];

/** @param {unknown} v */
const num = (v) => (typeof v === 'number' && Number.isFinite(v) ? v : null);

/** @param {unknown} v */
const str = (v) => (typeof v === 'string' && v.trim() ? v.trim() : null);

/**
 * Normalizes a map path or name (e.g. `/Game/Maps/Ascent/Ascent` or `' ascent '`)
 * into a clean display label, or `null` when empty.
 * @param {string | null | undefined} mapName
 * @returns {string | null}
 */
export function normalizeMapName(mapName) {
  const raw = str(mapName);
  if (!raw) return null;
  const labeled = mapLabel(raw);
  return labeled ? labeled.trim() : raw;
}

/**
 * @param {unknown} value
 * @returns {'win' | 'loss' | 'draw' | null}
 */
function parseResult(value) {
  const res = String(value ?? '')
    .trim()
    .toLowerCase();
  if (!res) return null;
  if (res === 'win' || res === 'won' || res === 'victory' || res === 'w') return 'win';
  if (res === 'loss' || res === 'lost' || res === 'defeat' || res === 'l') return 'loss';
  if (res === 'draw' || res === 'tie' || res === 'd') return 'draw';
  return null;
}

/**
 * @typedef {Object} AgentMapRecommendation
 * @property {string} agent
 * @property {string} role
 * @property {number} matches
 * @property {number} wins
 * @property {number} losses
 * @property {number} draws
 * @property {number} winRate
 * @property {number} kd
 * @property {number | null} acs
 * @property {number} kills
 * @property {number} deaths
 * @property {number} assists
 */

/**
 * @typedef {Object} MapAdvisorResult
 * @property {string | null} map
 * @property {number} totalMatches
 * @property {AgentMapRecommendation[]} recommendations
 */

/**
 * @typedef {Object} MapAdvisorOptions
 * @property {number} [limit=3]
 * @property {number} [minMatches=1]
 */

/**
 * Recommends top agents for `mapName` from the player's own `matches` history,
 * ranked by Win Rate, K/D, ACS, and match count.
 *
 * @param {unknown} matches
 * @param {string | null | undefined} mapName
 * @param {MapAdvisorOptions} [options]
 * @returns {MapAdvisorResult}
 */
export function adviseAgentsForMap(matches, mapName, options = {}) {
  const targetMap = normalizeMapName(mapName);
  const limit =
    typeof options?.limit === 'number' && options.limit > 0 ? Math.floor(options.limit) : 3;
  const minMatches =
    typeof options?.minMatches === 'number' && options.minMatches > 0
      ? Math.floor(options.minMatches)
      : 1;

  if (!Array.isArray(matches) || !targetMap) {
    return { map: targetMap, totalMatches: 0, recommendations: [] };
  }

  const targetKey = targetMap.toLowerCase();
  let totalMatches = 0;

  /** @type {Map<string, { wins: number, losses: number, draws: number, matches: number, kills: number, deaths: number, assists: number, acsSum: number, acsCount: number }>} */
  const byAgent = new Map();

  for (const raw of matches) {
    if (!raw || typeof raw !== 'object') continue;
    const row = /** @type {Record<string, unknown>} */ (raw);
    const rowMap = normalizeMapName(str(row.map));
    if (!rowMap || rowMap.toLowerCase() !== targetKey) continue;

    const agent = canonicalAgent(str(row.agent));
    if (!agent) continue;

    const outcome = parseResult(row.result);
    if (!outcome) continue;

    totalMatches += 1;

    const cur = byAgent.get(agent) ?? {
      wins: 0,
      losses: 0,
      draws: 0,
      matches: 0,
      kills: 0,
      deaths: 0,
      assists: 0,
      acsSum: 0,
      acsCount: 0,
    };

    cur.matches += 1;
    if (outcome === 'win') cur.wins += 1;
    else if (outcome === 'loss') cur.losses += 1;
    else cur.draws += 1;

    cur.kills += num(row.kills) ?? 0;
    cur.deaths += num(row.deaths) ?? 0;
    cur.assists += num(row.assists) ?? 0;

    const acs = num(row.acs);
    if (acs !== null) {
      cur.acsSum += acs;
      cur.acsCount += 1;
    }

    byAgent.set(agent, cur);
  }

  /** @type {AgentMapRecommendation[]} */
  const recommendations = [];
  for (const [agent, stats] of byAgent.entries()) {
    if (stats.matches < minMatches) continue;
    const winRate = Math.round((stats.wins / stats.matches) * 1000) / 10;
    const kd = Math.round((stats.kills / Math.max(1, stats.deaths)) * 100) / 100;
    const acs = stats.acsCount > 0 ? Math.round(stats.acsSum / stats.acsCount) : null;

    recommendations.push({
      agent,
      role: agentRole(agent),
      matches: stats.matches,
      wins: stats.wins,
      losses: stats.losses,
      draws: stats.draws,
      winRate,
      kd,
      acs,
      kills: stats.kills,
      deaths: stats.deaths,
      assists: stats.assists,
    });
  }

  recommendations.sort((a, b) => {
    if (b.winRate !== a.winRate) return b.winRate - a.winRate;
    if (b.kd !== a.kd) return b.kd - a.kd;
    const aAcs = a.acs ?? -1;
    const bAcs = b.acs ?? -1;
    if (bAcs !== aAcs) return bAcs - aAcs;
    if (b.matches !== a.matches) return b.matches - a.matches;
    return a.agent.localeCompare(b.agent);
  });

  return {
    map: targetMap,
    totalMatches,
    recommendations: recommendations.slice(0, limit),
  };
}
