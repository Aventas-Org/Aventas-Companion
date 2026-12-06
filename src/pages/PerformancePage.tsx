import { useMemo, useState } from 'react';
import { ClutchBreakdown } from '../components/ClutchBreakdown';
import { DemoDataNotice } from '../components/DemoDataNotice';
import { EconomyImpactChart } from '../components/EconomyImpactChart';
import { MapHeatmap, type HeatMode } from '../components/MapHeatmap';
import { SectionCard } from '../components/SectionCard';
import { SegmentedControl } from '../components/SegmentedControl';
import { StatCard } from '../components/StatCard';
import { PageHeader } from '../components/WorkspaceUI';
import { useAnalysis } from '../hooks/useAnalysis';
import { useValorantAssets } from '../hooks/useValorantAssets';
import { collectFirstDuels, summarizeFirstDuels } from '../services/analysisStats';
import { mapArt } from '../services/valorant-assets.mjs';

type WindowId = 'history' | 'recent';

const WINDOW_OPTIONS = [
  { value: 'history' as const, label: 'Last 20 games' },
  { value: 'recent' as const, label: 'Last 5 games' },
];

const HEAT_OPTIONS = [
  { value: 'both' as const, label: 'Both' },
  { value: 'bloods' as const, label: 'First bloods' },
  { value: 'deaths' as const, label: 'First deaths' },
];

function pct(value: number | null): string {
  return value === null ? 'N/A' : `${Math.round(value)}%`;
}

export function PerformancePage() {
  const { history, recent } = useAnalysis();
  const art = useValorantAssets();
  const [windowId, setWindowId] = useState<WindowId>('history');
  const view = windowId === 'history' ? history : recent;

  const [heatMode, setHeatMode] = useState<HeatMode>('both');
  const [pinnedMap, setPinnedMap] = useState<string | null>(null);

  const allCells = useMemo(() => collectFirstDuels(view.rounds), [view.rounds]);

  // Maps ordered by how many opening duels were recorded on them.
  const mapCells = useMemo(() => {
    const byMap = new Map<string, typeof allCells>();
    for (const cell of allCells) {
      const list = byMap.get(cell.map);
      if (list) list.push(cell);
      else byMap.set(cell.map, [cell]);
    }
    return [...byMap.entries()]
      .map(([map, cells]) => ({ map, cells, summary: summarizeFirstDuels(cells) }))
      .sort((a, b) => b.cells.length - a.cells.length);
  }, [allCells]);

  const activeMap =
    pinnedMap && mapCells.some((entry) => entry.map === pinnedMap)
      ? pinnedMap
      : (mapCells[0]?.map ?? 'Ascent');

  const activeCells = useMemo(
    () => allCells.filter((cell) => cell.map === activeMap),
    [allCells, activeMap],
  );

  const activeMinimapUrl = mapArt(art, activeMap)?.minimap || null;
  const openingDuels = useMemo(() => summarizeFirstDuels(allCells), [allCells]);
  const eco = view.economy.breakdown.find((entry) => entry.buyType === 'eco') ?? null;

  return (
    <div className="page-stage space-y-6">
      <PageHeader
        eyebrow="Tactical Telemetry"
        title="Round Analysis"
        description="Round-by-round context: where your opening duels happen, how your economy converts, and how you hold up when you are outnumbered."
        action={
          <SegmentedControl
            ariaLabel="Analysis window"
            value={windowId}
            options={WINDOW_OPTIONS}
            onChange={setWindowId}
          />
        }
      />

      <DemoDataNotice />

      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
        <StatCard
          label="Rounds Analysed"
          value={String(view.rounds.length)}
          helper={`${view.matches.length} matches · ${pct(view.record.winRate)} win rate`}
          tone="default"
        />
        <StatCard
          label="Opening Duel Win Rate"
          value={pct(openingDuels.openingDuelWinRate)}
          helper={`${openingDuels.firstBloods} first bloods · ${openingDuels.firstDeaths} first deaths`}
          tone="accent"
        />
        <StatCard
          label="Clutch Win Rate"
          value={pct(view.clutch.winRate)}
          helper={`${view.clutch.wins}/${view.clutch.attempts} outnumbered rounds won`}
          tone={view.clutch.verdict === 'choking' ? 'warning' : 'accent'}
        />
        <StatCard
          label="Eco Round Win Rate"
          value={pct(eco?.winRate ?? null)}
          helper={
            eco ? `${eco.rounds} eco rounds · ${eco.averageSpend} avg credits` : 'No eco rounds'
          }
          tone="default"
        />
      </div>

      <div className="grid grid-cols-1 gap-6 xl:grid-cols-3">
        <SectionCard
          title="First blood / first death heatmap"
          subtitle={`${activeCells.length} opening duels plotted on ${activeMap}.`}
          className="xl:col-span-2"
          action={
            <SegmentedControl
              ariaLabel="Heatmap layer"
              value={heatMode}
              options={HEAT_OPTIONS}
              onChange={setHeatMode}
            />
          }
        >
          <div className="mb-4 flex flex-wrap gap-2">
            {mapCells.map((entry) => {
              const isActive = entry.map === activeMap;
              return (
                <button
                  key={entry.map}
                  type="button"
                  onClick={() => setPinnedMap(entry.map)}
                  aria-pressed={isActive}
                  className={[
                    'rounded-md border px-3 py-1.5 text-xs font-medium transition-colors',
                    'focus:outline-none focus-visible:ring-2 focus-visible:ring-accent/60',
                    isActive
                      ? 'border-accent/50 bg-accent/10 text-ink'
                      : 'border-line bg-panel text-ink-muted hover:text-ink',
                  ].join(' ')}
                >
                  {entry.map}
                  <span className="ml-2 font-mono text-ink-muted">{entry.cells.length}</span>
                </button>
              );
            })}
          </div>
          <MapHeatmap
            key={activeMap}
            map={activeMap}
            cells={activeCells}
            mode={heatMode}
            minimapUrl={activeMinimapUrl}
          />
        </SectionCard>

        <SectionCard
          title="Opening duels by map"
          subtitle="Where your first contacts are being won and lost."
        >
          <div className="flex flex-col gap-2">
            {mapCells.map((entry) => {
              const rate = entry.summary.openingDuelWinRate ?? 0;
              const isActive = entry.map === activeMap;
              const banner = mapArt(art, entry.map)?.banner ?? null;
              return (
                <button
                  key={entry.map}
                  type="button"
                  onClick={() => setPinnedMap(entry.map)}
                  aria-pressed={isActive}
                  className={[
                    'relative flex w-full items-center justify-between gap-3 overflow-hidden rounded-md border px-3 py-2.5 text-left transition-colors',
                    'focus:outline-none focus-visible:ring-2 focus-visible:ring-accent/60',
                    isActive
                      ? 'border-accent/50 bg-accent/10'
                      : 'border-line bg-panel hover:border-ink-muted/40',
                  ].join(' ')}
                >
                  {banner && (
                    <img
                      src={banner}
                      alt=""
                      aria-hidden="true"
                      className="pointer-events-none absolute inset-y-0 right-0 h-full w-1/2 object-cover opacity-15"
                      style={{
                        WebkitMaskImage: 'linear-gradient(90deg, transparent 0, #000 75%)',
                        maskImage: 'linear-gradient(90deg, transparent 0, #000 75%)',
                      }}
                      draggable={false}
                      loading="lazy"
                    />
                  )}
                  <div className="relative min-w-0">
                    <p className="font-display text-sm font-semibold text-ink">{entry.map}</p>
                    <p className="text-[11px] text-ink-muted">
                      {entry.summary.firstBloods} bloods · {entry.summary.firstDeaths} deaths
                    </p>
                  </div>
                  <div className="relative text-right">
                    <p
                      className={`a-number text-sm ${
                        rate >= 55
                          ? 'text-win'
                          : rate >= 45
                            ? 'text-warn'
                            : 'text-loss'
                      }`}
                    >
                      {Math.round(rate)}%
                    </p>
                    <p className="font-mono text-[11px] text-ink-muted">{entry.cells.length} duels</p>
                  </div>
                </button>
              );
            })}
          </div>
        </SectionCard>
      </div>

      <SectionCard
        title="Economy vs win rate"
        subtitle="Whether your buy decisions are converting rounds or burning credits."
      >
        <EconomyImpactChart economy={view.economy} />
      </SectionCard>

      <SectionCard
        title="Clutch breakdown"
        subtitle="Performance in outnumbered situations, split by man advantage."
      >
        <ClutchBreakdown clutch={view.clutch} />
      </SectionCard>
    </div>
  );
}
