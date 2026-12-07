import { useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { SectionHeading } from './WorkspaceUI';
import { summarizeConnection } from '../services/connectionDiagnostics.mjs';

const COUNT = 5;
const format = (n: number | null) => (n === null ? '—' : Math.round(n) + ' ms');

export function ConnectionDiagnostics() {
  const [samples, setSamples] = useState<(number | null)[]>([]);
  const [running, setRunning] = useState(false);
  const operation = useRef(0);
  const active = useRef(false);
  useEffect(
    () => () => {
      operation.current++;
      active.current = false;
    },
    [],
  );
  async function run() {
    if (active.current) return;
    active.current = true;
    const id = ++operation.current;
    setSamples([]);
    setRunning(true);
    try {
      for (let i = 0; i < COUNT; i++) {
        if (operation.current !== id) return;
        let result: number | null = null;
        try {
          const value = await invoke<number>('probe_aventas_connection');
          if (typeof value === 'number' && Number.isFinite(value) && value >= 0) result = value;
        } catch {
          /* Preserve failed sample, never invent latency. */
        }
        if (operation.current !== id) return;
        setSamples((previous) => [...previous, result]);
        if (i < COUNT - 1) await new Promise<void>((resolve) => window.setTimeout(resolve, 500));
      }
    } finally {
      if (operation.current === id) {
        active.current = false;
        setRunning(false);
      }
    }
  }
  const summary = summarizeConnection(samples);
  return (
    <section className="workspace-panel space-y-5 p-6">
      <SectionHeading
        title="Connection diagnostics"
        detail="Measure the HTTPS connection to Aventas. No account or game data is sent."
        trailing={
          <button type="button" className="a-button" disabled={running} onClick={() => void run()}>
            {running ? 'Testing… ' + samples.length + '/' + COUNT : 'Run connection test'}
          </button>
        }
      />
      <div className="grid gap-4 sm:grid-cols-3">
        {[
          ['Median response', format(summary.medianMs)],
          ['Response variation', format(summary.variationMs)],
          [
            'Successful requests',
            summary.attempts ? summary.successes + '/' + summary.attempts : '—',
          ],
        ].map(([label, value]) => (
          <div key={label} className="a-panel-soft p-4">
            <p className="a-eyebrow">{label}</p>
            <p className="a-number mt-3 text-[28px] text-ink">{value}</p>
          </div>
        ))}
      </div>
      {samples.length > 0 && (
        <div aria-live="polite" className="space-y-2">
          <div className="flex flex-wrap gap-2">
            {samples.map((value, i) => (
              <span key={i} className="a-chip">
                {i + 1}: {value === null ? 'Failed' : format(value)}
              </span>
            ))}
          </div>
          <p className="text-[12px] text-ink-muted">
            Fastest {format(summary.minMs)} · Slowest {format(summary.maxMs)} · Failed{' '}
            {summary.failures}
          </p>
          {!running && (
            <p className="text-[12px] text-ink-muted">
              {summary.failures
                ? 'Some requests failed. This can reflect network, DNS, TLS or Aventas service issues.'
                : 'All five requests succeeded.'}
            </p>
          )}
        </div>
      )}
      <p className="text-[11px] leading-5 text-ink-muted">
        These are application-level response times, including server processing. Variation is not
        game-server jitter, and failed requests are not a packet-loss measurement. Results stay in
        this window; no continuous testing runs in the background.
      </p>
    </section>
  );
}
