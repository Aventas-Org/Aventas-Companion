import { useEffect, useState } from 'react';
import type { AssetIndex } from '../services/valorant-assets.d.mts';
import { agentArt, mapArt, weaponArt } from '../services/valorant-assets.mjs';
import type { Match, MatchScoreboardRow } from '../types/match';
import { AgentFace, RankBadge, RoleMark, WeaponArt } from './ValorantGrind';

interface MatchDetailPanelProps {
  match: Match;
  onClose: () => void;
  art?: AssetIndex | null;
}

const isNum = (v: unknown): v is number => typeof v === 'number' && Number.isFinite(v);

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

function kdRatio(kills: number, deaths: number): number {
  if (!isNum(kills) || !isNum(deaths)) return 0;
  if (deaths === 0) return kills;
  return kills / deaths;
}

function StatRow({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex items-center justify-between border-b border-white/[0.06] py-2 last:border-b-0 last:pb-0">
      <span className="text-[11px] font-medium uppercase tracking-wider text-ink-muted">
        {label}
      </span>
      <span className="text-xs font-medium tabular-nums text-ink">{value}</span>
    </div>
  );
}

function TeamScoreboardTable({
  title,
  tone,
  rows,
  art,
}: {
  title: string;
  tone: 'ally' | 'enemy';
  rows: MatchScoreboardRow[];
  art: AssetIndex | null;
}) {
  const sorted = [...rows].sort((a, b) => (isNum(b.acs) ? b.acs : 0) - (isNum(a.acs) ? a.acs : 0));

  return (
    <div className="overflow-hidden rounded-[8px] border border-white/[0.06] bg-[#090D14]/55">
      <div className="flex items-center justify-between border-b border-white/[0.06] px-3 py-2">
        <span
          className={[
            'text-[10px] font-bold uppercase tracking-[0.08em]',
            tone === 'ally' ? 'text-win' : 'text-loss',
          ].join(' ')}
        >
          {title}
        </span>
        <span className="font-mono text-[10px] tabular-nums text-ink-muted">
          {sorted.length} players
        </span>
      </div>

      <div className="overflow-x-auto">
        <table className="w-full min-w-[360px] border-collapse text-left text-[11px] tabular-nums">
          <thead>
            <tr className="border-b border-white/[0.05] text-[9px] font-semibold uppercase tracking-wider text-ink-muted">
              <th className="px-2.5 py-1.5">Player</th>
              <th className="px-1.5 py-1.5 text-right">ACS</th>
              <th className="px-1.5 py-1.5 text-right">K/D/A</th>
              <th className="px-1.5 py-1.5 text-right">K/D</th>
              <th className="px-1.5 py-1.5 text-right" title="First Bloods">
                FB
              </th>
              <th className="px-2.5 py-1.5 text-right" title="Plants / Defuses">
                P/D
              </th>
            </tr>
          </thead>
          <tbody className="divide-y divide-white/[0.04]">
            {sorted.map((row, idx) => {
              const kd = kdRatio(row.kills, row.deaths);
              return (
                <tr
                  key={`${row.team}-${row.name}-${idx}`}
                  className={
                    row.isSelf
                      ? 'bg-accent/[0.11] ring-1 ring-inset ring-accent/35'
                      : 'hover:bg-white/[0.02]'
                  }
                >
                  <td className="px-2.5 py-2">
                    <div className="flex items-center gap-2">
                      <AgentFace agent={row.agent || null} art={art} size={24} />
                      <div className="min-w-0">
                        <div className="flex items-center gap-1.5">
                          <span
                            className={[
                              'max-w-[95px] truncate font-display text-[11px] font-semibold',
                              row.isSelf ? 'text-accent' : 'text-ink',
                            ].join(' ')}
                          >
                            {row.name}
                          </span>
                          {row.isSelf && (
                            <span className="rounded bg-accent/20 px-1 py-px font-mono text-[8px] font-bold uppercase tracking-wider text-accent">
                              YOU
                            </span>
                          )}
                        </div>
                        <div className="mt-0.5">
                          <RankBadge
                            rank={row.rank || null}
                            art={art}
                            size="sm"
                            className="!gap-1 !border-0 !bg-transparent !p-0 [&_img]:!h-3.5 [&_img]:!w-3.5 [&_span]:!text-[10px]"
                          />
                        </div>
                      </div>
                    </div>
                  </td>
                  <td className="px-1.5 py-2 text-right font-display font-semibold text-ink">
                    {isNum(row.acs) ? row.acs : '—'}
                  </td>
                  <td className="px-1.5 py-2 text-right font-mono text-[10px] text-ink-muted">
                    {isNum(row.kills) ? row.kills : 0}/{isNum(row.deaths) ? row.deaths : 0}/
                    {isNum(row.assists) ? row.assists : 0}
                  </td>
                  <td
                    className={[
                      'px-1.5 py-2 text-right font-semibold',
                      kd >= 1.2 ? 'text-win' : kd < 0.9 ? 'text-loss' : 'text-ink',
                    ].join(' ')}
                  >
                    {kd.toFixed(2)}
                  </td>
                  <td className="px-1.5 py-2 text-right text-ink">
                    {isNum(row.firstBloods) ? row.firstBloods : 0}
                  </td>
                  <td className="px-2.5 py-2 text-right font-mono text-[10px] text-ink-muted">
                    {isNum(row.plants) ? row.plants : 0}/{isNum(row.defuses) ? row.defuses : 0}
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </div>
  );
}

function MatchScoreboardSection({
  scoreboard,
  art,
}: {
  scoreboard?: MatchScoreboardRow[];
  art: AssetIndex | null;
}) {
  if (!scoreboard || scoreboard.length === 0) {
    return (
      <div className="rounded-[8px] border border-white/[0.06] bg-[#090D14]/55 p-4 text-center">
        <p className="text-[11px] text-ink-muted">
          10-player scoreboard unavailable for this match.
        </p>
      </div>
    );
  }

  const allies = scoreboard.filter((r) => r.team === 'ally');
  const enemies = scoreboard.filter((r) => r.team === 'enemy');

  return (
    <div className="space-y-3">
      {allies.length > 0 && (
        <TeamScoreboardTable title="Ally Team" tone="ally" rows={allies} art={art} />
      )}
      {enemies.length > 0 && (
        <TeamScoreboardTable title="Enemy Team" tone="enemy" rows={enemies} art={art} />
      )}
    </div>
  );
}

export function MatchDetailPanel({ match, onClose, art = null }: MatchDetailPanelProps) {
  const isVictory = match.result === 'victory';
  const ratio = kdRatio(match.kills, match.deaths);
  const mapInfo = mapArt(art, match.map);
  const bannerUrl = mapInfo?.splash ?? mapInfo?.banner ?? null;
  const minimapUrl = mapInfo?.minimap ?? null;
  const agentInfo = agentArt(art, match.agent);

  const [bannerFailed, setBannerFailed] = useState(false);
  const [minimapFailed, setMinimapFailed] = useState(false);
  const [activeTab, setActiveTab] = useState<'overview' | 'scoreboard'>('overview');

  useEffect(() => {
    setBannerFailed(false);
  }, [bannerUrl]);

  useEffect(() => {
    setMinimapFailed(false);
  }, [minimapUrl]);

  const hasHs = isNum(match.headshotPercent);
  const hasBs = isNum(match.bodyshotPercent);
  const hasLs = isNum(match.legshotPercent);
  const scoreboardCount = match.scoreboard?.length ?? 0;

  return (
    <div className="sticky top-6 overflow-hidden rounded-[10px] border border-white/[0.07] bg-panel">
      {/* Top 3px outcome bar */}
      <div className={`h-[3px] w-full ${isVictory ? 'bg-win' : 'bg-loss'}`} aria-hidden="true" />

      {/* Map banner header */}
      <div className="relative overflow-hidden border-b border-white/[0.07] bg-[#090D14]/80 px-5 pb-4 pt-4">
        {bannerUrl && !bannerFailed && (
          <img
            src={bannerUrl}
            alt=""
            aria-hidden="true"
            className="pointer-events-none absolute inset-0 h-full w-full object-cover opacity-25"
            draggable={false}
            onError={() => setBannerFailed(true)}
          />
        )}
        <div
          className="pointer-events-none absolute inset-0 bg-gradient-to-t from-panel via-panel/80 to-panel/30"
          aria-hidden="true"
        />
        <div className="relative flex items-start justify-between gap-3">
          <div className="min-w-0">
            <div className="flex items-center gap-2 text-[11px] font-bold uppercase tracking-[0.08em]">
              <span className={isVictory ? 'text-win' : 'text-loss'}>
                {isVictory ? 'Victory' : 'Defeat'}
              </span>
              {match.mode && (
                <>
                  <span className="text-white/20" aria-hidden="true">
                    ·
                  </span>
                  <span className="font-medium text-ink-muted">{match.mode}</span>
                </>
              )}
            </div>
            <div className="mt-1 flex items-baseline gap-2.5">
              <h3 className="truncate font-display text-xl font-bold tracking-tight text-ink">
                {match.map}
              </h3>
              <span className="font-display text-lg font-semibold tabular-nums text-ink-muted">
                {match.score}
              </span>
            </div>
            <p className="mt-0.5 text-[11px] text-ink-muted">{formatDate(match.date)}</p>
          </div>

          <button
            type="button"
            onClick={onClose}
            aria-label="Close match details"
            className="rounded-[6px] border border-white/[0.08] bg-[#090D14]/75 p-1.5 text-ink-muted transition-colors hover:border-white/[0.18] hover:text-ink focus:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
          >
            <svg
              width="15"
              height="15"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              strokeLinejoin="round"
              aria-hidden="true"
            >
              <path d="M18 6L6 18" />
              <path d="M6 6l12 12" />
            </svg>
          </button>
        </div>
      </div>

      <div className="space-y-4 p-5">
        {/* Agent & RR / KDA strip */}
        <div className="flex items-center justify-between gap-3">
          <div className="flex min-w-0 items-center gap-3">
            <AgentFace agent={match.agent ?? null} art={art} size={44} />
            <div className="min-w-0">
              <p className="truncate font-display text-base font-semibold text-ink">
                {match.agent ?? 'Unknown Agent'}
              </p>
              {agentInfo?.role && (
                <p className="mt-0.5 flex items-center gap-1.5 text-xs text-ink-muted">
                  <RoleMark role={agentInfo.role} art={art} size={12} />
                  {agentInfo.role}
                </p>
              )}
            </div>
          </div>

          {isNum(match.rrChange) && (
            <span
              className={[
                'rounded-[6px] border px-2.5 py-1 font-display text-xs font-semibold tabular-nums',
                match.rrChange >= 0
                  ? 'border-win/25 bg-win/10 text-win'
                  : 'border-loss/25 bg-loss/10 text-loss',
              ].join(' ')}
            >
              {match.rrChange >= 0 ? '+' : ''}
              {match.rrChange} RR
            </span>
          )}
        </div>

        {/* Key combat metrics */}
        <div className="grid grid-cols-4 gap-2 rounded-[8px] border border-white/[0.06] bg-[#090D14]/65 p-3 text-center">
          <div>
            <p className="font-display text-base font-semibold tabular-nums text-ink">
              {match.kills}/{match.deaths}/{match.assists}
            </p>
            <p className="mt-0.5 text-[10px] font-medium uppercase tracking-wider text-ink-muted">
              K / D / A
            </p>
          </div>
          <div>
            <p
              className={`font-display text-base font-semibold tabular-nums ${
                ratio >= 1.2 ? 'text-win' : ratio < 0.9 ? 'text-loss' : 'text-ink'
              }`}
            >
              {ratio.toFixed(2)}
            </p>
            <p className="mt-0.5 text-[10px] font-medium uppercase tracking-wider text-ink-muted">
              K/D
            </p>
          </div>
          <div>
            <p className="font-display text-base font-semibold tabular-nums text-ink">
              {isNum(match.acs) ? match.acs : '—'}
            </p>
            <p className="mt-0.5 text-[10px] font-medium uppercase tracking-wider text-ink-muted">
              ACS
            </p>
          </div>
          <div>
            <p className="font-display text-base font-semibold tabular-nums text-ink">
              {hasHs ? `${Math.round(match.headshotPercent!)}%` : '—'}
            </p>
            <p className="mt-0.5 text-[10px] font-medium uppercase tracking-wider text-ink-muted">
              HS%
            </p>
          </div>
        </div>

        {/* Tab switcher: Overview vs 10-Player Scoreboard */}
        <div
          role="tablist"
          aria-label="Match detail sections"
          className="grid grid-cols-2 gap-1 rounded-[8px] border border-white/[0.06] bg-[#090D14]/75 p-1"
        >
          <button
            type="button"
            role="tab"
            aria-selected={activeTab === 'overview'}
            onClick={() => setActiveTab('overview')}
            className={[
              'rounded-[6px] px-3 py-1.5 text-[11px] font-semibold transition-colors',
              activeTab === 'overview'
                ? 'bg-panel text-ink shadow-sm ring-1 ring-white/[0.08]'
                : 'text-ink-muted hover:text-ink',
            ].join(' ')}
          >
            Overview
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={activeTab === 'scoreboard'}
            onClick={() => setActiveTab('scoreboard')}
            className={[
              'flex items-center justify-center gap-1.5 rounded-[6px] px-3 py-1.5 text-[11px] font-semibold transition-colors',
              activeTab === 'scoreboard'
                ? 'bg-panel text-ink shadow-sm ring-1 ring-white/[0.08]'
                : 'text-ink-muted hover:text-ink',
            ].join(' ')}
          >
            <span>Scoreboard</span>
            {scoreboardCount > 0 && (
              <span className="rounded bg-white/[0.08] px-1.5 py-px font-mono text-[9px] tabular-nums text-ink-muted">
                {scoreboardCount}
              </span>
            )}
          </button>
        </div>

        {activeTab === 'scoreboard' ? (
          <MatchScoreboardSection scoreboard={match.scoreboard} art={art} />
        ) : (
          <>
            {/* Metadata rows */}
            <div className="px-0.5">
              {match.mode && <StatRow label="Queue" value={match.mode} />}
              {isNum(match.durationMinutes) && (
                <StatRow label="Duration" value={`${match.durationMinutes} min`} />
              )}
            </div>

            {/* Hit Distribution (HS / BS / LS%) */}
            <div className="rounded-[8px] border border-white/[0.06] bg-[#090D14]/55 p-3">
              <div className="mb-2 flex items-center justify-between">
                <span className="av-eyebrow">Hit Distribution</span>
                {hasHs && (
                  <span className="font-display text-xs font-semibold tabular-nums text-win">
                    {Math.round(match.headshotPercent!)}% HS
                  </span>
                )}
              </div>
              {hasHs || hasBs || hasLs ? (
                (() => {
                  const hs = Math.max(0, hasHs ? match.headshotPercent! : 0);
                  const bs = Math.max(0, hasBs ? match.bodyshotPercent! : 0);
                  const ls = Math.max(0, hasLs ? match.legshotPercent! : 0);
                  const total = hs + bs + ls || 1;
                  return (
                    <>
                      <div className="flex h-2 w-full overflow-hidden rounded-full bg-white/[0.07]">
                        <div
                          className="h-full bg-win"
                          style={{ width: `${(hs / total) * 100}%` }}
                          title={`Headshot ${hs.toFixed(1)}%`}
                        />
                        <div
                          className="h-full bg-info/80"
                          style={{ width: `${(bs / total) * 100}%` }}
                          title={`Bodyshot ${bs.toFixed(1)}%`}
                        />
                        <div
                          className="h-full bg-warn/75"
                          style={{ width: `${(ls / total) * 100}%` }}
                          title={`Legshot ${ls.toFixed(1)}%`}
                        />
                      </div>
                      <div className="mt-2 grid grid-cols-3 gap-2 text-[11px] tabular-nums">
                        <div>
                          <span className="text-ink-muted">HS </span>
                          <span className="font-semibold text-win">{Math.round(hs)}%</span>
                        </div>
                        <div className="text-center">
                          <span className="text-ink-muted">BS </span>
                          <span className="font-semibold text-info">{Math.round(bs)}%</span>
                        </div>
                        <div className="text-right">
                          <span className="text-ink-muted">LS </span>
                          <span className="font-semibold text-warn">{Math.round(ls)}%</span>
                        </div>
                      </div>
                    </>
                  );
                })()
              ) : (
                <p className="text-[11px] text-ink-muted">
                  Hit distribution unavailable for this match.
                </p>
              )}
            </div>

            {/* Top Weapon & Multikills */}
            <div className="grid grid-cols-2 gap-2.5">
              <div className="rounded-[8px] border border-white/[0.06] bg-[#090D14]/55 p-3">
                <p className="av-eyebrow">Top Weapon</p>
                {match.topWeapon ? (
                  (() => {
                    const w = weaponArt(art, match.topWeapon);
                    const meta = [
                      w?.category ?? null,
                      w && w.cost > 0 ? `${w.cost.toLocaleString()} CR` : null,
                    ]
                      .filter(Boolean)
                      .join(' · ');
                    return (
                      <div className="mt-2 flex items-center gap-2.5">
                        <WeaponArt name={match.topWeapon} art={art} size="sm" />
                        <div className="min-w-0">
                          <p className="truncate font-display text-sm font-semibold text-ink">
                            {match.topWeapon}
                          </p>
                          {meta && (
                            <p className="truncate text-[10px] uppercase tracking-wider text-ink-muted">
                              {meta}
                            </p>
                          )}
                        </div>
                      </div>
                    );
                  })()
                ) : (
                  <p className="mt-1.5 font-display text-sm font-semibold text-ink-muted">—</p>
                )}
              </div>
              <div className="rounded-[8px] border border-white/[0.06] bg-[#090D14]/55 p-3">
                <p className="av-eyebrow">Multikills</p>
                {match.multikills ? (
                  <div className="mt-2 flex items-center gap-2.5 text-xs tabular-nums">
                    <span className={match.multikills.threeK > 0 ? 'text-ink' : 'text-ink-muted'}>
                      <span className="font-display font-semibold">{match.multikills.threeK}</span>{' '}
                      3K
                    </span>
                    <span className={match.multikills.fourK > 0 ? 'text-accent' : 'text-ink-muted'}>
                      <span className="font-display font-semibold">{match.multikills.fourK}</span>{' '}
                      4K
                    </span>
                    <span className={match.multikills.ace > 0 ? 'text-win' : 'text-ink-muted'}>
                      <span className="font-display font-semibold">{match.multikills.ace}</span> ACE
                    </span>
                  </div>
                ) : (
                  <p className="mt-1.5 text-xs text-ink-muted">—</p>
                )}
              </div>
            </div>

            {/* Compact Round-by-Round Timeline */}
            <div className="rounded-[8px] border border-white/[0.06] bg-[#090D14]/55 p-3">
              <div className="mb-2 flex items-center justify-between">
                <span className="av-eyebrow">Round Timeline</span>
                {match.roundEvents && match.roundEvents.length > 0 && (
                  <span className="text-[10px] tabular-nums text-ink-muted">
                    {match.roundEvents.length} rounds
                  </span>
                )}
              </div>
              {match.roundEvents && match.roundEvents.length > 0 ? (
                <>
                  <div className="flex flex-wrap gap-1.5">
                    {match.roundEvents.map((ev) => {
                      const isWin = ev.outcome === 'win';
                      const buyTag =
                        ev.buyType === 'eco'
                          ? 'E'
                          : ev.buyType === 'force'
                            ? 'F'
                            : ev.buyType === 'bonus'
                              ? 'B'
                              : '$';
                      return (
                        <div
                          key={ev.round}
                          title={`Round ${ev.round}: ${isWin ? 'Win' : 'Loss'} · ${ev.buyType} · ${ev.kills}K${ev.clutch ? ' · Clutch' : ''}`}
                          className={[
                            'relative flex min-w-[33px] flex-col items-center rounded-[5px] border px-1.5 py-1 text-[10px] leading-tight tabular-nums',
                            isWin
                              ? 'border-win/35 bg-win/10 text-win'
                              : 'border-loss/30 bg-loss/10 text-loss',
                          ].join(' ')}
                        >
                          <span className="font-display font-semibold">{ev.round}</span>
                          <span className="text-[9px] opacity-80">
                            {buyTag}
                            {ev.kills > 0 ? `·${ev.kills}K` : ''}
                          </span>
                          {ev.clutch && (
                            <span
                              className="absolute -right-1 -top-1 h-2 w-2 rounded-full bg-accent ring-1 ring-panel"
                              aria-label="Clutch"
                            />
                          )}
                        </div>
                      );
                    })}
                  </div>
                  <div className="mt-2.5 flex items-center gap-3 text-[10px] text-ink-muted">
                    <span className="flex items-center gap-1">
                      <span className="inline-block h-2 w-2 rounded-sm bg-win/70" /> Win
                    </span>
                    <span className="flex items-center gap-1">
                      <span className="inline-block h-2 w-2 rounded-sm bg-loss/70" /> Loss
                    </span>
                    <span className="flex items-center gap-1">
                      <span className="inline-block h-2 w-2 rounded-full bg-accent" /> Clutch
                    </span>
                    <span className="ml-auto font-mono">E/F/B/$ = Buy</span>
                  </div>
                </>
              ) : (
                <p className="text-[11px] text-ink-muted">Round-by-round timeline unavailable.</p>
              )}
            </div>

            {/* Tactical Minimap */}
            {minimapUrl && !minimapFailed && (
              <div className="rounded-[8px] border border-white/[0.06] bg-[#090D14]/65 p-3">
                <div className="mb-2 flex items-center justify-between">
                  <span className="av-eyebrow">Tactical Minimap</span>
                  <span className="text-[10px] uppercase tracking-wider text-ink-muted">
                    {match.map}
                  </span>
                </div>
                <img
                  src={minimapUrl}
                  alt={`${match.map} minimap`}
                  className="mx-auto max-h-40 w-full object-contain opacity-85"
                  draggable={false}
                  loading="lazy"
                  onError={() => setMinimapFailed(true)}
                />
              </div>
            )}
          </>
        )}
      </div>
    </div>
  );
}
