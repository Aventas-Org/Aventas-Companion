export const COMPETITIVE_MAPS: readonly string[];

export interface AgentMapRecommendation {
  agent: string;
  role: string;
  matches: number;
  wins: number;
  losses: number;
  draws: number;
  winRate: number;
  kd: number;
  acs: number | null;
  kills: number;
  deaths: number;
  assists: number;
}

export interface MapAdvisorResult {
  map: string | null;
  totalMatches: number;
  recommendations: AgentMapRecommendation[];
}

export interface MapAdvisorOptions {
  limit?: number;
  minMatches?: number;
}

export function normalizeMapName(mapName: string | null | undefined): string | null;

export function adviseAgentsForMap(
  matches: unknown,
  mapName: string | null | undefined,
  options?: MapAdvisorOptions,
): MapAdvisorResult;
