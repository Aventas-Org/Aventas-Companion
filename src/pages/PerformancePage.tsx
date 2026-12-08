import { useMemo, useState } from 'react';
import { ClutchBreakdown } from '../components/ClutchBreakdown';
import { DemoDataNotice } from '../components/DemoDataNotice';
import { EconomyImpactChart } from '../components/EconomyImpactChart';
import { MapHeatmap, type HeatMode } from '../components/MapHeatmap';
import { SegmentedControl } from '../components/SegmentedControl';
import { PageHeader, Signal } from '../components/WorkspaceUI';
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

function StatTile({
  label,
  value,
  helper,
  tone = 'default',
}: {
  label: string;
  value: string;
  helper: string;
  tone?: 'default' | 'accent' | 'warning';
}) {
  const valueTone =
    tone === 'warning' ? 'text-warn' : tone === 'accent' ? 'text-accent' : 'text-ink';
  return (
    <div className="rounded-[10px] border border-white/[0.07] bg-panel px-4 py-3.5">
      <p className="av-eyebrow">{label}</p>
      <p
        className={`mt-2 font-display text-2xl font-semibold leading-none tabular-nums ${valueTone}`}
      >
        {value}
      </p>
      <p className="mt-2 text-xs leading-none text-ink-muted">{helper}</p>
    </div>
  );
}

export function PerformancePage() {
  const { history, recent, isLive } = useAnalysis();
  const art = useValorantAssets();
  const [windowId, setWindowId] = useState<WindowId>('history');
  const view = windowId === 'history' ? history : recent;

  const [heatMode, setHeatMode] = useState<HeatMode>('both');
  const [pinnedMap, setPinnedMap] = useState<string | null>(null);

  const allCells = useMemo(() => collectFirstDuels(view.rounds), [view.rounds]);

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
    <div className="page-stage space-y-5">
      <PageHeader
        eyebrow="Tactical Telemetry"
        title="Round Analysis"
        description="Round-by-round context: where your opening duels happen, how your economy converts, and how you hold up when you are outnumbered."
        action={
          <>
            <Signal tone={isLive ? 'live' : 'warning'}>
              {isLive ? 'Live data' : 'Sample data'}
            </Signal>
            <SegmentedControl
              ariaLabel="Analysis window"
              value={windowId}
              options={WINDOW_OPTIONS}
              onChange={setWindowId}
            />
          </>
        }
      />

      {!isLive && <DemoDataNotice />}

      <div className="grid grid-cols-1 gap-3.5 sm:grid-cols-2 xl:grid-cols-4">
        <StatTile
          label="Rounds Analysed"
          value={String(view.rounds.length)}
          helper={`${view.matches.length} matches · ${pct(view.record.winRate)} win rate`}
          tone="default"
        />
        <StatTile
          label="Opening Duel Win Rate"
          value={pct(openingDuels.openingDuelWinRate)}
          helper={`${openingDuels.firstBloods} first bloods · ${openingDuels.firstDeaths} first deaths`}
          tone="accent"
        />
        <StatTile
          label="Clutch Win Rate"
          value={pct(view.clutch.winRate)}
          helper={`${view.clutch.wins}/${view.clutch.attempts} outnumbered rounds won`}
          tone={view.clutch.verdict === 'choking' ? 'warning' : 'accent'}
        />
        <StatTile
          label="Eco Round Win Rate"
          value={pct(eco?.winRate ?? null)}
          helper={
            eco ? `${eco.rounds} eco rounds · ${eco.averageSpend} avg credits` : 'No eco rounds'
          }
          tone="default"
        />
      </div>

      <div className="grid grid-cols-1 gap-5 xl:grid-cols-3">
        <section className="rounded-[10px] border border-white/[0.07] bg-panel p-5 xl:col-span-2">
          <div className="flex flex-wrap items-start justify-between gap-3">
            <div>
              <h3 className="av-eyebrow">First blood / first death heatmap</h3>
              <p className="mt-1 text-xs text-ink-muted">
                {activeCells.length} opening duels plotted on {activeMap}.
              </p>
            </div>
            <SegmentedControl
              ariaLabel="Heatmap layer"
              value={heatMode}
              options={HEAT_OPTIONS}
              onChange={setHeatMode}
            />
          </div>

          <div className="mt-4">
            <div className="mb-4 flex flex-wrap gap-1.5">
              {mapCells.map((entry) => {
                const isActive = entry.map === activeMap;
                return (
                  <button
                    key={entry.map}
                    type="button"
                    onClick={() => setPinnedMap(entry.map)}
                    aria-pressed={isActive}
                    className={[
                      'rounded-[6px] border px-2.5 py-1.5 text-xs font-medium transition-colors',
                      'focus:outline-none focus-visible:ring-2 focus-visible:ring-accent/60',
                      isActive
                        ? 'border-accent/55 bg-accent/15 text-ink'
                        : 'border-white/[0.07] bg-[#090D14]/60 text-ink-muted hover:border-white/[0.15] hover:text-ink',
                    ].join(' ')}
                  >
                    {entry.map}
                    <span className="ml-2 font-mono tabular-nums text-ink-muted">
                      {entry.cells.length}
                    </span>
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
          </div>
        </section>

        <section className="rounded-[10px] border border-white/[0.07] bg-panel p-5">
          <div>
            <h3 className="av-eyebrow">Opening duels by map</h3>
            <p className="mt-1 text-xs text-ink-muted">
              Where your first contacts are being won and lost.
            </p>
          </div>
          <div className="mt-4 flex flex-col gap-2">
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
                    'relative flex w-full items-center justify-between gap-3 overflow-hidden rounded-[8px] border px-3 py-2.5 text-left transition-colors',
                    'focus:outline-none focus-visible:ring-2 focus-visible:ring-accent/60',
                    isActive
                      ? 'border-accent/55 bg-accent/[0.08]'
                      : 'border-white/[0.07] bg-[#090D14]/55 hover:border-white/[0.15] hover:bg-white/[0.02]',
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
                    <p className="text-[11px] tabular-nums text-ink-muted">
                      {entry.summary.firstBloods} bloods · {entry.summary.firstDeaths} deaths
                    </p>
                  </div>
                  <div className="relative text-right tabular-nums">
                    <p
                      className={`font-display text-sm font-semibold ${
                        rate >= 55 ? 'text-win' : rate >= 45 ? 'text-warn' : 'text-loss'
                      }`}
                    >
                      {Math.round(rate)}%
                    </p>
                    <p className="font-mono text-[11px] text-ink-muted">
                      {entry.cells.length} duels
                    </p>
                  </div>
                </button>
              );
            })}
          </div>
        </section>
      </div>

      <section className="rounded-[10px] border border-white/[0.07] bg-panel p-5">
        <div>
          <h3 className="av-eyebrow">Economy vs win rate</h3>
          <p className="mt-1 text-xs text-ink-muted">
            Whether your buy decisions are converting rounds or burning credits.
          </p>
        </div>
        <div className="mt-4">
          <EconomyImpactChart economy={view.economy} />
        </div>
      </section>

      <section className="rounded-[10px] border border-white/[0.07] bg-panel p-5">
        <div>
          <h3 className="av-eyebrow">Clutch breakdown</h3>
          <p className="mt-1 text-xs text-ink-muted">
            Performance in outnumbered situations, split by man advantage.
          </p>
        </div>
        <div className="mt-4">
          <ClutchBreakdown clutch={view.clutch} />
        </div>
      </section>
    </div>
  );
}
