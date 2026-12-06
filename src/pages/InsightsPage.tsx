import { useMemo, useState } from 'react';
import { DemoDataNotice } from '../components/DemoDataNotice';
import { INSIGHT_CATEGORY_LABELS, InsightCard } from '../components/InsightCard';
import { SectionCard } from '../components/SectionCard';
import { SegmentedControl } from '../components/SegmentedControl';
import { PageHeader } from '../components/WorkspaceUI';
import { useAnalysis } from '../hooks/useAnalysis';
import { filterRoundsByMatches } from '../services/analysisStats';
import { analyzeWindow } from '../services/analysisView';

type WindowId = 'recent' | 'history';

const WINDOW_OPTIONS = [
  { value: 'recent' as const, label: 'Last 5 games' },
  { value: 'history' as const, label: 'Last 20 games' },
];

function pct(value: number | null): string {
  return value === null ? 'N/A' : `${Math.round(value)}%`;
}

export function InsightsPage() {
  const { session, history, recent } = useAnalysis();
  const [windowId, setWindowId] = useState<WindowId>('recent');
  const [selectedAgent, setSelectedAgent] = useState<string>('all');
  const [selectedMap, setSelectedMap] = useState<string>('all');

  const baseView = windowId === 'recent' ? recent : history;

  const agentOptions = useMemo(() => {
    const set = new Set<string>();
    for (const match of baseView.matches) {
      if (match.agent) set.add(match.agent);
    }
    return Array.from(set).sort((a, b) => a.localeCompare(b));
  }, [baseView.matches]);

  const mapOptions = useMemo(() => {
    const set = new Set<string>();
    for (const match of baseView.matches) {
      if (match.map) set.add(match.map);
    }
    return Array.from(set).sort((a, b) => a.localeCompare(b));
  }, [baseView.matches]);

  const effectiveAgent = agentOptions.includes(selectedAgent) ? selectedAgent : 'all';
  const effectiveMap = mapOptions.includes(selectedMap) ? selectedMap : 'all';
  const isFiltered = effectiveAgent !== 'all' || effectiveMap !== 'all';

  const view = useMemo(() => {
    if (!isFiltered) return baseView;
    const filteredMatches = baseView.matches.filter((match) => {
      if (effectiveAgent !== 'all' && match.agent !== effectiveAgent) return false;
      if (effectiveMap !== 'all' && match.map !== effectiveMap) return false;
      return true;
    });
    const matchIds = filteredMatches.map((match) => match.id);
    const filteredRounds = filterRoundsByMatches(baseView.rounds, matchIds);
    return analyzeWindow(session, filteredMatches, filteredRounds);
  }, [baseView, effectiveAgent, effectiveMap, isFiltered, session]);

  const headlineIds = new Set(view.insights.map((insight) => insight.id));
  const remaining = view.allInsights.filter((insight) => !headlineIds.has(insight.id));

  return (
    <div className="page-stage space-y-7">
      <PageHeader
        eyebrow="Aventas / Intelligence"
        title="Insights"
        description="Automated takeaways from your match data — no numbers to decode, just what to change before your next queue."
        action={
          <SegmentedControl
            ariaLabel="Insights window"
            value={windowId}
            options={WINDOW_OPTIONS}
            onChange={setWindowId}
          />
        }
      />

      <DemoDataNotice />

      <section
        aria-label="Insight slice filters"
        className="workspace-panel flex flex-wrap items-center justify-between gap-3 p-4"
      >
        <div className="flex flex-wrap items-center gap-3">
          <label className="flex items-center gap-2 text-xs text-ink-muted">
            <span className="a-eyebrow">Agent</span>
            <select
              aria-label="Filter insights by agent"
              className="a-input !min-h-[35px] !w-auto !py-1.5"
              value={effectiveAgent}
              onChange={(e) => setSelectedAgent(e.target.value)}
            >
              <option value="all">All agents</option>
              {agentOptions.map((agent) => (
                <option key={agent} value={agent}>
                  {agent}
                </option>
              ))}
            </select>
          </label>

          <label className="flex items-center gap-2 text-xs text-ink-muted">
            <span className="a-eyebrow">Map</span>
            <select
              aria-label="Filter insights by map"
              className="a-input !min-h-[35px] !w-auto !py-1.5"
              value={effectiveMap}
              onChange={(e) => setSelectedMap(e.target.value)}
            >
              <option value="all">All maps</option>
              {mapOptions.map((map) => (
                <option key={map} value={map}>
                  {map}
                </option>
              ))}
            </select>
          </label>

          {isFiltered && (
            <button
              type="button"
              className="a-button"
              onClick={() => {
                setSelectedAgent('all');
                setSelectedMap('all');
              }}
            >
              Reset slice
            </button>
          )}
        </div>

        <p className="text-xs text-ink-muted">
          <span className="a-number text-ink">{view.record.matches}</span>{' '}
          {view.record.matches === 1 ? 'match' : 'matches'} ·{' '}
          <span className="a-number text-ink">{view.rounds.length}</span> rounds
        </p>
      </section>

      <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
        <div className="workspace-panel p-5">
          <p className="a-eyebrow">Record</p>
          <p className="a-number mt-2 text-[28px] leading-none text-ink">
            {view.record.wins}
            <span className="text-ink-muted">W</span> {view.record.losses}
            <span className="text-ink-muted">L</span>
          </p>
          <p className="mt-2 text-[11px] text-ink-muted">
            {pct(view.record.winRate)} win rate over {view.record.matches} matches
          </p>
        </div>
        <div className="workspace-panel p-5">
          <p className="a-eyebrow">Rounds analysed</p>
          <p className="a-number mt-2 text-[28px] leading-none text-accent">{view.rounds.length}</p>
          <p className="mt-2 text-[11px] text-ink-muted">
            {view.utility.flashAssists} teammate kills created by your flashes
          </p>
        </div>
        <div className="workspace-panel p-5">
          <p className="a-eyebrow">Top focus right now</p>
          <p className="mt-2 text-sm font-semibold leading-snug text-amber-300">
            {view.insights[0]?.title ?? 'No standout issue — keep grinding.'}
          </p>
        </div>
      </div>

      <SectionCard
        title="This week's takeaways"
        subtitle="The three highest-impact findings, ranked by how much they are costing you."
      >
        {view.insights.length === 0 ? (
          <p className="rounded-lg border border-dashed border-line bg-panel px-4 py-10 text-center text-sm text-ink-muted">
            Not enough data in this slice to generate takeaways yet.
          </p>
        ) : (
          <div className="flex flex-col gap-3">
            {view.insights.map((insight) => (
              <InsightCard key={insight.id} insight={insight} />
            ))}
          </div>
        )}
      </SectionCard>

      {remaining.length > 0 && (
        <SectionCard
          title={`All signals (${remaining.length})`}
          subtitle="Everything else the analysis noticed, in case you want to dig deeper."
        >
          <div className="flex flex-col gap-3">
            {remaining.map((insight) => (
              <InsightCard key={insight.id} insight={insight} />
            ))}
          </div>
          <p className="mt-4 text-[11px] text-ink-muted">
            Categories: {Object.values(INSIGHT_CATEGORY_LABELS).join(' · ')}
          </p>
        </SectionCard>
      )}
    </div>
  );
}
