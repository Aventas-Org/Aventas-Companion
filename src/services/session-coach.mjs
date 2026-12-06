// Session Coach: reads your own matches (never teammates') to tell you when to keep
// queuing and when to stop. Pure; shared verbatim with the website.
import { normalizeMatches, matchScore } from './grind.mjs';

export const SESSION_GAP_MS = 90 * 60 * 1000;
const BLOCKS = [
  ['Night', 0, 6],
  ['Morning', 6, 12],
  ['Afternoon', 12, 18],
  ['Evening', 18, 24],
];

/** Split matches (ascending) into sessions separated by 90+ minute breaks. */
export function splitSessions(ms) {
  const out = [];
  for (const m of ms) {
    const last = out[out.length - 1];
    if (last && m.playedAt - last[last.length - 1].playedAt < SESSION_GAP_MS) last.push(m);
    else out.push([m]);
  }
  return out;
}

const avg = (a) => (a.length ? a.reduce((s, v) => s + v, 0) / a.length : null);

/**
 * @param {unknown} rows @param {number} now @param {number} [tzOffsetMin] minutes east of UTC
 */
export function buildSessionCoach(rows, now, tzOffsetMin = 0) {
  const ms = normalizeMatches(rows);
  const sessions = splitSessions(ms);
  const lastS = sessions[sessions.length - 1] ?? [];
  const live = lastS.length > 0 && now - lastS[lastS.length - 1].playedAt < SESSION_GAP_MS;
  const cur = live ? lastS : [];
  const before = ms.slice(0, ms.length - cur.length).slice(-30);
  const baseline = avg(before.map(matchScore));
  const scores = cur.map(matchScore);
  let lossRun = 0;
  for (let i = cur.length - 1; i >= 0 && cur[i].result === 'defeat'; i--) lossRun++;
  const last3 = avg(scores.slice(-3));
  const first = avg(scores.slice(0, Math.max(1, scores.length - 3)));
  const decay = cur.length >= 5 && last3 !== null && first !== null ? last3 - first : 0;
  const below = baseline !== null && last3 !== null && cur.length >= 3 ? last3 - baseline : 0;

  // Tilt 0–100 from your own results only.
  let tilt = 0;
  const signals = [];
  if (lossRun >= 2) {
    tilt += Math.min(45, lossRun * 15);
    signals.push(`${lossRun} losses in a row`);
  }
  if (below <= -8) {
    tilt += Math.min(30, Math.round(-below));
    signals.push(`Last 3 games ${Math.round(-below)} points under your usual`);
  }
  if (decay <= -8) {
    tilt += 15;
    signals.push('Your form is dropping as the session goes on');
  }
  if (cur.length >= 7) {
    tilt += 10;
    signals.push(`${cur.length} games this session`);
  }
  tilt = Math.min(100, tilt);

  // Session length where you historically peak: mean score by game index across past sessions.
  const byIdx = [];
  for (const s of sessions.slice(0, live ? -1 : undefined))
    s.forEach((m, i) => {
      (byIdx[Math.min(i, 9)] ??= []).push(matchScore(m));
    });
  let sweetSpot = null;
  if (sessions.length >= 4) {
    let best = -1,
      peak = 0;
    byIdx.forEach((v, i) => {
      const a = v.length >= 3 ? avg(v) : null;
      if (a !== null && a > best) {
        best = a;
        peak = i;
      }
    });
    // Sweet spot: last game index still within 5 points of your peak.
    byIdx.forEach((v, i) => {
      const a = v.length >= 3 ? avg(v) : null;
      if (
        i >= peak &&
        a !== null &&
        a >= best - 5 &&
        (sweetSpot === null || i + 1 === sweetSpot + 1)
      )
        sweetSpot = i + 1;
    });
  }

  const verdict =
    cur.length === 0
      ? {
          tone: 'idle',
          label: 'Ready',
          text: 'No games in the last 90 minutes. Fresh session, fresh start.',
        }
      : tilt >= 55
        ? {
            tone: 'stop',
            label: 'Call it',
            text: 'Your own numbers say this session has turned. Take a break and come back fresh — the RR will still be there.',
          }
        : tilt >= 30
          ? {
              tone: 'warn',
              label: 'One more, then rest',
              text: 'Some warning signs. Play one more with a clear goal, and stop if it goes badly.',
            }
          : {
              tone: 'go',
              label: 'Keep going',
              text: 'You are playing at or above your usual level. Good time to queue.',
            };

  const net = cur.reduce((s, m) => s + (m.rrChange ?? 0), 0);
  const hasRR = cur.some((m) => m.rrChange !== null);

  const blocks = BLOCKS.map(([label, a, b]) => {
    const g = ms.filter((m) => {
      const h = new Date(m.playedAt + tzOffsetMin * 60000).getUTCHours();
      return h >= a && h < b;
    });
    const wins = g.filter((m) => m.result === 'victory').length;
    return {
      label,
      games: g.length,
      winRate: g.length ? Math.round((wins / g.length) * 100) : null,
      score: g.length ? Math.round(avg(g.map(matchScore))) : null,
    };
  });
  const ranked = blocks.filter((b) => b.games >= 3).sort((x, y) => y.score - x.score);

  return {
    live,
    games: cur.length,
    wins: cur.filter((m) => m.result === 'victory').length,
    losses: cur.filter((m) => m.result === 'defeat').length,
    netRR: hasRR ? net : null,
    form: scores.map(Math.round),
    baseline: baseline === null ? null : Math.round(baseline),
    tilt,
    signals,
    verdict,
    sweetSpot,
    blocks,
    bestBlock: ranked[0]?.label ?? null,
    worstBlock: ranked.length > 1 ? ranked[ranked.length - 1].label : null,
  };
}
