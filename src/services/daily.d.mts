import type { RankState } from './grind.d.mts';
export interface ModeOption {
  id: string;
  label: string;
  games: number;
}
export function listModes(rows: unknown): ModeOption[];
export function filterByMode(rows: unknown, mode: string): unknown[];
export function readPeak(profile: unknown): (RankState & { when: string | null }) | null;
export function checkIn(
  days: unknown,
  now: number,
  tzOffsetMin?: number,
): { days: string[]; today: string; streak: number; best: number; isNew: boolean };
