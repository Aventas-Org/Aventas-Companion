import type { ReactNode } from 'react';

/** The same visual vocabulary across Tracker, Events, Directory and Device. */
export function PageHeader({
  eyebrow,
  title,
  description,
  action,
}: {
  eyebrow: string;
  title: string;
  description?: string;
  action?: ReactNode;
}) {
  return (
    <header className="flex flex-wrap items-end justify-between gap-4 border-b border-white/[0.07] pb-5">
      <div className="min-w-0">
        <p className="hud-label flex items-center gap-2">
          <span className="inline-block h-[2px] w-6 bg-accent" aria-hidden="true" />
          {eyebrow}
        </p>
        <h1 className="page-heading mt-2 text-ink">{title}</h1>
        {description && (
          <p className="mt-2 max-w-[640px] text-[14px] leading-relaxed text-ink-muted">
            {description}
          </p>
        )}
      </div>
      {action && <div className="flex shrink-0 items-center gap-2">{action}</div>}
    </header>
  );
}

export function SectionHeading({
  title,
  detail,
  trailing,
}: {
  title: string;
  detail?: string;
  trailing?: ReactNode;
}) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h2 className="font-display text-[15px] font-semibold tracking-[-0.015em] text-ink">
          {title}
        </h2>
        {detail && <p className="mt-0.5 text-[12px] leading-5 text-ink-muted">{detail}</p>}
      </div>
      {trailing}
    </div>
  );
}

export function Signal({
  tone = 'neutral',
  children,
}: {
  tone?: 'neutral' | 'live' | 'warning' | 'accent';
  children: ReactNode;
}) {
  return (
    <span
      className={
        'inline-flex items-center gap-2 text-[12.5px] ' +
        (tone === 'live'
          ? 'text-win'
          : tone === 'warning'
            ? 'text-warn'
            : tone === 'accent'
              ? 'text-accent'
              : 'text-ink-muted')
      }
    >
      <span className="a-status-dot" aria-hidden="true" />
      {children}
    </span>
  );
}

export function EmptyWorkspace({
  kicker,
  title,
  detail,
  action,
}: {
  kicker?: string;
  title: string;
  detail: string;
  action?: ReactNode;
}) {
  return (
    <div className="rounded-[12px] border border-white/[0.07] px-6 py-10 text-center">
      {kicker && <p className="mb-1 text-[12px] text-ink-muted">{kicker}</p>}
      <p className="text-[14px] font-medium text-ink">{title}</p>
      <p className="mx-auto mt-1 max-w-[480px] text-[12.5px] leading-relaxed text-ink-muted">
        {detail}
      </p>
      {action && <div className="mt-4">{action}</div>}
    </div>
  );
}

export function LoadingWorkspace({ label = 'Checking website records…' }: { label?: string }) {
  return (
    <div
      className="a-panel space-y-4 !rounded-[10px] !border-white/[0.07] p-5"
      role="status"
      aria-live="polite"
    >
      <div className="flex items-center gap-2.5 text-[12px] text-ink-muted">
        <span className="size-[7px] animate-pulse rounded-full bg-accent" aria-hidden="true" />
        {label}
      </div>
      <div className="grid gap-3 sm:grid-cols-3">
        {Array.from({ length: 3 }, (_, i) => (
          <div key={i} className="h-[72px] animate-pulse rounded-[8px] bg-white/[0.04]" />
        ))}
      </div>
    </div>
  );
}

export function ErrorWorkspace({ detail, onRetry }: { detail: string; onRetry?: () => void }) {
  return (
    <div
      className="a-panel flex flex-wrap items-center justify-between gap-4 !rounded-[10px] !border-warn/25 p-5"
      role="alert"
    >
      <div>
        <p className="font-display text-[14.5px] font-semibold text-ink">
          Unable to sync this view
        </p>
        <p className="mt-1 max-w-[540px] text-[12px] leading-relaxed text-ink-muted">{detail}</p>
      </div>
      {onRetry && (
        <button type="button" onClick={onRetry} className="a-button">
          Try again
        </button>
      )}
    </div>
  );
}

export function MetricGrid({
  values,
}: {
  values: Array<{
    label: string;
    value: string;
    hint?: string;
    tone?: 'default' | 'accent' | 'positive';
  }>;
}) {
  return (
    <div className="workspace-metrics !rounded-[10px] !border-white/[0.07]">
      {values.map((item) => (
        <div key={item.label} className="workspace-metric !px-5 !py-4">
          <p className="text-[12px] text-ink-muted">{item.label}</p>
          <p
            className={
              'a-number mt-1.5 text-[24px] font-semibold leading-none tracking-[-0.02em] ' +
              (item.tone === 'positive'
                ? 'text-win'
                : item.tone === 'accent'
                  ? 'text-accent'
                  : 'text-ink')
            }
          >
            {item.value}
          </p>
          <p className="mt-1.5 min-h-[16px] text-[11px] text-ink-muted">{item.hint ?? '\u00a0'}</p>
        </div>
      ))}
    </div>
  );
}

export function WorkspaceTabs<T extends string>({
  items,
  value,
  onChange,
  label,
}: {
  items: ReadonlyArray<{ id: T; name: string }>;
  value: T;
  onChange: (id: T) => void;
  label: string;
}) {
  return (
    <div
      className="workspace-tabs !rounded-[8px] !border-white/[0.07] !bg-[#0B0F18]/80 !p-1"
      role="group"
      aria-label={label}
    >
      {items.map((item) => (
        <button
          key={item.id}
          type="button"
          aria-pressed={value === item.id}
          className="workspace-tab !min-h-[32px] !rounded-[6px] !px-3 !py-1.5 !text-[12px]"
          onClick={() => onChange(item.id)}
        >
          {item.name}
        </button>
      ))}
    </div>
  );
}

export function formatMetric(value: unknown, decimals = 0, suffix = ''): string {
  return typeof value === 'number' && Number.isFinite(value)
    ? value.toFixed(decimals) + suffix
    : '—';
}
export function asRecord(value: unknown): Record<string, unknown> {
  return value && typeof value === 'object' && !Array.isArray(value)
    ? (value as Record<string, unknown>)
    : {};
}
export function asArray<T>(value: unknown): T[] {
  return Array.isArray(value) ? (value as T[]) : [];
}
export function formatStamp(value: unknown): string {
  if (typeof value !== 'number' || !Number.isFinite(value) || value <= 0) return 'Date unavailable';
  const date = new Date(value);
  return Number.isNaN(date.getTime())
    ? 'Date unavailable'
    : date.toLocaleDateString(undefined, { day: '2-digit', month: 'short', year: 'numeric' });
}
