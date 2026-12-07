import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { SectionCard } from './SectionCard';
import { isDesktopShell } from '../services/overlayWindow';

interface PresenceConfig {
  enabled: boolean;
  applicationId: string;
}
interface PresenceStatus {
  config: PresenceConfig;
  status: string;
  details: string | null;
  description: string | null;
}
const STATUS: Record<string, string> = {
  starting: 'Connecting…',
  connected: 'Connected to Discord',
  disabled: 'Activity sharing is off',
  not_configured: 'Discord Application ID needs to be configured',
  waiting_for_discord: 'Waiting for Discord desktop — open it or restart it to reconnect',
  waiting_for_game: 'Waiting for VALORANT',
  unsupported: 'Available in the Windows companion',
};

export function DiscordPresenceCard() {
  const [presence, setPresence] = useState<PresenceStatus | null>(null);
  const [applicationId, setApplicationId] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const desktop = isDesktopShell();
  useEffect(() => {
    if (!desktop) return;
    let active = true;
    let timer = 0;
    let initialized = false;
    const read = async () => {
      try {
        const next = await invoke<PresenceStatus>('discord_presence_status');
        if (!active) return;
        setPresence(next);
        if (!initialized) {
          setApplicationId(next.config.applicationId);
          initialized = true;
        }
      } catch {
        if (active) setError('Could not read Discord status. Restart Companion and try again.');
      }
      if (active) timer = window.setTimeout(() => void read(), 2000);
    };
    void read();
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [desktop]);

  async function save(config: PresenceConfig) {
    setBusy(true);
    setError('');
    try {
      setPresence(await invoke<PresenceStatus>('set_discord_presence', { config }));
    } catch (err) {
      setError(typeof err === 'string' ? err : 'Could not save Discord settings.');
    } finally {
      setBusy(false);
    }
  }

  return (
    <SectionCard
      title="Discord activity"
      subtitle="Share your VALORANT match while Companion runs in the system tray."
    >
      <label className="flex items-center gap-3 text-sm text-ink">
        <input
          type="checkbox"
          checked={presence?.config.enabled ?? false}
          disabled={!presence || busy}
          onChange={(event) =>
            presence && void save({ ...presence.config, enabled: event.target.checked })
          }
        />
        Show my game on Discord
      </label>
      <p role="status" className="mt-3 text-sm text-ink-muted">
        {desktop
          ? (STATUS[presence?.status ?? 'starting'] ?? 'Connecting…')
          : 'Available in the Windows companion'}
      </p>
      {presence?.details && (
        <p className="mt-2 text-sm text-ink">
          {presence.details}
          <br />
          {presence.description}
        </p>
      )}
      <p className="mt-3 text-xs text-ink-muted">
        Shows mode, map, match phase, team score and your agent when available. Discord desktop must
        be running with activity sharing enabled. Agent selection is read for your own player; no
        opponent details are shared.
      </p>
      {desktop && presence && (
        <details
          className="mt-4 text-xs text-ink-muted"
          open={presence.status === 'not_configured' ? true : undefined}
        >
          <summary className="cursor-pointer">Discord application setup</summary>
          <label htmlFor="discord-application-id" className="mt-3 block">
            Application ID
          </label>
          <div className="mt-2 flex gap-2">
            <input
              id="discord-application-id"
              inputMode="numeric"
              autoComplete="off"
              maxLength={20}
              value={applicationId}
              onChange={(event) => setApplicationId(event.target.value)}
              className="min-w-0 flex-1 rounded border border-line bg-app px-3 py-2 text-ink"
            />
            <button
              type="button"
              disabled={busy}
              onClick={() => void save({ ...presence.config, applicationId })}
              className="rounded border border-line px-3 py-2 text-ink disabled:opacity-50"
            >
              Save
            </button>
          </div>
          <p className="mt-2">
            Use the public Application ID from the Aventas Discord application. Never enter a bot
            token or password.
          </p>
        </details>
      )}
      {error && (
        <p role="alert" className="mt-3 text-sm text-loss">
          {error}
        </p>
      )}
    </SectionCard>
  );
}
