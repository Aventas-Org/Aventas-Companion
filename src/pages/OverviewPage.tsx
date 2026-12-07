import { useOnMatchesUpdated } from '../platform/LiveGame';
import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useAventasAccount } from '../platform/AccountContext';
import { useValorantStatus } from '../hooks/useValorantStatus';
import { validTournament } from '../services/tournamentContract.mjs';
import type { Tournament } from '../services/tournamentContract.mjs';
import { CrosshairIcon, TrophyIcon, PerformanceIcon } from '../components/icons';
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
  if (typeof timestamp !== 'number' || timestamp <= 0 || !Number.isFinite(timestamp))
    return 'Date to be announced';
  return new Date(timestamp).toLocaleDateString(undefined, {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
  });
}

function SignalGlyph({
  running,
  checking,
  unavailable,
}: {
  running: boolean;
  checking: boolean;
  unavailable: boolean;
}) {
  return (
    <div
      className="relative mx-auto flex size-[196px] items-center justify-center sm:size-[216px]"
      aria-hidden="true"
    >
      <div
        className={
          'absolute inset-0 rounded-full ' + (running ? 'bg-win/[0.045]' : 'bg-accent/[0.025]')
        }
      />
      <svg
        viewBox="0 0 260 260"
        className={'absolute inset-0 size-full ' + (running ? 'text-win' : 'text-accent')}
        fill="none"
      >
        <circle cx="130" cy="130" r="115" stroke="currentColor" strokeOpacity=".17" />
        <circle
          cx="130"
          cy="130"
          r="100"
          stroke="currentColor"
          strokeOpacity=".35"
          strokeDasharray="3 10"
        />
        <circle cx="130" cy="130" r="81" stroke="currentColor" strokeOpacity=".17" />
        <path
          d="M130 0v38M130 222v38M0 130h38M222 130h38"
          stroke="currentColor"
          strokeOpacity=".36"
          strokeWidth="1.5"
        />
        <path
          d="M53 53l20 20M207 53l-20 20M53 207l20-20M207 207l-20-20"
          stroke="currentColor"
          strokeOpacity=".2"
        />
        <circle
          cx="130"
          cy="130"
          r="59"
          stroke="currentColor"
          strokeOpacity=".29"
          strokeWidth="7"
        />
        <path
          d="M130 46a84 84 0 0 1 84 84"
          stroke="currentColor"
          strokeWidth="3"
          strokeLinecap="round"
          strokeOpacity=".7"
        />
        {running && (
          <circle
            cx="130"
            cy="130"
            r="102"
            stroke="currentColor"
            strokeWidth="2"
            strokeDasharray="44 596"
            strokeLinecap="round"
            className="origin-center animate-[spin_14s_linear_infinite]"
          />
        )}
      </svg>
      <div
        className={
          'relative z-10 flex size-[112px] flex-col items-center justify-center rounded-full border ' +
          (running ? 'border-win/35 bg-win/[0.08]' : 'border-line bg-app/85')
        }
      >
        <CrosshairIcon width={32} height={32} className={running ? 'text-win' : 'text-accent'} />
        <span className="mt-2 font-display text-[12px] font-semibold text-ink">
          {unavailable
            ? 'Unavailable'
            : checking
              ? 'Scanning'
              : running
                ? 'Game active'
                : 'On standby'}
        </span>
      </div>
      <span className="absolute bottom-0 right-[-12px] rounded-[5px] border border-line bg-app px-2.5 py-1.5 font-mono text-[10px] text-ink-muted">
        LOCAL / PC
      </span>
    </div>
  );
}

function ActionLink({
  label,
  onClick,
  primary = false,
}: {
  label: string;
  onClick?: () => void;
  primary?: boolean;
}) {
  return (
    <button
      type="button"
      className={'a-button ' + (primary ? 'a-button-primary' : '')}
      onClick={onClick}
    >
      {label}
      <svg
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.8"
        width="15"
        height="15"
        aria-hidden="true"
      >
        <path d="M4 12h16m-7-7 7 7-7 7" />
      </svg>
    </button>
  );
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
      ? dashboard.recentMatches.map(record).slice(0, 4)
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

  const featuredMapName = recent[0]?.map ? String(recent[0].map) : null;
  const featuredMapArt = featuredMapName ? mapArt(art, featuredMapName) : null;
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
      ? 'Local detector unavailable'
      : checking
        ? 'Checking for VALORANT'
        : running
          ? 'VALORANT process running'
          : 'VALORANT is not running';

  return (
    <div className="page-stage space-y-6">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <p className="page-kicker">Aventas / Overview</p>
          <h1 className="page-heading mt-1.5">
            {userProfile.displayName.trim()
              ? `${userProfile.displayName.trim()}’s Desk`
              : 'Command Desk'}
          </h1>
          <p className="page-description mt-2">
            Live process detection, verified match records, and active Aventas brackets.
          </p>
        </div>
        <button
          type="button"
          className="a-button !py-2 disabled:cursor-not-allowed disabled:opacity-60"
          disabled={refreshing}
          aria-busy={refreshing}
          onClick={() => setRevision((value) => value + 1)}
        >
          <svg
            viewBox="0 0 24 24"
            width="15"
            height="15"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.8"
            aria-hidden="true"
            className={refreshing ? 'animate-spin' : undefined}
          >
            <path d="M20 6v5h-5M4 18v-5h5" />
            <path d="M5.5 10a7.5 7.5 0 0 1 12.8-3M18.5 14a7.5 7.5 0 0 1-12.8 3" />
          </svg>
          {refreshing ? 'Refreshing…' : 'Refresh'}
        </button>
      </div>

      {(offline || accountError) && (
        <div
          role="status"
          aria-live="polite"
          className="flex flex-wrap items-center justify-between gap-3 rounded-[10px] border border-warn/30 bg-warn/10 px-4 py-3 text-[12px] text-ink"
        >
          <div className="flex items-center gap-2.5">
            <span className="a-status-dot text-warn" aria-hidden="true" />
            <p className="text-ink-muted">
              <span className="font-semibold text-warn">
                {offline ? 'Aventas website unreachable: ' : 'Account sync notice: '}
              </span>
              {accountError ||
                'Could not reach aventasgaming.com. Local and practice views remain available.'}
            </p>
          </div>
          <button
            type="button"
            className="a-button !py-1.5 !text-[11px]"
            onClick={() => {
              void refresh();
              setRevision((value) => value + 1);
            }}
          >
            Retry
          </button>
        </div>
      )}

      <section className="a-hero grid min-h-[250px] items-center gap-4 lg:grid-cols-[minmax(0,1.5fr)_minmax(220px,.75fr)]">
        <div className="p-6 sm:p-8 lg:p-9">
          <span className="a-chip" data-tone={running ? 'live' : 'accent'}>
            <span className="a-status-dot" />
            {running
              ? 'Local session detected'
              : status.phase === 'error'
                ? 'Local detector offline'
                : 'Ready on standby'}
          </span>
          <h2 className="mt-4 max-w-[520px] font-display text-[28px] font-semibold leading-[1.1] tracking-[-.04em] text-ink sm:text-[36px]">
            {running ? 'VALORANT is live.' : 'Ready for your next match.'}
          </h2>
          <p className="mt-3 max-w-[460px] text-[13px] leading-6 text-ink-muted">
            {running
              ? 'Active game detected. Review your recent match history or track upcoming brackets.'
              : 'Open Live Tracker for verified Riot stats, browse tournament brackets, or warm up in the Practice lab.'}
          </p>
          <div className="mt-6 flex flex-wrap gap-2.5">
            <ActionLink primary label="Open Live Tracker" onClick={() => onNavigate?.('live')} />
            <ActionLink label="Browse tournaments" onClick={() => onNavigate?.('tournaments')} />
          </div>
        </div>
        <div className="flex flex-col items-center justify-center gap-2 pb-7 lg:pb-0 lg:pr-6">
          <SignalGlyph
            running={running}
            checking={checking}
            unavailable={status.phase === 'error'}
          />
          <p className="mt-1 text-[12px] font-medium text-ink">{processLabel}</p>
          <p className="text-center text-[11px] text-ink-muted">
            Read-only process detection · no game memory access
          </p>
        </div>
      </section>

      <section aria-label="Player profile card" className="a-panel relative overflow-hidden p-5">
        {favoriteMapArt?.banner && (
          <img
            src={favoriteMapArt.banner}
            alt=""
            aria-hidden="true"
            className="pointer-events-none absolute inset-y-0 right-0 h-full w-1/2 object-cover opacity-[.14] [mask-image:linear-gradient(90deg,transparent,black_70%)]"
            draggable={false}
          />
        )}
        <div
          className="pointer-events-none absolute -left-16 -top-16 size-48 rounded-full opacity-[.12]"
          style={{
            background: `radial-gradient(circle, ${userProfile.cardAccent}, transparent 70%)`,
          }}
          aria-hidden="true"
        />
        <div className="relative flex flex-wrap items-center justify-between gap-4">
          <div className="flex min-w-0 items-center gap-3.5">
            <AgentFace agent={userProfile.favoriteAgent} art={art} size={48} />
            <div className="min-w-0">
              <div className="flex flex-wrap items-center gap-2">
                <h2 className="truncate font-display text-[17px] font-semibold text-ink">
                  {profileName}
                </h2>
                {riotHandle && (
                  <span className="font-mono text-[11px] text-ink-muted">{riotHandle}</span>
                )}
                <span className="a-chip text-[10px]">{userProfile.role}</span>
                {userProfile.region && (
                  <span className="a-chip text-[10px]">{userProfile.region}</span>
                )}
              </div>
              <p className="mt-1 text-[12px] text-ink-muted">
                Main: <span className="font-medium text-ink">{userProfile.favoriteAgent}</span>
                {' · '}
                Home map: <span className="font-medium text-ink">{userProfile.favoriteMap}</span>
              </p>
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-4">
            {userProfile.showRankOnCard && (
              <div className="flex flex-wrap items-center gap-2.5">
                <div className="flex flex-col gap-0.5">
                  <span className="text-[10px] font-semibold uppercase tracking-[.06em] text-ink-muted">
                    Showcase
                  </span>
                  <RankBadge tier={userProfile.showcaseRank} art={art} size="sm" />
                </div>
                <span className="text-ink-muted" aria-hidden="true">
                  →
                </span>
                <div className="flex flex-col gap-0.5">
                  <span className="text-[10px] font-semibold uppercase tracking-[.06em] text-ink-muted">
                    Target
                  </span>
                  <RankBadge tier={userProfile.targetRank} art={art} size="sm" />
                </div>
              </div>
            )}
            <button
              type="button"
              className="a-button !py-2"
              onClick={() => onNavigate?.('profile')}
            >
              Customize profile
            </button>
          </div>
        </div>
      </section>

      <section aria-label="Account performance" className="space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-2">
            <h2 className="font-display text-[17px] font-semibold text-ink">
              Performance at a glance
            </h2>
            <span className="a-chip" data-tone={hasResults ? 'live' : 'warning'}>
              {hasResults ? 'Website records' : 'Not yet synced'}
            </span>
          </div>
          <span className="text-[11px] text-ink-muted">
            {online
              ? isDemo
                ? 'Demo identity hidden from live metrics'
                : account?.name
              : phase === 'signed-out'
                ? 'Connect your Aventas account to view stats'
                : phase === 'checking' || accountStatus === 'loading'
                  ? 'Checking website'
                  : 'Stats unavailable'}
          </span>
        </div>

        {(currentRank || topAgents.length > 0) && (
          <div className="grid gap-4 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.25fr)]">
            <div className="a-panel relative overflow-hidden p-5">
              {currentRank && (
                <div
                  className="pointer-events-none absolute -right-10 -top-10 size-40 rounded-full opacity-[.12]"
                  style={{
                    background: `radial-gradient(circle, ${currentRank.color}, transparent 70%)`,
                  }}
                  aria-hidden="true"
                />
              )}
              <p className="a-eyebrow mb-3">CURRENT RANK</p>
              <RankBadge rank={currentRank} art={art} size="lg" showRR />
            </div>
            <div className="a-panel p-5">
              <div className="mb-3 flex items-center justify-between gap-2">
                <p className="a-eyebrow">TOP AGENTS</p>
                <button
                  type="button"
                  onClick={() => onNavigate?.('live')}
                  className="text-[11px] font-semibold text-accent hover:underline"
                >
                  Agent breakdown ↗
                </button>
              </div>
              {topAgents.length > 0 ? (
                <div className="grid gap-2.5 sm:grid-cols-3">
                  {topAgents.map((a) => (
                    <div
                      key={a.agent}
                      className="flex items-center gap-3 rounded-[9px] border border-line/70 bg-app/45 px-3 py-2.5"
                    >
                      <AgentFace agent={a.agent} art={art} size={36} />
                      <div className="min-w-0">
                        <p className="truncate text-[13px] font-semibold text-ink">{a.agent}</p>
                        <p className="font-mono text-[11px] text-ink-muted">
                          {a.games}G{a.winRate !== null ? ` · ${numeric(a.winRate)}%` : ''}
                          {a.kd !== null ? ` · ${numeric(a.kd, 2)}` : ''}
                        </p>
                      </div>
                    </div>
                  ))}
                </div>
              ) : (
                <p className="text-[12px] text-ink-muted">
                  Play verified matches to surface your top agents.
                </p>
              )}
            </div>
          </div>
        )}

        <div className="a-metric-strip">
          {[
            {
              label: 'Recorded matches',
              value: hasResults ? numeric(games) : '—',
              hint: hasResults ? 'Official website history' : 'Awaiting match sync',
            },
            {
              label: 'Win rate',
              value: hasResults ? numeric(stats.winRate, 1, '%') : '—',
              hint: 'Verified competitive data only',
            },
            {
              label: 'K/D ratio',
              value: hasResults ? numeric(stats.kd, 2) : '—',
              hint: 'From completed matches',
            },
            {
              label: 'Average ACS',
              value: hasResults ? numeric(stats.acs) : '—',
              hint: 'Combat score',
            },
          ].map((item) => (
            <div key={item.label} className="a-metric">
              <p className="label">{item.label}</p>
              <p className="value mt-1 text-ink">{item.value}</p>
              <p className="hint">{item.hint}</p>
            </div>
          ))}
        </div>
      </section>

      <div className="grid gap-5 xl:grid-cols-[minmax(0,1.3fr)_minmax(310px,.82fr)]">
        <section className="a-panel min-w-0 overflow-hidden">
          <div className="relative flex items-center justify-between overflow-hidden border-b border-line px-5 py-4">
            {featuredMapArt?.banner && (
              <img
                src={featuredMapArt.banner}
                alt=""
                aria-hidden="true"
                className="pointer-events-none absolute inset-y-0 right-0 h-full w-1/2 object-cover opacity-[.14] [mask-image:linear-gradient(90deg,transparent,black_70%)]"
                draggable={false}
              />
            )}
            <div className="relative">
              <h2 className="font-display text-[17px] font-semibold text-ink">
                Recent performance
              </h2>
              <p className="mt-1 text-[11px] text-ink-muted">
                {featuredMapName ? `Latest on ${featuredMapName} · ` : ''}Your completed matches on
                the Aventas website
              </p>
            </div>
            <button
              type="button"
              onClick={() => onNavigate?.('live')}
              className="relative text-[12px] font-semibold text-accent hover:underline"
            >
              Full history
            </button>
          </div>
          {recent.length > 0 && hasResults ? (
            <div className="divide-y divide-line/70">
              {recent.map((match, index) => {
                const outcome = String(match.result || '').toLowerCase();
                const resultTone =
                  outcome === 'win'
                    ? 'text-win'
                    : outcome === 'loss'
                      ? 'text-loss'
                      : 'text-ink-muted';
                const matchMapArt = mapArt(art, String(match.map || ''));
                return (
                  <div
                    key={String(match.id || index)}
                    className="relative flex min-h-[72px] items-center gap-3.5 overflow-hidden px-5 py-3"
                  >
                    {matchMapArt?.banner && (
                      <img
                        src={matchMapArt.banner}
                        alt=""
                        aria-hidden="true"
                        className="pointer-events-none absolute inset-y-0 right-0 h-full w-[42%] object-cover opacity-[.12] [mask-image:linear-gradient(90deg,transparent,black_75%)]"
                        draggable={false}
                        loading="lazy"
                      />
                    )}
                    <span
                      className={
                        'relative flex size-8 shrink-0 items-center justify-center rounded-[6px] border border-line bg-app font-display text-[13px] font-semibold ' +
                        resultTone
                      }
                    >
                      {outcome === 'win' ? 'W' : outcome === 'loss' ? 'L' : '–'}
                    </span>
                    <div className="relative shrink-0">
                      <AgentFace
                        agent={typeof match.agent === 'string' ? match.agent : null}
                        art={art}
                        size={36}
                      />
                    </div>
                    <div className="relative min-w-0 flex-1">
                      <p className="truncate text-[13px] font-semibold text-ink">
                        {String(match.map || 'Map unavailable')}
                      </p>
                      <p className="mt-0.5 truncate text-[11px] text-ink-muted">
                        {String(match.agent || 'Agent unavailable')} ·{' '}
                        {formatDate(match.playedAt as number | undefined)}
                      </p>
                    </div>
                    <div className="relative text-right">
                      <p className="a-number text-[16px] text-ink">
                        {[match.kills, match.deaths, match.assists]
                          .map((value) => numeric(value))
                          .join(' / ')}
                      </p>
                      <p className="text-[10px] text-ink-muted">Kills / deaths / assists</p>
                    </div>
                  </div>
                );
              })}
            </div>
          ) : (
            <div className="a-empty m-4">
              <p className="font-semibold text-ink">No verified matches yet</p>
              <p className="mt-1">
                Your Riot match history will appear here when your website account is linked and
                authorized data is available.
              </p>
              <button
                type="button"
                onClick={() => onNavigate?.('live')}
                className="mt-3 text-[12px] font-semibold text-accent hover:underline"
              >
                Connect to Aventas
              </button>
            </div>
          )}
        </section>

        <section className="a-panel min-w-0 overflow-hidden">
          <div className="flex items-center justify-between border-b border-line px-5 py-4">
            <div>
              <h2 className="font-display text-[17px] font-semibold text-ink">Competition board</h2>
              <p className="mt-1 text-[11px] text-ink-muted">Upcoming and active Aventas events</p>
            </div>
            <TrophyIcon width={20} height={20} className="text-accent" />
          </div>
          {eventStatus === 'ready' && events.length ? (
            <div className="divide-y divide-line/70">
              {events.slice(0, 3).map((event) => (
                <button
                  key={event.slug}
                  type="button"
                  onClick={() => onNavigate?.('tournaments')}
                  className="a-pressable flex w-full items-center gap-3 px-5 py-4 text-left"
                >
                  <span className="flex size-9 shrink-0 items-center justify-center rounded-[7px] border border-line bg-app text-accent">
                    <TrophyIcon width={18} height={18} />
                  </span>
                  <span className="min-w-0 flex-1">
                    <span className="block truncate text-[13px] font-semibold text-ink">
                      {event.name}
                    </span>
                    <span className="mt-1 block text-[11px] text-ink-muted">
                      {event.status === 'live' ? 'Live tournament' : formatDate(event.startsAt)}
                      {event.region ? ' · ' + event.region : ''}
                    </span>
                  </span>
                  <span className="text-[15px] text-ink-muted" aria-hidden="true">
                    ›
                  </span>
                </button>
              ))}
            </div>
          ) : (
            <div className="a-empty m-4">
              <p className="font-semibold text-ink">
                {eventStatus === 'loading'
                  ? 'Loading events…'
                  : eventStatus === 'unavailable'
                    ? 'Website unavailable'
                    : 'No active competitions'}
              </p>
              <p className="mt-1">
                {eventStatus === 'unavailable'
                  ? 'Check your connection, then refresh the board.'
                  : 'Events will appear here when they are published on Aventas.'}
              </p>
            </div>
          )}
          <div className="border-t border-line px-5 py-4">
            <button
              type="button"
              onClick={() => onNavigate?.('tournaments')}
              className="flex items-center gap-2 text-[12px] font-semibold text-ink hover:text-accent"
            >
              See the full bracket board <span aria-hidden="true">↗</span>
            </button>
          </div>
        </section>
      </div>

      <section className="a-panel-soft flex flex-wrap items-start gap-4 p-5 md:items-center">
        <span className="flex size-10 shrink-0 items-center justify-center rounded-[8px] border border-line bg-panel text-accent">
          <PerformanceIcon width={20} height={20} />
        </span>
        <div className="min-w-[220px] flex-1">
          <h2 className="font-display text-[15px] font-semibold text-ink">
            Practice lab (Sample data)
          </h2>
          <p className="mt-1 text-[12px] leading-5 text-ink-muted">
            Preview round analysis and heatmaps with clearly labelled sample data while Riot sync is
            pending.
          </p>
        </div>
        <ActionLink label="Open Practice lab" onClick={() => onNavigate?.('performance')} />
      </section>
    </div>
  );
}
