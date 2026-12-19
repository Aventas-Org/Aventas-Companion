import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

export interface AventasAccount {
  id: string;
  name: string;
  email: string;
  role?: string;
  discordHandle?: string;
}
type AccountPhase = 'checking' | 'signed-out' | 'signed-in';
interface AccountContextValue {
  phase: AccountPhase;
  account: AventasAccount | null;
  offline: boolean;
  error: string | null;
  login: (email: string, password: string) => Promise<void>;
  logout: () => Promise<void>;
  /** Opens the website to approve this app; finishes via the aventas:// link. */
  loginWithBrowser: () => Promise<void>;
  browserError: string;
  refresh: () => Promise<void>;
}

const Context = createContext<AccountContextValue | null>(null);

function validAccount(value: unknown): value is AventasAccount {
  if (!value || typeof value !== 'object') return false;
  const data = value as Record<string, unknown>;
  return (
    typeof data.id === 'string' && typeof data.name === 'string' && typeof data.email === 'string'
  );
}

function errorMessage(err: unknown): string {
  if (err instanceof Error) return err.message;
  if (typeof err === 'string') return err;
  return 'Could not verify your Aventas session.';
}

function isPreviewEnvironment(message: string): boolean {
  return /reading 'invoke'|__TAURI_INTERNALS__/i.test(message);
}

function isUnauthenticatedError(message: string): boolean {
  return /sign in to your aventas account first|session expired|credentials were rejected|unauthorized|\b401\b/i.test(
    message,
  );
}

function isOfflineError(message: string): boolean {
  if (typeof navigator !== 'undefined' && navigator.onLine === false) return true;
  return /could not connect|network|offline|timed out|timeout|temporarily unavailable|could not read the website response|econn|enotfound/i.test(
    message,
  );
}

/** The website bearer token never leaves the native Rust process.
 * Reloads require reauthentication: we deliberately do not write tokens to
 * localStorage, cookies, config files or a plaintext disk cache.
 */
export function AccountProvider({ children }: { children: ReactNode }) {
  const [phase, setPhase] = useState<AccountPhase>('checking');
  const [account, setAccount] = useState<AventasAccount | null>(null);
  const [offline, setOffline] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // A boot-time /api/me response must never overwrite a later login/logout.
  const revision = useRef(0);

  const refresh = useCallback(async () => {
    const operation = ++revision.current;
    try {
      const response = await invoke<unknown>('desktop_account');
      if (!validAccount(response)) throw new Error('Account response invalid');
      if (revision.current !== operation) return;
      setAccount(response);
      setOffline(false);
      setError(null);
      setPhase('signed-in');
    } catch (err) {
      if (revision.current !== operation) return;
      const message = errorMessage(err);
      const preview = isPreviewEnvironment(message);
      const unauthenticated = preview || isUnauthenticatedError(message);
      setOffline(!unauthenticated && isOfflineError(message));
      setError(preview || message === 'Sign in to your Aventas account first.' ? null : message);
      setAccount(null);
      setPhase('signed-out');
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const [browserError, setBrowserError] = useState('');
  useEffect(() => {
    let stop: (() => void) | undefined;
    let cancelled = false;
    listen<{ ok: boolean; account?: unknown; error?: string }>('browser-login', ({ payload }) => {
      if (payload.ok && validAccount(payload.account)) {
        ++revision.current;
        setBrowserError('');
        setAccount(payload.account);
        setPhase('signed-in');
      } else {
        setBrowserError(payload.error || 'Browser sign-in did not finish. Try again.');
      }
    })
      .then((unlisten) => {
        if (cancelled) unlisten();
        else stop = unlisten;
      })
      .catch(() => {});
    return () => {
      cancelled = true;
      stop?.();
    };
  }, []);

  const loginWithBrowser = useCallback(async () => {
    setBrowserError('');
    try {
      await invoke('desktop_browser_login_start');
    } catch (error) {
      setBrowserError(String(error));
    }
  }, []);

  const login = useCallback(async (email: string, password: string) => {
    const operation = ++revision.current;
    const response = await invoke<unknown>('desktop_login', { email, password });
    if (!validAccount(response)) throw new Error('The website did not confirm the account.');
    if (revision.current !== operation) return;
    setAccount(response);
    setOffline(false);
    setError(null);
    setPhase('signed-in');
  }, []);

  const logout = useCallback(async () => {
    ++revision.current;
    // Hide private profile data immediately. Server revocation is attempted
    // even when the website is offline; Rust clears the native token first.
    setAccount(null);
    setOffline(false);
    setError(null);
    setPhase('signed-out');
    try {
      await invoke('desktop_logout');
    } catch {
      /* local sign-out still wins */
    }
  }, []);

  const value = useMemo<AccountContextValue>(
    () => ({
      phase,
      account,
      offline,
      error,
      login,
      logout,
      refresh,
      loginWithBrowser,
      browserError,
    }),
    [phase, account, offline, error, login, logout, refresh, loginWithBrowser, browserError],
  );

  return <Context.Provider value={value}>{children}</Context.Provider>;
}

export function useAventasAccount(): AccountContextValue {
  const ctx = useContext(Context);
  if (!ctx) throw new Error('Missing AccountProvider');
  return ctx;
}
