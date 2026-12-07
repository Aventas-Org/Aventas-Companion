// @ts-check
/**
 * Aventas Pro — Detailed Match Review.
 *
 * Compares one finished match against the player's own baseline (the 20
 * matches before it), the same agent and the same map, then writes a short
 * coach-style read: verdict, strengths, focus points and a next-game goal.
 * Pure and deterministic; shared verbatim by Companion and the website.
 */
import { normalizeMatches, matchScore, scoreGrade, agentRole } from './grind.mjs';

/** @typedef {import('./grind.mjs').GrindMatch} GrindMatch */

const METRICS = [
  {
    key: 'acs',
    label: 'Combat score',
    unit: '',
    good: 'You drove rounds with damage and impact.',
    bad: 'Impact per round was below your usual level.',
  },
  {
    key: 'kd',
    label: 'K/D',
    unit: '',
    good: 'You traded efficiently and stayed alive.',
    bad: 'Deaths outpaced kills; look at first-contact positions.',
  },
  {
    key: 'adr',
    label: 'Damage / round',
    unit: '',
    good: 'Consistent damage even in rounds without kills.',
    bad: 'Low chip damage; take more utility-backed duels.',
  },
  {
    key: 'headshotPercent',
    label: 'Headshot %',
    unit: '%',
    good: 'Crosshair placement was sharp.',
    bad: 'Headshot rate dipped; check crosshair height on entry.',
  },
  {
    key: 'assists',
    label: 'Assists',
    unit: '',
    good: 'Your utility and trades set teammates up.',
    bad: 'Few assists; coordinate utility with your entries.',
  },
];

/** @param {GrindMatch} m @param {string} key */
function value(m, key) {
  if (key === 'kd') return m.kills / Math.max(1, m.deaths);
  const v = /** @type {any} */ (m)[key];
  return typeof v === 'number' && Number.isFinite(v) ? v : null;
}
/** @param {(number|null)[]} list */
const mean = (list) => {
  const v = /** @type {number[]} */ (list.filter((x) => x !== null));
  return v.length ? v.reduce((s, x) => s + x, 0) / v.length : null;
};

/**
 * @param {unknown} rows the player's match history (any supported source)
 * @param {string} matchId
 */
export function reviewMatch(rows, matchId) {
  const all = normalizeMatches(rows);
  const index = all.findIndex((m) => m.id === matchId);
  if (index < 0) return null;
  const match = all[index];
  const prior = all.slice(Math.max(0, index - 20), index);
  const score = matchScore(match);
  const priorScores = all.slice(0, index).map(matchScore);
  const percentile = priorScores.length
    ? Math.round((priorScores.filter((s) => s < score).length / priorScores.length) * 100)
    : null;

  const metrics = METRICS.map((def) => {
    const current = value(match, def.key);
    const baseline = mean(prior.map((m) => value(m, def.key)));
    const delta =
      current !== null && baseline !== null && baseline !== 0
        ? (current - baseline) / Math.abs(baseline)
        : null;
    return {
      key: def.key,
      label: def.label,
      unit: def.unit,
      value: current,
      baseline,
      delta,
      good: def.good,
      bad: def.bad,
    };
  });

  const ranked = metrics
    .filter((m) => m.delta !== null)
    .sort((a, b) => /** @type {number} */ (b.delta) - /** @type {number} */ (a.delta));
  const strengths = ranked
    .filter((m) => /** @type {number} */ (m.delta) >= 0.08)
    .slice(0, 2)
    .map((m) => ({ label: m.label, delta: m.delta, note: m.good }));
  const focus = ranked
    .filter((m) => /** @type {number} */ (m.delta) <= -0.08)
    .slice(-2)
    .reverse()
    .map((m) => ({ label: m.label, delta: m.delta, note: m.bad }));

  const onAgent = all.slice(0, index).filter((m) => m.agent && m.agent === match.agent);
  const onMap = all.slice(0, index).filter((m) => m.map && m.map === match.map);
  const context = (/** @type {GrindMatch[]} */ list) =>
    list.length
      ? {
          games: list.length,
          winRate: (list.filter((m) => m.result === 'victory').length / list.length) * 100,
          score: mean(list.map(matchScore)),
        }
      : null;

  const baselineScore = mean(prior.map(matchScore));
  const diff = baselineScore === null ? null : score - baselineScore;
  const verdict =
    diff === null
      ? 'First recorded game — this sets your baseline.'
      : diff >= 15
        ? 'A standout game well above your recent level.'
        : diff >= 5
          ? 'Above your recent level.'
          : diff > -5
            ? 'Right on your recent level.'
            : diff > -15
              ? 'Below your recent level.'
              : 'A rough game well below your recent level.';
  const result =
    match.result === 'victory'
      ? diff !== null && diff < -5
        ? ' The team carried this one.'
        : ''
      : diff !== null && diff > 5
        ? ' You performed; the result did not follow.'
        : '';

  const target = focus[0] ?? null;
  const goal = target
    ? `Next game: bring ${target.label.toLowerCase()} back to your ${fmt(metrics.find((m) => m.label === target.label)?.baseline, target.label === 'K/D' ? 2 : 0)} average.`
    : `Next game: hold an Aventas Score of ${Math.max(score, Math.round(baselineScore ?? score))}+ to keep this form.`;

  return {
    id: match.id,
    map: match.map,
    agent: match.agent,
    role: agentRole(match.agent),
    result: match.result,
    playedAt: match.playedAt,
    rrChange: match.rrChange,
    kills: match.kills,
    deaths: match.deaths,
    assists: match.assists,
    score,
    grade: scoreGrade(score),
    baselineScore,
    percentile,
    sample: prior.length,
    verdict: verdict + result,
    metrics,
    strengths,
    focus,
    goal,
    agentContext: context(onAgent),
    mapContext: context(onMap),
  };
}

/** @param {number|null|undefined} v @param {number} d */
function fmt(v, d) {
  return typeof v === 'number' ? v.toFixed(d) : '—';
}
