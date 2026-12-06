import type { ClutchAnalysis } from '../services/analysisStats';

const VERDICT_STYLES: Record<
  ClutchAnalysis['verdict'],
  { label: string; className: string; blurb: string }
> = {
  clutch: {
    label: 'Clutch player',
    className: 'bg-emerald-500/15 text-emerald-300',
    blurb: 'You win more than your share of outnumbered rounds.',
  },
  steady: {
    label: 'Steady under pressure',
    className: 'bg-line text-ink',
    blurb: 'You convert clutches at roughly the rank average.',
  },
  choking: {
    label: 'Losing the clutch',
    className: 'bg-red-500/15 text-red-300',
    blurb: 'You convert fewer clutches than the rank average.',
  },
};

interface ClutchBreakdownProps {
  clutch: ClutchAnalysis;
}

/** Performance specifically in outnumbered situations, versus rank benchmarks. */
export function ClutchBreakdown({ clutch }: ClutchBreakdownProps) {
  const verdict = VERDICT_STYLES[clutch.verdict];

  return (
    <div className="flex flex-col gap-5">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-3">
          <span className={`rounded-full px-3 py-1 text-xs font-semibold ${verdict.className}`}>
            {verdict.label}
          </span>
          <span className="text-xs text-ink-muted">{verdict.blurb}</span>
        </div>
        <span className="text-xs text-ink-muted">
          <span className="a-number text-ink">{clutch.wins}/{clutch.attempts}</span> situations won
          {clutch.winRate !== null && clutch.expectedRate !== null && (
            <>
              {' · '}
              <span className="a-number text-ink">{Math.round(clutch.winRate)}%</span>
              {' vs '}
              <span className="a-number">{Math.round(clutch.expectedRate)}%</span> rank average
            </>
          )}
        </span>
      </div>

      {clutch.breakdown.length === 0 ? (
        <p className="workspace-panel border-dashed px-4 py-8 text-center text-xs text-ink-muted">
          No clutch situations recorded in this window.
        </p>
      ) : (
        <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-5">
          {clutch.breakdown.map((entry) => {
            const winRate = entry.winRate ?? 0;
            const ahead = entry.delta >= 0;
            return (
              <div key={entry.type} className="workspace-panel p-3.5">
                <div className="flex items-center justify-between">
                  <span className="font-display text-sm font-semibold text-ink">{entry.type}</span>
                  <span className="a-number text-[11px] text-ink-muted">
                    {entry.wins}/{entry.attempts}
                  </span>
                </div>
                <p
                  className={`a-number mt-1.5 text-xl leading-none ${ahead ? 'text-emerald-300' : 'text-red-300'}`}
                >
                  {Math.round(winRate)}%
                </p>
                <div className="relative mt-2.5 h-1.5 w-full rounded-full bg-line/80">
                  <div
                    className={`h-full rounded-full ${ahead ? 'bg-emerald-400' : 'bg-red-400'}`}
                    style={{ width: `${Math.min(100, Math.max(0, winRate))}%` }}
                  />
                  {/* Rank-average benchmark tick */}
                  <span
                    className="absolute -top-1 h-3.5 w-0.5 bg-ink-muted"
                    style={{ left: `${Math.min(100, Math.max(0, entry.benchmark))}%` }}
                    title={`Rank average ${entry.benchmark}%`}
                  />
                </div>
                <p className="mt-2 text-[10px] text-ink-muted">
                  Avg <span className="a-number">{entry.benchmark}%</span> ·{' '}
                  <span className={`a-number ${ahead ? 'text-emerald-400' : 'text-red-400'}`}>
                    {entry.delta >= 0 ? '+' : ''}
                    {Math.round(entry.delta)} pts
                  </span>
                </p>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
