import type { BuyType } from '../types/analysis';
import type { EconomyAnalysis } from '../services/analysisStats';

const BAR_COLORS: Record<BuyType, string> = {
  eco: 'bg-ink-muted',
  force: 'bg-amber-400',
  half: 'bg-sky-400',
  full: 'bg-accent',
};

function winRateColor(winRate: number | null): string {
  if (winRate === null) return 'text-ink-muted';
  if (winRate >= 60) return 'text-emerald-300';
  if (winRate >= 45) return 'text-amber-300';
  return 'text-red-300';
}

interface EconomyImpactChartProps {
  economy: EconomyAnalysis;
}

/** Win rate by spending posture, plus the specific rounds that leaked credits. */
export function EconomyImpactChart({ economy }: EconomyImpactChartProps) {
  return (
    <div className="flex flex-col gap-5">
      <div className="flex flex-col gap-4">
        {economy.breakdown.map((entry) => {
          const winRate = entry.winRate ?? 0;
          const hasRounds = entry.rounds > 0;
          return (
            <div key={entry.buyType} className={hasRounds ? '' : 'opacity-40'}>
              <div className="flex flex-wrap items-baseline justify-between gap-2 text-xs">
                <span className="font-display font-medium text-ink">{entry.label}</span>
                <span className="text-ink-muted">
                  <span className="a-number">{entry.rounds}</span> rounds ·{' '}
                  <span className="a-number">{entry.averageSpend}</span> avg credits
                </span>
                <span className={`a-number text-sm ${winRateColor(entry.winRate)}`}>
                  {entry.winRate === null ? 'N/A' : `${Math.round(entry.winRate)}%`}
                </span>
              </div>
              <div className="mt-1.5 h-2.5 w-full overflow-hidden rounded-full bg-line/80">
                <div
                  className={`h-full rounded-full ${BAR_COLORS[entry.buyType]} transition-[width]`}
                  style={{ width: `${Math.min(100, Math.max(0, winRate))}%` }}
                />
              </div>
            </div>
          );
        })}
      </div>

      <div className="flex flex-wrap items-center justify-between gap-2 border-t border-line/70 pt-3 text-[11px] text-ink-muted">
        <span>Bars are round win rate per buy type.</span>
        <span>50% would be an even split.</span>
      </div>

      <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
        <div className="workspace-panel p-3.5">
          <p className="text-[10px] font-medium uppercase tracking-wider text-ink-muted">
            Over-buys on eco
          </p>
          <p className="a-number mt-1.5 text-2xl leading-none text-amber-300">
            {economy.overbuyCount}
          </p>
        </div>
        <div className="workspace-panel p-3.5">
          <p className="text-[10px] font-medium uppercase tracking-wider text-ink-muted">
            Under-buys on full
          </p>
          <p className="a-number mt-1.5 text-2xl leading-none text-red-300">
            {economy.underbuyCount}
          </p>
        </div>
        <div className="workspace-panel p-3.5">
          <p className="text-[10px] font-medium uppercase tracking-wider text-ink-muted">
            Credits burned
          </p>
          <p className="a-number mt-1.5 text-2xl leading-none text-ink">
            {economy.wastedCredits.toLocaleString()}
          </p>
        </div>
      </div>

      {economy.flags.length > 0 && (
        <div>
          <p className="text-[10px] font-medium uppercase tracking-wider text-ink-muted">
            Flagged rounds
          </p>
          <ul className="mt-2 flex flex-col gap-2">
            {economy.flags.slice(0, 4).map((flag) => (
              <li
                key={`${flag.matchId}-${flag.round}`}
                className="workspace-panel flex items-start gap-2.5 p-2.5"
              >
                <span
                  className={[
                    'mt-0.5 shrink-0 rounded px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-wider',
                    flag.kind === 'overbuy'
                      ? 'bg-amber-500/15 text-amber-300'
                      : 'bg-red-500/15 text-red-300',
                  ].join(' ')}
                >
                  {flag.kind === 'overbuy' ? 'Over-buy' : 'Under-buy'}
                </span>
                <div>
                  <p className="text-xs text-ink">
                    {flag.map} · round <span className="a-number">{flag.round}</span> ·{' '}
                    <span className="a-number">{flag.spend}</span> avg credits
                  </p>
                  <p className="mt-0.5 text-[11px] text-ink-muted">{flag.note}</p>
                </div>
              </li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}
