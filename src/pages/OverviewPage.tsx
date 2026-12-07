import { useOnMatchesUpdated } from '../platform/LiveGame';
import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useAventasAccount } from '../platform/AccountContext';
import { useValorantStatus } from '../hooks/useValorantStatus';
import { validTournament } from '../services/tournamentContract.mjs';
import type { Tournament } from '../services/tournamentContract.mjs';
import { CodexIcon, CrosshairIcon, GrindIcon, TrophyIcon } from '../components/icons';
import type { NavId } from '../components/nav';
import { useValorantAssets } from '../hooks/useValorantAssets';
import { AgentFace, RankBadge } from '../components/ValorantGrind';
import { mapArt } from '../services/valorant-assets.mjs';
import { readRank } from '../services/grind.mjs';
import { useProfile } from '../services/profile';

type Data = Record<string, unknown>;
type AccountStatus = 'loading' | 'ready' | 'unavailable';
type EventStatus = 'loading' | 'ready' | 'unavailable';

function record(value: unknown): Data {
  return value && typeof value === 'object' && !Array.isArray(value) ? (value as Data) : {};
}

function numeric(value: unknown, decimals = 0, suffix = ''): string {
  return typeof value === 'number' && Number.isFinite(value)
    ? value.toFixed(decimals) + suffix
    : '—';
}

function formatDate(timestamp?: number): string {
  if (typeof timestamp !== 'number' || timestamp <= 0 || !Number.isFinite(timestamp)) return 'TBD';
  return new Date(timestamp).toLocaleDateString(undefined, {
    day: 'numeric',
    month: 'short',
  });
}

function formatMatchTime(timestamp?: number): string {
  if (typeof timestamp !== 'number' || timestamp <= 0 || !Number.isFinite(timestamp))
    return 'Recent';
  return new Date(timestamp).toLocaleDateString(undefined, {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
  });
}

function kdRatio(kills: unknown, deaths: unknown): string | null {
  if (typeof kills !== 'number' || typeof deaths !== 'number') return null;
  if (!Number.isFinite(kills) || !Number.isFinite(deaths)) return null;
  const ratio = deaths > 0 ? kills / deaths : kills;
  return ratio.toFixed(2);
}

export function OverviewPage({ onNavigate }: { onNavigate?: (id: NavId) => void }) {
  const status = useValorantStatus();
  const { phase, account, offline, error: accountError, refresh } = useAventasAccount();
  const art = useValorantAssets();
  const userProfile = useProfile();
  const [dashboard, setDashboard] = useState<Data | null>(null);
  const [profile, setProfile] = useState<Data | null>(null);
  const [accountStatus, setAccountStatus] = useState<AccountStatus>('loading');
  const [events, setEvents] = useState<Tournament[]>([]);
  const [eventStatus, setEventStatus] = useState<EventStatus>('loading');
  const [revision, setRevision] = useState(0);
  useOnMatchesUpdated(() => setRevision((v) => v + 1));

  const accountId = account?.id;
  useEffect(() => {
    if (phase !== 'signed-in' || !accountId) {
      setDashboard(null);
      setProfile(null);
      setAccountStatus('unavailable');
      return;
    }
    let cancelled = false;
    setAccountStatus('loading');
    void Promise.all([
      invoke<Data>('desktop_companion_data', { endpoint: 'dashboard' }),
      invoke<Data>('desktop_companion_data', { endpoint: 'profile' }),
    ])
      .then(([stats, meta]) => {
        if (cancelled) return;
        setDashboard(stats);
        setProfile(meta);
        setAccountStatus('ready');
      })
      .catch(() => {
        if (!cancelled) {
          setDashboard(null);
          setProfile(null);
          setAccountStatus('unavailable');
        }
      });
    return () => {
      cancelled = true;
    };
  }, [phase, accountId, revision]);

  useEffect(() => {
    let cancelled = false;
    setEventStatus('loading');
    void invoke<{ tournaments: unknown[] }>('fetch_public_tournaments')
      .then((data) => {
        if (cancelled) return;
        if (!Array.isArray(data?.tournaments)) throw new Error('Invalid tournament list');
        const filtered = data.tournaments
          .filter(validTournament)
          .filter((item) => item.status === 'upcoming' || item.status === 'live')
          .sort(
            (a, b) =>
              (a.startsAt || Number.MAX_SAFE_INTEGER) - (b.startsAt || Number.MAX_SAFE_INTEGER),
          );
        setEvents(filtered);
        setEventStatus('ready');
      })
      .catch(() => {
        if (!cancelled) {
          setEventStatus('unavailable');
          setEvents([]);
        }
      });
    return () => {
      cancelled = true;
    };
  }, [revision]);

  useEffect(() => {
    const timer = window.setInterval(() => setRevision((value) => value + 1), 60_000);
    return () => window.clearInterval(timer);
  }, []);

  const online = phase === 'signed-in' && accountStatus === 'ready';
  const meta = record(profile?.meta);
  const isDemo = meta.isDemo === true;
  const stats = record(dashboard?.statistics);
  const games = !isDemo && online && typeof stats.games === 'number' ? stats.games : null;
  const hasResults = typeof games === 'number' && games > 0;
  const recent =
    Array.isArray(dashboard?.recentMatches) && !isDemo
      ? dashboard.recentMatches.map(record).slice(0, 6)
      : [];
  const currentRank = !isDemo && online ? (readRank(dashboard) ?? readRank(profile)) : null;

  const topAgents: Array<{
    agent: string;
    games: number;
    winRate: number | null;
    kd: number | null;
  }> = (() => {
    if (isDemo || !online) return [];
    if (Array.isArray(dashboard?.agents) && dashboard.agents.length > 0) {
      return dashboard.agents
        .map(record)
        .slice(0, 3)
        .map((a) => ({
          agent: String(a.agent || 'Unknown'),
          games: typeof a.games === 'number' ? a.games : 0,
          winRate: typeof a.winRate === 'number' ? a.winRate : null,
          kd: typeof a.kd === 'number' ? a.kd : null,
        }));
    }
    if (!recent.length) return [];
    const byAgent = new Map<
      string,
      { games: number; wins: number; kills: number; deaths: number }
    >();
    for (const m of recent) {
      const name = typeof m.agent === 'string' && m.agent.trim() ? m.agent.trim() : null;
      if (!name) continue;
      const cur = byAgent.get(name) ?? { games: 0, wins: 0, kills: 0, deaths: 0 };
      cur.games += 1;
      if (String(m.result || '').toLowerCase() === 'win') cur.wins += 1;
      cur.kills += typeof m.kills === 'number' ? m.kills : 0;
      cur.deaths += typeof m.deaths === 'number' ? m.deaths : 0;
      byAgent.set(name, cur);
    }
    return [...byAgent.entries()]
      .sort((a, b) => b[1].games - a[1].games)
      .slice(0, 3)
      .map(([agent, d]) => ({
        agent,
        games: d.games,
        winRate: d.games ? (d.wins / d.games) * 100 : null,
        kd: d.deaths ? d.kills / d.deaths : d.kills,
      }));
  })();

  const favoriteMapArt = userProfile.favoriteMap ? mapArt(art, userProfile.favoriteMap) : null;
  const profileName = userProfile.displayName.trim() || account?.name || 'Guest Player';
  const riotHandle = userProfile.riotIdName.trim()
    ? `${userProfile.riotIdName.trim()}${userProfile.riotIdTagline.trim() ? `#${userProfile.riotIdTagline.trim()}` : ''}`
    : null;

  const running = status.phase === 'ready' && status.response.status === 'running';
  const checking = status.phase === 'loading';
  const refreshing = accountStatus === 'loading' || eventStatus === 'loading';
  const processLabel =
    status.phase === 'error'
      ? 'Detector offline'
      : checking
        ? 'Scanning…'
        : running
          ? 'VALORANT Live'
          : 'Standby';

  const winRateNum = typeof stats.winRate === 'number' ? stats.winRate : null;
  const kdNum = typeof stats.kd === 'number' ? stats.kd : null;

  return (
    <div className="page-stage space-y-5">
      {/* Compact Tracker Home Header */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <p className="page-kicker">Aventas / Tracker Home</p>
          <h1 className="mt-1 font-display text-[22px] font-semibold tracking-[-.025em] text-ink">
            Overview
          </h1>
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <span
            className={
              'inline-flex items-center gap-2 rounded-[10px] border px-3 py-1.5 text-[11px] font-medium ' +
              (running
                ? 'border-win/30 bg-win/10 text-win'
                : 'border-white/[0.07] bg-panel text-ink-muted')
            }
          >
            <span
              className={
                'size-1.5 rounded-full ' +
                (running
                  ? 'animate-pulse bg-win'
                  : status.phase === 'error'
                    ? 'bg-warn'
                    : 'bg-ink-muted/60')
              }
              aria-hidden="true"
            />
            {processLabel}
          </span>
          <button
            type="button"
            className="a-button !rounded-[10px] !py-1.5 !text-[12px] disabled:cursor-not-allowed disabled:opacity-60"
            disabled={refreshing}
            aria-busy={refreshing}
            onClick={() => setRevision((value) => value + 1)}
          >
            <svg
              viewBox="0 0 24 24"
              width="14"
              height="14"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.8"
              aria-hidden="true"
              className={refreshing ? 'animate-spin' : undefined}
            >
              <path d="M20 6v5h-5M4 18v-5h5" />
              <path d="M5.5 10a7.5 7.5 0 0 1 12.8-3M18.5 14a7.5 7.5 0 0 1-12.8 3" />
            </svg>
            {refreshing ? 'Syncing…' : 'Refresh'}
          </button>
        </div>
      </div>

      {(offline || accountError) && (
        <div
          role="status"
          aria-live="polite"
          className="flex flex-wrap items-center justify-between gap-3 rounded-[10px] border border-warn/30 bg-warn/10 px-4 py-2.5 text-[12px] text-ink"
        >
          <div className="flex items-center gap-2.5">
            <span className="a-status-dot text-warn" aria-hidden="true" />
            <p className="text-ink-muted">
              <span className="font-semibold text-warn">
                {offline ? 'Aventas website unreachable: ' : 'Account sync notice: '}
              </span>
              {accountError || 'Could not reach aventasgaming.com. Local views remain available.'}
            </p>
          </div>
          <button
            type="button"
            className="a-button !rounded-[8px] !py-1 !text-[11px]"
            onClick={() => {
              void refresh();
              setRevision((value) => value + 1);
            }}
          >
            Retry
          </button>
        </div>
      )}

      {/* Player Identity & Rank Header */}
      <section
        aria-label="Player identity and rank"
        className="relative overflow-hidden rounded-[12px] border border-white/[0.07] bg-panel p-5"
      >
        {favoriteMapArt?.banner && (
          <img
            src={favoriteMapArt.banner}
            alt=""
            aria-hidden="true"
            className="pointer-events-none absolute inset-y-0 right-0 h-full w-1/2 object-cover opacity-[0.14] [mask-image:linear-gradient(90deg,transparent,black_75%)]"
            draggable={false}
          />
        )}
        <div
          className="pointer-events-none absolute -left-20 -top-20 size-52 rounded-full opacity-[0.1]"
          style={{
            background: `radial-gradient(circle, ${currentRank?.color ?? userProfile.cardAccent}, transparent 70%)`,
          }}
          aria-hidden="true"
        />

        <div className="relative flex flex-wrap items-center justify-between gap-5">
          <div className="flex min-w-0 items-center gap-4">
            <div className="shrink-0 rounded-[10px] border border-white/[0.1] bg-app p-0.5">
              <AgentFace agent={userProfile.favoriteAgent} art={art} size={52} />
            </div>
            <div className="min-w-0">
              <div className="flex flex-wrap items-center gap-2">
                <h2 className="truncate font-display text-[19px] font-semibold tracking-[-.02em] text-ink">
                  {profileName}
                </h2>
                {riotHandle && (
                  <span className="rounded-[6px] border border-white/[0.07] bg-app/80 px-2 py-0.5 font-mono text-[11px] text-ink-muted">
                    {riotHandle}
                  </span>
                )}
                <span className="rounded-[6px] border border-white/[0.07] bg-white/[0.03] px-2 py-0.5 text-[10px] font-semibold uppercase tracking-[.05em] text-ink-muted">
                  {userProfile.role}
                </span>
                {userProfile.region && (
                  <span className="rounded-[6px] border border-white/[0.07] bg-white/[0.03] px-2 py-0.5 font-mono text-[10px] uppercase text-ink-muted">
                    {userProfile.region}
                  </span>
                )}
              </div>
              <p className="mt-1 text-[12px] text-ink-muted">
                Main <span className="font-medium text-ink">{userProfile.favoriteAgent}</span>
                {' · '}
                Home map <span className="font-medium text-ink">{userProfile.favoriteMap}</span>
                {' · '}
                <span className={hasResults ? 'text-win' : 'text-ink-muted'}>
                  {online
                    ? isDemo
                      ? 'Demo hidden'
                      : hasResults
                        ? 'Website synced'
                        : 'Awaiting matches'
                    : phase === 'signed-out'
                      ? 'Not signed in'
                      : 'Checking sync'}
                </span>
              </p>
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-4">
            {currentRank ? (
              <div className="flex items-center gap-3 rounded-[10px] border border-white/[0.07] bg-app/70 px-3.5 py-2">
                <RankBadge rank={currentRank} art={art} size="md" showRR />
              </div>
            ) : userProfile.showRankOnCard ? (
              <div className="flex items-center gap-2.5 rounded-[10px] border border-white/[0.07] bg-app/70 px-3.5 py-2">
                <div className="flex flex-col">
                  <span className="text-[9px] font-semibold uppercase tracking-[.08em] text-ink-muted">
                    Showcase
                  </span>
                  <RankBadge tier={userProfile.showcaseRank} art={art} size="sm" />
                </div>
                <span className="text-ink-muted" aria-hidden="true">
                  →
                </span>
                <div className="flex flex-col">
                  <span className="text-[9px] font-semibold uppercase tracking-[.08em] text-ink-muted">
                    Target
                  </span>
                  <RankBadge tier={userProfile.targetRank} art={art} size="sm" />
                </div>
              </div>
            ) : null}

            <button
              type="button"
              className="a-button !rounded-[10px] !py-2 !text-[12px]"
              onClick={() => onNavigate?.('profile')}
            >
              Edit card
            </button>
          </div>
        </div>
      </section>

      {/* 5 Crisp Career Stat Tiles */}
      <section aria-label="Career statistics" className="grid grid-cols-2 gap-3 sm:grid-cols-5">
        {[
          {
            label: 'Matches',
            value: hasResults ? numeric(games) : '—',
            sub: hasResults ? 'Verified' : 'Not synced',
            tone: 'text-ink',
          },
          {
            label: 'Win Rate',
            value: hasResults ? numeric(stats.winRate, 1, '%') : '—',
            sub: 'Competitive',
            tone: winRateNum === null ? 'text-ink' : winRateNum >= 50 ? 'text-win' : 'text-loss',
          },
          {
            label: 'K/D Ratio',
            value: hasResults ? numeric(stats.kd, 2) : '—',
            sub: 'Kills / Deaths',
            tone: kdNum === null ? 'text-ink' : kdNum >= 1 ? 'text-win' : 'text-ink',
          },
          {
            label: 'Avg ACS',
            value: hasResults ? numeric(stats.acs) : '—',
            sub: 'Combat score',
            tone: 'text-ink',
          },
          {
            label: 'Headshot %',
            value: hasResults ? numeric(stats.headshotPercent, 1, '%') : '—',
            sub: 'Accuracy',
            tone: 'text-accent',
          },
        ].map((tile) => (
          <div
            key={tile.label}
            className="rounded-[11px] border border-white/[0.07] bg-panel px-4 py-3.5"
          >
            <p className="text-[10px] font-semibold uppercase tracking-[.08em] text-ink-muted">
              {tile.label}
            </p>
            <p
              className={`mt-1.5 font-display text-[22px] font-semibold tabular-nums leading-none ${tile.tone}`}
            >
              {tile.value}
            </p>
            <p className="mt-1.5 text-[10px] text-ink-muted">{tile.sub}</p>
          </div>
        ))}
      </section>

      {/* Direct Navigation Strip to Core Tracker Modules */}
      <section aria-label="Quick navigation" className="grid gap-3 sm:grid-cols-3">
        {[
          {
            id: 'live' as NavId,
            title: 'Live Tracker',
            detail: 'Full match archive, agent & map splits',
            icon: CrosshairIcon,
            accent: 'text-accent',
          },
          {
            id: 'grind' as NavId,
            title: 'The Grind',
            detail: 'Session tracker, RR pace & rank targets',
            icon: GrindIcon,
            accent: 'text-win',
          },
          {
            id: 'codex' as NavId,
            title: 'Arsenal & Codex',
            detail: 'Weapons, agents, maps & rank tiers',
            icon: CodexIcon,
            accent: 'text-info',
          },
        ].map((item) => {
          const Icon = item.icon;
          return (
            <button
              key={item.id}
              type="button"
              onClick={() => onNavigate?.(item.id)}
              className="group flex items-center gap-3.5 rounded-[11px] border border-white/[0.07] bg-panel px-4 py-3.5 text-left transition-colors hover:border-white/[0.15] hover:bg-white/[0.025]"
            >
              <span
                className={`flex size-9 shrink-0 items-center justify-center rounded-[9px] border border-white/[0.07] bg-app ${item.accent}`}
              >
                <Icon width={18} height={18} />
              </span>
              <span className="min-w-0 flex-1">
                <span className="block text-[13px] font-semibold text-ink group-hover:text-accent">
                  {item.title}
                </span>
                <span className="mt-0.5 block truncate text-[11px] text-ink-muted">
                  {item.detail}
                </span>
              </span>
              <span className="text-[14px] text-ink-muted transition-transform group-hover:translate-x-0.5 group-hover:text-ink">
                →
              </span>
            </button>
          );
        })}
      </section>

      {/* Main Content Split: Recent Matches + Right Rail (Top Agents & Tournaments) */}
      <div className="grid gap-5 xl:grid-cols-[minmax(0,1.4fr)_minmax(290px,.8fr)]">
        {/* Recent Matches */}
        <section className="min-w-0 overflow-hidden rounded-[12px] border border-white/[0.07] bg-panel">
          <div className="flex items-center justify-between border-b border-white/[0.07] px-5 py-3.5">
            <div>
              <h2 className="font-display text-[15px] font-semibold text-ink">Recent Matches</h2>
              <p className="mt-0.5 text-[11px] text-ink-muted">
                Latest verified matches from your Aventas account
              </p>
            </div>
            <button
              type="button"
              onClick={() => onNavigate?.('live')}
              className="text-[11px] font-semibold text-accent hover:underline"
            >
              Full history ↗
            </button>
          </div>

          {recent.length > 0 && hasResults ? (
            <div className="divide-y divide-white/[0.05]">
              {recent.map((match, index) => {
                const outcome = String(match.result || '').toLowerCase();
                const isWin = outcome === 'win';
                const isLoss = outcome === 'loss';
                const barTone = isWin ? 'bg-win' : isLoss ? 'bg-loss' : 'bg-white/20';
                const textTone = isWin ? 'text-win' : isLoss ? 'text-loss' : 'text-ink-muted';
                const matchMapArt = mapArt(art, String(match.map || ''));
                const ratio = kdRatio(match.kills, match.deaths);
                const rrDelta =
                  typeof match.rrDelta === 'number'
                    ? match.rrDelta
                    : typeof match.rrChange === 'number'
                      ? match.rrChange
                      : null;

                return (
                  <div
                    key={String(match.id || index)}
                    className="relative flex items-center gap-3.5 overflow-hidden px-4 py-3 transition-colors hover:bg-white/[0.02]"
                  >
                    <span
                      className={`absolute inset-y-1.5 left-0 w-[3px] rounded-r ${barTone}`}
                      aria-hidden="true"
                    />
                    {matchMapArt?.banner && (
                      <img
                        src={matchMapArt.banner}
                        alt=""
                        aria-hidden="true"
                        className="pointer-events-none absolute inset-y-0 right-0 h-full w-[38%] object-cover opacity-[0.11] [mask-image:linear-gradient(90deg,transparent,black_80%)]"
                        draggable={false}
                        loading="lazy"
                      />
                    )}

                    <div className="relative shrink-0 pl-1">
                      <AgentFace
                        agent={typeof match.agent === 'string' ? match.agent : null}
                        art={art}
                        size={40}
                      />
                    </div>

                    <div className="relative min-w-0 flex-1">
                      <div className="flex items-center gap-2">
                        <p className="truncate text-[13px] font-semibold text-ink">
                          {String(match.map || 'Unknown Map')}
                        </p>
                        {typeof match.score === 'string' && match.score.trim() && (
                          <span
                            className={`font-mono text-[11px] font-semibold tabular-nums ${textTone}`}
                          >
                            {match.score}
                          </span>
                        )}
                      </div>
                      <p className="mt-0.5 truncate text-[11px] text-ink-muted">
                        {String(match.agent || 'Agent')}
                        {match.queue ? ` · ${String(match.queue)}` : ''}
                        {' · '}
                        {formatMatchTime(match.playedAt as number | undefined)}
                      </p>
                    </div>

                    <div className="relative hidden text-right sm:block">
                      <p className="font-mono text-[13px] font-semibold tabular-nums text-ink">
                        {[match.kills, match.deaths, match.assists]
                          .map((value) => numeric(value))
                          .join(' / ')}
                      </p>
                      <p className="text-[10px] tabular-nums text-ink-muted">
                        {ratio ? `${ratio} K/D` : 'K / D / A'}
                      </p>
                    </div>

                    <div className="relative min-w-[52px] text-right">
                      <p className="font-mono text-[13px] font-semibold tabular-nums text-ink">
                        {numeric(match.acs)}
                      </p>
                      <p className="text-[10px] text-ink-muted">ACS</p>
                    </div>

                    <div className="relative min-w-[56px] text-right">
                      {rrDelta !== null ? (
                        <span
                          className={`inline-block rounded-[6px] border px-2 py-0.5 font-mono text-[11px] font-semibold tabular-nums ${
                            rrDelta >= 0
                              ? 'border-win/30 bg-win/10 text-win'
                              : 'border-loss/30 bg-loss/10 text-loss'
                          }`}
                        >
                          {rrDelta >= 0 ? `+${rrDelta}` : rrDelta} RR
                        </span>
                      ) : (
                        <span
                          className={`inline-block rounded-[6px] border px-2 py-0.5 text-[10px] font-semibold uppercase ${
                            isWin
                              ? 'border-win/30 bg-win/10 text-win'
                              : isLoss
                                ? 'border-loss/30 bg-loss/10 text-loss'
                                : 'border-white/[0.08] bg-white/[0.03] text-ink-muted'
                          }`}
                        >
                          {isWin ? 'WIN' : isLoss ? 'LOSS' : '—'}
                        </span>
                      )}
                    </div>
                  </div>
                );
              })}
            </div>
          ) : (
            <div className="m-4 rounded-[10px] border border-dashed border-white/[0.08] bg-app/50 p-6 text-center">
              <p className="text-[13px] font-semibold text-ink">No verified matches synced</p>
              <p className="mx-auto mt-1 max-w-[380px] text-[12px] leading-5 text-ink-muted">
                {phase === 'signed-out'
                  ? 'Sign in with your Aventas account in Live Tracker to load your Riot match history.'
                  : 'Your Riot match history will appear here once synced with your Aventas account.'}
              </p>
              <button
                type="button"
                onClick={() => onNavigate?.('live')}
                className="a-button a-button-primary mt-4 !rounded-[9px] !py-1.5 !text-[12px]"
              >
                Open Live Tracker
              </button>
            </div>
          )}
        </section>

        {/* Right Rail: Top Agents + Tournaments */}
        <div className="space-y-5">
          {/* Top Agents */}
          <section className="overflow-hidden rounded-[12px] border border-white/[0.07] bg-panel">
            <div className="flex items-center justify-between border-b border-white/[0.07] px-5 py-3.5">
              <h2 className="font-display text-[14px] font-semibold text-ink">Top Agents</h2>
              <button
                type="button"
                onClick={() => onNavigate?.('live')}
                className="text-[11px] font-semibold text-accent hover:underline"
              >
                Splits ↗
              </button>
            </div>
            {topAgents.length > 0 ? (
              <div className="divide-y divide-white/[0.05]">
                {topAgents.map((a) => (
                  <div key={a.agent} className="flex items-center gap-3 px-4 py-3">
                    <AgentFace agent={a.agent} art={art} size={36} />
                    <div className="min-w-0 flex-1">
                      <p className="truncate text-[13px] font-semibold text-ink">{a.agent}</p>
                      <p className="text-[11px] tabular-nums text-ink-muted">
                        {a.games} {a.games === 1 ? 'match' : 'matches'}
                      </p>
                    </div>
                    <div className="text-right tabular-nums">
                      <p
                        className={`font-mono text-[12px] font-semibold ${
                          a.winRate !== null && a.winRate >= 50 ? 'text-win' : 'text-ink'
                        }`}
                      >
                        {a.winRate !== null ? `${numeric(a.winRate, 0)}% WR` : '—'}
                      </p>
                      <p className="font-mono text-[11px] text-ink-muted">
                        {a.kd !== null ? `${numeric(a.kd, 2)} K/D` : '—'}
                      </p>
                    </div>
                  </div>
                ))}
              </div>
            ) : (
              <p className="px-5 py-5 text-[12px] text-ink-muted">
                Agent breakdown appears after synced matches are recorded.
              </p>
            )}
          </section>

          {/* Competition Board */}
          <section className="overflow-hidden rounded-[12px] border border-white/[0.07] bg-panel">
            <div className="flex items-center justify-between border-b border-white/[0.07] px-5 py-3.5">
              <div className="flex items-center gap-2">
                <TrophyIcon width={16} height={16} className="text-accent" />
                <h2 className="font-display text-[14px] font-semibold text-ink">
                  Aventas Tournaments
                </h2>
              </div>
              <button
                type="button"
                onClick={() => onNavigate?.('tournaments')}
                className="text-[11px] font-semibold text-accent hover:underline"
              >
                Brackets ↗
              </button>
            </div>
            {eventStatus === 'ready' && events.length ? (
              <div className="divide-y divide-white/[0.05]">
                {events.slice(0, 3).map((event) => (
                  <button
                    key={event.slug}
                    type="button"
                    onClick={() => onNavigate?.('tournaments')}
                    className="flex w-full items-center gap-3 px-4 py-3 text-left transition-colors hover:bg-white/[0.02]"
                  >
                    <span
                      className={`size-2 shrink-0 rounded-full ${
                        event.status === 'live' ? 'animate-pulse bg-win' : 'bg-accent'
                      }`}
                      aria-hidden="true"
                    />
                    <span className="min-w-0 flex-1">
                      <span className="block truncate text-[13px] font-semibold text-ink">
                        {event.name}
                      </span>
                      <span className="mt-0.5 block text-[11px] text-ink-muted">
                        {event.status === 'live' ? 'Live now' : formatDate(event.startsAt)}
                        {event.region ? ` · ${event.region}` : ''}
                      </span>
                    </span>
                    <span className="text-[14px] text-ink-muted" aria-hidden="true">
                      ›
                    </span>
                  </button>
                ))}
              </div>
            ) : (
              <p className="px-5 py-5 text-[12px] text-ink-muted">
                {eventStatus === 'loading'
                  ? 'Loading brackets…'
                  : eventStatus === 'unavailable'
                    ? 'Could not reach tournament board.'
                    : 'No active or upcoming tournaments.'}
              </p>
            )}
          </section>
        </div>
      </div>
    </div>
  );
}
