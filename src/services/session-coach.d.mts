export type CoachTone = 'idle' | 'go' | 'warn' | 'stop';
export interface TimeBlock {
  label: string;
  games: number;
  winRate: number | null;
  score: number | null;
}
export interface SessionCoach {
  live: boolean;
  games: number;
  wins: number;
  losses: number;
  netRR: number | null;
  form: number[];
  baseline: number | null;
  tilt: number;
  signals: string[];
  verdict: { tone: CoachTone; label: string; text: string };
  sweetSpot: number | null;
  blocks: TimeBlock[];
  bestBlock: string | null;
  worstBlock: string | null;
}
export const SESSION_GAP_MS: number;
export function splitSessions<T extends { playedAt: number }>(ms: T[]): T[][];
export function buildSessionCoach(rows: unknown, now: number, tzOffsetMin?: number): SessionCoach;
