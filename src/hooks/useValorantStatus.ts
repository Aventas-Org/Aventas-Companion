import { useEffect, useState } from 'react';
import { checkValorantProcess, type ValorantProcessResponse } from '../services/gameStatus';

/** Refresh interval in milliseconds (5 seconds). */
const REFRESH_INTERVAL_MS = 5000;

/** Internal state for the hook. */
type ValorantStatusState =
  { phase: 'loading' } | { phase: 'ready'; response: ValorantProcessResponse } | { phase: 'error' };

/**
 * Hook that periodically checks the VALORANT game process status.
 * - Runs an initial check on mount.
 * - Refreshes every 5 seconds while the component is mounted.
 * - Cleans up the interval on unmount.
 * - Returns a discriminated union for loading/ready/error states.
 */
export function useValorantStatus(): ValorantStatusState {
  const [state, setState] = useState<ValorantStatusState>({ phase: 'loading' });

  useEffect(() => {
    let cancelled = false;
    let intervalId: number | null = null;

    const runCheck = async () => {
      try {
        const response = await checkValorantProcess();
        if (!cancelled) {
          setState((prev) => {
            if (
              prev.phase === 'ready' &&
              prev.response.status === response.status &&
              prev.response.processName === response.processName
            ) {
              return prev;
            }
            return { phase: 'ready', response };
          });
        }
      } catch {
        if (!cancelled) {
          setState((prev) => (prev.phase === 'error' ? prev : { phase: 'error' }));
        }
      }
    };

    const stopPolling = () => {
      if (intervalId !== null) {
        window.clearInterval(intervalId);
        intervalId = null;
      }
    };

    const startPolling = () => {
      stopPolling();
      intervalId = window.setInterval(() => {
        if (typeof document !== 'undefined' && document.hidden) return;
        void runCheck();
      }, REFRESH_INTERVAL_MS);
    };

    const onVisibilityChange = () => {
      if (document.hidden) {
        stopPolling();
      } else {
        void runCheck();
        startPolling();
      }
    };

    // Initial check
    void runCheck();

    // Periodic refresh while visible
    if (typeof document === 'undefined' || !document.hidden) {
      startPolling();
    }

    if (typeof document !== 'undefined') {
      document.addEventListener('visibilitychange', onVisibilityChange);
    }

    // Cleanup on unmount
    return () => {
      cancelled = true;
      stopPolling();
      if (typeof document !== 'undefined') {
        document.removeEventListener('visibilitychange', onVisibilityChange);
      }
    };
  }, []);

  return state;
}
