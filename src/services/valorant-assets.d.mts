export const ASSET_CDN: string;
export function assetKey(name: string | null | undefined): string;
export interface AgentArt {
  name: string;
  icon: string | null;
  small: string | null;
  portrait: string | null;
  background: string | null;
  gradient: string[];
  role: string | null;
  roleIcon: string | null;
}
export interface TierArt {
  name: string;
  icon: string | null;
  color: string | null;
}
export interface MapCallout {
  regionName?: string;
  superRegionName?: string;
  location?: { x: number; y: number };
}
export interface MapArt {
  name: string;
  banner: string | null;
  splash: string | null;
  minimap: string;
  callouts: MapCallout[];
}
export interface AssetIndex {
  agents: Record<string, AgentArt>;
  tiers: Record<string, TierArt>;
  maps?: Record<string, MapArt>;
  fetchedAt: number;
}
export function buildAssetIndex(
  agentsPayload: unknown,
  tiersPayload: unknown,
  mapsPayload?: unknown,
): AssetIndex;
export function mapArt(index: AssetIndex | null, map: string | null | undefined): MapArt | null;
export function agentArt(
  index: AssetIndex | null,
  agent: string | null | undefined,
): AgentArt | null;
export function rankArt(
  index: AssetIndex | null,
  rank: { tier: string; division: number; radiant?: boolean } | null | undefined,
): TierArt | null;
export function roleArt(index: AssetIndex | null, role: string): string | null;
export function loadAssetIndex(
  fetchJson: (path: '/v1/agents' | '/v1/competitivetiers' | '/v1/maps') => Promise<unknown>,
  now: number,
): Promise<AssetIndex | null>;
