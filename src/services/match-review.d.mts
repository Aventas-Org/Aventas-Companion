export interface ReviewMetric {
  key: string;
  label: string;
  unit: string;
  value: number | null;
  baseline: number | null;
  delta: number | null;
  good: string;
  bad: string;
}
export interface ReviewPoint {
  label: string;
  delta: number | null;
  note: string;
}
export interface ReviewContext {
  games: number;
  winRate: number;
  score: number | null;
}
export interface MatchReview {
  id: string;
  map: string | null;
  agent: string | null;
  role: string;
  result: 'victory' | 'defeat' | 'draw';
  playedAt: number;
  rrChange: number | null;
  kills: number;
  deaths: number;
  assists: number;
  score: number;
  grade: string;
  baselineScore: number | null;
  percentile: number | null;
  sample: number;
  verdict: string;
  metrics: ReviewMetric[];
  strengths: ReviewPoint[];
  focus: ReviewPoint[];
  goal: string;
  agentContext: ReviewContext | null;
  mapContext: ReviewContext | null;
}
export function reviewMatch(rows: unknown, matchId: string): MatchReview | null;
