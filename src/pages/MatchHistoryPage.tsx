import { useCallback, useMemo, useState } from 'react';
import type { Match, MatchFilter } from '../types/match';
import { MatchFilter as MatchFilterTabs } from '../components/MatchFilter';
import { MatchHistoryItem } from '../components/MatchHistoryItem';
import { MatchDetailPanel } from '../components/MatchDetailPanel';
import { DemoDataNotice } from '../components/DemoDataNotice';
import { PageHeader, Signal } from '../components/WorkspaceUI';
import { useAnalysis } from '../hooks/useAnalysis';
import { useValorantAssets } from '../hooks/useValorantAssets';

export function MatchHistoryPage() {
  const [filter, setFilter] = useState<MatchFilter>('all');
  const [selectedMatchId, setSelectedMatchId] = useState<string | null>(null);
  const art = useValorantAssets();
  const { matches: allMatches, isLive } = useAnalysis();

  const matches = useMemo(() => {
    if (filter === 'wins') return allMatches.filter((m) => m.result === 'victory');
    if (filter === 'losses') return allMatches.filter((m) => m.result === 'defeat');
    return allMatches;
  }, [allMatches, filter]);

  const selectedMatch: Match | undefined = useMemo(
    () => (selectedMatchId ? allMatches.find((m) => m.id === selectedMatchId) : undefined),
    [allMatches, selectedMatchId],
  );

  const handleFilterChange = (newFilter: MatchFilter) => {
    setFilter(newFilter);
    setSelectedMatchId(null);
  };

  const handleSelectMatch = useCallback((match: Match) => {
    setSelectedMatchId(match.id);
  }, []);

  const handleClearSelection = useCallback(() => {
    setSelectedMatchId(null);
  }, []);

  return (
    <div className="page-stage space-y-5">
      <PageHeader
        eyebrow="Match Archive"
        title="Match History"
        description={
          isLive
            ? 'Inspect your recorded matches, scoreboards, and round-by-round telemetry.'
            : 'Explore a sample match history. Your actual website records are available under Live Tracker once authorized.'
        }
        action={
          <Signal tone={isLive ? 'live' : 'warning'}>{isLive ? 'Live data' : 'Sample data'}</Signal>
        }
      />

      {!isLive && <DemoDataNotice />}

      {/* Unified filter bar */}
      <div className="flex flex-wrap items-center justify-between gap-3 rounded-[10px] border border-white/[0.07] bg-panel px-4 py-3">
        <MatchFilterTabs value={filter} onChange={handleFilterChange} />
        <span className="font-mono text-xs tabular-nums text-ink-muted">
          {matches.length} {matches.length === 1 ? 'match' : 'matches'}
        </span>
      </div>

      {/* Content */}
      {matches.length === 0 ? (
        <EmptyState filter={filter} />
      ) : (
        <div className="grid grid-cols-1 gap-5 xl:grid-cols-3">
          <div className="xl:col-span-2">
            <MatchHistoryItem
              matches={matches}
              selectedId={selectedMatchId}
              onSelect={handleSelectMatch}
              art={art}
            />
          </div>

          <div className="xl:col-span-1">
            {selectedMatch ? (
              <MatchDetailPanel match={selectedMatch} onClose={handleClearSelection} art={art} />
            ) : (
              <div className="rounded-[10px] border border-white/[0.07] bg-panel p-6 text-center">
                <p className="av-eyebrow">Match Inspector</p>
                <p className="mt-2 text-xs text-ink-muted">
                  Select a match from the list to inspect hit distribution, round timeline, and
                  minimap.
                </p>
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
}

function EmptyState({ filter }: { filter: MatchFilter }) {
  const message =
    filter === 'wins'
      ? 'No victories yet. Play a match to see your wins here.'
      : filter === 'losses'
        ? 'No defeats recorded. Play a match to see your losses here.'
        : 'No sample matches match this filter. Real history is in Live Tracker.';

  return (
    <div className="flex flex-col items-center justify-center rounded-[10px] border border-dashed border-white/[0.1] bg-panel px-6 py-16 text-center">
      <div className="mx-auto mb-3.5 flex h-11 w-11 items-center justify-center rounded-[8px] border border-accent/25 bg-accent/10 text-accent">
        <svg
          width="20"
          height="20"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.8"
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden="true"
        >
          <path d="M8 6h13" />
          <path d="M8 12h13" />
          <path d="M8 18h13" />
          <circle cx="3.5" cy="6" r="1.2" />
          <circle cx="3.5" cy="12" r="1.2" />
          <circle cx="3.5" cy="18" r="1.2" />
        </svg>
      </div>
      <p className="text-sm text-ink-muted">{message}</p>
    </div>
  );
}
