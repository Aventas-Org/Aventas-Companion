// Daily loop helpers: match-type filter, peak rank, daily check-in streak. Pure; shared with the website.
import { readRank, normalizeMatches } from './grind.mjs';

const MODE_LABEL = {
  competitive: 'Competitive',
  unrated: 'Unrated',
  swiftplay: 'Swiftplay',
  premier: 'Premier',
  deathmatch: 'Deathmatch',
  spikerush: 'Spike Rush',
};
const key = (m) => (m ?? 'unknown').replace(/[\s_-]/g, '');

/** Modes present in the rows, most played first. */
export function listModes(rows) {
  const c = new Map();
  for (const m of normalizeMatches(rows)) {
    const k = key(m.mode);
    c.set(k, (c.get(k) ?? 0) + 1);
  }
  return [...c]
    .sort((a, b) => b[1] - a[1])
    .map(([id, games]) => ({
      id,
      label: MODE_LABEL[id] ?? (id === 'unknown' ? 'Other' : id[0].toUpperCase() + id.slice(1)),
      games,
    }));
}

/** Keep only rows of one mode ('all' keeps everything). */
export function filterByMode(rows, mode) {
  if (!Array.isArray(rows) || mode === 'all') return Array.isArray(rows) ? rows : [];
  return rows.filter(
    (r) =>
      r &&
      typeof r === 'object' &&
      key(String(r.mode ?? r.queue ?? '').toLowerCase() || null) === mode,
  );
}

/** Peak rank and when it was reached, if the profile carries it. */
export function readPeak(profile) {
  if (!profile || typeof profile !== 'object') return null;
  const p = profile.player?.peakRank ?? profile.peakRank ?? profile.rank?.peak ?? null;
  const rank = readRank(p ? { currentRank: p } : null);
  if (!rank) return null;
  const when = typeof p.act === 'string' ? p.act : typeof p.season === 'string' ? p.season : null;
  return { ...rank, when };
}

const dayKey = (t, tz) => new Date(t + tz * 60000).toISOString().slice(0, 10);

/**
 * Record today's check-in and return the streak of consecutive days.
 * @param {string[]} days stored ISO dates @param {number} now @param {number} tzOffsetMin
 */
export function checkIn(days, now, tzOffsetMin = 0) {
  const today = dayKey(now, tzOffsetMin);
  const set = new Set(
    (Array.isArray(days) ? days : []).filter(
      (d) => typeof d === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(d),
    ),
  );
  const isNew = !set.has(today);
  set.add(today);
  let streak = 0;
  for (
    let t = Date.parse(today + 'T00:00:00Z');
    set.has(new Date(t).toISOString().slice(0, 10));
    t -= 864e5
  )
    streak++;
  let best = 0,
    run = 0,
    prev = null;
  for (const d of [...set].sort()) {
    const t = Date.parse(d + 'T00:00:00Z');
    run = prev !== null && t - prev === 864e5 ? run + 1 : 1;
    best = Math.max(best, run);
    prev = t;
  }
  return { days: [...set].sort().slice(-400), today, streak, best, isNew };
}
