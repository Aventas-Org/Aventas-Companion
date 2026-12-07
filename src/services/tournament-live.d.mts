export function subscribeTournamentUpdates(options: {
  url: string;
  refresh: () => Promise<unknown> | void;
  onMode?: (mode: 'connecting' | 'live' | 'polling') => void;
}): () => void;
