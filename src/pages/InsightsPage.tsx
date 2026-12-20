import { useMemo, useState } from 'react';
import { DemoDataNotice } from '../components/DemoDataNotice';
import { INSIGHT_CATEGORY_LABELS, InsightCard } from '../components/InsightCard';
import { SegmentedControl } from '../components/SegmentedControl';
import { PageHeader, Signal } from '../components/WorkspaceUI';
import type { NavId } from '../components/nav';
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

export function InsightsPage({ onNavigate }: { onNavigate?: (id: NavId) => void }) {
  const { session, history, recent, isLive } = useAnalysis();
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
    <div className="page-stage space-y-5">
      <PageHeader
        eyebrow="Aventas / Intelligence"
        title="Insights"
        description="Automated takeaways from your match data — no numbers to decode, just what to change before your next queue."
        action={
          <>
            <Signal tone={isLive ? 'live' : 'warning'}>
              {isLive ? 'Live data' : 'Sample data'}
            </Signal>
            <SegmentedControl
              ariaLabel="Insights window"
              value={windowId}
              options={WINDOW_OPTIONS}
              onChange={setWindowId}
            />
          </>
        }
      />

      {!isLive && <DemoDataNotice />}

      <section
        aria-label="Insight slice filters"
        className="flex flex-wrap items-center justify-between gap-3 rounded-[10px] border border-white/[0.07] bg-panel px-4 py-3"
      >
        <div className="flex flex-wrap items-center gap-3">
          <label className="flex items-center gap-2 text-xs text-ink-muted">
            <span className="av-eyebrow">Agent</span>
            <select
              aria-label="Filter insights by agent"
              className="rounded-[7px] border border-white/[0.08] bg-app/80 px-2.5 py-1.5 text-xs text-ink focus:border-accent focus:outline-none"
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
            <span className="av-eyebrow">Map</span>
            <select
              aria-label="Filter insights by map"
              className="rounded-[7px] border border-white/[0.08] bg-app/80 px-2.5 py-1.5 text-xs text-ink focus:border-accent focus:outline-none"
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
              className="a-button !py-1.5"
              onClick={() => {
                setSelectedAgent('all');
                setSelectedMap('all');
              }}
            >
              Reset slice
            </button>
          )}
        </div>

        <p className="font-mono text-xs tabular-nums text-ink-muted">
          <span className="font-semibold text-ink">{view.record.matches}</span>{' '}
          {view.record.matches === 1 ? 'match' : 'matches'} ·{' '}
          <span className="font-semibold text-ink">{view.rounds.length}</span> rounds
        </p>
      </section>

      <div className="grid grid-cols-1 gap-3.5 sm:grid-cols-3">
        <div className="rounded-[10px] border border-white/[0.07] bg-panel px-4 py-3.5">
          <p className="av-eyebrow">Record</p>
          <p className="mt-2 font-display text-2xl font-semibold leading-none tabular-nums text-ink">
            {view.record.wins}
            <span className="text-ink-muted">W</span> {view.record.losses}
            <span className="text-ink-muted">L</span>
          </p>
          <p className="mt-2 text-xs tabular-nums text-ink-muted">
            {pct(view.record.winRate)} win rate over {view.record.matches} matches
          </p>
        </div>
        <div className="rounded-[10px] border border-white/[0.07] bg-panel px-4 py-3.5">
          <p className="av-eyebrow">Rounds analysed</p>
          <p className="mt-2 font-display text-2xl font-semibold leading-none tabular-nums text-accent">
            {view.rounds.length}
          </p>
          <p className="mt-2 text-xs tabular-nums text-ink-muted">
            {view.utility.flashAssists} teammate kills created by your flashes
          </p>
        </div>
        <div className="flex flex-col justify-between gap-3 rounded-[10px] border border-white/[0.07] bg-panel px-4 py-3.5">
          <div>
            <p className="av-eyebrow">Top focus right now</p>
            <p className="mt-2 text-sm font-semibold leading-snug text-warn">
              {view.insights[0]?.title ?? 'No standout issue — keep grinding.'}
            </p>
          </div>
          {onNavigate && (
            <button
              type="button"
              onClick={() => onNavigate('grind')}
              className="a-button a-button-primary self-start"
            >
              Practice in The Grind
            </button>
          )}
        </div>
      </div>

      <section className="rounded-[10px] border border-white/[0.07] bg-panel p-5">
        <div>
          <h3 className="av-eyebrow">This week&apos;s takeaways</h3>
          <p className="mt-1 text-xs text-ink-muted">
            The three highest-impact findings, ranked by how much they are costing you.
          </p>
        </div>
        <div className="mt-4">
          {view.insights.length === 0 ? (
            <p className="rounded-[8px] border border-dashed border-white/[0.1] bg-app/45 px-4 py-10 text-center text-sm text-ink-muted">
              Not enough data in this slice to generate takeaways yet.
            </p>
          ) : (
            <div className="flex flex-col gap-3">
              {view.insights.map((insight) => (
                <InsightCard key={insight.id} insight={insight} />
              ))}
            </div>
          )}
        </div>
      </section>

      {remaining.length > 0 && (
        <section className="rounded-[10px] border border-white/[0.07] bg-panel p-5">
          <div>
            <h3 className="av-eyebrow">All signals ({remaining.length})</h3>
            <p className="mt-1 text-xs text-ink-muted">
              Everything else the analysis noticed, in case you want to dig deeper.
            </p>
          </div>
          <div className="mt-4 flex flex-col gap-3">
            {remaining.map((insight) => (
              <InsightCard key={insight.id} insight={insight} />
            ))}
          </div>
          <p className="mt-4 text-[11px] text-ink-muted">
            Categories: {Object.values(INSIGHT_CATEGORY_LABELS).join(' · ')}
          </p>
        </section>
      )}
    </div>
  );
}
