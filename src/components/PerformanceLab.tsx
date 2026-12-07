import { useEffect, useRef, useState } from 'react';
import { SectionHeading } from './WorkspaceUI';
import { MAX_CAPTURE_BYTES } from '../services/frame-capture.mjs';
import type { CaptureStream, FrameSummary } from '../services/frame-capture.mjs';

type Stream = Omit<CaptureStream, 'samples'> & { count: number };
type Result = {
  key: string;
  budget: number;
  summary: FrameSummary;
  envelope: Array<{ min: number; max: number }>;
};
const format = (value: number | null, unit = '') =>
  value === null ? 'Not enough frames' : value.toFixed(1) + unit;
const metrics = (s: FrameSummary) => [
  ['Average FPS', format(s.averageFps)],
  ['1% low FPS', format(s.low1)],
  ['0.1% low FPS', format(s.low01)],
  ['P99 frame time', format(s.p99, ' ms')],
  ['Frame budget misses', ((100 * s.budgetMisses) / s.count).toFixed(1) + '%'],
  ['Long-frame spikes', String(s.spikes)],
];

export function PerformanceLab() {
  const worker = useRef<Worker | null>(null),
    epoch = useRef(0);
  const [file, setFile] = useState(''),
    [metric, setMetric] = useState(''),
    [streams, setStreams] = useState<Stream[]>([]);
  const [key, setKey] = useState(''),
    [hz, setHz] = useState(144),
    [result, setResult] = useState<Result | null>(null);
  const [baseline, setBaseline] = useState<{
    metric: string;
    summary: FrameSummary;
    label: string;
    budget: number;
  } | null>(null);
  const [busy, setBusy] = useState(false),
    [error, setError] = useState('');
  useEffect(
    () => () => {
      epoch.current++;
      worker.current?.terminate();
    },
    [],
  );
  async function importFile(input: File) {
    const id = ++epoch.current;
    worker.current?.terminate();
    worker.current = null;
    setFile(input.name);
    setMetric('');
    setStreams([]);
    setKey('');
    setResult(null);
    setError('');
    setBusy(true);
    try {
      if (input.size > MAX_CAPTURE_BYTES) throw Error('Choose a CSV file no larger than 8 MiB.');
      const text = await input.text();
      if (id !== epoch.current) return;
      const w = new Worker(new URL('../services/frame-capture.worker.ts', import.meta.url), {
        type: 'module',
      });
      worker.current = w;
      w.onmessage = (event) => {
        if (id !== epoch.current) return;
        const d = event.data;
        if (d.type === 'parsed') {
          setMetric(d.metric);
          setStreams(d.streams);
          setKey(d.streams[0].key);
          setBusy(false);
        } else if (d.type === 'analysis') {
          setResult(d);
          setBusy(false);
        } else if (d.type === 'error') {
          setError(d.message);
          setBusy(false);
        }
      };
      w.onerror = () => {
        if (id === epoch.current) {
          setError('Capture analysis worker failed.');
          setBusy(false);
        }
      };
      w.postMessage({ type: 'parse', text });
    } catch (e) {
      if (id === epoch.current) {
        setError(e instanceof Error ? e.message : 'Unable to read CSV.');
        setBusy(false);
      }
    }
  }
  useEffect(() => {
    if (!key || !worker.current) return;
    setBusy(true);
    setResult(null);
    setError('');
    worker.current.postMessage({ type: 'select', key, budget: 1000 / hz });
  }, [key, hz, metric]);
  const current = result?.key === key && result.budget === 1000 / hz ? result : null;
  const summary = current?.summary,
    stream = streams.find((s) => s.key === key);
  const max = Math.max(1000 / hz, ...(current?.envelope.map((x) => x.max) ?? []));
  return (
    <section className="workspace-panel space-y-5 p-6">
      <SectionHeading
        title="Performance Lab"
        detail="Analyze your own PresentMon frame capture, entirely on this device."
      />
      <label className="block text-[12px] text-ink">
        Import PresentMon CSV
        <input
          type="file"
          accept=".csv,text/csv"
          className="mt-2 block max-w-full text-[12px] text-ink-muted"
          onChange={(e) => {
            const f = e.target.files?.[0];
            e.target.value = '';
            if (f) void importFile(f);
          }}
        />
      </label>
      <p className="text-[11px] text-ink-muted">
        Up to 8 MiB or 200,000 rows. No upload, game hooks or background capture. Use a compatible
        tool permitted by your game.
      </p>
      {file && <p className="break-all text-[12px] text-ink-muted">{file}</p>}
      {streams.length > 0 && (
        <div className="grid gap-3 sm:grid-cols-2">
          <label className="text-[12px] text-ink">
            Capture stream
            <select
              className="a-input mt-2 w-full"
              value={key}
              onChange={(e) => setKey(e.target.value)}
            >
              {streams.map((s) => (
                <option key={s.key} value={s.key}>
                  {s.application} · PID {s.processId} · {s.swapChain} · {s.count} frames
                </option>
              ))}
            </select>
          </label>
          <label className="text-[12px] text-ink">
            Target frame budget
            <select
              className="a-input mt-2 w-full"
              value={hz}
              onChange={(e) => setHz(Number(e.target.value))}
            >
              {[60, 120, 144, 165, 240, 360].map((n) => (
                <option key={n} value={n}>
                  {n} FPS ({(1000 / n).toFixed(2)} ms)
                </option>
              ))}
            </select>
          </label>
        </div>
      )}
      {busy && (
        <p role="status" className="text-[12px] text-ink-muted">
          Analyzing frame capture…
        </p>
      )}
      {error && (
        <p role="alert" className="text-[12px] text-warn">
          {error}
        </p>
      )}
      {summary && current && (
        <div className="space-y-4">
          <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
            {metrics(summary).map(([label, value]) => (
              <div className="a-panel-soft p-4" key={label}>
                <p className="a-eyebrow">{label}</p>
                <p className="a-number mt-2 text-[25px] text-ink">{value}</p>
              </div>
            ))}
          </div>
          <div className="a-panel-soft p-4">
            <p className="text-[12px] font-semibold text-ink">Frame-time range · milliseconds</p>
            <svg
              role="img"
              aria-label="Minimum and maximum frame intervals across the capture"
              viewBox="0 0 600 130"
              className="mt-3 h-[130px] w-full"
              preserveAspectRatio="none"
            >
              <path
                d={'M0 ' + (126 - (120 * (1000 / hz)) / max) + ' H600'}
                stroke="currentColor"
                strokeDasharray="4 4"
                className="text-ink-muted"
              />
              {current.envelope.map((v, i) => {
                const x = ((i + 0.5) * 600) / current.envelope.length;
                return (
                  <line
                    key={i}
                    x1={x}
                    x2={x}
                    y1={126 - (120 * v.min) / max}
                    y2={126 - (120 * v.max) / max}
                    stroke="currentColor"
                    className="text-accent"
                    strokeWidth="2"
                  />
                );
              })}
            </svg>
            <p className="text-[11px] text-ink-muted">
              Peak {format(max, ' ms')} · P50 {format(summary.p50, ' ms')} · P95{' '}
              {format(summary.p95, ' ms')} · {summary.count.toLocaleString()} valid intervals ·{' '}
              {stream?.invalid ?? 0} invalid intervals excluded
            </p>
            <p className="mt-2 text-[11px] text-ink-muted">
              Source: {metric}. FPS is reciprocal mean frame interval, not monitor display FPS. Lows
              use the mean of the slowest 1% and 0.1% of intervals; spikes are intervals ≥{' '}
              {summary.threshold.toFixed(1)} ms (heuristic, not a confirmed stutter cause).
            </p>
          </div>
          <div className="flex flex-wrap items-center gap-3">
            <button
              type="button"
              className="a-button"
              onClick={() => setBaseline({ metric, summary, label: file, budget: current.budget })}
            >
              Set as comparison baseline
            </button>
            {baseline && (
              <button type="button" className="a-button" onClick={() => setBaseline(null)}>
                Clear baseline
              </button>
            )}
          </div>
          {baseline && (
            <div className="a-panel-soft p-4">
              <p className="break-all text-[12px] text-ink">Baseline: {baseline.label}</p>
              {baseline.metric !== metric || baseline.budget !== current.budget ? (
                <p className="mt-2 text-[12px] text-ink-muted">
                  Choose the same frame metric and target FPS to compare.
                </p>
              ) : (
                <p className="mt-2 text-[12px] text-ink-muted">
                  Average FPS change:{' '}
                  {((summary.averageFps / baseline.summary.averageFps - 1) * 100).toFixed(1)}% · P99
                  frame time change: {((summary.p99 / baseline.summary.p99 - 1) * 100).toFixed(1)}%.
                  Compare equivalent game scenes and settings; this is not a causal hardware
                  diagnosis.
                </p>
              )}
            </div>
          )}
        </div>
      )}
    </section>
  );
}
