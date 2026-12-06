/**
 * Match result types.
 */
export type MatchResult = 'victory' | 'defeat';

/**
 * Filter options for match history.
 */
export type MatchFilter = 'all' | 'wins' | 'losses';

/**
 * Multikill counts achieved in a single match.
 */
export interface MatchMultikills {
  threeK: number;
  fourK: number;
  ace: number;
}

/**
 * Round buy posture for match-level round summaries.
 */
export type MatchRoundBuyType = 'eco' | 'force' | 'full' | 'bonus';

/**
 * Outcome of a single round in a match summary.
 */
export type MatchRoundOutcome = 'win' | 'loss';

/**
 * Compact round-by-round summary event attached to a match.
 */
export interface MatchRoundEvent {
  round: number;
  outcome: MatchRoundOutcome;
  buyType: MatchRoundBuyType;
  kills: number;
  clutch?: boolean;
}

/**
 * Represents a single VALORANT match.
 * This is a pure data model — no live data fetching is included.
 */
export interface Match {
  /** Unique match identifier. */
  id: string;
  /** Victory or defeat. */
  result: MatchResult;
  /** Match score, e.g. "13 - 9". */
  score: string;
  /** Map name, e.g. "Ascent". */
  map: string;
  /** Match date/time as an ISO string. */
  date: string;
  /** Number of kills. */
  kills: number;
  /** Number of deaths. */
  deaths: number;
  /** Number of assists. */
  assists: number;
  /** Optional combat score (ACS). */
  acs?: number;
  /** Optional agent name played. */
  agent?: string;
  /** Optional game mode, e.g. "Competitive", "Unrated". */
  mode?: string;
  /** Optional match duration in minutes. */
  durationMinutes?: number;
  /** Optional headshot percentage (0-100). */
  headshotPercent?: number;
  /** Optional bodyshot percentage (0-100). */
  bodyshotPercent?: number;
  /** Optional legshot percentage (0-100). */
  legshotPercent?: number;
  /** Optional Ranked Rating (RR) delta for competitive matches. */
  rrChange?: number;
  /** Optional multikill breakdown for the match. */
  multikills?: MatchMultikills;
  /** Optional primary/most-effective weapon name, e.g. "Vandal". */
  topWeapon?: string;
  /** Optional compact round-by-round events for timeline rendering. */
  roundEvents?: MatchRoundEvent[];
}

/** Alias for Match used in tracker/summary contexts. */
export type MatchRecord = Match;

