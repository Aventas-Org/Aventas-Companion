import { useState } from 'react';
import type { MatchFilter } from '../types/match';
import { MatchFilter as MatchFilterTabs } from '../components/MatchFilter';
import { MatchHistoryItem } from '../components/MatchHistoryItem';
import { MatchDetailPanel } from '../components/MatchDetailPanel';
import { DemoDataNotice } from '../components/DemoDataNotice';
import { PageHeader, Signal } from '../components/WorkspaceUI';
import { useValorantAssets } from '../hooks/useValorantAssets';
import { getDemoMatches, getDemoMatchById } from '../services/matchData';
import type { Match } from '../types/match';

export function MatchHistoryPage() {
  const [filter, setFilter] = useState<MatchFilter>('all');
  const [selectedMatchId, setSelectedMatchId] = useState<string | null>(null);
  const art = useValorantAssets();

  const matches = getDemoMatches(filter);
  const selectedMatch: Match | undefined = selectedMatchId
    ? getDemoMatchById(selectedMatchId)
    : undefined;

  const handleFilterChange = (newFilter: MatchFilter) => {
    setFilter(newFilter);
    // Clear selection when filter changes to avoid stale IDs
    setSelectedMatchId(null);
  };

  const handleSelectMatch = (match: Match) => {
    setSelectedMatchId(match.id);
  };

  const handleClearSelection = () => {
    setSelectedMatchId(null);
  };

  return (
    <div className="page-stage space-y-6">
      <PageHeader
        eyebrow="Match Archive"
        title="Match History"
        description="Explore a sample match history. Your actual website records are available under Live Tracker once authorized."
        action={<Signal tone="warning">Sample data</Signal>}
      />

      <DemoDataNotice />

      {/* Filters + count */}
      <div className="flex flex-wrap items-center justify-between gap-4">
        <MatchFilterTabs value={filter} onChange={handleFilterChange} />
        <span className="font-mono text-xs text-ink-muted">
          {matches.length} {matches.length === 1 ? 'match' : 'matches'}
        </span>
      </div>

      {/* Content */}
      {matches.length === 0 ? (
        <EmptyState filter={filter} />
      ) : (
        <div className="grid grid-cols-1 gap-6 xl:grid-cols-3">
          {/* Match list */}
          <div className="xl:col-span-2">
            <MatchHistoryItem
              matches={matches}
              selectedId={selectedMatchId}
              onSelect={handleSelectMatch}
              art={art}
            />
          </div>

          {/* Detail panel */}
          <div className="xl:col-span-1">
            {selectedMatch ? (
              <MatchDetailPanel match={selectedMatch} onClose={handleClearSelection} art={art} />
            ) : (
              <div className="a-panel p-6 text-center">
                <p className="text-sm text-ink-muted">Select a match to view details.</p>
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
    <div className="flex flex-col items-center justify-center rounded-lg border border-dashed border-line bg-panel px-6 py-16 text-center">
      <div className="mx-auto mb-4 flex h-12 w-12 items-center justify-center rounded-xl bg-accent/10 text-accent">
        <svg
          width="24"
          height="24"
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
