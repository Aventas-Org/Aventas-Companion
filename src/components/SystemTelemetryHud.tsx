import { useId } from 'react';
import { useSystemTelemetry, type ConnectionProbeSample } from '../hooks/useSystemTelemetry';
import type { NavId } from './nav';

export interface SystemTelemetryPillProps {
  onClick?: () => void;
  className?: string;
}

export interface SystemConnectionCardProps {
  onNavigate?: (id: NavId) => void;
  className?: string;
}

export interface LatencySparklineProps {
  samples: ReadonlyArray<Pick<ConnectionProbeSample, 'rttMs'>>;
  height?: number;
  label?: string;
  className?: string;
}

const formatPercent = (value: number | null) => (value === null ? '—' : `${Math.round(value)}%`);

const formatMs = (value: number | null) => (value === null ? '—' : `${Math.round(value)} ms`);

const formatGb = (bytes: number | null) =>
  bytes === null ? '—' : `${(bytes / 1024 ** 3).toFixed(1)} GB`;

/**
 * Compact SVG latency sparkline for Aventas HTTPS probes.
 * Handles failed (`null`) samples and single-point series safely.
 */
export function LatencySparkline({
  samples,
  height = 44,
  label = 'Aventas HTTPS latency sparkline',
  className = '',
}: LatencySparklineProps) {
  const gradientId = useId();
  const width = 240;
  const padX = 6;
  const padY = 6;
  const innerW = width - padX * 2;
  const innerH = height - padY * 2;

  const validValues = samples
    .map((s) => s.rttMs)
    .filter((v): v is number => typeof v === 'number' && Number.isFinite(v) && v >= 0);

  if (samples.length === 0 || validValues.length === 0) {
    return (
      <div
        className={`flex items-center justify-center rounded-[8px] border border-white/[0.06] bg-white/[0.02] px-3 text-[11px] text-ink-muted ${className}`}
        style={{ height }}
        role="img"
        aria-label={label}
      >
        No latency samples yet
      </div>
    );
  }

  const min = Math.min(...validValues);
  const max = Math.max(...validValues);
  const span = Math.max(max - min, 8);
  const count = samples.length;

  const xAt = (index: number) =>
    count <= 1 ? padX + innerW / 2 : padX + (index / (count - 1)) * innerW;

  const yAt = (rtt: number) => {
    const normalized = (rtt - min) / span;
    return padY + innerH - normalized * innerH;
  };

  // Build continuous polyline segments across valid samples; break on failed (`null`) samples.
  const segments: string[] = [];
  let current: string[] = [];
  samples.forEach((sample, i) => {
    if (sample.rttMs === null) {
      if (current.length > 0) {
        segments.push(current.join(' '));
        current = [];
      }
    } else {
      current.push(`${xAt(i).toFixed(1)},${yAt(sample.rttMs).toFixed(1)}`);
    }
  });
  if (current.length > 0) {
    segments.push(current.join(' '));
  }

  const firstValidIdx = samples.findIndex((s) => s.rttMs !== null);
  const lastValidIdx =
    samples.length - 1 - [...samples].reverse().findIndex((s) => s.rttMs !== null);

  let areaPath = '';
  if (segments.length === 1 && firstValidIdx >= 0 && lastValidIdx > firstValidIdx) {
    const pts = segments[0];
    areaPath = `M ${xAt(firstValidIdx).toFixed(1)},${(height - padY).toFixed(1)} L ${pts
      .split(' ')
      .join(' L ')} L ${xAt(lastValidIdx).toFixed(1)},${(height - padY).toFixed(1)} Z`;
  }

  return (
    <svg
      viewBox={`0 0 ${width} ${height}`}
      className={`w-full overflow-visible rounded-[8px] border border-white/[0.06] bg-white/[0.02] ${className}`}
      style={{ height }}
      role="img"
      aria-label={label}
    >
      <defs>
        <linearGradient id={gradientId} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stopColor="rgb(var(--color-win))" stopOpacity="0.28" />
          <stop offset="100%" stopColor="rgb(var(--color-win))" stopOpacity="0.02" />
        </linearGradient>
      </defs>
      {areaPath && <path d={areaPath} fill={`url(#${gradientId})`} />}
      {segments.map((points, idx) => (
        <polyline
          key={idx}
          fill="none"
          stroke="rgb(var(--color-win))"
          strokeWidth="1.75"
          strokeLinecap="round"
          strokeLinejoin="round"
          points={points}
        />
      ))}
      {samples.map((sample, i) => {
        const cx = xAt(i);
        if (sample.rttMs === null) {
          return (
            <circle key={i} cx={cx} cy={height - padY - 2} r="2.4" fill="rgb(var(--color-loss))" />
          );
        }
        const isLast = i === samples.length - 1;
        return (
          <circle
            key={i}
            cx={cx}
            cy={yAt(sample.rttMs)}
            r={isLast ? 2.8 : 1.8}
            fill={isLast ? 'rgb(var(--color-ink))' : 'rgb(var(--color-win))'}
          />
        );
      })}
    </svg>
  );
}

/**
 * Ultra-clean compact Topbar pill showing live CPU% · RAM% · Ping ms
 * (or a clean offline/browser-safe indicator outside Tauri).
 */
export function SystemTelemetryPill({ onClick, className = '' }: SystemTelemetryPillProps) {
  const { status, cpuPercent, memoryPercent, rttMs } = useSystemTelemetry();

  const isWarning =
    status === 'unavailable' ||
    (cpuPercent !== null && cpuPercent >= 85) ||
    (memoryPercent !== null && memoryPercent >= 90);

  const dotClass =
    status === 'browser' || status === 'loading'
      ? 'text-ink-muted/60'
      : isWarning
        ? 'text-warn'
        : 'text-win';

  const content =
    status === 'browser' ? (
      <>
        <span className={`a-status-dot ${dotClass}`} aria-hidden="true" />
        <span className="font-mono text-[11px] tracking-[0.04em] text-ink-muted">
          HUD · Desktop
        </span>
      </>
    ) : status === 'unavailable' ? (
      <>
        <span className={`a-status-dot ${dotClass}`} aria-hidden="true" />
        <span className="font-mono text-[11px] tracking-[0.04em] text-warn">Telemetry offline</span>
      </>
    ) : (
      <>
        <span className={`a-status-dot ${dotClass}`} aria-hidden="true" />
        <span className="flex items-center gap-1.5 font-mono text-[11px] tabular-nums text-ink-muted">
          <span>
            CPU <strong className="font-semibold text-ink">{formatPercent(cpuPercent)}</strong>
          </span>
          <span aria-hidden="true" className="text-white/20">
            ·
          </span>
          <span>
            RAM <strong className="font-semibold text-ink">{formatPercent(memoryPercent)}</strong>
          </span>
          <span aria-hidden="true" className="text-white/20">
            ·
          </span>
          <span>
            Ping{' '}
            <strong className="font-semibold text-ink">
              {rttMs === null ? '— ms' : `${Math.round(rttMs)} ms`}
            </strong>
          </span>
        </span>
      </>
    );

  const baseClasses =
    'hidden items-center gap-2 rounded-[6px] border border-white/[0.08] bg-white/[0.03] px-2.5 py-1 transition-colors md:inline-flex ' +
    (onClick ? 'hover:border-white/[0.16] hover:bg-white/[0.06] cursor-pointer ' : '') +
    className;

  const title =
    status === 'browser'
      ? 'Live CPU & RAM telemetry runs in the Windows desktop app — open Gaming Utilities'
      : 'Live system telemetry & Aventas ping — open Gaming Utilities';

  if (onClick) {
    return (
      <button type="button" onClick={onClick} className={baseClasses} title={title}>
        {content}
      </button>
    );
  }

  return (
    <span className={baseClasses} title={title}>
      {content}
    </span>
  );
}

/**
 * Broadcast HUD card showing live CPU/RAM gauges, Aventas RTT/jitter,
 * and a quick link to Gaming Utilities.
 */
export function SystemConnectionCard({ onNavigate, className = '' }: SystemConnectionCardProps) {
  const {
    status,
    cpuPercent,
    memoryPercent,
    usedMemoryBytes,
    totalMemoryBytes,
    rttMs,
    jitterMs,
    failureRate,
    latencyHistory,
    probing,
    probeNow,
  } = useSystemTelemetry();

  const cpuVal = cpuPercent ?? 0;
  const ramVal = memoryPercent ?? 0;
  const cpuTone = cpuVal >= 85 ? 'bg-warn' : 'bg-accent';
  const ramTone = ramVal >= 90 ? 'bg-warn' : 'bg-win';

  return (
    <section
      className={`workspace-panel flex flex-col justify-between gap-4 p-5 ${className}`}
      aria-label="System and connection HUD"
    >
      <div className="flex items-center justify-between gap-3">
        <div className="flex items-center gap-2">
          <span
            className={
              'a-status-dot ' +
              (status === 'ready'
                ? 'text-win'
                : status === 'unavailable'
                  ? 'text-warn'
                  : 'text-ink-muted/60')
            }
            aria-hidden="true"
          />
          <h2 className="hud-label !text-[11px]">System &amp; Connection HUD</h2>
        </div>
        {onNavigate && (
          <button
            type="button"
            onClick={() => onNavigate('utilities')}
            className="text-[11.5px] font-medium text-accent transition-colors hover:text-ink"
          >
            Utilities →
          </button>
        )}
      </div>

      {status === 'browser' ? (
        <div className="a-panel-soft space-y-2 p-4">
          <p className="text-[13px] font-medium text-ink">Desktop telemetry idle in browser</p>
          <p className="text-[12px] leading-relaxed text-ink-muted">
            Live Windows CPU, RAM, and Aventas HTTPS latency probes run inside the desktop
            companion. Crosshair and sensitivity tools remain available in Gaming Utilities.
          </p>
        </div>
      ) : (
        <div className="space-y-4">
          <div className="grid gap-3 sm:grid-cols-2">
            <div className="a-panel-soft space-y-2 p-3.5">
              <div className="flex items-baseline justify-between gap-2">
                <span className="text-[11.5px] text-ink-muted">CPU Load</span>
                <span className="a-number text-[18px] font-semibold text-ink">
                  {formatPercent(cpuPercent)}
                </span>
              </div>
              <div
                className="h-1.5 w-full overflow-hidden rounded-full bg-white/[0.07]"
                role="progressbar"
                aria-label="CPU usage"
                aria-valuemin={0}
                aria-valuemax={100}
                aria-valuenow={cpuPercent !== null ? Math.round(cpuPercent) : 0}
              >
                <div
                  className={`h-full rounded-full transition-all duration-300 ${cpuTone}`}
                  style={{ width: `${Math.max(0, Math.min(100, cpuVal))}%` }}
                />
              </div>
            </div>

            <div className="a-panel-soft space-y-2 p-3.5">
              <div className="flex items-baseline justify-between gap-2">
                <span className="text-[11.5px] text-ink-muted">Memory</span>
                <span className="a-number text-[18px] font-semibold text-ink">
                  {formatPercent(memoryPercent)}
                </span>
              </div>
              <div
                className="h-1.5 w-full overflow-hidden rounded-full bg-white/[0.07]"
                role="progressbar"
                aria-label="Memory usage"
                aria-valuemin={0}
                aria-valuemax={100}
                aria-valuenow={memoryPercent !== null ? Math.round(memoryPercent) : 0}
              >
                <div
                  className={`h-full rounded-full transition-all duration-300 ${ramTone}`}
                  style={{ width: `${Math.max(0, Math.min(100, ramVal))}%` }}
                />
              </div>
              {usedMemoryBytes !== null && totalMemoryBytes !== null && (
                <p className="font-mono text-[10.5px] text-ink-muted">
                  {formatGb(usedMemoryBytes)} / {formatGb(totalMemoryBytes)}
                </p>
              )}
            </div>
          </div>

          <div className="a-panel-soft space-y-3 p-3.5">
            <div className="flex items-center justify-between gap-2">
              <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-[12px]">
                <span className="text-ink-muted">
                  Aventas RTT{' '}
                  <strong className="a-number font-semibold text-ink">{formatMs(rttMs)}</strong>
                </span>
                <span className="text-ink-muted">
                  Jitter{' '}
                  <strong className="a-number font-semibold text-ink">{formatMs(jitterMs)}</strong>
                </span>
                <span className="text-ink-muted">
                  Loss{' '}
                  <strong className="a-number font-semibold text-ink">
                    {failureRate === null ? '—' : `${Math.round(failureRate * 100)}%`}
                  </strong>
                </span>
              </div>
              <button
                type="button"
                onClick={() => void probeNow()}
                disabled={probing}
                className="rounded-[6px] border border-white/[0.1] bg-white/[0.04] px-2.5 py-1 text-[11px] font-medium text-ink transition-colors hover:border-white/[0.2] hover:bg-white/[0.08] disabled:opacity-50"
              >
                {probing ? 'Probing…' : 'Test ping'}
              </button>
            </div>
            {latencyHistory.length > 0 && (
              <LatencySparkline
                samples={latencyHistory}
                height={36}
                label="Recent Aventas HTTPS latency"
              />
            )}
          </div>
        </div>
      )}
    </section>
  );
}
