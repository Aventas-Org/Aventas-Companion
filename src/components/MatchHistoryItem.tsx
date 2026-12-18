import type { AssetIndex } from '../services/valorant-assets.d.mts';
import { mapArt } from '../services/valorant-assets.mjs';
import type { Match } from '../types/match';
import { AgentFace } from './ValorantGrind';

interface MatchHistoryItemProps {
  matches: Match[];
  selectedId: string | null;
  onSelect: (match: Match) => void;
  art?: AssetIndex | null;
}

function formatDate(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) {
    return 'Unknown date';
  }
  return date.toLocaleString(undefined, {
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
}

function kdNumber(kills: number, deaths: number): number {
  if (deaths === 0) return kills;
  return kills / deaths;
}

export function MatchHistoryItem({
  matches,
  selectedId,
  onSelect,
  art = null,
}: MatchHistoryItemProps) {
  if (matches.length === 0) {
    return null;
  }

  return (
    <div className="flex flex-col gap-1">
      {matches.map((match) => {
        const isSelected = match.id === selectedId;
        const isVictory = match.result === 'victory';
        const mapBanner = mapArt(art, match.map)?.banner ?? null;
        const kd = kdNumber(match.kills, match.deaths);
        const kdTone = kd >= 1.2 ? 'text-win' : kd < 0.9 ? 'text-loss' : 'text-ink-muted';

        return (
          <button
            key={match.id}
            type="button"
            onClick={() => onSelect(match)}
            aria-pressed={isSelected}
            className={[
              'group relative flex w-full items-center justify-between gap-4 overflow-hidden border bg-panel/95 py-3.5 pl-5 pr-4 text-left transition-colors [clip-path:polygon(0_0,100%_0,100%_calc(100%-10px),calc(100%-10px)_100%,0_100%)]',
              'focus:outline-none focus-visible:ring-2 focus-visible:ring-accent/60',
              isSelected
                ? 'border-accent/60 bg-accent/[0.06]'
                : 'border-white/[0.07] hover:border-white/[0.15] hover:bg-white/[0.025]',
            ].join(' ')}
          >
            {/* 3px Tracker.gg outcome bar */}
            <span
              aria-hidden="true"
              className={[
                'absolute inset-y-0 left-0 w-[4px]',
                isVictory ? 'bg-win' : 'bg-loss',
              ].join(' ')}
            />

            {/* Subtle gradient-masked map banner */}
            {mapBanner && (
              <img
                src={mapBanner}
                alt=""
                aria-hidden="true"
                className="pointer-events-none absolute inset-y-0 right-0 h-full w-1/2 object-cover opacity-[0.12] transition-opacity group-hover:opacity-[0.18]"
                style={{
                  WebkitMaskImage: 'linear-gradient(90deg, transparent 0%, #000 75%)',
                  maskImage: 'linear-gradient(90deg, transparent 0%, #000 75%)',
                }}
                draggable={false}
                loading="lazy"
              />
            )}

            {/* Left: AgentFace + Map / Mode / Date */}
            <div className="relative flex min-w-0 items-center gap-3.5">
              <AgentFace agent={match.agent ?? null} art={art} size={44} />
              <div className="min-w-0">
                <div className="flex items-center gap-2">
                  <span
                    className={[
                      'hud-result !text-[13px]',
                      isVictory ? 'text-win' : 'text-loss',
                    ].join(' ')}
                  >
                    {isVictory ? 'Win' : 'Loss'}
                  </span>
                  <span className="text-white/20" aria-hidden="true">
                    ·
                  </span>
                  <p className="truncate font-display text-[20px] font-bold uppercase leading-none tracking-[0.04em] text-ink">
                    {match.map}
                  </p>
                  {match.agent && (
                    <span className="hidden truncate text-[13px] text-ink-muted sm:inline">
                      · {match.agent}
                    </span>
                  )}
                </div>
                <p className="mt-1.5 truncate text-[12.5px] text-ink-muted">
                  {match.mode ? `${match.mode} · ` : ''}
                  {formatDate(match.date)}
                </p>
              </div>
            </div>

            {/* Right: Scannable tabular columns */}
            <div className="relative flex shrink-0 items-center gap-4 sm:gap-5">
              {/* Score */}
              <div className="min-w-[54px] text-right">
                <p className="font-display text-[20px] font-semibold leading-none tabular-nums text-ink">
                  {match.score}
                </p>
                <p className="mt-1 font-display text-[10.5px] font-semibold uppercase tracking-[0.12em] text-ink-muted">
                  Score
                </p>
              </div>

              {/* K/D/A + K/D */}
              <div className="hidden min-w-[78px] text-right sm:block">
                <p className="font-display text-[20px] font-semibold leading-none tabular-nums text-ink">
                  <span>{match.kills}</span>
                  <span className="text-ink-muted/60"> / </span>
                  <span>{match.deaths}</span>
                  <span className="text-ink-muted/60"> / </span>
                  <span className="text-ink-muted">{match.assists}</span>
                </p>
                <p
                  className={`mt-1 font-display text-[11.5px] font-semibold uppercase tracking-[0.08em] tabular-nums ${kdTone}`}
                >
                  {kd.toFixed(2)} K/D
                </p>
              </div>

              {/* ACS */}
              {typeof match.acs === 'number' && Number.isFinite(match.acs) && (
                <div className="hidden min-w-[40px] text-right md:block">
                  <p className="font-display text-[20px] font-semibold leading-none tabular-nums text-ink">
                    {match.acs}
                  </p>
                  <p className="mt-1 font-display text-[10.5px] font-semibold uppercase tracking-[0.12em] text-ink-muted">
                    ACS
                  </p>
                </div>
              )}

              {/* HS% */}
              {typeof match.headshotPercent === 'number' &&
                Number.isFinite(match.headshotPercent) && (
                  <div className="hidden min-w-[40px] text-right lg:block">
                    <p className="font-display text-[20px] font-semibold leading-none tabular-nums text-ink">
                      {Math.round(match.headshotPercent)}%
                    </p>
                    <p className="mt-1 font-display text-[10.5px] font-semibold uppercase tracking-[0.12em] text-ink-muted">
                      HS%
                    </p>
                  </div>
                )}

              {/* RR delta */}
              {typeof match.rrChange === 'number' && Number.isFinite(match.rrChange) && (
                <span
                  className={[
                    'hidden min-w-[64px] border px-2 py-1 text-center font-display text-[14px] font-semibold uppercase tracking-[0.04em] tabular-nums sm:inline-block',
                    match.rrChange >= 0
                      ? 'border-win/25 bg-win/10 text-win'
                      : 'border-loss/25 bg-loss/10 text-loss',
                  ].join(' ')}
                >
                  {match.rrChange >= 0 ? '+' : ''}
                  {match.rrChange} RR
                </span>
              )}

              <svg
                width="15"
                height="15"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
                className={`shrink-0 transition-transform ${
                  isSelected ? 'rotate-90 text-accent' : 'text-ink-muted group-hover:text-ink'
                }`}
                aria-hidden="true"
              >
                <path d="M9 18l6-6-6-6" />
              </svg>
            </div>
          </button>
        );
      })}
    </div>
  );
}
