export type NavId =
  | 'overview'
  | 'live'
  | 'grind'
  | 'codex'
  | 'directory'
  | 'performance'
  | 'benchmark'
  | 'insights'
  | 'matches'
  | 'tournaments'
  | 'utilities'
  | 'profile'
  | 'statistics'
  | 'settings';

export interface NavItem {
  id: NavId;
  label: string;
  /** Whether the section is implemented. Disabled items are shown but not actionable. */
  enabled: boolean;
}

export const NAV_ITEMS: NavItem[] = [
  { id: 'overview', label: 'Overview', enabled: true },
  { id: 'live', label: 'Live Tracker', enabled: true },
  { id: 'grind', label: 'The Grind', enabled: true },
  { id: 'codex', label: 'Arsenal & Codex', enabled: true },
  { id: 'directory', label: 'Player Directory', enabled: true },
  { id: 'performance', label: 'Round Analysis', enabled: true },
  { id: 'benchmark', label: 'Benchmark', enabled: true },
  { id: 'insights', label: 'Insights', enabled: true },
  { id: 'matches', label: 'Matches', enabled: true },
  { id: 'tournaments', label: 'Tournaments', enabled: true },
  { id: 'utilities', label: 'Gaming Utilities', enabled: true },
  { id: 'profile', label: 'Riot ID Preview', enabled: true },
  { id: 'statistics', label: 'Statistics', enabled: true },
  { id: 'settings', label: 'Settings', enabled: true },
];
