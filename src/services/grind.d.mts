export type GrindResult = 'victory' | 'defeat' | 'draw';
export interface GrindMatch {
  id: string; playedAt: number; result: GrindResult;
  kills: number; deaths: number; assists: number;
  acs: number | null; adr: number | null; headshotPercent: number | null;
  map: string | null; agent: string | null;
}
export interface ScoredMatch extends GrindMatch { score: number; grade: string; xp: number }
export interface LevelState { level: number; into: number; needed: number; progress: number }
export interface Mission { id: string; title: string; target: number; xp: number; value: number; done: boolean }
export interface Badge { id: string; name: string; detail: string; value: number; tier: number; tierName: string; next: number | null; progress: number }
export interface Record_ { value: number; match: ScoredMatch }
export interface Grind {
  matches: number; totalXp: number; level: LevelState;
  form: { score: number | null; previousScore: number | null; lastTen: Array<{ id: string; result: GrindResult; score: number; grade: string }> };
  streaks: { days: number; playedToday: boolean; wins: number; bestWins: number; bestDays: number };
  missions: Mission[]; weekEndsAt: number; badges: Badge[];
  records: { score: Record_ | null; acs: Record_ | null; kills: Record_ | null; headshotPercent: Record_ | null; adr: Record_ | null };
  session: { games: number; wins: number; losses: number; xp: number; score: number | null; bestGrade: string; endedAt: number } | null;
  history: ScoredMatch[];
}
export function normalizeMatches(rows: unknown): GrindMatch[];
export function matchScore(match: GrindMatch): number;
export function scoreGrade(score: number): string;
export function xpForLevel(level: number): number;
export function levelFromXp(total: number): LevelState;
export function weekStart(now: number): number;
export function buildGrind(rows: unknown, now: number): Grind;
