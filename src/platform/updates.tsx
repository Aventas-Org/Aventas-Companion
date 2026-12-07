import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useRef,
  useState,
  type ReactNode,
} from 'react';
import { check, type Update } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';

const RECHECK_MS = 6 * 60 * 60 * 1000;

export type UpdateState =
  | { status: 'idle' | 'checking' | 'current' }
  | { status: 'available'; version: string; notes: string }
  | { status: 'installing'; version: string; percent: number | null }
  | { status: 'error'; message: string };

/** Checks GitHub Releases for a signed build on start and every six hours. */
function useUpdaterState() {
  const [state, setState] = useState<UpdateState>({ status: 'idle' });
  const update = useRef<Update | null>(null);

  const checkNow = useCallback(async () => {
    setState({ status: 'checking' });
    try {
      const found = await check();
      update.current = found;
      setState(
        found
          ? { status: 'available', version: found.version, notes: found.body ?? '' }
          : { status: 'current' },
      );
    } catch (error) {
      setState({
        status: 'error',
        message: error instanceof Error ? error.message : String(error),
      });
    }
  }, []);

  const install = useCallback(async () => {
    const found = update.current;
    if (!found) return;
    let total = 0;
    let done = 0;
    setState({ status: 'installing', version: found.version, percent: null });
    try {
      await found.downloadAndInstall((event) => {
        if (event.event === 'Started') total = event.data.contentLength ?? 0;
        if (event.event === 'Progress') {
          done += event.data.chunkLength;
          if (total)
            setState({
              status: 'installing',
              version: found.version,
              percent: Math.min(100, Math.round((done / total) * 100)),
            });
        }
      });
      await relaunch();
    } catch (error) {
      setState({
        status: 'error',
        message: error instanceof Error ? error.message : String(error),
      });
    }
  }, []);

  useEffect(() => {
    if (!('__TAURI_INTERNALS__' in window)) return;
    void checkNow();
    const timer = window.setInterval(() => {
      void checkNow();
    }, RECHECK_MS);
    return () => window.clearInterval(timer);
  }, [checkNow]);

  return { state, checkNow, install };
}

type Updater = ReturnType<typeof useUpdaterState>;
const UpdaterContext = createContext<Updater | null>(null);

export function UpdaterProvider({ children }: { children: ReactNode }) {
  return <UpdaterContext.Provider value={useUpdaterState()}>{children}</UpdaterContext.Provider>;
}

export function useUpdater(): Updater {
  const value = useContext(UpdaterContext);
  if (!value) throw new Error('useUpdater must be used inside UpdaterProvider');
  return value;
}

/** A quiet bar under the top bar when a new version is ready. */
export function UpdateBar() {
  const { state, install } = useUpdater();
  const [hidden, setHidden] = useState('');
  if (state.status === 'available' && hidden !== state.version) {
    return (
      <div
        role="status"
        className="flex items-center justify-between gap-3 border-b border-line bg-accent/10 px-5 py-2 text-[12px] xl:px-10"
      >
        <span className="text-ink">
          Version {state.version} is ready. The app restarts to finish installing.
        </span>
        <span className="flex items-center gap-2">
          <button type="button" className="a-button !py-1" onClick={() => setHidden(state.version)}>
            Later
          </button>
          <button
            type="button"
            className="a-button a-button-primary !py-1"
            onClick={() => {
              void install();
            }}
          >
            Update now
          </button>
        </span>
      </div>
    );
  }
  if (state.status === 'installing') {
    return (
      <div
        role="status"
        className="border-b border-line bg-accent/10 px-5 py-2 text-[12px] text-ink xl:px-10"
      >
        Downloading version {state.version}
        {state.percent === null ? '…' : ` · ${state.percent}%`}
      </div>
    );
  }
  return null;
}
