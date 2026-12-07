import { useOnMatchesUpdated } from '../platform/LiveGame';
import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useAventasAccount } from '../platform/AccountContext';
import { useValorantStatus } from '../hooks/useValorantStatus';
import { validTournament } from '../services/tournamentContract.mjs';
import type { Tournament } from '../services/tournamentContract.mjs';
import type { NavId } from '../components/nav';
import { useValorantAssets } from '../hooks/useValorantAssets';
import { AgentFace, RankBadge } from '../components/ValorantGrind';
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
  const [filter, setFilter] = useState<'all' | 'win' | 'loss'>('all');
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

  const profileName = userProfile.displayName.trim() || account?.name || 'Guest Player';
  const riotHandle = userProfile.riotIdName.trim()
    ? `${userProfile.riotIdName.trim()}${userProfile.riotIdTagline.trim() ? `#${userProfile.riotIdTagline.trim()}` : ''}`
    : null;

  const running = status.phase === 'ready' && status.response.status === 'running';
  const checking = status.phase === 'loading';
  const refreshing = accountStatus === 'loading' || eventStatus === 'loading';
  const processLabel =
    status.phase === 'error'
      ? 'Detector unavailable'
      : checking
        ? 'Scanning…'
        : running
          ? 'In game'
          : 'Game closed';

  const winRateNum = typeof stats.winRate === 'number' ? stats.winRate : null;
  const kdNum = typeof stats.kd === 'number' ? stats.kd : null;

  const filtered = recent.filter((match) => {
    if (filter === 'all') return true;
    return String(match.result || '').toLowerCase() === filter;
  });
  const wins = recent.filter((m) => String(m.result || '').toLowerCase() === 'win').length;
  const losses = recent.filter((m) => String(m.result || '').toLowerCase() === 'loss').length;
  const today = new Date().toLocaleDateString(undefined, {
    weekday: 'long',
    day: 'numeric',
    month: 'long',
  });
  const syncNote = online
    ? isDemo
      ? 'Demo account; stats hidden'
      : hasResults
        ? `${numeric(games)} verified matches`
        : 'Signed in · no matches yet'
    : phase === 'signed-out'
      ? 'Not signed in'
      : 'Checking account';

  const kpis = [
    { label: 'Matches', value: numeric(games), tone: 'text-ink' },
    {
      label: 'Win rate',
      value: numeric(stats.winRate, 1, '%'),
      tone: winRateNum === null ? 'text-ink' : winRateNum >= 50 ? 'text-win' : 'text-loss',
    },
    {
      label: 'K/D',
      value: numeric(stats.kd, 2),
      tone: kdNum === null ? 'text-ink' : kdNum >= 1 ? 'text-win' : 'text-ink',
    },
    { label: 'ACS', value: numeric(stats.acs), tone: 'text-ink' },
    {
      label: 'Headshot',
      value: numeric(stats.headshotPct ?? stats.hsPct, 1, '%'),
      tone: 'text-ink',
    },
  ];

  return (
    <div className="page-stage mx-auto max-w-[1180px] space-y-8">
      {/* Page header: who you are, today, and the game state */}
      <header className="flex flex-wrap items-end justify-between gap-4">
        <div className="flex min-w-0 items-center gap-4">
          <AgentFace agent={userProfile.favoriteAgent} art={art} size={48} />
          <div className="min-w-0">
            <p className="text-[12px] text-ink-muted">{today}</p>
            <h1 className="mt-0.5 truncate font-display text-[24px] font-semibold tracking-[-.02em] text-ink">
              {profileName}
              {riotHandle && (
                <span className="ml-2 font-sans text-[14px] font-normal text-ink-muted">
                  {riotHandle}
                </span>
              )}
            </h1>
            <p className="mt-0.5 text-[12.5px] text-ink-muted">
              {userProfile.role} · {userProfile.favoriteAgent} · {syncNote}
            </p>
          </div>
        </div>
        <div className="flex flex-wrap items-center gap-3">
          {currentRank ? (
            <RankBadge rank={currentRank} art={art} size="md" showRR />
          ) : userProfile.showRankOnCard ? (
            <span className="flex items-center gap-2 text-[12px] text-ink-muted">
              <RankBadge tier={userProfile.showcaseRank} art={art} size="sm" />
              <span aria-hidden="true">→</span>
              <span className="sr-only">target</span>
              <RankBadge tier={userProfile.targetRank} art={art} size="sm" />
            </span>
          ) : null}
          <span className="h-5 w-px bg-white/[0.08]" aria-hidden="true" />
          <span className="flex items-center gap-2 text-[12.5px] text-ink-muted">
            <span
              className={
                'size-2 rounded-full ' +
                (running ? 'bg-win' : status.phase === 'error' ? 'bg-warn' : 'bg-ink-muted/50')
              }
              aria-hidden="true"
            />
            {processLabel}
          </span>
          <button
            type="button"
            className="rounded-[8px] px-2.5 py-1.5 text-[12.5px] text-ink-muted transition-colors hover:bg-white/[0.05] hover:text-ink disabled:opacity-50"
            disabled={refreshing}
            aria-busy={refreshing}
            onClick={() => setRevision((value) => value + 1)}
          >
            {refreshing ? 'Syncing…' : 'Refresh'}
          </button>
          <button
            type="button"
            className="rounded-[8px] border border-white/[0.1] px-3 py-1.5 text-[12.5px] font-medium text-ink transition-colors hover:bg-white/[0.05]"
            onClick={() => onNavigate?.('profile')}
          >
            Edit profile
          </button>
        </div>
      </header>

      {(offline || accountError) && (
        <div
          role="status"
          aria-live="polite"
          className="flex items-center justify-between gap-3 border-l-2 border-warn pl-3 text-[12.5px] text-ink-muted"
        >
          <p>
            {offline
              ? 'Aventas website unreachable. Local views still work.'
              : 'Account sync failed. Your matches will load once it reconnects.'}
          </p>
          <button
            type="button"
            className="shrink-0 text-[12.5px] font-medium text-ink hover:underline"
            onClick={() => {
              void refresh();
              setRevision((value) => value + 1);
            }}
          >
            Retry
          </button>
        </div>
      )}

      {/* KPI strip: one surface, hairline dividers */}
      <section
        aria-label="Career statistics"
        className="grid grid-cols-2 overflow-hidden rounded-[12px] border border-white/[0.07] sm:grid-cols-5"
      >
        {kpis.map((kpi, index) => (
          <div
            key={kpi.label}
            className={
              'px-5 py-4 ' +
              (index > 0 ? 'sm:border-l sm:border-white/[0.07] ' : '') +
              (index > 1 ? 'border-t border-white/[0.07] sm:border-t-0' : '')
            }
          >
            <p className="text-[12px] text-ink-muted">{kpi.label}</p>
            <p
              className={`mt-1 font-display text-[24px] font-semibold tabular-nums tracking-[-.02em] ${
                hasResults ? kpi.tone : 'text-ink-muted/40'
              }`}
            >
              {hasResults ? kpi.value : '–'}
            </p>
          </div>
        ))}
      </section>

      <div className="grid gap-8 xl:grid-cols-[minmax(0,1fr)_300px]">
        {/* Recent matches: dense log table */}
        <section aria-labelledby="recent-heading" className="min-w-0">
          <div className="mb-3 flex flex-wrap items-center justify-between gap-3">
            <h2 id="recent-heading" className="text-[15px] font-semibold text-ink">
              Recent matches
            </h2>
            <div className="flex items-center gap-1" role="group" aria-label="Filter matches">
              {(
                [
                  ['all', 'All', recent.length],
                  ['win', 'Wins', wins],
                  ['loss', 'Losses', losses],
                ] as const
              ).map(([id, label, count]) => (
                <button
                  key={id}
                  type="button"
                  aria-pressed={filter === id}
                  onClick={() => setFilter(id)}
                  className={
                    'rounded-full px-3 py-1 text-[12px] transition-colors ' +
                    (filter === id
                      ? 'bg-ink font-medium text-app'
                      : 'text-ink-muted hover:bg-white/[0.05] hover:text-ink')
                  }
                >
                  {label} <span className="tabular-nums opacity-70">{count}</span>
                </button>
              ))}
              <button
                type="button"
                onClick={() => onNavigate?.('live')}
                className="ml-2 text-[12px] text-ink-muted hover:text-ink"
              >
                View all →
              </button>
            </div>
          </div>

          <div className="overflow-hidden rounded-[12px] border border-white/[0.07]">
            <table className="w-full text-left text-[13px]">
              <thead className="bg-white/[0.025] text-[12px] text-ink-muted">
                <tr>
                  <th className="px-4 py-2.5 font-medium">Map</th>
                  <th className="px-4 py-2.5 font-medium">Agent</th>
                  <th className="px-4 py-2.5 font-medium">Result</th>
                  <th className="hidden px-4 py-2.5 text-right font-medium md:table-cell">
                    K / D / A
                  </th>
                  <th className="px-4 py-2.5 text-right font-medium">ACS</th>
                  <th className="hidden px-4 py-2.5 text-right font-medium sm:table-cell">
                    Played
                  </th>
                </tr>
              </thead>
              <tbody className="divide-y divide-white/[0.06]">
                {filtered.length > 0 && hasResults ? (
                  filtered.map((match, index) => {
                    const outcome = String(match.result || '').toLowerCase();
                    const tone =
                      outcome === 'win'
                        ? 'text-win'
                        : outcome === 'loss'
                          ? 'text-loss'
                          : 'text-ink-muted';
                    const ratio = kdRatio(match.kills, match.deaths);
                    const rrDelta =
                      typeof match.rrDelta === 'number'
                        ? match.rrDelta
                        : typeof match.rrChange === 'number'
                          ? match.rrChange
                          : null;
                    return (
                      <tr
                        key={String(match.id || index)}
                        className="transition-colors hover:bg-white/[0.025]"
                      >
                        <td className="px-4 py-2.5 font-medium text-ink">
                          {String(match.map || 'Unknown')}
                          {match.queue ? (
                            <span className="ml-2 text-[12px] font-normal text-ink-muted">
                              {String(match.queue)}
                            </span>
                          ) : null}
                        </td>
                        <td className="px-4 py-2.5">
                          <span className="flex items-center gap-2 text-ink-muted">
                            <AgentFace
                              agent={typeof match.agent === 'string' ? match.agent : null}
                              art={art}
                              size={22}
                            />
                            {String(match.agent || '—')}
                          </span>
                        </td>
                        <td className={`px-4 py-2.5 font-medium ${tone}`}>
                          <span className="inline-flex items-center gap-1.5">
                            <span className="size-1.5 rounded-full bg-current" aria-hidden="true" />
                            {outcome === 'win' ? 'Win' : outcome === 'loss' ? 'Loss' : 'Draw'}
                            {typeof match.score === 'string' && match.score.trim() ? (
                              <span className="font-mono text-[12px] font-normal text-ink-muted">
                                {match.score}
                              </span>
                            ) : null}
                            {rrDelta !== null ? (
                              <span className="font-mono text-[12px] font-normal">
                                {rrDelta >= 0 ? `+${rrDelta}` : rrDelta}
                              </span>
                            ) : null}
                          </span>
                        </td>
                        <td className="hidden px-4 py-2.5 text-right font-mono text-[12.5px] tabular-nums text-ink md:table-cell">
                          {[match.kills, match.deaths, match.assists]
                            .map((value) => numeric(value))
                            .join(' / ')}
                          {ratio ? <span className="ml-2 text-ink-muted">{ratio}</span> : null}
                        </td>
                        <td className="px-4 py-2.5 text-right font-mono text-[12.5px] tabular-nums text-ink">
                          {numeric(match.acs)}
                        </td>
                        <td className="hidden px-4 py-2.5 text-right text-[12px] tabular-nums text-ink-muted sm:table-cell">
                          {formatMatchTime(match.playedAt as number | undefined)}
                        </td>
                      </tr>
                    );
                  })
                ) : (
                  <tr>
                    <td colSpan={6} className="px-4 py-10 text-center">
                      <p className="text-[13px] text-ink">
                        {hasResults ? 'No matches in this filter.' : 'No matches yet.'}
                      </p>
                      <p className="mt-1 text-[12.5px] text-ink-muted">
                        {phase === 'signed-out'
                          ? 'Sign in to load your verified match history.'
                          : 'Finished competitive matches appear here after they sync.'}
                      </p>
                      {phase === 'signed-out' && (
                        <button
                          type="button"
                          onClick={() => onNavigate?.('live')}
                          className="mt-4 rounded-[8px] bg-ink px-3.5 py-1.5 text-[12.5px] font-medium text-app transition-opacity hover:opacity-90"
                        >
                          Sign in
                        </button>
                      )}
                    </td>
                  </tr>
                )}
              </tbody>
            </table>
          </div>
        </section>

        {/* Side lists: plain rows, no card chrome */}
        <aside className="space-y-8">
          <section aria-labelledby="agents-heading">
            <h2 id="agents-heading" className="mb-3 text-[15px] font-semibold text-ink">
              Top agents
            </h2>
            {topAgents.length > 0 ? (
              <ul className="divide-y divide-white/[0.06]">
                {topAgents.map((agent) => (
                  <li key={agent.agent} className="flex items-center gap-3 py-2.5">
                    <AgentFace agent={agent.agent} art={art} size={28} />
                    <span className="min-w-0 flex-1">
                      <span className="block truncate text-[13px] font-medium text-ink">
                        {agent.agent}
                      </span>
                      <span className="block text-[12px] text-ink-muted">
                        {agent.games} {agent.games === 1 ? 'match' : 'matches'}
                      </span>
                    </span>
                    <span className="text-right font-mono text-[12.5px] tabular-nums">
                      <span
                        className={
                          'block ' +
                          (agent.winRate !== null && agent.winRate >= 50 ? 'text-win' : 'text-ink')
                        }
                      >
                        {agent.winRate !== null ? `${agent.winRate.toFixed(0)}%` : '—'}
                      </span>
                      <span className="block text-[12px] text-ink-muted">
                        {agent.kd !== null ? `${agent.kd.toFixed(2)} K/D` : ''}
                      </span>
                    </span>
                  </li>
                ))}
              </ul>
            ) : (
              <p className="text-[12.5px] text-ink-muted">
                Your most played agents show up after a few synced matches.
              </p>
            )}
          </section>

          <section aria-labelledby="events-heading">
            <div className="mb-3 flex items-center justify-between">
              <h2 id="events-heading" className="text-[15px] font-semibold text-ink">
                Tournaments
              </h2>
              <button
                type="button"
                onClick={() => onNavigate?.('tournaments')}
                className="text-[12px] text-ink-muted hover:text-ink"
              >
                All →
              </button>
            </div>
            {events.length > 0 ? (
              <ul className="divide-y divide-white/[0.06]">
                {events.slice(0, 4).map((event) => (
                  <li key={event.id}>
                    <button
                      type="button"
                      onClick={() => onNavigate?.('tournaments')}
                      className="flex w-full items-center gap-3 py-2.5 text-left"
                    >
                      <span className="min-w-0 flex-1">
                        <span className="block truncate text-[13px] font-medium text-ink hover:underline">
                          {event.name}
                        </span>
                        <span className="block text-[12px] text-ink-muted">
                          {formatDate(event.startsAt)}
                          {event.region ? ` · ${event.region}` : ''}
                        </span>
                      </span>
                      {event.status === 'live' && (
                        <span className="flex items-center gap-1.5 text-[12px] text-win">
                          <span className="size-1.5 rounded-full bg-win" aria-hidden="true" />
                          Live
                        </span>
                      )}
                    </button>
                  </li>
                ))}
              </ul>
            ) : (
              <p className="text-[12.5px] text-ink-muted">
                {eventStatus === 'loading'
                  ? 'Loading…'
                  : eventStatus === 'unavailable'
                    ? 'Tournament list unavailable right now.'
                    : 'No upcoming tournaments.'}
              </p>
            )}
          </section>
        </aside>
      </div>
    </div>
  );
}
