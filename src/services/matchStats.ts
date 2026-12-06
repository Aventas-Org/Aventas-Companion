import type { Match, MatchFilter, MatchResult } from '../types/match';

/**
 * Aggregated statistics derived from a set of matches.
 */
export interface MatchStats {
  totalMatches: number;
  wins: number;
  losses: number;
  winRate: number | null;
  totalKills: number;
  totalDeaths: number;
  totalAssists: number;
  overallKd: number | null;
  averageAcs: number | null;
}

/**
 * A single data point for a performance trend chart.
 */
export interface TrendPoint {
  /** Short label for the x-axis, e.g. "Match 1". */
  label: string;
  /** The numeric value to plot. */
  value: number;
  /** Optional result for color-coding. */
  result?: MatchResult;
  /** Optional map name for tooltip context. */
  map?: string;
  /** Optional agent name for tooltip context. */
  agent?: string;
}

/**
 * Supported metrics for trend series generation.
 */
export type TrendMetric = 'acs' | 'kd' | 'rr';

/**
 * Filter criteria for slicing match lists.
 */
export interface MatchFilterOptions {
  result?: MatchFilter;
  agent?: string;
  map?: string;
  mode?: string;
}

/**
 * Unique filter values available in a match dataset.
 */
export interface MatchFilterChoices {
  agents: string[];
  maps: string[];
  modes: string[];
}

/**
 * Average hit-zone distribution (HS / BS / LS %) across matches.
 */
export interface HitDistribution {
  headshotPercent: number | null;
  bodyshotPercent: number | null;
  legshotPercent: number | null;
  sampleCount: number;
}

/**
 * Per-agent performance summary.
 */
export interface AgentBreakdown {
  agent: string;
  matches: number;
  wins: number;
  losses: number;
  winRate: number | null;
  kd: number | null;
  averageAcs: number | null;
  averageHs: number | null;
}

/**
 * Per-map performance summary.
 */
export interface MapBreakdown {
  map: string;
  matches: number;
  wins: number;
  losses: number;
  winRate: number | null;
  kd: number | null;
  averageAcs: number | null;
  netRr: number | null;
}

/**
 * Top weapon frequency and win-rate summary.
 */
export interface WeaponBreakdown {
  weapon: string;
  matches: number;
  wins: number;
  winRate: number | null;
  sharePercent: number;
}

/**
 * Filters matches by result, agent, map, and/or mode.
 * Passing `'all'` or omitting a criterion leaves that dimension unfiltered.
 */
export function filterMatches(matches: Match[], options: MatchFilterOptions = {}): Match[] {
  const { result = 'all', agent, map, mode } = options;
  const agentFilter = agent && agent !== 'all' ? agent.toLowerCase() : null;
  const mapFilter = map && map !== 'all' ? map.toLowerCase() : null;
  const modeFilter = mode && mode !== 'all' ? mode.toLowerCase() : null;

  return matches.filter((m) => {
    if (result === 'wins' && m.result !== 'victory') return false;
    if (result === 'losses' && m.result !== 'defeat') return false;
    if (agentFilter && (m.agent ?? '').toLowerCase() !== agentFilter) return false;
    if (mapFilter && m.map.toLowerCase() !== mapFilter) return false;
    if (modeFilter && (m.mode ?? '').toLowerCase() !== modeFilter) return false;
    return true;
  });
}

/**
 * Extracts sorted unique agent, map, and mode names from a match list.
 */
export function getMatchFilterOptions(matches: Match[]): MatchFilterChoices {
  const agents = new Set<string>();
  const maps = new Set<string>();
  const modes = new Set<string>();

  for (const m of matches) {
    if (m.agent) agents.add(m.agent);
    if (m.map) maps.add(m.map);
    if (m.mode) modes.add(m.mode);
  }

  return {
    agents: Array.from(agents).sort((a, b) => a.localeCompare(b)),
    maps: Array.from(maps).sort((a, b) => a.localeCompare(b)),
    modes: Array.from(modes).sort((a, b) => a.localeCompare(b)),
  };
}

const isFiniteNum = (v: unknown): v is number => typeof v === 'number' && Number.isFinite(v);

/**
 * Computes aggregate statistics from an array of matches.
 * Returns null-safe values: division by zero yields `null` rather than NaN.
 *
 * @param matches The matches to aggregate.
 * @returns A `MatchStats` object with safe numeric values.
 */
export function computeMatchStats(matches: Match[]): MatchStats {
  const totalMatches = matches.length;

  if (totalMatches === 0) {
    return {
      totalMatches: 0,
      wins: 0,
      losses: 0,
      winRate: null,
      totalKills: 0,
      totalDeaths: 0,
      totalAssists: 0,
      overallKd: null,
      averageAcs: null,
    };
  }

  let wins = 0;
  let losses = 0;
  let totalKills = 0;
  let totalDeaths = 0;
  let totalAssists = 0;
  let acsSum = 0;
  let acsCount = 0;

  for (const m of matches) {
    if (m.result === 'victory') {
      wins += 1;
    } else {
      losses += 1;
    }
    totalKills += isFiniteNum(m.kills) ? m.kills : 0;
    totalDeaths += isFiniteNum(m.deaths) ? m.deaths : 0;
    totalAssists += isFiniteNum(m.assists) ? m.assists : 0;
    if (isFiniteNum(m.acs)) {
      acsSum += m.acs;
      acsCount += 1;
    }
  }

  const winRate = totalMatches > 0 ? (wins / totalMatches) * 100 : null;
  const overallKd = totalDeaths > 0 ? totalKills / totalDeaths : null;
  const averageAcs = acsCount > 0 ? acsSum / acsCount : null;

  return {
    totalMatches,
    wins,
    losses,
    winRate,
    totalKills,
    totalDeaths,
    totalAssists,
    overallKd,
    averageAcs,
  };
}

/**
 * Computes average headshot, bodyshot, and legshot percentages across matches
 * that report hit-zone data.
 */
export function computeHitDistribution(matches: Match[]): HitDistribution {
  let hsSum = 0;
  let hsCount = 0;
  let bsSum = 0;
  let bsCount = 0;
  let lsSum = 0;
  let lsCount = 0;

  for (const m of matches) {
    if (isFiniteNum(m.headshotPercent)) {
      hsSum += m.headshotPercent;
      hsCount += 1;
    }
    if (isFiniteNum(m.bodyshotPercent)) {
      bsSum += m.bodyshotPercent;
      bsCount += 1;
    }
    if (isFiniteNum(m.legshotPercent)) {
      lsSum += m.legshotPercent;
      lsCount += 1;
    }
  }

  return {
    headshotPercent: hsCount > 0 ? hsSum / hsCount : null,
    bodyshotPercent: bsCount > 0 ? bsSum / bsCount : null,
    legshotPercent: lsCount > 0 ? lsSum / lsCount : null,
    sampleCount: Math.max(hsCount, bsCount, lsCount),
  };
}

/**
 * Aggregates match performance grouped by agent, sorted by match count descending.
 */
export function computeAgentBreakdown(matches: Match[]): AgentBreakdown[] {
  const byAgent = new Map<string, Match[]>();
  for (const m of matches) {
    const key = m.agent?.trim() || 'Unknown';
    const list = byAgent.get(key);
    if (list) {
      list.push(m);
    } else {
      byAgent.set(key, [m]);
    }
  }

  const rows: AgentBreakdown[] = [];
  for (const [agent, group] of byAgent.entries()) {
    const stats = computeMatchStats(group);
    const hits = computeHitDistribution(group);
    rows.push({
      agent,
      matches: stats.totalMatches,
      wins: stats.wins,
      losses: stats.losses,
      winRate: stats.winRate,
      kd: stats.overallKd,
      averageAcs: stats.averageAcs,
      averageHs: hits.headshotPercent,
    });
  }

  return rows.sort((a, b) => {
    if (b.matches !== a.matches) return b.matches - a.matches;
    const wrDiff = (b.winRate ?? -1) - (a.winRate ?? -1);
    if (wrDiff !== 0) return wrDiff;
    return a.agent.localeCompare(b.agent);
  });
}

/**
 * Aggregates match performance grouped by map, sorted by match count descending.
 */
export function computeMapBreakdown(matches: Match[]): MapBreakdown[] {
  const byMap = new Map<string, Match[]>();
  for (const m of matches) {
    const key = m.map.trim() || 'Unknown';
    const list = byMap.get(key);
    if (list) {
      list.push(m);
    } else {
      byMap.set(key, [m]);
    }
  }

  const rows: MapBreakdown[] = [];
  for (const [map, group] of byMap.entries()) {
    const stats = computeMatchStats(group);
    let rrSum = 0;
    let rrCount = 0;
    for (const m of group) {
      if (isFiniteNum(m.rrChange)) {
        rrSum += m.rrChange;
        rrCount += 1;
      }
    }
    rows.push({
      map,
      matches: stats.totalMatches,
      wins: stats.wins,
      losses: stats.losses,
      winRate: stats.winRate,
      kd: stats.overallKd,
      averageAcs: stats.averageAcs,
      netRr: rrCount > 0 ? rrSum : null,
    });
  }

  return rows.sort((a, b) => {
    if (b.matches !== a.matches) return b.matches - a.matches;
    const wrDiff = (b.winRate ?? -1) - (a.winRate ?? -1);
    if (wrDiff !== 0) return wrDiff;
    return a.map.localeCompare(b.map);
  });
}

/**
 * Aggregates top-weapon counts and win rates across matches with `topWeapon`.
 */
export function computeWeaponBreakdown(matches: Match[]): WeaponBreakdown[] {
  const counts = new Map<string, { matches: number; wins: number }>();
  let totalWithWeapon = 0;

  for (const m of matches) {
    const weapon = m.topWeapon?.trim();
    if (!weapon) continue;
    totalWithWeapon += 1;
    const entry = counts.get(weapon) ?? { matches: 0, wins: 0 };
    entry.matches += 1;
    if (m.result === 'victory') entry.wins += 1;
    counts.set(weapon, entry);
  }

  if (totalWithWeapon === 0) return [];

  const rows: WeaponBreakdown[] = [];
  for (const [weapon, entry] of counts.entries()) {
    rows.push({
      weapon,
      matches: entry.matches,
      wins: entry.wins,
      winRate: entry.matches > 0 ? (entry.wins / entry.matches) * 100 : null,
      sharePercent: (entry.matches / totalWithWeapon) * 100,
    });
  }

  return rows.sort((a, b) => {
    if (b.matches !== a.matches) return b.matches - a.matches;
    if (b.wins !== a.wins) return b.wins - a.wins;
    return a.weapon.localeCompare(b.weapon);
  });
}

/**
 * Builds a performance trend series from recent matches.
 * The most recent match is plotted last (rightmost).
 *
 * @param matches The matches to plot, ordered oldest-first.
 * @param maxPoints Maximum number of points to include.
 * @returns An array of trend points.
 */
export function buildTrendSeries(matches: Match[], maxPoints = 10): TrendPoint[] {
  // Sort oldest-first so the most recent is last.
  const sorted = [...matches].sort((a, b) => {
    const ta = new Date(a.date).getTime();
    const tb = new Date(b.date).getTime();
    return (Number.isFinite(ta) ? ta : 0) - (Number.isFinite(tb) ? tb : 0);
  });

  const recent = sorted.slice(-maxPoints);

  return recent.map((m, index) => {
    const label = `Match ${sorted.length - recent.length + index + 1}`;
    const value = isFiniteNum(m.acs) ? m.acs : isFiniteNum(m.kills) ? m.kills : 0;
    return {
      label,
      value,
      result: m.result,
      map: m.map,
      agent: m.agent,
    };
  });
}

/**
 * Builds a trend series for a specific metric (`'acs'`, `'kd'`, or `'rr'`).
 * Matches lacking the requested metric (e.g. Unrated matches for `'rr'`) are omitted.
 * Ordered oldest-first so the most recent match is last.
 */
export function buildMetricTrendSeries(
  matches: Match[],
  metric: TrendMetric,
  maxPoints = 10,
): TrendPoint[] {
  const sorted = [...matches].sort((a, b) => {
    const ta = new Date(a.date).getTime();
    const tb = new Date(b.date).getTime();
    return (Number.isFinite(ta) ? ta : 0) - (Number.isFinite(tb) ? tb : 0);
  });

  const points: TrendPoint[] = [];
  for (const m of sorted) {
    let value: number | null = null;
    if (metric === 'acs') {
      value = isFiniteNum(m.acs) ? m.acs : null;
    } else if (metric === 'kd') {
      if (isFiniteNum(m.kills) && isFiniteNum(m.deaths)) {
        value = m.deaths > 0 ? Number((m.kills / m.deaths).toFixed(2)) : m.kills;
      }
    } else if (metric === 'rr') {
      value = isFiniteNum(m.rrChange) ? m.rrChange : null;
    }

    if (!isFiniteNum(value)) continue;
    points.push({
      label: `${m.map} #${points.length + 1}`,
      value,
      result: m.result,
      map: m.map,
      agent: m.agent,
    });
  }

  return points.slice(-maxPoints);
}

/**
 * Formats a ratio/percentage value for display.
 * Returns "N/A" when the value is null (unavailable).
 *
 * @param value The numeric value or null.
 * @param decimals Number of decimal places.
 * @param suffix Optional suffix, e.g. "%".
 * @returns A formatted string.
 */
export function formatMetric(value: number | null, decimals = 1, suffix = ''): string {
  if (value === null || !Number.isFinite(value)) return 'N/A';
  return `${value.toFixed(decimals)}${suffix}`;
}

