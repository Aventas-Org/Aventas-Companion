import { useState } from 'react';
import { SectionCard } from './SectionCard';
import { useUpdater } from '../platform/updates';

export function UpdatesCard({ version }: { version: string }) {
  const { state, checkNow, install } = useUpdater();
  const [browserNotice, setBrowserNotice] = useState<string | null>(null);
  const isDesktop = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
  const line =
    browserNotice ??
    (state.status === 'checking'
      ? 'Checking…'
      : state.status === 'current'
        ? `You're on the latest version (v${version}).`
        : state.status === 'available'
          ? `Version ${state.version} is available.`
          : state.status === 'installing'
            ? `Installing ${state.version}${state.percent === null ? '…' : ` · ${state.percent}%`}`
            : state.status === 'error'
              ? `Couldn't check for updates: ${state.message}`
              : 'Updates are checked when the app starts and every six hours.');
  return (
    <SectionCard title="Updates" subtitle="Signed builds from the official GitHub releases.">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p
          role="status"
          className={
            'text-[13px] ' + (!browserNotice && state.status === 'error' ? 'text-loss' : 'text-ink')
          }
        >
          {line}
        </p>
        {state.status === 'available' ? (
          <button
            type="button"
            className="a-button a-button-primary"
            onClick={() => {
              void install();
            }}
          >
            Update and restart
          </button>
        ) : (
          <button
            type="button"
            className="a-button"
            disabled={state.status === 'checking' || state.status === 'installing'}
            onClick={() => {
              if (!isDesktop) {
                setBrowserNotice('Desktop app required for auto-updates');
                return;
              }
              void checkNow();
            }}
          >
            Check for updates
          </button>
        )}
      </div>
    </SectionCard>
  );
}
