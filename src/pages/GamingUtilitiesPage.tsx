import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useValorantStatus } from '../hooks/useValorantStatus';
import { OverlayControl } from '../components/OverlayControl';
import { ConnectionDiagnostics } from '../components/ConnectionDiagnostics';
import { PerformanceLab } from '../components/PerformanceLab';
import { PageHeader, SectionHeading, Signal } from '../components/WorkspaceUI';

interface Metrics {
  cpuPercent: number | null;
  memoryPercent: number;
  totalMemoryBytes: number;
  usedMemoryBytes: number;
}
interface Sample {
  cpu: number | null;
  memory: number;
}
const percentage = (n: number | null | undefined) =>
  typeof n === 'number' && Number.isFinite(n) ? n.toFixed(1) + '%' : '—';
const gib = (n: number | null | undefined) =>
  typeof n === 'number' && Number.isFinite(n) ? (n / 1073741824).toFixed(1) + ' GiB' : '—';
const elapsed = (total: number) =>
  [Math.floor(total / 3600), Math.floor((total % 3600) / 60), total % 60]
    .map((x) => String(x).padStart(2, '0'))
    .join(':');

function LiveSparkline({ samples, kind }: { samples: Sample[]; kind: 'cpu' | 'memory' }) {
  const values = samples
    .map((s, i) => ({ index: i, value: s[kind] }))
    .filter((p) => typeof p.value === 'number' && Number.isFinite(p.value));
  if (values.length < 2)
    return (
      <p className="flex h-[58px] items-center text-[11px] text-ink-muted">
        Collecting Windows samples…
      </p>
    );
  const width = 220,
    divisor = Math.max(samples.length - 1, 1);
  const points = values.map((p) => ({
    x: (width * p.index) / divisor,
    y: Math.max(4, Math.min(60, 64 - (p.value as number) * 0.6)),
  }));
  const stroke = points
    .map((p, i) => (i ? 'L' : 'M') + p.x.toFixed(1) + ' ' + p.y.toFixed(1))
    .join(' ');
  const fill =
    stroke +
    ' L ' +
    points[points.length - 1].x.toFixed(1) +
    ' 64 L ' +
    points[0].x.toFixed(1) +
    ' 64 Z';
  const color = kind === 'cpu' ? 'rgb(var(--color-accent))' : 'rgb(var(--color-info))';
  return (
    <svg
      role="img"
      aria-label={
        kind === 'cpu' ? 'Recent Windows CPU utilization' : 'Recent Windows RAM utilization'
      }
      className="h-[58px] w-full"
      viewBox="0 0 220 64"
      preserveAspectRatio="none"
    >
      <title>{kind === 'cpu' ? 'CPU' : 'RAM'} usage sampled every five seconds</title>
      <path
        d="M0 16H220M0 32H220M0 48H220"
        stroke="rgb(var(--color-line))"
        strokeWidth=".5"
        strokeDasharray="3 5"
      />
      <path
        d={fill}
        fill={kind === 'cpu' ? 'rgb(var(--color-accent) / .1)' : 'rgb(var(--color-info) / .1)'}
      />
      <path
        d={stroke}
        stroke={color}
        strokeWidth="2"
        strokeLinecap="round"
        strokeLinejoin="round"
        fill="none"
      />
    </svg>
  );
}

function Gauge({
  title,
  value,
  detail,
  meter,
  history,
  kind,
}: {
  title: string;
  value: string;
  detail: string;
  meter?: number | null;
  history?: Sample[];
  kind?: 'cpu' | 'memory';
}) {
  return (
    <div className="workspace-panel p-6">
      <div className="flex items-center justify-between">
        <p className="a-eyebrow">{title}</p>
        <span className="size-1.5 rounded-full bg-accent/70" aria-hidden="true" />
      </div>
      <p className="a-number mt-3 text-[24px] leading-none text-ink">{value}</p>
      <div className="workspace-progress mt-5">
        <span style={{ width: Math.min(100, Math.max(0, meter ?? 0)) + '%' }} />
      </div>
      {history && kind && (
        <div className="mt-4">
          <LiveSparkline samples={history} kind={kind} />
        </div>
      )}
      <p className="mt-4 text-[11px] leading-5 text-ink-muted">{detail}</p>
    </div>
  );
}

export function GamingUtilitiesPage() {
  const game = useValorantStatus();
  const running = game.phase === 'ready' && game.response.status === 'running';
  const [start, setStart] = useState<number | null>(null);
  const [seconds, setSeconds] = useState(0);
  const [metrics, setMetrics] = useState<Metrics | null>(null);
  const [history, setHistory] = useState<Sample[]>([]);
  const [error, setError] = useState(false);
  const [checked, setChecked] = useState<number | null>(null);
  useEffect(() => {
    let stopped = false,
      fetching = false;
    async function sample() {
      if (fetching) return;
      fetching = true;
      try {
        const response = await invoke<Metrics>('read_system_metrics');
        if (!stopped) {
          setMetrics(response);
          setError(false);
          setChecked(Date.now());
          setHistory((current) =>
            [
              ...current,
              {
                cpu: typeof response.cpuPercent === 'number' ? response.cpuPercent : null,
                memory: response.memoryPercent,
              },
            ].slice(-24),
          );
        }
      } catch {
        if (!stopped) {
          setMetrics(null);
          setError(true);
        }
      } finally {
        fetching = false;
      }
    }
    void sample();
    const timer = window.setInterval(() => void sample(), 5000);
    return () => {
      stopped = true;
      window.clearInterval(timer);
    };
  }, []);
  useEffect(() => {
    if (!running) {
      setStart(null);
      setSeconds(0);
    } else setStart((t) => t ?? Date.now());
  }, [running]);
  useEffect(() => {
    if (!start || !running) return;
    const timer = window.setInterval(
      () => setSeconds(Math.floor((Date.now() - start) / 1000)),
      1000,
    );
    return () => window.clearInterval(timer);
  }, [start, running]);

  const headline =
    game.phase === 'loading'
      ? 'Scanning for VALORANT…'
      : game.phase === 'error'
        ? 'Windows game monitor unavailable'
        : running
          ? 'VALORANT is running'
          : 'VALORANT is not running';
  return (
    <div className="page-stage space-y-7">
      <PageHeader
        eyebrow="Aventas / Device"
        title="Gaming Utilities"
        description="Windows performance readings and game-session tools."
      />
      <section className="flex flex-wrap items-center justify-between gap-4 rounded-[12px] border border-white/[0.07] px-5 py-4">
        <div className="min-w-0">
          <Signal tone={running ? 'live' : game.phase === 'error' ? 'warning' : 'neutral'}>
            {headline}
          </Signal>
          <p className="mt-1 text-[12.5px] text-ink-muted">
            {running
              ? 'The game executable is running.'
              : 'Checks the Windows process list every five seconds. It never reads in-game state.'}
          </p>
        </div>
        <dl className="flex flex-wrap gap-8 text-[12.5px]">
          <div>
            <dt className="text-ink-muted">Process</dt>
            <dd className="mt-0.5 font-mono text-ink">
              {game.phase === 'ready' ? game.response.processName || 'Not detected' : '—'}
            </dd>
          </div>
          <div>
            <dt className="text-ink-muted">Sampling</dt>
            <dd className="mt-0.5 text-ink">Every 5 s</dd>
          </div>
        </dl>
      </section>
      <section className="space-y-3">
        <SectionHeading
          title="Machine health"
          detail="Read-only system-wide OS statistics, not VALORANT-specific FPS or GPU diagnostics."
          trailing={
            <span className="text-[11px] text-ink-muted">
              {checked
                ? 'Checked ' + new Date(checked).toLocaleTimeString()
                : 'Waiting for Windows sample'}
            </span>
          }
        />
        <div className="grid gap-4 md:grid-cols-3">
          <Gauge
            title="Total CPU load"
            value={error ? 'Unavailable' : percentage(metrics?.cpuPercent)}
            meter={metrics?.cpuPercent}
            history={history}
            kind="cpu"
            detail="Windows kernel and user time measured between system samples."
          />
          <Gauge
            title="Physical memory"
            value={error ? 'Unavailable' : percentage(metrics?.memoryPercent)}
            meter={metrics?.memoryPercent}
            history={history}
            kind="memory"
            detail={
              metrics
                ? gib(metrics.usedMemoryBytes) +
                  ' used / ' +
                  gib(metrics.totalMemoryBytes) +
                  ' installed'
                : 'Waiting for RAM totals from Windows.'
            }
          />
          <div className="workspace-panel p-6">
            <p className="a-eyebrow">Observed game runtime</p>
            <p className="a-number mt-3 text-[24px] leading-none text-ink">
              {elapsed(running ? seconds : 0)}
            </p>
            <p className="mt-5 text-[11px] leading-6 text-ink-muted">
              This counter starts when the game is detected while this screen is open. It resets on
              close; it is not your lifetime or full-session gameplay record.
            </p>
            <div className="mt-5 border-t border-line pt-3">
              <Signal tone={running ? 'live' : 'neutral'}>
                {running ? 'Currently observing' : 'Observation idle'}
              </Signal>
            </div>
          </div>
        </div>
      </section>
      <ConnectionDiagnostics />
      <PerformanceLab />
      <div className="grid gap-5 xl:grid-cols-[minmax(0,1.15fr)_minmax(0,.85fr)]">
        <section className="workspace-panel p-6">
          <SectionHeading
            title="Desktop overlay"
            detail="Historical personal data only; no real-time enemy intel."
          />
          <div className="mt-5">
            <OverlayControl />
          </div>
        </section>
        <section className="workspace-panel p-6">
          <SectionHeading
            title="Compatibility notes"
            detail="The boundaries that keep this Companion safe and predictable."
          />
          <div className="mt-5 space-y-4">
            {[
              ['Read-only', 'No process memory reading, DLL injection, or input automation.'],
              ['Privacy', 'No telemetry upload to Aventas; hardware metrics remain on-device.'],
              [
                'Not supported',
                'GPU temperatures and live FPS capture require a separate provider. Performance Lab analyzes imported frame captures.',
              ],
            ].map(([title, detail], i) => (
              <div
                key={title}
                className="flex gap-3 border-b border-line/70 pb-4 last:border-0 last:pb-0"
              >
                <span className="a-number w-6 text-[12px] text-accent">
                  {String(i + 1).padStart(2, '0')}
                </span>
                <div>
                  <p className="text-[12px] font-semibold text-ink">{title}</p>
                  <p className="mt-1 text-[11px] leading-5 text-ink-muted">{detail}</p>
                </div>
              </div>
            ))}
          </div>
        </section>
      </div>
    </div>
  );
}
