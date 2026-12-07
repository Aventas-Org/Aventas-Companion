import { useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import {
  isPermissionGranted,
  requestPermission,
  sendNotification,
} from '@tauri-apps/plugin-notification';
import { storedPref } from './desktopPrefs';
import {
  mapLabel,
  matchJustEnded,
  matchToast,
  newestMatch,
  queueLabel,
  type LiveGame,
} from '../services/live-sync.mjs';

/** Pages listen for this to reload after a new match is synced. */
export const MATCHES_UPDATED = 'aventas:matches-updated';
/** The website needs a moment to ingest a finished match; check a few times. */
const SYNC_DELAYS_MS = [45_000, 120_000, 300_000];

/** Settings → Notifications → "Post-match summary alerts". */
function matchNotificationsEnabled(): boolean {
  return storedPref('notifyMatchSummary', true);
}

async function notify(title: string, body: string) {
  if (!matchNotificationsEnabled()) return;
  try {
    let granted = await isPermissionGranted();
    if (!granted) granted = (await requestPermission()) === 'granted';
    if (granted) sendNotification({ title, body });
  } catch {
    /* not running in the desktop shell */
  }
}

async function latestMatchId(): Promise<string | null> {
  const data = await invoke<Record<string, unknown>>('desktop_companion_data', {
    endpoint: 'matches',
  });
  if (data.offline) return null;
  return newestMatch(data.matches)?.id ?? null;
}

/**
 * Polls the local Riot Client for the player's own game state. When a match
 * ends it re-checks the website until the new match lands, then reloads the
 * open page and shows a Windows notification with the result.
 */
export function useLiveGame(signedIn: boolean): LiveGame | null {
  const [game, setGame] = useState<LiveGame | null>(null);
  const previous = useRef<string | null>(null);
  const known = useRef<string | null>(null);
  const timers = useRef<number[]>([]);

  // Remember the newest synced match so a "new" one can be told apart.
  useEffect(() => {
    known.current = null;
    if (signedIn)
      latestMatchId()
        .then((id) => {
          known.current = id;
        })
        .catch(() => {});
  }, [signedIn]);

  useEffect(() => {
    let alive = true;
    let timer = 0;
    const clearSync = () => {
      timers.current.forEach((id) => window.clearTimeout(id));
      timers.current = [];
    };

    const checkForNewMatch = async () => {
      try {
        const data = await invoke<Record<string, unknown>>('desktop_companion_data', {
          endpoint: 'matches',
        });
        if (data.offline) return;
        const match = newestMatch(data.matches);
        if (!match || match.id === known.current) return;
        known.current = match.id;
        clearSync();
        window.dispatchEvent(new Event(MATCHES_UPDATED));
        const toast = matchToast(match);
        await notify(toast.title, toast.body);
      } catch {
        /* try again on the next scheduled check */
      }
    };

    const poll = async () => {
      let next: LiveGame;
      try {
        next = await invoke<LiveGame>('live_game_state');
      } catch {
        next = { phase: 'offline', map: null, queue: null, allyScore: null, enemyScore: null };
      }
      if (!alive) return;
      setGame(next);
      if (signedIn && matchJustEnded(previous.current, next.phase)) {
        clearSync();
        timers.current = SYNC_DELAYS_MS.map((delay) =>
          window.setTimeout(() => void checkForNewMatch(), delay),
        );
      }
      previous.current = next.phase;
      // Faster while playing so the score stays fresh.
      timer = window.setTimeout(
        () => void poll(),
        next.phase === 'ingame' || next.phase === 'pregame' ? 5_000 : 15_000,
      );
    };
    void poll();
    return () => {
      alive = false;
      window.clearTimeout(timer);
      clearSync();
    };
  }, [signedIn]);

  return game;
}

/** Compact live-match strip for the top bar. Hidden outside a match. */
export function LiveStrip({ game }: { game: LiveGame | null }) {
  if (!game || (game.phase !== 'ingame' && game.phase !== 'pregame')) return null;
  const map = mapLabel(game.map);
  const queue = queueLabel(game.queue);
  const score = game.phase === 'ingame' && game.allyScore != null && game.enemyScore != null;
  return (
    <div
      className="live-strip flex items-center gap-2 rounded-md border border-line px-3 py-1.5 text-[12px]"
      role="status"
      aria-live="polite"
    >
      <span className="a-status-dot text-loss" aria-hidden="true" />
      <span className="font-semibold text-ink">
        {game.phase === 'pregame' ? 'Agent select' : 'Live'}
      </span>
      {[queue, map].filter(Boolean).map((part) => (
        <span key={part} className="text-ink-muted">
          · {part}
        </span>
      ))}
      {game.agent && <span className="text-ink-muted">· {game.agent}</span>}
      {score && (
        <span className="tr-num ml-1 text-ink">
          <span className={game.allyScore! >= game.enemyScore! ? 'text-win' : 'text-loss'}>
            {game.allyScore}
          </span>
          <span className="text-ink-muted"> – </span>
          {game.enemyScore}
        </span>
      )}
    </div>
  );
}

/** Re-run a page's data load when a new match has been synced. */
export function useOnMatchesUpdated(reload: () => void) {
  const latest = useRef(reload);
  latest.current = reload;
  useEffect(() => {
    const listener = () => latest.current();
    window.addEventListener(MATCHES_UPDATED, listener);
    return () => window.removeEventListener(MATCHES_UPDATED, listener);
  }, []);
}
