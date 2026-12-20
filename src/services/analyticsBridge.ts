import { invoke } from '@tauri-apps/api/core';
import type { ActRankEntry, DuoSynergyEntry, Match } from '../types/match';
import {
  buildActRankHistory,
  buildMetricTrendSeries,
  computeAgentBreakdown,
  computeDuoSynergy,
  computeHitDistribution,
  computeMapBreakdown,
  computeMatchStats,
  computeWeaponBreakdown,
  filterMatches,
  getMatchFilterOptions,
  type AgentBreakdown,
  type HitDistribution,
  type MapBreakdown,
  type MatchFilterChoices,
  type MatchFilterOptions,
  type MatchStats,
  type TrendMetric,
  type TrendPoint,
  type WeaponBreakdown,
} from './matchStats';

/**
 * Filter and trend options for computing a full match statistics bundle.
 */
export interface MatchStatsBundleOptions extends MatchFilterOptions {
  trendMetric?: TrendMetric;
  maxTrendPoints?: number;
}

/**
 * Aggregated match statistics bundle returned by both the Rust Tauri command
 * and the synchronous TypeScript fallback.
 */
export interface MatchStatsBundle {
  choices: MatchFilterChoices;
  filteredCount: number;
  stats: MatchStats;
  hitDist: HitDistribution;
  agentBreakdown: AgentBreakdown[];
  mapBreakdown: MapBreakdown[];
  weaponBreakdown: WeaponBreakdown[];
  trend: TrendPoint[];
  actHistory: ActRankEntry[];
  duoSynergy: DuoSynergyEntry[];
}

function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

/**
 * Synchronous TypeScript computation of the full match statistics bundle.
 * Used as the browser-mode implementation and as a fallback if IPC fails.
 */
export function computeMatchStatsBundleSync(
  matches: Match[],
  options: MatchStatsBundleOptions = {},
): MatchStatsBundle {
  const { result, agent, map, mode, trendMetric = 'acs', maxTrendPoints = 10 } = options;

  const choices = getMatchFilterOptions(matches);
  const filtered = filterMatches(matches, { result, agent, map, mode });

  return {
    choices,
    filteredCount: filtered.length,
    stats: computeMatchStats(filtered),
    hitDist: computeHitDistribution(filtered),
    agentBreakdown: computeAgentBreakdown(filtered),
    mapBreakdown: computeMapBreakdown(filtered),
    weaponBreakdown: computeWeaponBreakdown(filtered),
    trend: buildMetricTrendSeries(filtered, trendMetric, maxTrendPoints),
    actHistory: buildActRankHistory(filtered),
    duoSynergy: computeDuoSynergy(filtered),
  };
}

/**
 * Computes the full match statistics bundle.
 * Offloads to native Rust (`compute_match_stats_bundle`) when running inside Tauri,
 * and falls back cleanly to synchronous TypeScript helpers in browser mode or on error.
 */
export async function computeMatchStatsBundleAsync(
  matches: Match[],
  options: MatchStatsBundleOptions = {},
): Promise<MatchStatsBundle> {
  if (!isTauriRuntime()) {
    return computeMatchStatsBundleSync(matches, options);
  }

  try {
    return await invoke<MatchStatsBundle>('compute_match_stats_bundle', {
      matches,
      filter: {
        result: options.result,
        agent: options.agent,
        map: options.map,
        mode: options.mode,
        trendMetric: options.trendMetric ?? 'acs',
        maxTrendPoints: options.maxTrendPoints ?? 10,
      },
    });
  } catch {
    return computeMatchStatsBundleSync(matches, options);
  }
}
