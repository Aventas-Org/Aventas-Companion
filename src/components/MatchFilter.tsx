import type { MatchFilter } from '../types/match';

const OPTIONS: { value: MatchFilter; label: string }[] = [
  { value: 'all', label: 'All' },
  { value: 'wins', label: 'Wins' },
  { value: 'losses', label: 'Losses' },
];

interface MatchFilterProps {
  value: MatchFilter;
  onChange: (filter: MatchFilter) => void;
}

export function MatchFilter({ value, onChange }: MatchFilterProps) {
  return (
    <div role="group" aria-label="Filter matches" className="inline-flex">
      {OPTIONS.map((opt) => {
        const isActive = value === opt.value;
        return (
          <button
            key={opt.value}
            type="button"
            onClick={() => onChange(opt.value)}
            aria-pressed={isActive}
            className={[
              'border-b-2 px-3.5 py-1.5 font-display text-[14px] font-semibold uppercase tracking-[0.08em] transition-colors',
              'focus:outline-none focus-visible:ring-2 focus-visible:ring-accent/60',
              isActive
                ? 'border-accent text-ink'
                : 'border-transparent text-ink-muted hover:text-ink',
            ].join(' ')}
          >
            {opt.label}
          </button>
        );
      })}
    </div>
  );
}
