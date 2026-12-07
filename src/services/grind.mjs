// @ts-check
/**
 * Aventas Grind engine — progression derived only from the player's own finished matches.
 *
 * Shared verbatim by the Windows Companion and the website tracker so both surfaces
 * show the same score, level, streaks, missions and badges for the same match record.
 * Pure and deterministic: no clock reads except the `now` argument, no network, no storage.
 */

/** @typedef {{ id: string, playedAt: number, result: 'victory'|'defeat'|'draw', kills: number, deaths: number, assists: number, acs: number|null, adr: number|null, headshotPercent: number|null, map: string|null, agent: string|null, rrChange: number|null, mode: string|null }} GrindMatch */

const DAY = 86_400_000;

/** @param {unknown} v */
const num = (v) => (typeof v === 'number' && Number.isFinite(v) ? v : null);
/** @param {unknown} v */
const str = (v) => (typeof v === 'string' && v.trim() ? v.trim() : null);
/** @param {number} v @param {number} lo @param {number} hi */
const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, v));

/* ───────────────────────── VALORANT reference data ───────────────────────── */

/** Every agent and its role. Unknown/new agents still count, under role "Unknown". */
export const AGENT_ROLES = {
  Jett: 'Duelist',
  Raze: 'Duelist',
  Reyna: 'Duelist',
  Phoenix: 'Duelist',
  Yoru: 'Duelist',
  Neon: 'Duelist',
  Iso: 'Duelist',
  Waylay: 'Duelist',
  Sova: 'Initiator',
  Breach: 'Initiator',
  Skye: 'Initiator',
  'KAY/O': 'Initiator',
  Fade: 'Initiator',
  Gekko: 'Initiator',
  Tejo: 'Initiator',
  Omen: 'Controller',
  Brimstone: 'Controller',
  Viper: 'Controller',
  Astra: 'Controller',
  Harbor: 'Controller',
  Clove: 'Controller',
  Sage: 'Sentinel',
  Cypher: 'Sentinel',
  Killjoy: 'Sentinel',
  Chamber: 'Sentinel',
  Deadlock: 'Sentinel',
  Vyse: 'Sentinel',
  Veto: 'Sentinel',
};
export const ROLES = ['Duelist', 'Initiator', 'Controller', 'Sentinel'];
const AGENT_KEYS = new Map(
  Object.keys(AGENT_ROLES).map((name) => [name.toLowerCase().replace(/[^a-z]/g, ''), name]),
);
/** "kayo", "KAY/O", "jett " → canonical agent name. */
export function canonicalAgent(/** @type {string|null} */ name) {
  if (!name) return null;
  return AGENT_KEYS.get(name.toLowerCase().replace(/[^a-z]/g, '')) ?? name;
}
export function agentRole(/** @type {string|null} */ name) {
  const agent = canonicalAgent(name);
  return agent ? /** @type {Record<string,string>} */ (AGENT_ROLES[agent] ?? 'Unknown') : 'Unknown';
}

/** Competitive ladder, lowest first, with an emblem colour per tier. */
export const RANK_TIERS = [
  { tier: 'Iron', color: '#8C8C8C' },
  { tier: 'Bronze', color: '#B0784A' },
  { tier: 'Silver', color: '#C9D1D8' },
  { tier: 'Gold', color: '#E6B84A' },
  { tier: 'Platinum', color: '#4FB7C4' },
  { tier: 'Diamond', color: '#C58CF0' },
  { tier: 'Ascendant', color: '#3FC48A' },
  { tier: 'Immortal', color: '#E0465C' },
  { tier: 'Radiant', color: '#FFE89A' },
];

/**
 * Reads a rank from a profile/dashboard payload or a plain {tier, division, rr}.
 * Accepts "Gold 2", tier ids, `player.currentRank` and `rank.current`.
 */
export function readRank(/** @type {unknown} */ input) {
  if (!input) return null;
  let src = /** @type {any} */ (input);
  if (typeof input === 'object') {
    const r = /** @type {Record<string, any>} */ (input);
    src = r.player?.currentRank ?? r.currentRank ?? r.rank?.current ?? r.rank ?? r;
  }
  if (!src) return null;
  let tierName =
    typeof src === 'string' ? str(src) : typeof src === 'object' ? str(src.tier) : null;
  let division = typeof src === 'object' ? num(src.division) : null;
  if (tierName && /\d$/.test(tierName)) {
    division = Number(tierName.slice(-1));
    tierName = tierName.slice(0, -1).trim();
  }
  const index = RANK_TIERS.findIndex(
    (t) => t.tier.toLowerCase() === (tierName ?? '').toLowerCase(),
  );
  if (index < 0) return null;
  const radiant = index === RANK_TIERS.length - 1;
  return {
    tier: RANK_TIERS[index].tier,
    index,
    color: RANK_TIERS[index].color,
    division: radiant ? 1 : clamp(Math.round(division ?? 1), 1, 3),
    rr: clamp(
      Math.round((typeof src === 'object' ? num(src.rr) : null) ?? 0),
      0,
      radiant ? 9999 : 99,
    ),
    radiant,
  };
}

/** @param {{ tier: string, index: number, division: number, radiant: boolean }} r */
export function nextDivision(r) {
  if (r.radiant) return null;
  if (r.index === RANK_TIERS.length - 2)
    return r.division < 3 ? `Immortal ${r.division + 1}` : 'Radiant';
  return r.division < 3 ? `${r.tier} ${r.division + 1}` : `${RANK_TIERS[r.index + 1].tier} 1`;
}

/** @param {string|null|undefined} tier */
export function rankTierColor(tier) {
  const clean = (tier ?? '')
    .replace(/\s*\d+$/, '')
    .trim()
    .toLowerCase();
  return RANK_TIERS.find((t) => t.tier.toLowerCase() === clean)?.color ?? '#8C8C8C';
}

/** @param {{ tier: string, division?: number, radiant?: boolean }|null|undefined} rank */
export function formatRank(rank) {
  if (!rank) return 'Unranked';
  if (rank.radiant || /radiant/i.test(rank.tier)) return 'Radiant';
  return rank.division ? `${rank.tier} ${rank.division}` : rank.tier;
}

/** Agent mastery: per-agent XP unlocks levels 1–10. */
const MASTERY = [0, 600, 1500, 2800, 4500, 6600, 9200, 12400, 16200, 20600];
function masteryOf(/** @type {number} */ xp) {
  let level = 1;
  while (level < MASTERY.length && xp >= MASTERY[level]) level += 1;
  const floor = MASTERY[level - 1],
    next = MASTERY[level] ?? null;
  return { level, next, progress: next === null ? 1 : (xp - floor) / (next - floor) };
}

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
    const result =
      res.startsWith('v') || res === 'win' || res === 'won'
        ? 'victory'
        : (res.startsWith('d') && res !== 'draw') || res === 'loss' || res === 'lost'
          ? 'defeat'
          : res === 'draw' || res === 'tie'
            ? 'draw'
            : null;
    if (!result) continue;
    out.push({
      id: String(r.id ?? playedAt),
      playedAt,
      result,
      kills: num(r.kills) ?? 0,
      deaths: num(r.deaths) ?? 0,
      assists: num(r.assists) ?? 0,
      acs: num(r.acs),
      adr: num(r.adr),
      headshotPercent: num(r.headshotPercent),
      map: str(r.map),
      agent: canonicalAgent(str(r.agent)),
      rrChange: num(r.rrChange ?? r.rr_change),
      mode: str(r.mode ?? r.queue)?.toLowerCase() ?? null,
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
  const value =
    parts.reduce((s, [v, w]) => s + /** @type {number} */ (v) * /** @type {number} */ (w), 0) /
    weight;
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
  let level = 1,
    rest = total;
  while (rest >= xpForLevel(level)) {
    rest -= xpForLevel(level);
    level += 1;
  }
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
  {
    id: 'win5',
    title: 'Close out five wins',
    target: 5,
    xp: 500,
    metric: (/** @type {GrindMatch[]} */ w) => w.filter((m) => m.result === 'victory').length,
  },
  {
    id: 'play8',
    title: 'Finish eight matches',
    target: 8,
    xp: 350,
    metric: (/** @type {GrindMatch[]} */ w) => w.length,
  },
  {
    id: 'score70',
    title: 'Post three games scored 70+',
    target: 3,
    xp: 550,
    metric: (/** @type {GrindMatch[]} */ w) => w.filter((m) => matchScore(m) >= 70).length,
  },
  {
    id: 'acs250',
    title: 'Hit 250 ACS twice',
    target: 2,
    xp: 450,
    metric: (/** @type {GrindMatch[]} */ w) => w.filter((m) => (m.acs ?? 0) >= 250).length,
  },
  {
    id: 'maps3',
    title: 'Win on three different maps',
    target: 3,
    xp: 450,
    metric: (/** @type {GrindMatch[]} */ w) =>
      new Set(w.filter((m) => m.result === 'victory' && m.map).map((m) => m.map)).size,
  },
  {
    id: 'kills100',
    title: 'Bank 100 kills',
    target: 100,
    xp: 400,
    metric: (/** @type {GrindMatch[]} */ w) => w.reduce((s, m) => s + m.kills, 0),
  },
  {
    id: 'positive4',
    title: 'Finish four games with a positive K/D',
    target: 4,
    xp: 400,
    metric: (/** @type {GrindMatch[]} */ w) => w.filter((m) => m.kills > m.deaths).length,
  },
  {
    id: 'streak3',
    title: 'Win three in a row',
    target: 3,
    xp: 600,
    metric: (/** @type {GrindMatch[]} */ w) => longestRun(w, (m) => m.result === 'victory'),
  },
  {
    id: 'roles3',
    title: 'Win with three different roles',
    target: 3,
    xp: 600,
    metric: (/** @type {GrindMatch[]} */ w) =>
      new Set(
        w
          .filter((m) => m.result === 'victory')
          .map((m) => agentRole(m.agent))
          .filter((r) => r !== 'Unknown'),
      ).size,
  },
  {
    id: 'duelist',
    title: 'Top-frag twice as a Duelist (20+ kills)',
    target: 2,
    xp: 450,
    metric: (/** @type {GrindMatch[]} */ w) =>
      w.filter((m) => agentRole(m.agent) === 'Duelist' && m.kills >= 20).length,
  },
  {
    id: 'support',
    title: 'Win three on Controller or Sentinel',
    target: 3,
    xp: 500,
    metric: (/** @type {GrindMatch[]} */ w) =>
      w.filter(
        (m) => m.result === 'victory' && ['Controller', 'Sentinel'].includes(agentRole(m.agent)),
      ).length,
  },
  {
    id: 'assists',
    title: 'Rack up 40 assists',
    target: 40,
    xp: 400,
    metric: (/** @type {GrindMatch[]} */ w) => w.reduce((s, m) => s + m.assists, 0),
  },
  {
    id: 'rr',
    title: 'Net +40 RR this week',
    target: 40,
    xp: 650,
    metric: (/** @type {GrindMatch[]} */ w) =>
      Math.max(
        0,
        w.reduce((s, m) => s + (m.rrChange ?? 0), 0),
      ),
  },
  {
    id: 'hs25',
    title: 'Two games at 25%+ headshots',
    target: 2,
    xp: 450,
    metric: (/** @type {GrindMatch[]} */ w) =>
      w.filter((m) => (m.headshotPercent ?? 0) >= 25).length,
  },
];

/** @param {GrindMatch[]} list @param {(m: GrindMatch) => boolean} test */
function longestRun(list, test) {
  let best = 0,
    run = 0;
  for (const m of list) {
    run = test(m) ? run + 1 : 0;
    best = Math.max(best, run);
  }
  return best;
}

/** Badge ladder. Each badge has bronze → silver → gold → apex thresholds. */
const BADGES = [
  {
    id: 'veteran',
    name: 'Veteran',
    detail: 'Matches finished',
    tiers: [10, 50, 150, 400],
    value: (/** @type {GrindMatch[]} */ a) => a.length,
  },
  {
    id: 'closer',
    name: 'Closer',
    detail: 'Matches won',
    tiers: [5, 25, 80, 200],
    value: (/** @type {GrindMatch[]} */ a) => a.filter((m) => m.result === 'victory').length,
  },
  {
    id: 'heater',
    name: 'Heater',
    detail: 'Longest win streak',
    tiers: [3, 5, 8, 12],
    value: (/** @type {GrindMatch[]} */ a) => longestRun(a, (m) => m.result === 'victory'),
  },
  {
    id: 'standout',
    name: 'Standout',
    detail: 'Games scored 80+',
    tiers: [1, 5, 20, 50],
    value: (/** @type {GrindMatch[]} */ a) => a.filter((m) => matchScore(m) >= 80).length,
  },
  {
    id: 'deadeye',
    name: 'Deadeye',
    detail: 'Best headshot %',
    tiers: [25, 32, 40, 50],
    value: (/** @type {GrindMatch[]} */ a) => Math.max(0, ...a.map((m) => m.headshotPercent ?? 0)),
  },
  {
    id: 'carry',
    name: 'Carry',
    detail: 'Highest ACS',
    tiers: [250, 300, 350, 400],
    value: (/** @type {GrindMatch[]} */ a) => Math.max(0, ...a.map((m) => m.acs ?? 0)),
  },
  {
    id: 'cartographer',
    name: 'Cartographer',
    detail: 'Maps won on',
    tiers: [3, 5, 7, 10],
    value: (/** @type {GrindMatch[]} */ a) =>
      new Set(a.filter((m) => m.result === 'victory' && m.map).map((m) => m.map)).size,
  },
  {
    id: 'flex',
    name: 'Flex',
    detail: 'Roles won with',
    tiers: [2, 3, 4, 4],
    value: (/** @type {GrindMatch[]} */ a) =>
      new Set(
        a
          .filter((m) => m.result === 'victory')
          .map((m) => agentRole(m.agent))
          .filter((r) => r !== 'Unknown'),
      ).size,
  },
  {
    id: 'pool',
    name: 'Agent Pool',
    detail: 'Agents won with',
    tiers: [3, 6, 10, 15],
    value: (/** @type {GrindMatch[]} */ a) =>
      new Set(a.filter((m) => m.result === 'victory' && m.agent).map((m) => m.agent)).size,
  },
  {
    id: 'otp',
    name: 'One-Trick',
    detail: 'Games on your main',
    tiers: [10, 40, 100, 250],
    value: (/** @type {GrindMatch[]} */ a) =>
      Math.max(
        0,
        ...Object.values(
          a.reduce((c, m) => {
            if (m.agent) c[m.agent] = (c[m.agent] ?? 0) + 1;
            return c;
          }, /** @type {Record<string, number>} */ ({})),
        ),
      ),
  },
  {
    id: 'ace',
    name: 'Ace Hunter',
    detail: 'Games with 30+ kills',
    tiers: [1, 5, 15, 40],
    value: (/** @type {GrindMatch[]} */ a) => a.filter((m) => m.kills >= 30).length,
  },
  {
    id: 'regular',
    name: 'Regular',
    detail: 'Longest daily streak',
    tiers: [3, 7, 14, 30],
    value: (/** @type {GrindMatch[]} */ a) => longestDayStreak(a),
  },
];
const TIER_NAMES = ['Bronze', 'Silver', 'Gold', 'Apex'];

/** @param {GrindMatch[]} list */
function longestDayStreak(list) {
  const days = [...new Set(list.map((m) => dayKey(m.playedAt)))].sort((a, b) => a - b);
  let best = 0,
    run = 0;
  days.forEach((d, i) => {
    run = i && d - days[i - 1] === 1 ? run + 1 : 1;
    best = Math.max(best, run);
  });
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
 * @param {unknown} [rankSource] profile payload or {tier, division, rr}
 */
export function buildGrind(rows, now, rankSource) {
  const all = normalizeMatches(rows).filter((m) => m.playedAt <= now);
  let xp = 0,
    winStreak = 0;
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
  const week = all.filter((m) => m.playedAt >= start);
  const seed = Math.floor(start / (7 * DAY));
  // Stable weekly shuffle: rank every mission by a hash of (id, week) and take four.
  const hash = (/** @type {string} */ t) => {
    let h = 2166136261;
    for (const ch of t) h = Math.imul(h ^ ch.charCodeAt(0), 16777619);
    return h >>> 0;
  };
  const picks = [...MISSIONS].sort((a, b) => hash(a.id + seed) - hash(b.id + seed)).slice(0, 4);
  const missions = picks.map((mission) => {
    const value = mission.metric(week);
    return {
      id: mission.id,
      title: mission.title,
      target: mission.target,
      xp: mission.xp,
      value: Math.min(value, mission.target),
      done: value >= mission.target,
    };
  });
  xp += missions.filter((m) => m.done).reduce((s, m) => s + m.xp, 0);

  const badges = BADGES.map((badge) => {
    const value = Math.round(badge.value(all));
    const tier = badge.tiers.filter((t) => value >= t).length;
    const next = badge.tiers[tier] ?? null;
    const floor = tier ? badge.tiers[tier - 1] : 0;
    return {
      id: badge.id,
      name: badge.name,
      detail: badge.detail,
      value,
      tier,
      tierName: tier ? TIER_NAMES[tier - 1] : 'Locked',
      next,
      progress: next === null ? 1 : clamp((value - floor) / (next - floor), 0, 1),
    };
  });

  // Daily streak: consecutive days with a match ending today or yesterday (still alive).
  const days = new Set(all.map((m) => dayKey(m.playedAt)));
  const today = dayKey(now);
  let dayStreak = 0;
  for (let d = days.has(today) ? today : today - 1; days.has(d); d -= 1) dayStreak += 1;
  const playedToday = days.has(today);

  // Last session: matches separated by gaps under 3 hours.
  /** @type {typeof scored} */
  const session = [];
  for (let i = scored.length - 1; i >= 0; i -= 1) {
    if (session.length && session[session.length - 1].playedAt - scored[i].playedAt > 3 * 3_600_000)
      break;
    session.push(scored[i]);
  }
  session.reverse();

  const recent = scored.slice(-20);
  const avg = (/** @type {number[]} */ list) =>
    list.length ? list.reduce((s, v) => s + v, 0) / list.length : null;
  const best = (/** @type {(m: typeof scored[number]) => number|null} */ pick) => {
    let top = null;
    for (const m of scored) {
      const v = pick(m);
      if (v !== null && (!top || v > top.value)) top = { value: v, match: m };
    }
    return top;
  };

  // Agents: mastery from XP earned on each agent.
  /** @type {Map<string, typeof scored>} */
  const byAgent = new Map();
  for (const m of scored) if (m.agent) byAgent.set(m.agent, [...(byAgent.get(m.agent) ?? []), m]);
  const agents = [...byAgent]
    .map(([agent, list]) => {
      const xpSum = list.reduce((s, m) => s + m.xp, 0);
      const wins = list.filter((m) => m.result === 'victory').length;
      return {
        agent,
        role: agentRole(agent),
        games: list.length,
        wins,
        winRate: (wins / list.length) * 100,
        kd:
          list.reduce((s, m) => s + m.kills, 0) /
          Math.max(
            1,
            list.reduce((s, m) => s + m.deaths, 0),
          ),
        acs: avg(list.map((m) => m.acs).filter((v) => v !== null)),
        score: avg(list.map((m) => m.score)) ?? 0,
        xp: xpSum,
        mastery: masteryOf(xpSum),
      };
    })
    .sort((a, b) => b.xp - a.xp);

  const roles = ROLES.map((role) => {
    const list = scored.filter((m) => agentRole(m.agent) === role);
    const wins = list.filter((m) => m.result === 'victory').length;
    return {
      role,
      games: list.length,
      wins,
      winRate: list.length ? (wins / list.length) * 100 : null,
      score: avg(list.map((m) => m.score)),
      share: scored.length ? list.length / scored.length : 0,
    };
  });

  /** @type {Map<string, typeof scored>} */
  const byMap = new Map();
  for (const m of scored) if (m.map) byMap.set(m.map, [...(byMap.get(m.map) ?? []), m]);
  const maps = [...byMap]
    .map(([map, list]) => {
      const wins = list.filter((m) => m.result === 'victory').length;
      const agentsOnMap = list.reduce((c, m) => {
        if (m.agent) c[m.agent] = (c[m.agent] ?? 0) + 1;
        return c;
      }, /** @type {Record<string, number>} */ ({}));
      return {
        map,
        games: list.length,
        wins,
        winRate: (wins / list.length) * 100,
        score: avg(list.map((m) => m.score)) ?? 0,
        topAgent: Object.entries(agentsOnMap).sort((a, b) => b[1] - a[1])[0]?.[0] ?? null,
      };
    })
    .sort((a, b) => b.games - a.games);

  // Rank: RR to the next division, recent RR trend and a wins-needed estimate.
  const current = readRank(rankSource);
  const rrGames = scored.filter((m) => m.rrChange !== null).slice(-20);
  const winGains = rrGames
    .filter((m) => m.result === 'victory')
    .map((m) => /** @type {number} */ (m.rrChange));
  const avgWin = avg(winGains);
  const rank = current
    ? {
        ...current,
        label: current.radiant ? 'Radiant' : `${current.tier} ${current.division}`,
        next: nextDivision(current),
        rrToNext: current.radiant ? null : 100 - current.rr,
        winsToNext:
          current.radiant || !avgWin || avgWin <= 0 ? null : Math.ceil((100 - current.rr) / avgWin),
        recentNet: rrGames.length
          ? rrGames.reduce((s, m) => s + /** @type {number} */ (m.rrChange), 0)
          : null,
        recentGames: rrGames.length,
        avgWinRR: avgWin,
        avgLossRR: avg(
          rrGames
            .filter((m) => m.result === 'defeat')
            .map((m) => /** @type {number} */ (m.rrChange)),
        ),
      }
    : null;

  return {
    matches: scored.length,
    rank,
    agents,
    roles,
    maps,
    totalXp: xp,
    level: levelFromXp(xp),
    form: {
      score: avg(recent.map((m) => m.score)),
      previousScore: avg(scored.slice(-40, -20).map((m) => m.score)),
      lastTen: scored
        .slice(-10)
        .map((m) => ({ id: m.id, result: m.result, score: m.score, grade: m.grade })),
    },
    streaks: {
      days: dayStreak,
      playedToday,
      wins: (() => {
        let n = 0;
        for (let i = scored.length - 1; i >= 0 && scored[i].result === 'victory'; i -= 1) n += 1;
        return n;
      })(),
      bestWins: longestRun(all, (m) => m.result === 'victory'),
      bestDays: longestDayStreak(all),
    },
    missions,
    weekEndsAt: start + 7 * DAY,
    badges,
    records: {
      score: best((m) => m.score),
      acs: best((m) => m.acs),
      kills: best((m) => m.kills),
      headshotPercent: best((m) => m.headshotPercent),
      adr: best((m) => m.adr),
    },
    session: session.length
      ? {
          games: session.length,
          wins: session.filter((m) => m.result === 'victory').length,
          losses: session.filter((m) => m.result === 'defeat').length,
          xp: session.reduce((s, m) => s + m.xp, 0),
          score: avg(session.map((m) => m.score)),
          bestGrade: session.reduce((b, m) => (m.score > b.score ? m : b)).grade,
          endedAt: session[session.length - 1].playedAt,
        }
      : null,
    history: scored.slice(-12).reverse(),
  };
}
