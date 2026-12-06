import type { AssetIndex } from '../services/valorant-assets.d.mts';
import { mapArt } from '../services/valorant-assets.mjs';
import type { Match, MatchResult } from '../types/match';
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
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
}

function kdRatio(kills: number, deaths: number): string {
  if (deaths === 0) return kills.toFixed(1);
  return (kills / deaths).toFixed(2);
}

function ResultBadge({ result }: { result: MatchResult }) {
  const isVictory = result === 'victory';
  return (
    <span
      className={[
        'inline-flex items-center rounded-full px-2 py-0.5 text-[11px] font-semibold uppercase tracking-wide',
        isVictory ? 'bg-win/15 text-win' : 'bg-loss/15 text-loss',
      ].join(' ')}
    >
      {isVictory ? 'Victory' : 'Defeat'}
    </span>
  );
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
    <div className="flex flex-col gap-2.5">
      {matches.map((match) => {
        const isSelected = match.id === selectedId;
        const isVictory = match.result === 'victory';
        const mapBanner = mapArt(art, match.map)?.banner ?? null;

        return (
          <button
            key={match.id}
            type="button"
            onClick={() => onSelect(match)}
            aria-pressed={isSelected}
            className={[
              'tr-match a-press relative flex w-full items-center justify-between gap-4 border p-3.5 text-left transition-colors',
              'focus:outline-none focus-visible:ring-2 focus-visible:ring-accent/60',
              isVictory ? 'is-win' : 'is-loss',
              isSelected
                ? 'border-accent/60 ring-1 ring-accent/40'
                : 'border-line/80 hover:border-ink-muted/40',
            ].join(' ')}
          >
            {mapBanner && (
              <img
                src={mapBanner}
                alt=""
                aria-hidden="true"
                className="tr-match-map"
                draggable={false}
                loading="lazy"
              />
            )}

            <div className="relative flex min-w-0 items-center gap-3.5">
              <AgentFace agent={match.agent ?? null} art={art} size={40} />
              <div className="min-w-0">
                <div className="flex flex-wrap items-center gap-2">
                  <ResultBadge result={match.result} />
                  <p className="truncate font-display text-[15px] font-semibold text-ink">
                    {match.map}
                  </p>
                  {match.agent && (
                    <span className="hidden text-xs text-ink-muted sm:inline">· {match.agent}</span>
                  )}
                </div>
                <p className="mt-0.5 truncate text-xs text-ink-muted">
                  {match.mode ? `${match.mode} · ` : ''}
                  {formatDate(match.date)}
                </p>
              </div>
            </div>

            <div className="relative flex shrink-0 items-center gap-5 sm:gap-6">
              <div className="text-right">
                <p className="a-number text-sm text-ink">{match.score}</p>
                <p className="font-mono text-[11px] text-ink-muted">
                  {kdRatio(match.kills, match.deaths)} K/D
                </p>
              </div>

              <div className="hidden text-right sm:block">
                <p className="a-number text-sm text-ink">
                  <span className="text-win">{match.kills}</span>
                  <span className="text-ink-muted"> / </span>
                  <span className="text-loss">{match.deaths}</span>
                  <span className="text-ink-muted"> / </span>
                  <span className="text-ink-muted">{match.assists}</span>
                </p>
                <p className="text-[11px] text-ink-muted">K / D / A</p>
              </div>

              {typeof match.acs === 'number' && Number.isFinite(match.acs) && (
                <div className="hidden text-right md:block">
                  <p className="a-number text-sm text-ink">{match.acs}</p>
                  <p className="text-[11px] text-ink-muted">ACS</p>
                </div>
              )}

              <svg
                width="16"
                height="16"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
                className={`transition-transform ${isSelected ? 'rotate-90 text-accent' : 'text-ink-muted'}`}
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
