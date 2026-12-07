import { buildSessionCoach } from '../services/session-coach.mjs';

const toneBadge = {
  idle: 'border-white/10 bg-white/[0.04] text-ink-muted',
  go: 'border-win/30 bg-win/10 text-win',
  warn: 'border-warn/35 bg-warn/10 text-warn',
  stop: 'border-loss/35 bg-loss/10 text-loss',
} as const;

const toneDot = {
  idle: 'bg-ink-muted/60',
  go: 'bg-win',
  warn: 'bg-warn',
  stop: 'bg-loss',
} as const;

/** Compact single-row tactical session status strip: queue advice, today's W-L, and net RR. */
export function SessionCoach({ rows }: { rows: unknown[] }) {
  const c = buildSessionCoach(rows, Date.now(), -new Date().getTimezoneOffset());
  const best = c.blocks.find((b) => b.label === c.bestBlock);
  const adviceHint =
    c.signals.length > 0
      ? c.signals[0]
      : best
        ? `Best window: ${best.label} (${best.winRate}% WR)`
        : c.verdict.text;

  return (
    <section
      className="cw-enter flex flex-wrap items-center justify-between gap-x-4 gap-y-2 rounded-[10px] border border-white/[0.07] bg-panel/85 px-4 py-2.5"
      aria-label="Session coach"
    >
      <div className="flex min-w-0 flex-1 items-center gap-3">
        <span
          className={
            'inline-flex shrink-0 items-center gap-1.5 rounded-md border px-2 py-0.5 text-[11px] font-semibold tracking-tight ' +
            toneBadge[c.verdict.tone]
          }
        >
          <span className={'size-1.5 rounded-full ' + toneDot[c.verdict.tone]} aria-hidden="true" />
          {c.verdict.label}
        </span>
        <p className="truncate text-[12px] text-ink-muted" title={c.verdict.text}>
          {adviceHint}
        </p>
      </div>

      <div className="flex shrink-0 items-center gap-3 text-[12px]">
        <span className="text-[11px] uppercase tracking-[0.08em] text-ink-muted">Today</span>
        {c.live ? (
          <>
            <span className="font-mono font-semibold tabular-nums text-ink">
              <span className="text-win">{c.wins}W</span>
              <span className="mx-1 text-ink-muted/60">-</span>
              <span className="text-loss">{c.losses}L</span>
            </span>
            {c.netRR !== null && (
              <span
                className={
                  'rounded-md border px-2 py-0.5 font-mono text-[11px] font-semibold tabular-nums ' +
                  (c.netRR >= 0
                    ? 'border-win/25 bg-win/10 text-win'
                    : 'border-loss/25 bg-loss/10 text-loss')
                }
              >
                {c.netRR >= 0 ? '+' : ''}
                {c.netRR} RR
              </span>
            )}
            {c.tilt > 0 && (
              <span
                className="hidden border-l border-white/[0.07] pl-3 font-mono text-[11px] tabular-nums text-ink-muted sm:inline"
                title={`Tilt index: ${c.tilt}/100`}
              >
                Tilt {c.tilt}%
              </span>
            )}
          </>
        ) : (
          <span className="font-mono text-[11px] tabular-nums text-ink-muted">0W - 0L · Fresh</span>
        )}
      </div>
    </section>
  );
}
