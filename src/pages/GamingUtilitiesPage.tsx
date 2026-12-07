import { useEffect, useMemo, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useValorantStatus } from '../hooks/useValorantStatus';
import { OverlayControl } from '../components/OverlayControl';
import { ConnectionDiagnostics } from '../components/ConnectionDiagnostics';
import { PerformanceLab } from '../components/PerformanceLab';
import { PageHeader, SectionHeading, Signal } from '../components/WorkspaceUI';
import {
  CROSSHAIR_PRESETS,
  RIOT_COLOR_PALETTE,
  getCrosshairSvgGeometry,
  loadSavedCrosshair,
  parseCrosshairCode,
  saveCrosshair,
  serializeCrosshairCode,
  type CrosshairProfile,
} from '../services/crosshair';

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
        <p className="a-eyebrow uppercase">{title}</p>
        <span className="size-1.5 rounded-full bg-accent/70" aria-hidden="true" />
      </div>
      <p className="a-number mt-5 text-[42px] leading-none text-ink">{value}</p>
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

type BackdropId = 'obsidian' | 'ascent' | 'bind' | 'icebox';
type SourceGame = 'valorant' | 'cs2' | 'apex' | 'ow2';

const BACKDROPS: ReadonlyArray<{
  id: BackdropId;
  label: string;
  bgClass: string;
}> = [
  { id: 'obsidian', label: 'Obsidian', bgClass: 'bg-[#090D14]' },
  {
    id: 'ascent',
    label: 'Ascent Mid',
    bgClass: 'bg-gradient-to-b from-[#2A3342] via-[#474D57] to-[#232830]',
  },
  {
    id: 'bind',
    label: 'Bind Sand',
    bgClass: 'bg-gradient-to-b from-[#5E4A36] via-[#8B6F50] to-[#3B2E22]',
  },
  {
    id: 'icebox',
    label: 'Icebox Snow',
    bgClass: 'bg-gradient-to-b from-[#8CA4B8] via-[#B4C6D4] to-[#566A7A]',
  },
];

const GAME_YAW: Record<SourceGame, { label: string; yaw: number }> = {
  valorant: { label: 'Valorant', yaw: 0.07 },
  cs2: { label: 'CS2 / CS:GO', yaw: 0.022 },
  apex: { label: 'Apex Legends', yaw: 0.022 },
  ow2: { label: 'Overwatch 2', yaw: 0.0066 },
};

function CrosshairSlider({
  label,
  value,
  min,
  max,
  step = 1,
  onChange,
  disabled = false,
}: {
  label: string;
  value: number;
  min: number;
  max: number;
  step?: number;
  onChange: (value: number) => void;
  disabled?: boolean;
}) {
  return (
    <label className="flex flex-col gap-1.5">
      <div className="flex items-center justify-between text-[11px]">
        <span className={disabled ? 'text-ink-muted/50' : 'text-ink-muted'}>{label}</span>
        <span className="font-mono tabular-nums text-ink">{value}</span>
      </div>
      <input
        type="range"
        min={min}
        max={max}
        step={step}
        value={value}
        disabled={disabled}
        onChange={(e) => onChange(Number(e.target.value))}
        className="h-1.5 w-full cursor-pointer appearance-none rounded-full bg-white/[0.08] accent-[#FF4655] disabled:cursor-not-allowed disabled:opacity-40"
      />
    </label>
  );
}

function CrosshairBuilder() {
  const [profile, setProfile] = useState<CrosshairProfile>(() => loadSavedCrosshair());
  const [backdrop, setBackdrop] = useState<BackdropId>('obsidian');
  const [zoom, setZoom] = useState<1 | 2>(2);
  const [importText, setImportText] = useState('');
  const [importStatus, setImportStatus] = useState<{ tone: 'ok' | 'err'; text: string } | null>(
    null,
  );
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    saveCrosshair(profile);
  }, [profile]);

  const code = useMemo(() => serializeCrosshairCode(profile), [profile]);
  const geometry = useMemo(() => getCrosshairSvgGeometry(profile, 60), [profile]);
  const activeBackdrop = BACKDROPS.find((b) => b.id === backdrop) ?? BACKDROPS[0];

  function update<K extends keyof CrosshairProfile>(key: K, value: CrosshairProfile[K]) {
    setProfile((prev) => ({ ...prev, [key]: value }));
  }

  function handleApplyPreset(presetCode: string) {
    const { profile: parsed } = parseCrosshairCode(presetCode);
    setProfile(parsed);
    setImportStatus(null);
  }

  function handleImport() {
    const { profile: parsed, error } = parseCrosshairCode(importText);
    if (error) {
      setImportStatus({ tone: 'err', text: error });
      return;
    }
    setProfile(parsed);
    setImportStatus({ tone: 'ok', text: 'Profile imported into builder.' });
  }

  async function handleCopy() {
    try {
      await navigator.clipboard.writeText(code);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    } catch {
      setImportStatus({ tone: 'err', text: 'Clipboard unavailable in this environment.' });
    }
  }

  const allRects = [...geometry.outerLines, ...geometry.innerLines];

  return (
    <section className="rounded-[10px] border border-white/[0.07] bg-[#101622] p-5 sm:p-6">
      <SectionHeading
        title="Crosshair Builder"
        detail="Live Riot 0;P; profile editor, pro presets, and instant import/export."
        trailing={
          <div className="flex items-center gap-1.5">
            {([1, 2] as const).map((z) => (
              <button
                key={z}
                type="button"
                aria-pressed={zoom === z}
                onClick={() => setZoom(z)}
                className={
                  'rounded-[6px] border px-2.5 py-1 font-mono text-[11px] transition-colors ' +
                  (zoom === z
                    ? 'border-accent/55 bg-accent/15 text-ink'
                    : 'border-white/[0.08] bg-[#090D14]/70 text-ink-muted hover:text-ink')
                }
              >
                {z}x Zoom
              </button>
            ))}
          </div>
        }
      />

      {/* Pro presets */}
      <div className="mt-4 flex flex-wrap gap-1.5" role="group" aria-label="Crosshair presets">
        {CROSSHAIR_PRESETS.map((preset) => {
          const active = code === serializeCrosshairCode(parseCrosshairCode(preset.code).profile);
          return (
            <button
              key={preset.id}
              type="button"
              onClick={() => handleApplyPreset(preset.code)}
              title={preset.description}
              className={
                'rounded-[6px] border px-2.5 py-1.5 text-xs font-medium transition-colors ' +
                (active
                  ? 'border-[#FF4655]/60 bg-[#FF4655]/15 text-ink'
                  : 'border-white/[0.07] bg-[#090D14]/65 text-ink-muted hover:border-white/[0.16] hover:text-ink')
              }
            >
              {preset.name}
            </button>
          );
        })}
      </div>

      <div className="mt-5 grid gap-5 lg:grid-cols-[minmax(0,0.95fr)_minmax(0,1.05fr)]">
        {/* Preview + Riot Code */}
        <div className="flex flex-col gap-4">
          <div className="overflow-hidden rounded-[10px] border border-white/[0.08] bg-[#090D14]">
            <div className="flex items-center justify-between border-b border-white/[0.06] px-3.5 py-2">
              <span className="font-mono text-[10px] uppercase tracking-[0.08em] text-ink-muted">
                Live Viewport
              </span>
              <div className="flex gap-1" role="group" aria-label="Preview backdrop">
                {BACKDROPS.map((b) => (
                  <button
                    key={b.id}
                    type="button"
                    aria-pressed={backdrop === b.id}
                    onClick={() => setBackdrop(b.id)}
                    className={
                      'rounded-[5px] border px-2 py-0.5 text-[10px] font-medium transition-colors ' +
                      (backdrop === b.id
                        ? 'border-white/25 bg-white/10 text-ink'
                        : 'border-transparent text-ink-muted hover:text-ink')
                    }
                  >
                    {b.label}
                  </button>
                ))}
              </div>
            </div>

            <div
              className={`relative flex h-[220px] items-center justify-center overflow-hidden ${activeBackdrop.bgClass}`}
            >
              {/* Subtle tactical horizon / head-height reference line */}
              <div
                className="pointer-events-none absolute inset-x-0 top-1/2 h-px bg-white/[0.06]"
                aria-hidden="true"
              />
              <div
                className="pointer-events-none absolute inset-y-0 left-1/2 w-px bg-white/[0.06]"
                aria-hidden="true"
              />
              <svg
                role="img"
                aria-label="Live Valorant crosshair preview"
                width={120 * zoom}
                height={120 * zoom}
                viewBox="0 0 120 120"
                className="relative drop-shadow-[0_1px_2px_rgba(0,0,0,0.5)]"
              >
                {geometry.outline.enabled &&
                  allRects.map((rect, idx) => (
                    <rect
                      key={`ol-${idx}`}
                      x={rect.x - geometry.outline.thickness}
                      y={rect.y - geometry.outline.thickness}
                      width={rect.width + geometry.outline.thickness * 2}
                      height={rect.height + geometry.outline.thickness * 2}
                      fill="#000000"
                      fillOpacity={geometry.outline.opacity * rect.opacity}
                    />
                  ))}
                {geometry.outline.enabled && geometry.centerDot && (
                  <rect
                    x={geometry.centerDot.x - geometry.outline.thickness}
                    y={geometry.centerDot.y - geometry.outline.thickness}
                    width={geometry.centerDot.width + geometry.outline.thickness * 2}
                    height={geometry.centerDot.height + geometry.outline.thickness * 2}
                    fill="#000000"
                    fillOpacity={geometry.outline.opacity * geometry.centerDot.opacity}
                  />
                )}
                {allRects.map((rect, idx) => (
                  <rect
                    key={`fg-${idx}`}
                    x={rect.x}
                    y={rect.y}
                    width={rect.width}
                    height={rect.height}
                    fill={geometry.color}
                    fillOpacity={rect.opacity}
                  />
                ))}
                {geometry.centerDot && (
                  <rect
                    x={geometry.centerDot.x}
                    y={geometry.centerDot.y}
                    width={geometry.centerDot.width}
                    height={geometry.centerDot.height}
                    fill={geometry.color}
                    fillOpacity={geometry.centerDot.opacity}
                  />
                )}
              </svg>
            </div>
          </div>

          {/* Riot Profile Code Export / Import */}
          <div className="space-y-3 rounded-[10px] border border-white/[0.07] bg-[#090D14]/75 p-4">
            <div className="flex items-center justify-between gap-2">
              <span className="text-[11px] font-semibold uppercase tracking-[0.08em] text-ink-muted">
                Riot Profile Code
              </span>
              <button
                type="button"
                onClick={() => void handleCopy()}
                className="rounded-[6px] border border-[#FF4655]/50 bg-[#FF4655]/15 px-3 py-1 text-[11px] font-semibold text-ink transition-colors hover:bg-[#FF4655]/25"
              >
                {copied ? 'Copied' : 'Copy Code'}
              </button>
            </div>
            <p className="break-all rounded-[7px] border border-white/[0.06] bg-[#101622] px-3 py-2 font-mono text-[11px] text-ink">
              {code}
            </p>
            <div className="flex gap-2">
              <input
                type="text"
                value={importText}
                onChange={(e) => setImportText(e.target.value)}
                placeholder="Paste Riot code (0;P;c;5;h;0;...)"
                aria-label="Import Riot crosshair code"
                className="min-w-0 flex-1 rounded-[7px] border border-white/[0.08] bg-[#101622] px-3 py-1.5 font-mono text-xs text-ink placeholder:text-ink-muted focus:border-[#FF4655] focus:outline-none"
              />
              <button
                type="button"
                onClick={handleImport}
                className="shrink-0 rounded-[7px] border border-white/[0.1] bg-white/[0.04] px-3 py-1.5 text-xs font-medium text-ink transition-colors hover:border-white/[0.2] hover:bg-white/[0.08]"
              >
                Import
              </button>
            </div>
            {importStatus && (
              <p
                className={
                  'text-[11px] ' + (importStatus.tone === 'err' ? 'text-loss' : 'text-win')
                }
              >
                {importStatus.text}
              </p>
            )}
          </div>
        </div>

        {/* Interactive Controls */}
        <div className="space-y-4 rounded-[10px] border border-white/[0.07] bg-[#090D14]/65 p-4">
          {/* Color */}
          <div>
            <div className="mb-2 flex items-center justify-between">
              <span className="text-[11px] font-semibold uppercase tracking-[0.08em] text-ink-muted">
                Crosshair Color
              </span>
              <span className="font-mono text-[11px] text-ink">{geometry.color}</span>
            </div>
            <div className="flex flex-wrap items-center gap-2">
              {RIOT_COLOR_PALETTE.map((c) => {
                const active = profile.colorIndex === c.index;
                return (
                  <button
                    key={c.index}
                    type="button"
                    title={c.name}
                    aria-label={`Color ${c.name}`}
                    aria-pressed={active}
                    onClick={() => update('colorIndex', c.index)}
                    className={
                      'size-7 rounded-[6px] border transition-transform ' +
                      (active
                        ? 'scale-105 border-white ring-2 ring-[#FF4655]/70'
                        : 'border-white/20 hover:scale-105')
                    }
                    style={{ backgroundColor: c.hex }}
                  />
                );
              })}
              <label className="inline-flex cursor-pointer items-center gap-1.5 rounded-[6px] border border-white/[0.1] bg-[#101622] px-2 py-1 text-[11px] text-ink-muted hover:text-ink">
                <input
                  type="color"
                  value={profile.customColor}
                  onChange={(e) => {
                    setProfile((prev) => ({
                      ...prev,
                      colorIndex: 8,
                      customColor: e.target.value.toUpperCase(),
                    }));
                  }}
                  aria-label="Custom crosshair color"
                  className="size-4 cursor-pointer border-0 bg-transparent p-0"
                />
                Custom
              </label>
            </div>
          </div>

          {/* Outlines & Center Dot */}
          <div className="grid gap-4 border-t border-white/[0.06] pt-4 sm:grid-cols-2">
            <div className="space-y-2.5">
              <label className="flex cursor-pointer items-center justify-between text-xs font-medium text-ink">
                <span>Outlines</span>
                <input
                  type="checkbox"
                  checked={profile.outlines}
                  onChange={(e) => update('outlines', e.target.checked)}
                  className="size-4 accent-[#FF4655]"
                />
              </label>
              <CrosshairSlider
                label="Thickness"
                value={profile.outlineThickness}
                min={1}
                max={6}
                disabled={!profile.outlines}
                onChange={(v) => update('outlineThickness', v)}
              />
              <CrosshairSlider
                label="Opacity"
                value={profile.outlineOpacity}
                min={0}
                max={1}
                step={0.05}
                disabled={!profile.outlines}
                onChange={(v) => update('outlineOpacity', v)}
              />
            </div>

            <div className="space-y-2.5">
              <label className="flex cursor-pointer items-center justify-between text-xs font-medium text-ink">
                <span>Center Dot</span>
                <input
                  type="checkbox"
                  checked={profile.centerDot}
                  onChange={(e) => update('centerDot', e.target.checked)}
                  className="size-4 accent-[#FF4655]"
                />
              </label>
              <CrosshairSlider
                label="Thickness"
                value={profile.centerDotThickness}
                min={1}
                max={6}
                disabled={!profile.centerDot}
                onChange={(v) => update('centerDotThickness', v)}
              />
              <CrosshairSlider
                label="Opacity"
                value={profile.centerDotOpacity}
                min={0}
                max={1}
                step={0.05}
                disabled={!profile.centerDot}
                onChange={(v) => update('centerDotOpacity', v)}
              />
            </div>
          </div>

          {/* Inner Lines */}
          <div className="space-y-2.5 border-t border-white/[0.06] pt-4">
            <label className="flex cursor-pointer items-center justify-between text-xs font-medium text-ink">
              <span>Inner Lines</span>
              <input
                type="checkbox"
                checked={profile.innerLines}
                onChange={(e) => update('innerLines', e.target.checked)}
                className="size-4 accent-[#FF4655]"
              />
            </label>
            <div className="grid gap-3 sm:grid-cols-2">
              <CrosshairSlider
                label="Length"
                value={profile.innerLength}
                min={0}
                max={20}
                disabled={!profile.innerLines}
                onChange={(v) => update('innerLength', v)}
              />
              <CrosshairSlider
                label="Thickness"
                value={profile.innerThickness}
                min={1}
                max={10}
                disabled={!profile.innerLines}
                onChange={(v) => update('innerThickness', v)}
              />
              <CrosshairSlider
                label="Gap / Offset"
                value={profile.innerOffset}
                min={0}
                max={20}
                disabled={!profile.innerLines}
                onChange={(v) => update('innerOffset', v)}
              />
              <CrosshairSlider
                label="Opacity"
                value={profile.innerOpacity}
                min={0}
                max={1}
                step={0.05}
                disabled={!profile.innerLines}
                onChange={(v) => update('innerOpacity', v)}
              />
            </div>
          </div>

          {/* Outer Lines */}
          <div className="space-y-2.5 border-t border-white/[0.06] pt-4">
            <label className="flex cursor-pointer items-center justify-between text-xs font-medium text-ink">
              <span>Outer Lines</span>
              <input
                type="checkbox"
                checked={profile.outerLines}
                onChange={(e) => update('outerLines', e.target.checked)}
                className="size-4 accent-[#FF4655]"
              />
            </label>
            <div className="grid gap-3 sm:grid-cols-2">
              <CrosshairSlider
                label="Length"
                value={profile.outerLength}
                min={0}
                max={10}
                disabled={!profile.outerLines}
                onChange={(v) => update('outerLength', v)}
              />
              <CrosshairSlider
                label="Thickness"
                value={profile.outerThickness}
                min={1}
                max={10}
                disabled={!profile.outerLines}
                onChange={(v) => update('outerThickness', v)}
              />
              <CrosshairSlider
                label="Offset"
                value={profile.outerOffset}
                min={0}
                max={40}
                disabled={!profile.outerLines}
                onChange={(v) => update('outerOffset', v)}
              />
              <CrosshairSlider
                label="Opacity"
                value={profile.outerOpacity}
                min={0}
                max={1}
                step={0.05}
                disabled={!profile.outerLines}
                onChange={(v) => update('outerOpacity', v)}
              />
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}

function SensitivityConverter() {
  const [dpi, setDpi] = useState<number>(800);
  const [sourceGame, setSourceGame] = useState<SourceGame>('valorant');
  const [sourceSens, setSourceSens] = useState<number>(0.32);

  const safeDpi = Number.isFinite(dpi) && dpi > 0 ? dpi : 800;
  const safeSens = Number.isFinite(sourceSens) && sourceSens > 0 ? sourceSens : 0.001;

  const valSens = (safeSens * GAME_YAW[sourceGame].yaw) / GAME_YAW.valorant.yaw;
  const edpi = safeDpi * valSens;
  const cmPer360 = (360 / (safeDpi * valSens * GAME_YAW.valorant.yaw)) * 2.54;
  const inPer360 = cmPer360 / 2.54;

  const cs2Sens = (valSens * GAME_YAW.valorant.yaw) / GAME_YAW.cs2.yaw;
  const ow2Sens = (valSens * GAME_YAW.valorant.yaw) / GAME_YAW.ow2.yaw;

  const edpiBand =
    edpi < 200
      ? { label: 'Low sens (Arm aim)', tone: 'text-info' }
      : edpi <= 400
        ? { label: 'Pro sweet spot (200–400 eDPI)', tone: 'text-win' }
        : { label: 'High sens (Wrist aim)', tone: 'text-warn' };

  return (
    <section className="rounded-[10px] border border-white/[0.07] bg-[#101622] p-5 sm:p-6">
      <SectionHeading
        title="Sensitivity & eDPI Converter"
        detail="True 360° distance matching across Valorant, CS2, Apex Legends, and Overwatch 2."
        trailing={
          <span className={`font-mono text-[11px] font-medium ${edpiBand.tone}`}>
            {edpiBand.label}
          </span>
        }
      />

      <div className="mt-5 grid gap-5 lg:grid-cols-[minmax(0,0.95fr)_minmax(0,1.05fr)]">
        {/* Inputs */}
        <div className="space-y-4 rounded-[10px] border border-white/[0.07] bg-[#090D14]/65 p-4">
          <div>
            <div className="mb-1.5 flex items-center justify-between">
              <label
                htmlFor="sens-dpi"
                className="text-[11px] font-semibold uppercase tracking-[0.08em] text-ink-muted"
              >
                Mouse DPI
              </label>
              <div className="flex gap-1">
                {[400, 800, 1600, 3200].map((preset) => (
                  <button
                    key={preset}
                    type="button"
                    onClick={() => setDpi(preset)}
                    className={
                      'rounded-[5px] border px-2 py-0.5 font-mono text-[10px] transition-colors ' +
                      (dpi === preset
                        ? 'border-[#FF4655]/60 bg-[#FF4655]/15 text-ink'
                        : 'border-white/[0.08] bg-[#101622] text-ink-muted hover:text-ink')
                    }
                  >
                    {preset}
                  </button>
                ))}
              </div>
            </div>
            <input
              id="sens-dpi"
              type="number"
              min={50}
              max={25600}
              step={50}
              value={dpi}
              onChange={(e) => setDpi(Number(e.target.value))}
              className="w-full rounded-[7px] border border-white/[0.08] bg-[#101622] px-3 py-2 font-mono text-sm tabular-nums text-ink focus:border-[#FF4655] focus:outline-none"
            />
          </div>

          <div className="grid gap-3 sm:grid-cols-2">
            <div>
              <label
                htmlFor="sens-source-game"
                className="mb-1.5 block text-[11px] font-semibold uppercase tracking-[0.08em] text-ink-muted"
              >
                Source Game
              </label>
              <select
                id="sens-source-game"
                value={sourceGame}
                onChange={(e) => setSourceGame(e.target.value as SourceGame)}
                className="w-full rounded-[7px] border border-white/[0.08] bg-[#101622] px-3 py-2 text-xs text-ink focus:border-[#FF4655] focus:outline-none"
              >
                {(Object.keys(GAME_YAW) as SourceGame[]).map((g) => (
                  <option key={g} value={g}>
                    {GAME_YAW[g].label}
                  </option>
                ))}
              </select>
            </div>

            <div>
              <label
                htmlFor="sens-source-value"
                className="mb-1.5 block text-[11px] font-semibold uppercase tracking-[0.08em] text-ink-muted"
              >
                In-Game Sensitivity
              </label>
              <input
                id="sens-source-value"
                type="number"
                min={0.01}
                max={100}
                step={0.01}
                value={sourceSens}
                onChange={(e) => setSourceSens(Number(e.target.value))}
                className="w-full rounded-[7px] border border-white/[0.08] bg-[#101622] px-3 py-2 font-mono text-sm tabular-nums text-ink focus:border-[#FF4655] focus:outline-none"
              />
            </div>
          </div>
        </div>

        {/* Outputs */}
        <div className="grid gap-3 sm:grid-cols-2">
          <div className="rounded-[10px] border border-[#FF4655]/30 bg-[#090D14]/80 p-4">
            <p className="text-[10px] font-semibold uppercase tracking-[0.09em] text-ink-muted">
              Valorant Sensitivity
            </p>
            <p className="mt-2 font-display text-3xl font-bold tabular-nums text-ink">
              {valSens.toFixed(3)}
            </p>
            <p className="mt-1 text-[11px] text-ink-muted">Yaw 0.07°/count at {safeDpi} DPI</p>
          </div>

          <div className="rounded-[10px] border border-white/[0.07] bg-[#090D14]/80 p-4">
            <p className="text-[10px] font-semibold uppercase tracking-[0.09em] text-ink-muted">
              Valorant eDPI
            </p>
            <p className="mt-2 font-display text-3xl font-bold tabular-nums text-ink">
              {Math.round(edpi)}
            </p>
            <p className="mt-1 text-[11px] text-ink-muted">Effective DPI (DPI × Sens)</p>
          </div>

          <div className="rounded-[10px] border border-white/[0.07] bg-[#090D14]/80 p-4">
            <p className="text-[10px] font-semibold uppercase tracking-[0.09em] text-ink-muted">
              cm / 360° Turn
            </p>
            <p className="mt-2 font-display text-2xl font-bold tabular-nums text-ink">
              {cmPer360.toFixed(1)} cm
            </p>
            <p className="mt-1 font-mono text-[11px] tabular-nums text-ink-muted">
              {inPer360.toFixed(2)} in / 360°
            </p>
          </div>

          <div className="rounded-[10px] border border-white/[0.07] bg-[#090D14]/80 p-4">
            <p className="text-[10px] font-semibold uppercase tracking-[0.09em] text-ink-muted">
              Matched Equivalents
            </p>
            <dl className="mt-2 space-y-1 text-xs tabular-nums">
              <div className="flex items-center justify-between">
                <dt className="text-ink-muted">CS2 / Apex</dt>
                <dd className="font-mono font-semibold text-ink">{cs2Sens.toFixed(3)}</dd>
              </div>
              <div className="flex items-center justify-between">
                <dt className="text-ink-muted">Overwatch 2</dt>
                <dd className="font-mono font-semibold text-ink">{ow2Sens.toFixed(2)}</dd>
              </div>
            </dl>
          </div>
        </div>
      </div>
    </section>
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
        title="Your system, in view."
        description="Lightweight Windows performance readings and safe game-session tools. No process injection, no opponent scanning."
      />
      <section className="a-hero grid gap-6 lg:grid-cols-[minmax(0,1.15fr)_minmax(240px,.85fr)]">
        <div className="flex flex-col justify-between p-7 sm:p-9">
          <div>
            <Signal tone={running ? 'live' : game.phase === 'error' ? 'warning' : 'neutral'}>
              {running
                ? 'Game process detected'
                : game.phase === 'error'
                  ? 'Detector unavailable'
                  : 'On standby'}
            </Signal>
            <h2 className="mt-7 font-display text-[32px] font-semibold leading-[1.12] tracking-[-.035em] text-ink sm:text-[39px]">
              {headline}
            </h2>
            <p className="mt-3 text-[12px] leading-6 text-ink-muted">
              {running
                ? 'Read-only Windows process detection confirms the game executable is active.'
                : 'The Companion checks the Windows process list every five seconds. It does not inspect in-game state.'}
            </p>
          </div>
          <div className="mt-8 flex flex-wrap gap-6 border-t border-line pt-5">
            <div>
              <p className="a-eyebrow">PROCESS</p>
              <p className="mt-1 font-mono text-[12px] text-ink">
                {game.phase === 'ready' ? game.response.processName || 'Not detected' : '—'}
              </p>
            </div>
            <div>
              <p className="a-eyebrow">SAMPLING</p>
              <p className="mt-1 font-mono text-[12px] text-ink">5 second intervals</p>
            </div>
            <div>
              <p className="a-eyebrow">METHOD</p>
              <p className="mt-1 font-mono text-[12px] text-ink">Windows ToolHelp</p>
            </div>
          </div>
        </div>
        <div className="flex items-center justify-center border-t border-line p-6 lg:border-l lg:border-t-0">
          <div
            className="relative flex size-[205px] items-center justify-center"
            aria-hidden="true"
          >
            <div
              className={
                'absolute inset-0 rounded-full border border-dashed ' +
                (running ? 'border-win/50' : 'border-accent/30')
              }
            />
            <div
              className={
                'absolute inset-[21px] rounded-full border ' +
                (running ? 'border-win/35 bg-win/5' : 'border-line bg-app/50')
              }
            />
            <svg
              className={running ? 'relative text-win' : 'relative text-accent'}
              width="78"
              height="78"
              fill="none"
              viewBox="0 0 80 80"
              stroke="currentColor"
              strokeWidth="1.6"
            >
              <circle cx="40" cy="40" r="23" />
              <circle cx="40" cy="40" r="9" />
              <path d="M40 2v15M40 63v15M2 40h15M63 40h15M17 17l9 9M54 54l9 9M17 63l9-9M54 26l9-9" />
            </svg>
            <span className="absolute bottom-[-12px] font-mono text-[10px] text-ink-muted">
              LOCAL TELEMETRY
            </span>
          </div>
        </div>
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
            <p className="a-eyebrow uppercase">Observed game runtime</p>
            <p className="a-number mt-5 text-[40px] leading-none text-ink">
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
      <CrosshairBuilder />
      <SensitivityConverter />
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
