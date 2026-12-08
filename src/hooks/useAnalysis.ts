import { useEffect, useMemo, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useAventasAccount } from '../platform/AccountContext';
import { SESSION_MATCH_COUNT } from '../services/analysisData';
import { filterRoundsByMatches, lastMatchIds } from '../services/analysisStats';
import { analyzeWindow, buildAnalysis, type AnalysisBundle } from '../services/analysisView';
import { getDemoMatches } from '../services/matchData';
import { mapCompanionToMatches, mapCompanionToSession } from '../services/riotMapper';
import type { Match } from '../types/match';

export interface LiveAnalysisBundle extends AnalysisBundle {
  isLive: boolean;
  matches: Match[];
  loading: boolean;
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

  return useMemo(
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
}
