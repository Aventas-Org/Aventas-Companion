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
 * A single player's row in a 10-player match scoreboard.
 */
export interface MatchScoreboardRow {
  name: string;
  team: 'ally' | 'enemy';
  agent: string;
  rank: string;
  acs: number;
  kills: number;
  deaths: number;
  assists: number;
  firstBloods: number;
  plants: number;
  defuses: number;
  isSelf?: boolean;
}

/**
 * Per-act rank and RR progression summary.
 */
export interface ActRankEntry {
  act: string;
  peakTier: string;
  endTier: string;
  wins: number;
  netRr: number;
}

/**
 * Aggregated win-rate and K/D synergy with a party teammate.
 */
export interface DuoSynergyEntry {
  teammate: string;
  matches: number;
  wins: number;
  winRate: number;
  kd: number;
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
  /** Optional competitive act label, e.g. "V26 A5". */
  act?: string;
  /** Optional player rank tier at match time, e.g. "Ascendant 2". */
  rank?: string;
  /** Optional multikill breakdown for the match. */
  multikills?: MatchMultikills;
  /** Optional primary/most-effective weapon name, e.g. "Vandal". */
  topWeapon?: string;
  /** Optional compact round-by-round events for timeline rendering. */
  roundEvents?: MatchRoundEvent[];
  /** Optional 10-player match scoreboard (5 ally + 5 enemy). */
  scoreboard?: MatchScoreboardRow[];
  /** Optional Riot IDs of party/duo/squad teammates in this match. */
  partyMembers?: string[];
}

/** Alias for Match used in tracker/summary contexts. */
export type MatchRecord = Match;
