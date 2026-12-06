/** The native layer marks responses served from the on-disk cache with
 * `offline: { savedAt }` when the website cannot be reached. */
export function offlineSince(data: unknown): number | null {
  if (!data || typeof data !== 'object') return null;
  const marker = (data as Record<string, unknown>).offline;
  if (!marker || typeof marker !== 'object') return null;
  const saved = (marker as Record<string, unknown>).savedAt;
  return typeof saved === 'number' && saved > 0 ? saved : null;
}

export function offlineLabel(savedAt: number, now = Date.now()): string {
  const minutes = Math.max(0, Math.round((now - savedAt) / 60000));
  if (minutes < 1) return 'Offline · synced just now';
  if (minutes < 60) return `Offline · synced ${minutes} min ago`;
  const hours = Math.round(minutes / 60);
  if (hours < 48) return `Offline · synced ${hours} h ago`;
  return `Offline · synced ${Math.round(hours / 24)} days ago`;
}
