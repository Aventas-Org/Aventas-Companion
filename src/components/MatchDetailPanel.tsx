import { useEffect, useState } from 'react';
import type { AssetIndex } from '../services/valorant-assets.d.mts';
import { agentArt, mapArt, weaponArt } from '../services/valorant-assets.mjs';
import type { Match, MatchResult } from '../types/match';
import { AgentFace, RoleMark, WeaponArt } from './ValorantGrind';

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

function ResultBadge({ result }: { result: MatchResult }) {
  const isVictory = result === 'victory';
  return (
    <span
      className={[
        'inline-flex items-center rounded-full px-2.5 py-0.5 text-[11px] font-semibold uppercase tracking-wide',
        isVictory ? 'bg-win/20 text-win' : 'bg-loss/20 text-loss',
      ].join(' ')}
    >
      {isVictory ? 'Victory' : 'Defeat'}
    </span>
  );
}

function StatRow({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex items-center justify-between border-b border-line/70 py-2.5 last:border-b-0 last:pb-0">
      <span className="text-[11px] font-medium uppercase tracking-wider text-ink-muted">
        {label}
      </span>
      <span className="font-mono text-xs text-ink">{value}</span>
    </div>
  );
}

export function MatchDetailPanel({ match, onClose, art = null }: MatchDetailPanelProps) {
  const ratio = kdRatio(match.kills, match.deaths);
  const mapInfo = mapArt(art, match.map);
  const bannerUrl = mapInfo?.splash ?? mapInfo?.banner ?? null;
  const minimapUrl = mapInfo?.minimap ?? null;
  const agentInfo = agentArt(art, match.agent);

  const [bannerFailed, setBannerFailed] = useState(false);
  const [minimapFailed, setMinimapFailed] = useState(false);

  useEffect(() => {
    setBannerFailed(false);
  }, [bannerUrl]);

  useEffect(() => {
    setMinimapFailed(false);
  }, [minimapUrl]);

  const hasHs = isNum(match.headshotPercent);
  const hasBs = isNum(match.bodyshotPercent);
  const hasLs = isNum(match.legshotPercent);

  return (
    <div className="a-panel sticky top-6 overflow-hidden">
      {/* Map banner header */}
      <div className="relative overflow-hidden border-b border-line bg-app/70 px-5 pb-4 pt-5">
        {bannerUrl && !bannerFailed && (
          <img
            src={bannerUrl}
            alt=""
            aria-hidden="true"
            className="pointer-events-none absolute inset-0 h-full w-full object-cover opacity-30"
            draggable={false}
            onError={() => setBannerFailed(true)}
          />
        )}
        <div
          className="pointer-events-none absolute inset-0 bg-gradient-to-t from-panel via-panel/75 to-transparent"
          aria-hidden="true"
        />
        <div className="relative flex items-start justify-between gap-3">
          <div className="flex flex-col gap-1.5">
            <div className="flex items-center gap-2">
              <ResultBadge result={match.result} />
              {match.mode && (
                <span className="rounded bg-panel/80 px-2 py-0.5 text-[10px] font-medium uppercase tracking-wider text-ink-muted">
                  {match.mode}
                </span>
              )}
            </div>
            <h3 className="font-display text-xl font-semibold tracking-tight text-ink">
              {match.map}
            </h3>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Close match details"
            className="rounded-md bg-panel/70 p-1.5 text-ink-muted transition-colors hover:bg-line hover:text-ink focus:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
          >
            <svg
              width="16"
              height="16"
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

      <div className="p-5">
        {/* Agent & Score */}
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
          <div className="text-right">
            <p className="av-eyebrow">Score</p>
            <p className="a-number mt-0.5 text-xl text-ink">{match.score}</p>
          </div>
        </div>

        {/* K / D / A */}
        <div className="mt-4 grid grid-cols-3 gap-2 rounded-lg border border-line/70 bg-app/70 p-3">
          <div className="text-center">
            <p className="a-number text-lg text-win">{match.kills}</p>
            <p className="text-[10px] font-medium uppercase tracking-wider text-ink-muted">Kills</p>
          </div>
          <div className="text-center">
            <p className="a-number text-lg text-loss">{match.deaths}</p>
            <p className="text-[10px] font-medium uppercase tracking-wider text-ink-muted">
              Deaths
            </p>
          </div>
          <div className="text-center">
            <p className="a-number text-lg text-ink">{match.assists}</p>
            <p className="text-[10px] font-medium uppercase tracking-wider text-ink-muted">
              Assists
            </p>
          </div>
        </div>

        <div className="mt-4 flex items-center justify-between rounded-lg border border-line/60 bg-app/40 px-3.5 py-2.5">
          <span className="text-xs font-medium uppercase tracking-wider text-ink-muted">
            K/D Ratio
          </span>
          <span className="a-number text-xl text-accent">{ratio.toFixed(2)}</span>
        </div>

        <div className="mt-4">
          <StatRow label="Date / Time" value={formatDate(match.date)} />
          {match.mode && <StatRow label="Mode" value={match.mode} />}
          {match.agent && <StatRow label="Agent" value={match.agent} />}
          {isNum(match.acs) && <StatRow label="ACS" value={match.acs.toString()} />}
          {isNum(match.rrChange) && (
            <StatRow
              label="RR Change"
              value={`${match.rrChange >= 0 ? '+' : ''}${match.rrChange} RR`}
            />
          )}
          {isNum(match.durationMinutes) && (
            <StatRow label="Duration" value={`${match.durationMinutes} min`} />
          )}
        </div>

        {/* Hit Distribution (HS / BS / LS%) */}
        <div className="mt-4 rounded-lg border border-line/70 bg-app/60 p-3">
          <div className="mb-2 flex items-center justify-between">
            <span className="av-eyebrow">Hit Distribution</span>
            {hasHs && (
              <span className="a-number text-xs text-win">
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
                  <div className="flex h-2 w-full overflow-hidden rounded-full bg-line/70">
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
                  <div className="mt-2 grid grid-cols-3 gap-2 text-[11px]">
                    <div>
                      <span className="text-ink-muted">HS </span>
                      <span className="a-number text-win">{Math.round(hs)}%</span>
                    </div>
                    <div className="text-center">
                      <span className="text-ink-muted">BS </span>
                      <span className="a-number text-info">{Math.round(bs)}%</span>
                    </div>
                    <div className="text-right">
                      <span className="text-ink-muted">LS </span>
                      <span className="a-number text-warn">{Math.round(ls)}%</span>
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
        <div className="mt-3 grid grid-cols-2 gap-2.5">
          <div className="rounded-lg border border-line/70 bg-app/60 p-3">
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
                  <div className="mt-1.5 flex items-center gap-2">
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
              <p className="mt-1 truncate font-display text-sm font-semibold text-ink">—</p>
            )}
          </div>
          <div className="rounded-lg border border-line/70 bg-app/60 p-3">
            <p className="av-eyebrow">Multikills</p>
            {match.multikills ? (
              <div className="mt-1 flex items-center gap-2 text-[11px]">
                <span className={match.multikills.threeK > 0 ? 'text-ink' : 'text-ink-muted'}>
                  <span className="a-number">{match.multikills.threeK}</span> 3K
                </span>
                <span className={match.multikills.fourK > 0 ? 'text-accent' : 'text-ink-muted'}>
                  <span className="a-number">{match.multikills.fourK}</span> 4K
                </span>
                <span className={match.multikills.ace > 0 ? 'text-win' : 'text-ink-muted'}>
                  <span className="a-number">{match.multikills.ace}</span> ACE
                </span>
              </div>
            ) : (
              <p className="mt-1 text-[11px] text-ink-muted">—</p>
            )}
          </div>
        </div>

        {/* Compact Round-by-Round Timeline */}
        <div className="mt-3 rounded-lg border border-line/70 bg-app/60 p-3">
          <div className="mb-2 flex items-center justify-between">
            <span className="av-eyebrow">Round Timeline</span>
            {match.roundEvents && match.roundEvents.length > 0 && (
              <span className="font-mono text-[10px] text-ink-muted">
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
                        'relative flex min-w-[34px] flex-col items-center rounded border px-1.5 py-1 text-[10px] leading-tight',
                        isWin
                          ? 'border-win/40 bg-win/15 text-win'
                          : 'border-loss/35 bg-loss/12 text-loss',
                      ].join(' ')}
                    >
                      <span className="a-number font-semibold">{ev.round}</span>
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
              <div className="mt-2 flex items-center gap-3 text-[10px] text-ink-muted">
                <span className="flex items-center gap-1">
                  <span className="inline-block h-2 w-2 rounded-sm bg-win/60" /> Win
                </span>
                <span className="flex items-center gap-1">
                  <span className="inline-block h-2 w-2 rounded-sm bg-loss/60" /> Loss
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

        {minimapUrl && !minimapFailed && (
          <div className="mt-4 rounded-lg border border-line/70 bg-app/60 p-3">
            <div className="mb-2 flex items-center justify-between">
              <span className="av-eyebrow">Tactical Minimap</span>
              <span className="font-mono text-[10px] text-ink-muted">{match.map}</span>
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
      </div>
    </div>
  );
}
