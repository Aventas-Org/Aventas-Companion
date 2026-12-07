// Pure helpers for live game state and the post-match sync. Shared shape with
// the native `live_game_state` command.
import { normalizeMatches } from './grind.mjs';
import mapNames from '../data/presence-maps.json' with { type: 'json' };

/** @typedef {{ phase: 'offline'|'menus'|'pregame'|'ingame', map: string|null, queue: string|null, allyScore: number|null, enemyScore: number|null }} LiveGame */

/** A match ended when we leave a live game (pregame dodges are not matches). */
export function matchJustEnded(/** @type {string|null} */ previous, /** @type {string} */ next) {
  return previous === 'ingame' && next !== 'ingame';
}

/** Newest match in a website `matches` response, or null. */
export function newestMatch(/** @type {unknown} */ rows) {
  const list = normalizeMatches(rows);
  let best = null;
  for (const match of list) if (!best || match.playedAt > best.playedAt) best = match;
  return best;
}

/** `/Game/Maps/Ascent/Ascent` → `Ascent`; known internal names resolve to player-facing map names. */
export function mapLabel(/** @type {string|null} */ path) {
  if (!path) return null;
  const known = /** @type {Record<string, string>} */ (mapNames)[path];
  if (known) return known;
  const last = path.split('/').filter(Boolean).pop() ?? '';
  return last || null;
}

export function queueLabel(/** @type {string|null} */ queue) {
  if (!queue) return null;
  const names = {
    competitive: 'Competitive',
    unrated: 'Unrated',
    swiftplay: 'Swiftplay',
    spikerush: 'Spike Rush',
    deathmatch: 'Deathmatch',
    ggteam: 'Escalation',
    hurm: 'Team Deathmatch',
    premier: 'Premier',
    custom: 'Custom Game',
    onefa: 'Replication',
    snowball: 'Snowball Fight',
  };
  return (
    /** @type {Record<string,string>} */ (names)[queue] ??
    queue.charAt(0).toUpperCase() + queue.slice(1)
  );
}

/** Windows notification text for a freshly synced match. */
export function matchToast(/** @type {import('./grind.d.mts').GrindMatch} */ match) {
  const result =
    match.result === 'victory' ? 'Victory' : match.result === 'defeat' ? 'Defeat' : 'Draw';
  const where = [match.agent, match.map].filter(Boolean).join(' on ');
  const rr =
    typeof match.rrChange === 'number'
      ? ` · ${match.rrChange > 0 ? '+' : ''}${match.rrChange} RR`
      : '';
  return {
    title: `${result}${where ? ` · ${where}` : ''}`,
    body: `${match.kills}/${match.deaths}/${match.assists}${match.acs != null ? ` · ${Math.round(match.acs)} ACS` : ''}${rr}. Open Aventas for the full review.`,
  };
}
