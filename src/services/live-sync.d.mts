import type { GrindMatch } from './grind.d.mts';
export interface LiveGame {
  phase: 'offline' | 'menus' | 'pregame' | 'ingame';
  map: string | null;
  queue: string | null;
  allyScore: number | null;
  enemyScore: number | null;
  agent?: string | null;
  provisioningFlow?: string | null;
  matchmaking?: boolean;
}
export function matchJustEnded(previous: string | null, next: string): boolean;
export function newestMatch(rows: unknown): GrindMatch | null;
export function mapLabel(path: string | null): string | null;
export function queueLabel(queue: string | null): string | null;
export function matchToast(match: GrindMatch): { title: string; body: string };
