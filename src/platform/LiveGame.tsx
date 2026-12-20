import { useCallback, useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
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
import { useValorantAssets } from '../hooks/useValorantAssets';
import { AgentFace } from '../components/ValorantGrind';

/** Pages listen for this to reload after a new match is synced. */
export const MATCHES_UPDATED = 'aventas:matches-updated';
/** Fired when a live match finishes or when its synced stats arrive. */
export const POST_MATCH_RECAP_EVENT = 'aventas:post-match-recap';
/** The website needs a moment to ingest a finished match; check a few times. */
const SYNC_DELAYS_MS = [45_000, 120_000, 300_000];

export interface PostMatchRecapData {
  id: string;
  status: 'syncing' | 'ready';
  result: 'victory' | 'defeat' | 'draw' | null;
  map: string | null;
  queue: string | null;
  agent: string | null;
  allyScore: number | null;
  enemyScore: number | null;
  kills: number | null;
  deaths: number | null;
  assists: number | null;
  acs: number | null;
  adr: number | null;
  headshotPercent: number | null;
  rrChange: number | null;
  endedAt: number;
}

function emitPostMatchRecap(detail: PostMatchRecapData) {
  try {
    window.dispatchEvent(new CustomEvent<PostMatchRecapData>(POST_MATCH_RECAP_EVENT, { detail }));
  } catch {
    /* ignore */
  }
}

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

function isSameLiveGame(a: LiveGame | null, b: LiveGame): boolean {
  if (!a) return false;
  return (
    a.phase === b.phase &&
    a.map === b.map &&
    a.queue === b.queue &&
    a.allyScore === b.allyScore &&
    a.enemyScore === b.enemyScore &&
    a.agent === b.agent &&
    a.provisioningFlow === b.provisioningFlow &&
    a.matchmaking === b.matchmaking
  );
}

function extractLiveGamePayload(payload: unknown): LiveGame | null {
  if (!payload || typeof payload !== 'object') return null;
  const candidate = payload as Record<string, unknown>;
  if (typeof candidate.phase === 'string') {
    return candidate as unknown as LiveGame;
  }
  const nested = candidate.game;
  if (
    nested &&
    typeof nested === 'object' &&
    typeof (nested as Record<string, unknown>).phase === 'string'
  ) {
    return nested as LiveGame;
  }
  return null;
}

const FALLBACK_POLL_MS = 60_000;

/**
 * Subscribes to native `"live-game-changed"` events from the backend presence
 * loop (with an initial read and slow 60s fallback). When a match ends it
 * re-checks the website until the new match lands, then reloads the open page
 * and shows a Windows notification with the result.
 */
export function useLiveGame(signedIn: boolean): LiveGame | null {
  const [game, setGame] = useState<LiveGame | null>(null);
  const previous = useRef<string | null>(null);
  const lastInGame = useRef<LiveGame | null>(null);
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
    let unlisten: (() => void) | undefined;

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
        const snap = lastInGame.current;
        emitPostMatchRecap({
          id: match.id,
          status: 'ready',
          result: match.result,
          map: match.map ?? mapLabel(snap?.map ?? null),
          queue: match.mode ?? queueLabel(snap?.queue ?? null),
          agent: match.agent ?? snap?.agent ?? null,
          allyScore: snap?.allyScore ?? null,
          enemyScore: snap?.enemyScore ?? null,
          kills: match.kills,
          deaths: match.deaths,
          assists: match.assists,
          acs: match.acs,
          adr: match.adr,
          headshotPercent: match.headshotPercent,
          rrChange: match.rrChange,
          endedAt: match.playedAt || Date.now(),
        });
        const toast = matchToast(match);
        await notify(toast.title, toast.body);
      } catch {
        /* try again on the next scheduled check */
      }
    };

    const applyNext = (next: LiveGame) => {
      if (!alive) return;
      setGame((prev) => (isSameLiveGame(prev, next) ? prev : next));
      if (next.phase === 'ingame') {
        lastInGame.current = next;
      }
      if (matchJustEnded(previous.current, next.phase)) {
        const snap = lastInGame.current;
        const endedAt = Date.now();
        const provisionalResult =
          snap?.allyScore != null && snap?.enemyScore != null
            ? snap.allyScore > snap.enemyScore
              ? 'victory'
              : snap.allyScore < snap.enemyScore
                ? 'defeat'
                : 'draw'
            : null;
        emitPostMatchRecap({
          id: `live-${endedAt}`,
          status: signedIn ? 'syncing' : 'ready',
          result: provisionalResult,
          map: mapLabel(snap?.map ?? null),
          queue: queueLabel(snap?.queue ?? null),
          agent: snap?.agent ?? null,
          allyScore: snap?.allyScore ?? null,
          enemyScore: snap?.enemyScore ?? null,
          kills: null,
          deaths: null,
          assists: null,
          acs: null,
          adr: null,
          headshotPercent: null,
          rrChange: null,
          endedAt,
        });
        if (signedIn) {
          clearSync();
          timers.current = SYNC_DELAYS_MS.map((delay) =>
            window.setTimeout(() => void checkForNewMatch(), delay),
          );
        }
      }
      previous.current = next.phase;
    };

    const fetchState = async () => {
      let next: LiveGame;
      try {
        next = await invoke<LiveGame>('live_game_state');
      } catch {
        next = { phase: 'offline', map: null, queue: null, allyScore: null, enemyScore: null };
      }
      applyNext(next);
    };

    const scheduleFallback = () => {
      window.clearTimeout(timer);
      timer = window.setTimeout(() => {
        void fetchState().finally(() => {
          if (alive) scheduleFallback();
        });
      }, FALLBACK_POLL_MS);
    };

    listen<unknown>('live-game-changed', ({ payload }) => {
      if (!alive) return;
      const parsed = extractLiveGamePayload(payload);
      if (parsed) {
        applyNext(parsed);
      } else {
        void fetchState();
      }
      scheduleFallback();
    })
      .then((stop) => {
        if (!alive) stop();
        else unlisten = stop;
      })
      .catch(() => {});

    void fetchState().finally(() => {
      if (alive) scheduleFallback();
    });

    return () => {
      alive = false;
      window.clearTimeout(timer);
      unlisten?.();
      clearSync();
    };
  }, [signedIn]);

  return game;
}

/** Subscribes to Post-Match Recap triggers emitted when a live match finishes. */
export function usePostMatchRecap() {
  const [recap, setRecap] = useState<PostMatchRecapData | null>(null);

  useEffect(() => {
    const onRecap = (event: Event) => {
      const detail = (event as CustomEvent<PostMatchRecapData>).detail;
      if (detail) setRecap(detail);
    };
    window.addEventListener(POST_MATCH_RECAP_EVENT, onRecap);
    return () => window.removeEventListener(POST_MATCH_RECAP_EVENT, onRecap);
  }, []);

  const dismissRecap = useCallback(() => {
    setRecap(null);
  }, []);

  return { recap, dismissRecap };
}

/** Slide-over Post-Match Recap drawer shown when a live match finishes. */
export function PostMatchRecapDrawer({
  recap,
  onDismiss,
  onViewMatches,
}: {
  recap: PostMatchRecapData | null;
  onDismiss: () => void;
  onViewMatches?: () => void;
}) {
  const art = useValorantAssets();

  useEffect(() => {
    if (!recap) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        event.preventDefault();
        onDismiss();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [recap, onDismiss]);

  if (!recap) return null;

  const resultLabel =
    recap.result === 'victory'
      ? 'Victory'
      : recap.result === 'defeat'
        ? 'Defeat'
        : recap.result === 'draw'
          ? 'Draw'
          : 'Match Finished';
  const resultColor =
    recap.result === 'victory'
      ? 'text-win border-win/30 bg-win/10'
      : recap.result === 'defeat'
        ? 'text-loss border-loss/30 bg-loss/10'
        : 'text-warn border-warn/30 bg-warn/10';

  const hasKda = recap.kills != null && recap.deaths != null && recap.assists != null;
  const kdRatio =
    hasKda && recap.deaths! > 0
      ? (recap.kills! / recap.deaths!).toFixed(2)
      : hasKda
        ? recap.kills!.toFixed(2)
        : null;

  return (
    <div
      className="fixed inset-0 z-50 flex justify-end bg-[#020508]/65 backdrop-blur-[4px]"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) onDismiss();
      }}
    >
      <section
        role="dialog"
        aria-modal="true"
        aria-labelledby="post-match-recap-title"
        className="flex h-full w-full max-w-md flex-col justify-between border-l border-white/[0.08] bg-[#090D14] p-6 shadow-2xl"
      >
        <div className="space-y-5 overflow-y-auto pr-1">
          <div className="flex items-start justify-between gap-3">
            <div>
              <p className="text-[10px] font-semibold uppercase tracking-[0.14em] text-ink-muted">
                Post-Match Recap
              </p>
              <h2
                id="post-match-recap-title"
                className="mt-1 font-display text-lg font-semibold text-ink"
              >
                {recap.map ?? 'Recent Match'}
                {recap.queue ? ` · ${recap.queue}` : ''}
              </h2>
            </div>
            <button
              type="button"
              onClick={onDismiss}
              aria-label="Dismiss post-match recap"
              className="rounded-lg border border-white/[0.08] bg-white/[0.03] px-2.5 py-1 text-xs font-medium text-ink-muted transition-colors hover:border-white/20 hover:text-ink"
            >
              ✕
            </button>
          </div>

          <div className="flex items-center justify-between gap-3 rounded-xl border border-white/[0.07] bg-[#101622] p-4">
            <div className="flex items-center gap-3">
              {recap.agent && <AgentFace agent={recap.agent} art={art} size={40} />}
              <div>
                <span
                  className={`inline-flex items-center rounded-md border px-2 py-0.5 text-[11px] font-semibold ${resultColor}`}
                >
                  {resultLabel}
                </span>
                {recap.agent && (
                  <p className="mt-1 text-xs font-medium text-ink-muted">{recap.agent}</p>
                )}
              </div>
            </div>
            {recap.allyScore != null && recap.enemyScore != null && (
              <div className="text-right">
                <p className="text-[10px] uppercase tracking-wider text-ink-muted">Score</p>
                <p className="tr-num font-display text-xl font-bold text-ink">
                  <span className={recap.allyScore >= recap.enemyScore ? 'text-win' : 'text-loss'}>
                    {recap.allyScore}
                  </span>
                  <span className="text-ink-muted"> – </span>
                  <span>{recap.enemyScore}</span>
                </p>
              </div>
            )}
          </div>

          {recap.status === 'syncing' && (
            <div className="flex items-center gap-2.5 rounded-lg border border-info/25 bg-info/10 px-3.5 py-2.5 text-xs text-info">
              <span className="size-2 animate-pulse rounded-full bg-info" aria-hidden="true" />
              <span>Syncing full match stats from Aventas…</span>
            </div>
          )}

          {hasKda ? (
            <div className="grid grid-cols-2 gap-3">
              <div className="rounded-xl border border-white/[0.07] bg-[#101622] p-3.5">
                <p className="text-[10px] uppercase tracking-wider text-ink-muted">K / D / A</p>
                <p className="tr-num mt-1 text-base font-semibold text-ink">
                  {recap.kills} / {recap.deaths} / {recap.assists}
                </p>
                {kdRatio && <p className="mt-0.5 text-[11px] text-ink-muted">{kdRatio} K/D</p>}
              </div>

              <div className="rounded-xl border border-white/[0.07] bg-[#101622] p-3.5">
                <p className="text-[10px] uppercase tracking-wider text-ink-muted">Combat Score</p>
                <p className="tr-num mt-1 text-base font-semibold text-ink">
                  {recap.acs != null ? `${Math.round(recap.acs)} ACS` : '--'}
                </p>
                {recap.adr != null && (
                  <p className="mt-0.5 text-[11px] text-ink-muted">{Math.round(recap.adr)} ADR</p>
                )}
              </div>

              <div className="rounded-xl border border-white/[0.07] bg-[#101622] p-3.5">
                <p className="text-[10px] uppercase tracking-wider text-ink-muted">Headshot %</p>
                <p className="tr-num mt-1 text-base font-semibold text-ink">
                  {recap.headshotPercent != null ? `${Math.round(recap.headshotPercent)}%` : '--'}
                </p>
              </div>

              <div className="rounded-xl border border-white/[0.07] bg-[#101622] p-3.5">
                <p className="text-[10px] uppercase tracking-wider text-ink-muted">Rank Delta</p>
                <p
                  className={`tr-num mt-1 text-base font-semibold ${
                    recap.rrChange == null
                      ? 'text-ink'
                      : recap.rrChange >= 0
                        ? 'text-win'
                        : 'text-loss'
                  }`}
                >
                  {recap.rrChange != null
                    ? `${recap.rrChange > 0 ? '+' : ''}${recap.rrChange} RR`
                    : '--'}
                </p>
              </div>
            </div>
          ) : (
            <div className="rounded-xl border border-white/[0.07] bg-[#101622] p-4 text-xs leading-relaxed text-ink-muted">
              {recap.status === 'syncing'
                ? 'Your match just ended. Detailed K/D/A, ACS, and RR delta will populate automatically once ingestion finishes.'
                : 'Sign in with your Aventas account to sync full post-match K/D/A, ACS, and RR progression.'}
            </div>
          )}
        </div>

        <div className="mt-6 flex items-center justify-end gap-2.5 border-t border-white/[0.07] pt-4">
          <button
            type="button"
            onClick={onDismiss}
            className="rounded-[8px] border border-white/[0.08] bg-white/[0.03] px-3.5 py-2 text-xs font-medium text-ink-muted transition-colors hover:border-white/20 hover:text-ink"
          >
            Dismiss
          </button>
          {onViewMatches && (
            <button
              type="button"
              onClick={() => {
                onViewMatches();
                onDismiss();
              }}
              className="a-button a-button-primary"
            >
              View Match History
            </button>
          )}
        </div>
      </section>
    </div>
  );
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
