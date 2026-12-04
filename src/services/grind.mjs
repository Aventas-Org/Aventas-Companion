// @ts-check
/**
 * Aventas Grind engine — progression derived only from the player's own finished matches.
 *
 * Shared verbatim by the Windows Companion and the website tracker so both surfaces
 * show the same score, level, streaks, missions and badges for the same match record.
 * Pure and deterministic: no clock reads except the `now` argument, no network, no storage.
 */

/** @typedef {{ id: string, playedAt: number, result: 'victory'|'defeat'|'draw', kills: number, deaths: number, assists: number, acs: number|null, adr: number|null, headshotPercent: number|null, map: string|null, agent: string|null }} GrindMatch */

const DAY = 86_400_000;

/** @param {unknown} v */
const num = v => (typeof v === 'number' && Number.isFinite(v) ? v : null);
/** @param {unknown} v */
const str = v => (typeof v === 'string' && v.trim() ? v.trim() : null);
/** @param {number} v @param {number} lo @param {number} hi */
const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, v));

/** Accepts website API rows, Companion rows or demo rows; drops anything without a time and result. */
export function normalizeMatches(/** @type {unknown} */ rows) {
  if (!Array.isArray(rows)) return [];
  /** @type {GrindMatch[]} */
  const out = [];
  for (const raw of rows) {
    if (!raw || typeof raw !== 'object') continue;
    const r = /** @type {Record<string, unknown>} */ (raw);
    let playedAt = num(r.playedAt);
    if (playedAt === null && typeof r.date === 'string') playedAt = Date.parse(r.date);
    if (playedAt === null || !Number.isFinite(playedAt)) continue;
    if (playedAt < 1e12) playedAt *= 1000; // seconds → ms
    const res = String(r.result ?? '').toLowerCase();
    const result = res.startsWith('v') || res === 'win' || res === 'won' ? 'victory'
      : res.startsWith('d') && res !== 'draw' || res === 'loss' || res === 'lost' ? 'defeat'
      : res === 'draw' || res === 'tie' ? 'draw' : null;
    if (!result) continue;
    out.push({
      id: String(r.id ?? playedAt), playedAt, result,
      kills: num(r.kills) ?? 0, deaths: num(r.deaths) ?? 0, assists: num(r.assists) ?? 0,
      acs: num(r.acs), adr: num(r.adr), headshotPercent: num(r.headshotPercent),
      map: str(r.map), agent: str(r.agent),
    });
  }
  return out.sort((a, b) => a.playedAt - b.playedAt);
}

/**
 * Aventas Score: 0–100 per match. ACS carries the most weight, then K/D, damage,
 * precision and the result. 50 is a solid average game; 80+ is a standout.
 * @param {GrindMatch} m
 */
export function matchScore(m) {
  const kd = m.kills / Math.max(1, m.deaths);
  const parts = [
    [m.acs === null ? null : clamp((m.acs - 100) / 250, 0, 1), 0.38],
    [clamp((kd - 0.4) / 1.6, 0, 1), 0.24],
    [m.adr === null ? null : clamp((m.adr - 60) / 120, 0, 1), 0.14],
    [m.headshotPercent === null ? null : clamp((m.headshotPercent - 10) / 30, 0, 1), 0.09],
    [m.result === 'victory' ? 1 : m.result === 'draw' ? 0.5 : 0, 0.15],
  ].filter(([v]) => v !== null);
  const weight = parts.reduce((s, [, w]) => s + /** @type {number} */ (w), 0);
  const value = parts.reduce((s, [v, w]) => s + /** @type {number} */ (v) * /** @type {number} */ (w), 0) / weight;
  return Math.round(value * 100);
}

/** @param {number} score */
export function scoreGrade(score) {
  return score >= 85 ? 'S' : score >= 72 ? 'A' : score >= 58 ? 'B' : score >= 42 ? 'C' : 'D';
}

/** XP needed to go from `level` to `level + 1`. Gentle early, steady later. */
export function xpForLevel(/** @type {number} */ level) {
  return 400 + level * 60;
}

/** @param {number} total */
export function levelFromXp(total) {
  let level = 1, rest = total;
  while (rest >= xpForLevel(level)) { rest -= xpForLevel(level); level += 1; }
  return { level, into: rest, needed: xpForLevel(level), progress: rest / xpForLevel(level) };
}

const dayKey = (/** @type {number} */ t) => {
  const d = new Date(t);
  return Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()) / DAY;
};

/** ISO week start (Monday 00:00 local) for `now`. */
export function weekStart(/** @type {number} */ now) {
  const d = new Date(now);
  d.setHours(0, 0, 0, 0);
  d.setDate(d.getDate() - ((d.getDay() + 6) % 7));
  return d.getTime();
}

/** Mission pool. Each week rotates four of them, chosen deterministically from the week. */
const MISSIONS = [
  { id: 'win5', title: 'Close out five wins', target: 5, xp: 500, metric: (/** @type {GrindMatch[]} */ w) => w.filter(m => m.result === 'victory').length },
  { id: 'play8', title: 'Finish eight matches', target: 8, xp: 350, metric: (/** @type {GrindMatch[]} */ w) => w.length },
  { id: 'score70', title: 'Post three games scored 70+', target: 3, xp: 550, metric: (/** @type {GrindMatch[]} */ w) => w.filter(m => matchScore(m) >= 70).length },
  { id: 'acs250', title: 'Hit 250 ACS twice', target: 2, xp: 450, metric: (/** @type {GrindMatch[]} */ w) => w.filter(m => (m.acs ?? 0) >= 250).length },
  { id: 'maps3', title: 'Win on three different maps', target: 3, xp: 450, metric: (/** @type {GrindMatch[]} */ w) => new Set(w.filter(m => m.result === 'victory' && m.map).map(m => m.map)).size },
  { id: 'kills100', title: 'Bank 100 kills', target: 100, xp: 400, metric: (/** @type {GrindMatch[]} */ w) => w.reduce((s, m) => s + m.kills, 0) },
  { id: 'positive4', title: 'Finish four games with a positive K/D', target: 4, xp: 400, metric: (/** @type {GrindMatch[]} */ w) => w.filter(m => m.kills > m.deaths).length },
  { id: 'streak3', title: 'Win three in a row', target: 3, xp: 600, metric: (/** @type {GrindMatch[]} */ w) => longestRun(w, m => m.result === 'victory') },
  { id: 'hs25', title: 'Two games at 25%+ headshots', target: 2, xp: 450, metric: (/** @type {GrindMatch[]} */ w) => w.filter(m => (m.headshotPercent ?? 0) >= 25).length },
];

/** @param {GrindMatch[]} list @param {(m: GrindMatch) => boolean} test */
function longestRun(list, test) {
  let best = 0, run = 0;
  for (const m of list) { run = test(m) ? run + 1 : 0; best = Math.max(best, run); }
  return best;
}

/** Badge ladder. Each badge has bronze → silver → gold → apex thresholds. */
const BADGES = [
  { id: 'veteran', name: 'Veteran', detail: 'Matches finished', tiers: [10, 50, 150, 400], value: (/** @type {GrindMatch[]} */ a) => a.length },
  { id: 'closer', name: 'Closer', detail: 'Matches won', tiers: [5, 25, 80, 200], value: (/** @type {GrindMatch[]} */ a) => a.filter(m => m.result === 'victory').length },
  { id: 'heater', name: 'Heater', detail: 'Longest win streak', tiers: [3, 5, 8, 12], value: (/** @type {GrindMatch[]} */ a) => longestRun(a, m => m.result === 'victory') },
  { id: 'standout', name: 'Standout', detail: 'Games scored 80+', tiers: [1, 5, 20, 50], value: (/** @type {GrindMatch[]} */ a) => a.filter(m => matchScore(m) >= 80).length },
  { id: 'deadeye', name: 'Deadeye', detail: 'Best headshot %', tiers: [25, 32, 40, 50], value: (/** @type {GrindMatch[]} */ a) => Math.max(0, ...a.map(m => m.headshotPercent ?? 0)) },
  { id: 'carry', name: 'Carry', detail: 'Highest ACS', tiers: [250, 300, 350, 400], value: (/** @type {GrindMatch[]} */ a) => Math.max(0, ...a.map(m => m.acs ?? 0)) },
  { id: 'cartographer', name: 'Cartographer', detail: 'Maps won on', tiers: [3, 5, 7, 10], value: (/** @type {GrindMatch[]} */ a) => new Set(a.filter(m => m.result === 'victory' && m.map).map(m => m.map)).size },
  { id: 'regular', name: 'Regular', detail: 'Longest daily streak', tiers: [3, 7, 14, 30], value: (/** @type {GrindMatch[]} */ a) => longestDayStreak(a) },
];
const TIER_NAMES = ['Bronze', 'Silver', 'Gold', 'Apex'];

/** @param {GrindMatch[]} list */
function longestDayStreak(list) {
  const days = [...new Set(list.map(m => dayKey(m.playedAt)))].sort((a, b) => a - b);
  let best = 0, run = 0;
  days.forEach((d, i) => { run = i && d - days[i - 1] === 1 ? run + 1 : 1; best = Math.max(best, run); });
  return best;
}

/** XP for one match given the streak it extends. */
function matchXp(/** @type {GrindMatch} */ m, /** @type {number} */ winStreak) {
  const score = matchScore(m);
  const base = 100 + (m.result === 'victory' ? 60 : m.result === 'draw' ? 30 : 0);
  const performance = Math.round(score * 1.5);
  const streakBonus = m.result === 'victory' ? Math.min(winStreak - 1, 4) * 15 : 0;
  return base + performance + streakBonus;
}

/**
 * Builds the whole progression view.
 * @param {unknown} rows raw match rows from any source
 * @param {number} now epoch ms
 */
export function buildGrind(rows, now) {
  const all = normalizeMatches(rows).filter(m => m.playedAt <= now);
  let xp = 0, winStreak = 0;
  /** @type {Array<GrindMatch & { score: number, grade: string, xp: number }>} */
  const scored = [];
  for (const m of all) {
    winStreak = m.result === 'victory' ? winStreak + 1 : 0;
    const gained = matchXp(m, winStreak);
    xp += gained;
    scored.push({ ...m, score: matchScore(m), grade: scoreGrade(matchScore(m)), xp: gained });
  }

  // Missions: weekly, from this week's matches only. Completed missions add their XP.
  const start = weekStart(now);
  const week = all.filter(m => m.playedAt >= start);
  const seed = Math.floor(start / (7 * DAY));
  const picks = [];
  for (let i = 0; picks.length < 4 && i < MISSIONS.length * 2; i += 1) {
    const mission = MISSIONS[(seed * 5 + i * 7) % MISSIONS.length];
    if (!picks.includes(mission)) picks.push(mission);
  }
  const missions = picks.map(mission => {
    const value = mission.metric(week);
    return { id: mission.id, title: mission.title, target: mission.target, xp: mission.xp,
      value: Math.min(value, mission.target), done: value >= mission.target };
  });
  xp += missions.filter(m => m.done).reduce((s, m) => s + m.xp, 0);

  const badges = BADGES.map(badge => {
    const value = Math.round(badge.value(all));
    const tier = badge.tiers.filter(t => value >= t).length;
    const next = badge.tiers[tier] ?? null;
    const floor = tier ? badge.tiers[tier - 1] : 0;
    return { id: badge.id, name: badge.name, detail: badge.detail, value, tier,
      tierName: tier ? TIER_NAMES[tier - 1] : 'Locked', next,
      progress: next === null ? 1 : clamp((value - floor) / (next - floor), 0, 1) };
  });

  // Daily streak: consecutive days with a match ending today or yesterday (still alive).
  const days = new Set(all.map(m => dayKey(m.playedAt)));
  const today = dayKey(now);
  let dayStreak = 0;
  for (let d = days.has(today) ? today : today - 1; days.has(d); d -= 1) dayStreak += 1;
  const playedToday = days.has(today);

  // Last session: matches separated by gaps under 3 hours.
  /** @type {typeof scored} */
  const session = [];
  for (let i = scored.length - 1; i >= 0; i -= 1) {
    if (session.length && session[session.length - 1].playedAt - scored[i].playedAt > 3 * 3_600_000) break;
    session.push(scored[i]);
  }
  session.reverse();

  const recent = scored.slice(-20);
  const avg = (/** @type {number[]} */ list) => list.length ? list.reduce((s, v) => s + v, 0) / list.length : null;
  const best = (/** @type {(m: typeof scored[number]) => number|null} */ pick) => {
    let top = null;
    for (const m of scored) { const v = pick(m); if (v !== null && (!top || v > top.value)) top = { value: v, match: m }; }
    return top;
  };

  return {
    matches: scored.length,
    totalXp: xp,
    level: levelFromXp(xp),
    form: {
      score: avg(recent.map(m => m.score)),
      previousScore: avg(scored.slice(-40, -20).map(m => m.score)),
      lastTen: scored.slice(-10).map(m => ({ id: m.id, result: m.result, score: m.score, grade: m.grade })),
    },
    streaks: {
      days: dayStreak, playedToday,
      wins: (() => { let n = 0; for (let i = scored.length - 1; i >= 0 && scored[i].result === 'victory'; i -= 1) n += 1; return n; })(),
      bestWins: longestRun(all, m => m.result === 'victory'),
      bestDays: longestDayStreak(all),
    },
    missions, weekEndsAt: start + 7 * DAY,
    badges,
    records: {
      score: best(m => m.score), acs: best(m => m.acs), kills: best(m => m.kills),
      headshotPercent: best(m => m.headshotPercent), adr: best(m => m.adr),
    },
    session: session.length ? {
      games: session.length,
      wins: session.filter(m => m.result === 'victory').length,
      losses: session.filter(m => m.result === 'defeat').length,
      xp: session.reduce((s, m) => s + m.xp, 0),
      score: avg(session.map(m => m.score)),
      bestGrade: session.reduce((b, m) => (m.score > b.score ? m : b)).grade,
      endedAt: session[session.length - 1].playedAt,
    } : null,
    history: scored.slice(-12).reverse(),
  };
}
