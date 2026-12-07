import { useEffect, useMemo, useState } from 'react';
import { DemoDataNotice } from '../components/DemoDataNotice';
import { SegmentedControl } from '../components/SegmentedControl';
import { TrendChart } from '../components/TrendChart';
import { AgentFace, RankBadge, WeaponArt } from '../components/ValorantGrind';
import { PageHeader, Signal } from '../components/WorkspaceUI';
import { useAnalysis } from '../hooks/useAnalysis';
import { useValorantAssets } from '../hooks/useValorantAssets';
import { mapArt, weaponArt } from '../services/valorant-assets.mjs';
import {
  buildActRankHistory,
  buildMetricTrendSeries,
  computeAgentBreakdown,
  computeDuoSynergy,
  computeHitDistribution,
  computeMapBreakdown,
  computeMatchStats,
  computeWeaponBreakdown,
  filterMatches,
  formatMetric,
  getMatchFilterOptions,
  type TrendMetric,
} from '../services/matchStats';

const TREND_METRIC_OPTIONS: ReadonlyArray<{ value: TrendMetric; label: string }> = [
  { value: 'acs', label: 'ACS' },
  { value: 'kd', label: 'K/D' },
  { value: 'rr', label: 'RR' },
];

const TREND_SUBTITLES: Record<TrendMetric, string> = {
  acs: 'Average combat score per match over recent games.',
  kd: 'Kill/death ratio per match over recent games.',
  rr: 'Ranked rating delta per match relative to 0 RR.',
};

function StatTile({
  label,
  value,
  helper,
  tone = 'default',
}: {
  label: string;
  value: string;
  helper: string;
  tone?: 'default' | 'accent' | 'win';
}) {
  const valueTone = tone === 'win' ? 'text-win' : tone === 'accent' ? 'text-accent' : 'text-ink';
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

export function StatisticsPage() {
  const art = useValorantAssets();
  const { matches: allMatches, isLive } = useAnalysis();
  const choices = useMemo(() => getMatchFilterOptions(allMatches), [allMatches]);

  const [agent, setAgent] = useState<string>('all');
  const [map, setMap] = useState<string>('all');
  const [mode, setMode] = useState<string>('all');
  const [trendMetric, setTrendMetric] = useState<TrendMetric>('acs');

  const isFiltered = agent !== 'all' || map !== 'all' || mode !== 'all';

  const matches = useMemo(
    () =>
      filterMatches(allMatches, {
        agent: agent === 'all' ? undefined : agent,
        map: map === 'all' ? undefined : map,
        mode: mode === 'all' ? undefined : mode,
      }),
    [allMatches, agent, map, mode],
  );

  const stats = useMemo(() => computeMatchStats(matches), [matches]);
  const hitDist = useMemo(() => computeHitDistribution(matches), [matches]);
  const agentBreakdown = useMemo(() => computeAgentBreakdown(matches), [matches]);
  const mapBreakdown = useMemo(() => computeMapBreakdown(matches), [matches]);
  const weaponBreakdown = useMemo(() => computeWeaponBreakdown(matches), [matches]);
  const trend = useMemo(() => buildMetricTrendSeries(matches, trendMetric), [matches, trendMetric]);
  const actHistory = useMemo(() => buildActRankHistory(matches), [matches]);
  const duoSynergy = useMemo(() => computeDuoSynergy(matches), [matches]);

  const hasData = matches.length > 0;
  const resetFilters = () => {
    setAgent('all');
    setMap('all');
    setMode('all');
  };

  return (
    <div className="page-stage space-y-5">
      <PageHeader
        eyebrow="Aventas / Analytics"
        title="Statistics"
        description="Aggregated performance metrics derived from your match history."
        action={
          <Signal tone={isLive ? 'live' : 'warning'}>{isLive ? 'Live data' : 'Sample data'}</Signal>
        }
      />

      {!isLive && <DemoDataNotice />}

      {/* Unified Filter Bar */}
      <section
        aria-label="Match filters"
        className="flex flex-wrap items-center justify-between gap-3 rounded-[10px] border border-white/[0.07] bg-panel px-4 py-3"
      >
        <div className="flex flex-wrap items-center gap-3">
          <label className="flex items-center gap-2 text-xs text-ink-muted">
            <span className="av-eyebrow">Agent</span>
            <select
              aria-label="Filter by agent"
              className="rounded-[7px] border border-white/[0.08] bg-[#090D14]/80 px-2.5 py-1.5 text-xs text-ink focus:border-accent focus:outline-none"
              value={agent}
              onChange={(e) => setAgent(e.target.value)}
            >
              <option value="all">All agents</option>
              {choices.agents.map((item) => (
                <option key={item} value={item}>
                  {item}
                </option>
              ))}
            </select>
          </label>

          <label className="flex items-center gap-2 text-xs text-ink-muted">
            <span className="av-eyebrow">Map</span>
            <select
              aria-label="Filter by map"
              className="rounded-[7px] border border-white/[0.08] bg-[#090D14]/80 px-2.5 py-1.5 text-xs text-ink focus:border-accent focus:outline-none"
              value={map}
              onChange={(e) => setMap(e.target.value)}
            >
              <option value="all">All maps</option>
              {choices.maps.map((item) => (
                <option key={item} value={item}>
                  {item}
                </option>
              ))}
            </select>
          </label>

          <label className="flex items-center gap-2 text-xs text-ink-muted">
            <span className="av-eyebrow">Mode</span>
            <select
              aria-label="Filter by mode"
              className="rounded-[7px] border border-white/[0.08] bg-[#090D14]/80 px-2.5 py-1.5 text-xs text-ink focus:border-accent focus:outline-none"
              value={mode}
              onChange={(e) => setMode(e.target.value)}
            >
              <option value="all">All modes</option>
              {choices.modes.map((item) => (
                <option key={item} value={item}>
                  {item}
                </option>
              ))}
            </select>
          </label>

          {isFiltered && (
            <button type="button" className="a-button !py-1.5" onClick={resetFilters}>
              Reset filters
            </button>
          )}
        </div>

        <p className="font-mono text-xs tabular-nums text-ink-muted">
          Showing <span className="font-semibold text-ink">{matches.length}</span> of{' '}
          <span className="font-semibold text-ink">{allMatches.length}</span> matches
        </p>
      </section>

      {!hasData ? (
        <EmptyState
          hasAnyMatches={allMatches.length > 0}
          onReset={isFiltered ? resetFilters : undefined}
        />
      ) : (
        <>
          {/* Summary stat cards */}
          <div className="grid grid-cols-1 gap-3.5 sm:grid-cols-2 xl:grid-cols-4">
            <StatTile
              label="Total Matches"
              value={String(stats.totalMatches)}
              helper="Matches in selection"
              tone="default"
            />
            <StatTile
              label="Win Rate"
              value={formatMetric(stats.winRate, 1, '%')}
              helper={`${stats.wins}W / ${stats.losses}L`}
              tone="win"
            />
            <StatTile
              label="K/D Ratio"
              value={formatMetric(stats.overallKd, 2)}
              helper="Total kills ÷ total deaths"
              tone="default"
            />
            <StatTile
              label="Average ACS"
              value={formatMetric(stats.averageAcs, 0)}
              helper="Combat score average"
              tone="accent"
            />
          </div>

          {/* KDA + TrendChart */}
          <div className="grid grid-cols-1 gap-5 lg:grid-cols-3">
            <div className="flex flex-col justify-between rounded-[10px] border border-white/[0.07] bg-panel p-5">
              <div>
                <h3 className="av-eyebrow">Kill / Death / Assist Totals</h3>
                <div className="mt-4 grid grid-cols-3 divide-x divide-white/[0.06] rounded-[8px] border border-white/[0.06] bg-[#090D14]/60 py-3 text-center">
                  <div>
                    <p className="font-display text-2xl font-semibold tabular-nums text-win">
                      {stats.totalKills}
                    </p>
                    <p className="mt-1 text-[10px] font-medium uppercase tracking-wider text-ink-muted">
                      Kills
                    </p>
                  </div>
                  <div>
                    <p className="font-display text-2xl font-semibold tabular-nums text-loss">
                      {stats.totalDeaths}
                    </p>
                    <p className="mt-1 text-[10px] font-medium uppercase tracking-wider text-ink-muted">
                      Deaths
                    </p>
                  </div>
                  <div>
                    <p className="font-display text-2xl font-semibold tabular-nums text-ink">
                      {stats.totalAssists}
                    </p>
                    <p className="mt-1 text-[10px] font-medium uppercase tracking-wider text-ink-muted">
                      Assists
                    </p>
                  </div>
                </div>
              </div>

              {/* Hit Distribution bar */}
              <div className="mt-5 border-t border-white/[0.07] pt-4">
                <div className="flex items-center justify-between gap-2">
                  <h4 className="av-eyebrow">Hit Distribution</h4>
                  <span className="text-[11px] tabular-nums text-ink-muted">
                    {hitDist.sampleCount > 0 ? `${hitDist.sampleCount} matches` : 'No data'}
                  </span>
                </div>

                {(() => {
                  const hs =
                    typeof hitDist.headshotPercent === 'number' &&
                    Number.isFinite(hitDist.headshotPercent)
                      ? Math.max(0, hitDist.headshotPercent)
                      : 0;
                  const bs =
                    typeof hitDist.bodyshotPercent === 'number' &&
                    Number.isFinite(hitDist.bodyshotPercent)
                      ? Math.max(0, hitDist.bodyshotPercent)
                      : 0;
                  const ls =
                    typeof hitDist.legshotPercent === 'number' &&
                    Number.isFinite(hitDist.legshotPercent)
                      ? Math.max(0, hitDist.legshotPercent)
                      : 0;
                  const hasAnyHitZone =
                    hitDist.sampleCount > 0 &&
                    (hitDist.headshotPercent !== null ||
                      hitDist.bodyshotPercent !== null ||
                      hitDist.legshotPercent !== null);
                  const total = hs + bs + ls || 1;
                  const hsWidth = (hs / total) * 100;
                  const bsWidth = (bs / total) * 100;
                  const lsWidth = (ls / total) * 100;

                  return hasAnyHitZone ? (
                    <>
                      <div
                        className="mt-3 flex h-2 w-full overflow-hidden rounded-full bg-white/[0.07]"
                        role="img"
                        aria-label={`Hit distribution: ${formatMetric(hitDist.headshotPercent, 1, '%')} headshot, ${formatMetric(hitDist.bodyshotPercent, 1, '%')} bodyshot, ${formatMetric(hitDist.legshotPercent, 1, '%')} legshot`}
                      >
                        <div className="bg-win transition-all" style={{ width: `${hsWidth}%` }} />
                        <div
                          className="bg-accent transition-all"
                          style={{ width: `${bsWidth}%` }}
                        />
                        <div
                          className="bg-ink-muted/60 transition-all"
                          style={{ width: `${lsWidth}%` }}
                        />
                      </div>
                      <div className="mt-3 grid grid-cols-3 gap-2 text-xs tabular-nums">
                        <div>
                          <span className="inline-block size-2 rounded-full bg-win align-middle" />{' '}
                          <span className="text-ink-muted">HS</span>{' '}
                          <span className="font-display font-semibold text-ink">
                            {formatMetric(hitDist.headshotPercent, 1, '%')}
                          </span>
                        </div>
                        <div>
                          <span className="inline-block size-2 rounded-full bg-accent align-middle" />{' '}
                          <span className="text-ink-muted">BS</span>{' '}
                          <span className="font-display font-semibold text-ink">
                            {formatMetric(hitDist.bodyshotPercent, 1, '%')}
                          </span>
                        </div>
                        <div>
                          <span className="inline-block size-2 rounded-full bg-ink-muted/60 align-middle" />{' '}
                          <span className="text-ink-muted">LS</span>{' '}
                          <span className="font-display font-semibold text-ink">
                            {formatMetric(hitDist.legshotPercent, 1, '%')}
                          </span>
                        </div>
                      </div>
                    </>
                  ) : (
                    <p className="mt-3 text-xs text-ink-muted">
                      Hit-zone telemetry unavailable for this selection.
                    </p>
                  );
                })()}
              </div>
            </div>

            <div className="rounded-[10px] border border-white/[0.07] bg-panel p-5 lg:col-span-2">
              <div className="flex flex-wrap items-start justify-between gap-3">
                <div>
                  <h3 className="av-eyebrow">Performance Trend</h3>
                  <p className="mt-1 text-xs text-ink-muted">{TREND_SUBTITLES[trendMetric]}</p>
                </div>
                <SegmentedControl<TrendMetric>
                  ariaLabel="Trend metric"
                  value={trendMetric}
                  options={TREND_METRIC_OPTIONS}
                  onChange={setTrendMetric}
                />
              </div>

              {trendMetric === 'acs' && (
                <TrendChart
                  points={trend}
                  unit="ACS"
                  formatValue={(v) => Math.round(v).toString()}
                />
              )}
              {trendMetric === 'kd' && (
                <TrendChart points={trend} unit="K/D" formatValue={(v) => v.toFixed(2)} />
              )}
              {trendMetric === 'rr' && (
                <TrendChart
                  points={trend}
                  baseline={0}
                  formatValue={(v) => `${v >= 0 ? '+' : ''}${Math.round(v)} RR`}
                />
              )}
            </div>
          </div>

          {/* Agent / Map / Weapon breakdowns */}
          <div className="grid grid-cols-1 gap-5 lg:grid-cols-3">
            {/* Agent breakdown */}
            <section className="rounded-[10px] border border-white/[0.07] bg-panel p-5">
              <h3 className="av-eyebrow">Agent Breakdown</h3>
              <div className="mt-3.5 divide-y divide-white/[0.06] rounded-[8px] border border-white/[0.06] bg-[#090D14]/45">
                {agentBreakdown.map((row) => (
                  <div
                    key={row.agent}
                    className="flex items-center justify-between gap-3 px-3 py-2.5 transition-colors hover:bg-white/[0.02]"
                  >
                    <div className="flex min-w-0 items-center gap-3">
                      <AgentFace agent={row.agent} art={art} size={32} />
                      <div className="min-w-0">
                        <p className="truncate text-sm font-semibold text-ink">{row.agent}</p>
                        <p className="text-[11px] tabular-nums text-ink-muted">
                          {row.wins}W / {row.losses}L · {formatMetric(row.kd, 2)} K/D
                        </p>
                      </div>
                    </div>
                    <div className="shrink-0 text-right tabular-nums">
                      <p
                        className={`font-display text-sm font-semibold ${
                          (row.winRate ?? 0) >= 50 ? 'text-win' : 'text-ink'
                        }`}
                      >
                        {formatMetric(row.winRate, 0, '%')}
                      </p>
                      <p className="text-[11px] text-ink-muted">
                        {formatMetric(row.averageAcs, 0)} ACS
                      </p>
                    </div>
                  </div>
                ))}
              </div>
            </section>

            {/* Map breakdown */}
            <section className="rounded-[10px] border border-white/[0.07] bg-panel p-5">
              <h3 className="av-eyebrow">Map Breakdown</h3>
              <div className="mt-3.5 divide-y divide-white/[0.06] rounded-[8px] border border-white/[0.06] bg-[#090D14]/45">
                {mapBreakdown.map((row) => {
                  const m = mapArt(art, row.map);
                  const banner = m?.banner ?? m?.splash ?? null;
                  return (
                    <div
                      key={row.map}
                      className="flex items-center justify-between gap-3 px-3 py-2.5 transition-colors hover:bg-white/[0.02]"
                    >
                      <div className="flex min-w-0 items-center gap-3">
                        <MapBannerThumb name={row.map} src={banner} />
                        <div className="min-w-0">
                          <p className="truncate text-sm font-semibold text-ink">{row.map}</p>
                          <p className="text-[11px] tabular-nums text-ink-muted">
                            {row.wins}W / {row.losses}L · {formatMetric(row.averageAcs, 0)} ACS
                          </p>
                        </div>
                      </div>
                      <div className="shrink-0 text-right tabular-nums">
                        <p className="font-display text-sm font-semibold text-ink">
                          {formatMetric(row.winRate, 0, '%')}
                        </p>
                        {row.netRr !== null && (
                          <p
                            className={
                              'font-display text-[11px] font-semibold ' +
                              (row.netRr >= 0 ? 'text-win' : 'text-loss')
                            }
                          >
                            {row.netRr >= 0 ? '+' : ''}
                            {row.netRr} RR
                          </p>
                        )}
                      </div>
                    </div>
                  );
                })}
              </div>
            </section>

            {/* Weapon breakdown */}
            <section className="rounded-[10px] border border-white/[0.07] bg-panel p-5">
              <h3 className="av-eyebrow">Top Weapons</h3>
              {weaponBreakdown.length === 0 ? (
                <p className="mt-4 text-xs text-ink-muted">
                  No weapon telemetry recorded in this selection.
                </p>
              ) : (
                <div className="mt-3.5 space-y-2.5">
                  {weaponBreakdown.map((row) => {
                    const w = weaponArt(art, row.weapon);
                    const meta = [
                      w?.category ?? null,
                      w && w.cost > 0 ? `${w.cost.toLocaleString()} CR` : null,
                    ]
                      .filter(Boolean)
                      .join(' · ');
                    return (
                      <div
                        key={row.weapon}
                        className="rounded-[8px] border border-white/[0.06] bg-[#090D14]/45 px-3 py-2.5"
                      >
                        <div className="flex items-center justify-between gap-2.5">
                          <div className="flex min-w-0 items-center gap-2.5">
                            <WeaponArt name={row.weapon} art={art} size="sm" />
                            <div className="min-w-0">
                              <p className="truncate text-sm font-semibold text-ink">
                                {row.weapon}
                              </p>
                              {meta && (
                                <p className="truncate text-[10px] uppercase tracking-wider text-ink-muted">
                                  {meta}
                                </p>
                              )}
                            </div>
                          </div>
                          <span className="shrink-0 font-display text-xs font-semibold tabular-nums text-ink">
                            {formatMetric(row.winRate, 0, '%')} WR
                          </span>
                        </div>
                        <div className="mt-2 h-1.5 w-full overflow-hidden rounded-full bg-white/[0.07]">
                          <div
                            className="h-full rounded-full bg-accent"
                            style={{ width: `${Math.min(100, Math.max(4, row.sharePercent))}%` }}
                          />
                        </div>
                        <p className="mt-1.5 text-[11px] tabular-nums text-ink-muted">
                          {row.matches} {row.matches === 1 ? 'match' : 'matches'} ·{' '}
                          {formatMetric(row.sharePercent, 0, '%')} pick share
                        </p>
                      </div>
                    );
                  })}
                </div>
              )}
            </section>
          </div>

          {/* Wins / Losses breakdown */}
          <div className="grid grid-cols-1 gap-5 lg:grid-cols-2">
            <div className="rounded-[10px] border border-white/[0.07] bg-panel p-5">
              <h3 className="av-eyebrow">Victories</h3>
              <p className="mt-2 font-display text-3xl font-semibold tabular-nums text-win">
                {stats.wins}
              </p>
              <p className="mt-1 text-xs tabular-nums text-ink-muted">
                {formatMetric(stats.winRate, 1, '%')} win rate across selection
              </p>
            </div>
            <div className="rounded-[10px] border border-white/[0.07] bg-panel p-5">
              <h3 className="av-eyebrow">Defeats</h3>
              <p className="mt-2 font-display text-3xl font-semibold tabular-nums text-loss">
                {stats.losses}
              </p>
              <p className="mt-1 text-xs tabular-nums text-ink-muted">
                {formatMetric(
                  typeof stats.winRate === 'number' && Number.isFinite(stats.winRate)
                    ? Math.max(0, 100 - stats.winRate)
                    : null,
                  1,
                  '%',
                )}{' '}
                loss rate across selection
              </p>
            </div>
          </div>

          {/* Act / Episode Rank Progression & Duo / Squad Synergy */}
          <div className="grid grid-cols-1 gap-5 lg:grid-cols-2">
            <section className="rounded-[10px] border border-white/[0.07] bg-panel p-5">
              <div className="flex items-center justify-between gap-2">
                <h3 className="av-eyebrow">Act / Episode Rank &amp; RR Progression</h3>
                <span className="text-[11px] tabular-nums text-ink-muted">
                  {actHistory.length} {actHistory.length === 1 ? 'act' : 'acts'}
                </span>
              </div>
              {actHistory.length === 0 ? (
                <p className="mt-4 text-xs text-ink-muted">
                  No act rank progression recorded in this selection.
                </p>
              ) : (
                <div className="mt-3.5 divide-y divide-white/[0.06] rounded-[8px] border border-white/[0.06] bg-[#090D14]/45">
                  {actHistory.map((entry) => (
                    <div
                      key={entry.act}
                      className="flex flex-wrap items-center justify-between gap-3 px-3.5 py-3 transition-colors hover:bg-white/[0.02]"
                    >
                      <div className="min-w-0">
                        <p className="text-sm font-semibold text-ink">{entry.act}</p>
                        <p className="mt-0.5 text-[11px] tabular-nums text-ink-muted">
                          {entry.wins} {entry.wins === 1 ? 'win' : 'wins'}
                        </p>
                      </div>
                      <div className="flex flex-wrap items-center gap-2.5">
                        <div className="flex items-center gap-1.5">
                          <span className="text-[10px] uppercase tracking-wider text-ink-muted">
                            Peak
                          </span>
                          <RankBadge rank={entry.peakTier} art={art} size="sm" />
                        </div>
                        <div className="flex items-center gap-1.5">
                          <span className="text-[10px] uppercase tracking-wider text-ink-muted">
                            End
                          </span>
                          <RankBadge rank={entry.endTier} art={art} size="sm" />
                        </div>
                        <span
                          className={`min-w-[64px] text-right font-display text-xs font-semibold tabular-nums ${
                            entry.netRr >= 0 ? 'text-win' : 'text-loss'
                          }`}
                        >
                          {entry.netRr >= 0 ? '+' : ''}
                          {entry.netRr} RR
                        </span>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </section>

            <section className="rounded-[10px] border border-white/[0.07] bg-panel p-5">
              <div className="flex items-center justify-between gap-2">
                <h3 className="av-eyebrow">Duo / Squad Synergy</h3>
                <span className="text-[11px] tabular-nums text-ink-muted">
                  {duoSynergy.length} {duoSynergy.length === 1 ? 'teammate' : 'teammates'}
                </span>
              </div>
              {duoSynergy.length === 0 ? (
                <p className="mt-4 text-xs text-ink-muted">
                  No party / duo matches recorded in this selection.
                </p>
              ) : (
                <div className="mt-3.5 divide-y divide-white/[0.06] rounded-[8px] border border-white/[0.06] bg-[#090D14]/45">
                  {duoSynergy.map((row) => (
                    <div
                      key={row.teammate}
                      className="flex items-center justify-between gap-3 px-3.5 py-2.5 transition-colors hover:bg-white/[0.02]"
                    >
                      <div className="min-w-0">
                        <p className="truncate text-sm font-semibold text-ink">{row.teammate}</p>
                        <p className="text-[11px] tabular-nums text-ink-muted">
                          {row.wins}W / {Math.max(0, row.matches - row.wins)}L · {row.matches}{' '}
                          {row.matches === 1 ? 'match' : 'matches'}
                        </p>
                      </div>
                      <div className="shrink-0 text-right tabular-nums">
                        <p
                          className={`font-display text-sm font-semibold ${
                            row.winRate >= 50 ? 'text-win' : 'text-ink'
                          }`}
                        >
                          {formatMetric(row.winRate, 1, '%')} WR
                        </p>
                        <p className="text-[11px] text-ink-muted">{formatMetric(row.kd, 2)} K/D</p>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </section>
          </div>
        </>
      )}
    </div>
  );
}

function EmptyState({ hasAnyMatches, onReset }: { hasAnyMatches: boolean; onReset?: () => void }) {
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
          <path d="M4 20V10" />
          <path d="M10 20V4" />
          <path d="M16 20v-6" />
          <path d="M22 20H2" />
        </svg>
      </div>
      <p className="text-sm text-ink-muted">
        {hasAnyMatches
          ? 'No matches match the current Agent / Map / Mode filter.'
          : 'No match data available. Statistics will populate once matches are recorded.'}
      </p>
      {onReset && (
        <button type="button" className="a-button mt-4" onClick={onReset}>
          Reset filters
        </button>
      )}
    </div>
  );
}

function MapBannerThumb({ name, src }: { name: string; src: string | null }) {
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    setFailed(false);
  }, [src]);

  return (
    <span className="flex h-9 w-14 shrink-0 items-center justify-center overflow-hidden rounded-[6px] border border-white/[0.08] bg-[#090D14]/70">
      {src && !failed ? (
        <img
          src={src}
          alt={name}
          className="h-full w-full object-cover"
          loading="lazy"
          draggable={false}
          onError={() => setFailed(true)}
        />
      ) : (
        <span className="font-display text-[10px] font-semibold uppercase tracking-wider text-ink-muted">
          {name.slice(0, 3)}
        </span>
      )}
    </span>
  );
}
