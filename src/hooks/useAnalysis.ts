import { useEffect, useMemo, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useAventasAccount } from '../platform/AccountContext';
import { getDemoSession, SESSION_MATCH_COUNT } from '../services/analysisData';
import { filterRoundsByMatches, lastMatchIds } from '../services/analysisStats';
import { analyzeWindow, buildAnalysis, type AnalysisBundle } from '../services/analysisView';
import { getDemoMatches } from '../services/matchData';
import { mapCompanionToMatches, mapCompanionToSession } from '../services/riotMapper';
import type { AnalysisSession } from '../types/analysis';
import type { Match } from '../types/match';

export const ANALYSIS_SNAPSHOT_STORAGE_KEY = 'aventas.analysis.snapshot.v1';
const ANALYSIS_SNAPSHOT_EVENT = 'aventas:analysis-snapshot-updated';

export interface LiveAnalysisBundle extends AnalysisBundle {
  isLive: boolean;
  matches: Match[];
  loading: boolean;
}

interface AnalysisSnapshot {
  session: AnalysisSession;
  matches: Match[];
  isLive: boolean;
}

function isValidSnapshot(raw: unknown): raw is AnalysisSnapshot {
  if (!raw || typeof raw !== 'object') return false;
  const candidate = raw as Record<string, unknown>;
  if (typeof candidate.isLive !== 'boolean') return false;
  if (!Array.isArray(candidate.matches)) return false;
  const session = candidate.session as Record<string, unknown> | undefined;
  if (!session || typeof session !== 'object') return false;
  return (
    Boolean(session.player && typeof session.player === 'object') &&
    Boolean(session.aimProfile && typeof session.aimProfile === 'object') &&
    Array.isArray(session.matches) &&
    Array.isArray(session.rounds)
  );
}

function readAnalysisSnapshot(): AnalysisSnapshot | null {
  try {
    if (typeof localStorage === 'undefined') return null;
    const raw = localStorage.getItem(ANALYSIS_SNAPSHOT_STORAGE_KEY);
    if (!raw) return null;
    const parsed: unknown = JSON.parse(raw);
    return isValidSnapshot(parsed) ? parsed : null;
  } catch {
    return null;
  }
}

function writeAnalysisSnapshot(snapshot: AnalysisSnapshot): void {
  try {
    if (typeof localStorage === 'undefined') return;
    localStorage.setItem(ANALYSIS_SNAPSHOT_STORAGE_KEY, JSON.stringify(snapshot));
    if (typeof window !== 'undefined') {
      window.dispatchEvent(new Event(ANALYSIS_SNAPSHOT_EVENT));
    }
  } catch {
    /* storage unavailable */
  }
}

function buildBundleForSession(
  session: AnalysisSession,
  matches: Match[],
  isLive: boolean,
): LiveAnalysisBundle {
  const recentMatches = session.matches.slice(0, SESSION_MATCH_COUNT);
  const recentRounds = filterRoundsByMatches(
    session.rounds,
    lastMatchIds(session.matches, SESSION_MATCH_COUNT),
  );
  return {
    session,
    history: analyzeWindow(session, session.matches, session.rounds),
    recent: analyzeWindow(session, recentMatches, recentRounds),
    isLive,
    matches,
    loading: false,
  };
}

/**
 * Memoises the full analysis bundle. When signed in to Aventas, attempts to
 * fetch live companion matches and map them via `riotMapper.ts`, falling back
 * cleanly to the deterministic demo session when signed out or when no live
 * matches exist yet.
 */
export function useAnalysis(): LiveAnalysisBundle {
  const { phase, account } = useAventasAccount();
  const demoBundle = useMemo(() => buildAnalysis(), []);
  const demoMatches = useMemo(() => getDemoMatches('all'), []);

  const [liveState, setLiveState] = useState<{
    bundle: AnalysisBundle;
    matches: Match[];
  } | null>(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    if (phase === 'checking') return;
    if (phase !== 'signed-in' || !account) {
      setLiveState(null);
      setLoading(false);
      return;
    }

    let cancelled = false;
    setLoading(true);

    Promise.all([
      invoke<unknown>('desktop_companion_data', { endpoint: 'matches' }),
      invoke<unknown>('desktop_companion_data', { endpoint: 'profile' }).catch(() => null),
    ])
      .then(([matchesPayload, profilePayload]) => {
        if (cancelled) return;
        const mappedMatches = mapCompanionToMatches(matchesPayload);
        const session = mapCompanionToSession(matchesPayload, profilePayload);
        if (!session || mappedMatches.length === 0) {
          setLiveState(null);
          return;
        }
        const recentMatches = session.matches.slice(0, SESSION_MATCH_COUNT);
        const recentRounds = filterRoundsByMatches(
          session.rounds,
          lastMatchIds(session.matches, SESSION_MATCH_COUNT),
        );
        setLiveState({
          bundle: {
            session,
            history: analyzeWindow(session, session.matches, session.rounds),
            recent: analyzeWindow(session, recentMatches, recentRounds),
          },
          matches: mappedMatches,
        });
      })
      .catch(() => {
        if (!cancelled) setLiveState(null);
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });

    return () => {
      cancelled = true;
    };
  }, [phase, account]);

  const result = useMemo(
    () =>
      liveState
        ? {
            ...liveState.bundle,
            isLive: true,
            matches: liveState.matches,
            loading,
          }
        : {
            ...demoBundle,
            isLive: false,
            matches: demoMatches,
            loading,
          },
    [demoBundle, demoMatches, liveState, loading],
  );

  useEffect(() => {
    if (phase === 'checking' || loading) return;
    const snapshot: AnalysisSnapshot = {
      session: result.session,
      matches: result.matches,
      isLive: result.isLive,
    };
    if (typeof window !== 'undefined' && typeof window.requestIdleCallback === 'function') {
      const idleId = window.requestIdleCallback(() => {
        writeAnalysisSnapshot(snapshot);
      });
      return () => window.cancelIdleCallback(idleId);
    }
    const timerId = setTimeout(() => {
      writeAnalysisSnapshot(snapshot);
    }, 0);
    return () => clearTimeout(timerId);
  }, [phase, loading, result.session, result.matches, result.isLive]);

  return result;
}

/**
 * Standalone analysis hook for the overlay window, which renders outside
 * `AccountProvider`. Reads the latest snapshot persisted by `useAnalysis`,
 * syncs across windows via `storage` events, and falls back to the demo
 * session without calling `useAventasAccount()` or `invoke()`.
 */
export function useOverlayAnalysis(): LiveAnalysisBundle {
  const [snapshot, setSnapshot] = useState<AnalysisSnapshot | null>(() => readAnalysisSnapshot());

  useEffect(() => {
    if (typeof window === 'undefined') return;
    const sync = () => {
      setSnapshot(readAnalysisSnapshot());
    };
    const onStorage = (event: StorageEvent) => {
      if (event.key === null || event.key === ANALYSIS_SNAPSHOT_STORAGE_KEY) {
        sync();
      }
    };
    window.addEventListener('storage', onStorage);
    window.addEventListener(ANALYSIS_SNAPSHOT_EVENT, sync);
    return () => {
      window.removeEventListener('storage', onStorage);
      window.removeEventListener(ANALYSIS_SNAPSHOT_EVENT, sync);
    };
  }, []);

  return useMemo(() => {
    if (snapshot) {
      return buildBundleForSession(snapshot.session, snapshot.matches, snapshot.isLive);
    }
    return buildBundleForSession(getDemoSession(), getDemoMatches('all'), false);
  }, [snapshot]);
}
