import { useOnMatchesUpdated } from '../platform/LiveGame';
import { offlineLabel, offlineSince } from '../platform/offline';
import { useEffect, useMemo, useState, type FormEvent } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useAventasAccount } from '../platform/AccountContext';
import {
  PageHeader,
  SectionHeading,
  Signal,
  EmptyWorkspace,
  ErrorWorkspace,
  LoadingWorkspace,
  MetricGrid,
  WorkspaceTabs,
  formatMetric,
  formatStamp,
  asRecord,
  asArray,
} from '../components/WorkspaceUI';
import { useValorantAssets } from '../hooks/useValorantAssets';
import { AgentFace, RankBadge } from '../components/ValorantGrind';
import { MapAdvisorCard } from '../components/MapAdvisorCard';
import { mapArt } from '../services/valorant-assets.mjs';
import type { AssetIndex } from '../services/valorant-assets.d.mts';
import { readRank } from '../services/grind.mjs';

type Tab = 'dashboard' | 'matches' | 'agents' | 'maps' | 'progress' | 'insights';
type Outcome = 'all' | 'win' | 'loss';
const TABS: { id: Tab; name: string }[] = [
  { id: 'dashboard', name: 'Summary' },
  { id: 'matches', name: 'Match history' },
  { id: 'agents', name: 'Agents' },
  { id: 'maps', name: 'Maps' },
  { id: 'progress', name: 'Progress' },
  { id: 'insights', name: 'Insights' },
];
type Data = Record<string, unknown>;
interface Game {
  id: string;
  map?: string;
  agent?: string;
  queue?: string;
  result?: string;
  playedAt?: number;
  kills?: number;
  deaths?: number;
  assists?: number;
  acs?: number;
  adr?: number;
  headshotPercent?: number;
  score?: string;
  rrDelta?: number;
}
interface Ranked {
  agent?: string;
  map?: string;
  games?: number;
  winRate?: number;
  kd?: number;
  acs?: number;
  headshotPercent?: number;
}
type View = { phase: 'loading' | 'ready' | 'error'; data: Data | null; message: string };

function kdString(kills?: number, deaths?: number): string | null {
  if (typeof kills !== 'number' || typeof deaths !== 'number') return null;
  if (!Number.isFinite(kills) || !Number.isFinite(deaths)) return null;
  return (deaths > 0 ? kills / deaths : kills).toFixed(2);
}

function AccountLogin() {
  const { login, loginWithBrowser, browserError } = useAventasAccount();
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy) return;
    setBusy(true);
    setError('');
    try {
      await login(email, password);
    } catch (cause: unknown) {
      const detail =
        cause instanceof Error
          ? cause.message.trim()
          : typeof cause === 'string'
            ? cause.trim()
            : '';
      setError(
        detail ||
          'Could not verify those credentials with Aventas. Check your email, password, and connection.',
      );
    } finally {
      setBusy(false);
      setPassword('');
    }
  }

  return (
    <div className="mx-auto max-w-[460px] pt-2">
      <div className="overflow-hidden rounded-[12px] border border-white/[0.08] bg-panel p-6 sm:p-7">
        <div className="flex items-center justify-between gap-3">
          <Signal tone="accent">Aventas Account</Signal>
          <span className="font-mono text-[10px] text-ink-muted">Read-only sync</span>
        </div>

        <h2 className="mt-4 font-display text-[22px] font-semibold tracking-[-.025em] text-ink">
          Sign in to Live Tracker
        </h2>
        <p className="mt-1.5 text-[12px] leading-5 text-ink-muted">
          Connect your Aventas account to load verified Riot match history, rank rating, and agent
          &amp; map splits.
        </p>

        <button
          type="button"
          className="a-button a-button-primary mt-5 w-full justify-center !rounded-[10px] !py-2.5"
          onClick={() => void loginWithBrowser()}
        >
          Sign in with browser (Discord / 2FA)
        </button>

        {browserError && (
          <p
            role="alert"
            className="mt-3 rounded-[9px] border border-warn/30 bg-warn/10 px-3 py-2.5 text-[12px] leading-5 text-warn"
          >
            {browserError}
          </p>
        )}

        <div className="my-5 flex items-center gap-3">
          <div className="h-px flex-1 bg-white/[0.07]" />
          <span className="text-[11.5px] font-semibold text-ink-muted">
            Or email &amp; password
          </span>
          <div className="h-px flex-1 bg-white/[0.07]" />
        </div>

        <form className="space-y-4" onSubmit={(event) => void submit(event)}>
          <label className="block text-[11px] font-semibold text-ink-muted">
            Email address
            <input
              className="a-input mt-1.5 !rounded-[10px]"
              required
              type="email"
              autoComplete="email"
              placeholder="you@example.com"
              value={email}
              onChange={(event) => setEmail(event.target.value)}
            />
          </label>
          <label className="block text-[11px] font-semibold text-ink-muted">
            Password
            <input
              className="a-input mt-1.5 !rounded-[10px]"
              required
              type="password"
              autoComplete="current-password"
              placeholder="Your account password"
              value={password}
              onChange={(event) => setPassword(event.target.value)}
            />
          </label>
          {error && (
            <p
              role="alert"
              className="rounded-[9px] border border-warn/30 bg-warn/10 px-3 py-2.5 text-[12px] leading-5 text-warn"
            >
              {error}
            </p>
          )}
          <button
            className="a-button w-full justify-center !rounded-[10px] !py-2.5"
            type="submit"
            disabled={busy}
          >
            {busy ? 'Checking account…' : 'Sign in with email'}
          </button>
        </form>

        <div className="mt-5 flex items-center justify-between border-t border-white/[0.07] pt-4 text-[11px] text-ink-muted">
          <span>
            New here?{' '}
            <a
              href="https://aventasgaming.com"
              target="_blank"
              rel="noreferrer"
              className="font-medium text-accent hover:underline"
            >
              Create account
            </a>
          </span>
          <span>Session cleared on sign-out</span>
        </div>
      </div>
    </div>
  );
}

function MatchList({ matches, art }: { matches: Game[]; art: AssetIndex | null }) {
  const [search, setSearch] = useState('');
  const [outcome, setOutcome] = useState<Outcome>('all');

  const filtered = useMemo(
    () =>
      matches.filter((m) => {
        const term = search.trim().toLowerCase();
        return (
          (outcome === 'all' || String(m.result).toLowerCase() === outcome) &&
          (!term ||
            [m.map, m.agent, m.queue].some((text) =>
              String(text || '')
                .toLowerCase()
                .includes(term),
            ))
        );
      }),
    [matches, search, outcome],
  );

  if (!matches.length) {
    return (
      <EmptyWorkspace
        kicker="Match archive"
        title="Your match record is waiting."
        detail="No verified matches are available on the website yet. Once Riot access and account linking are approved, synced matches will appear here."
      />
    );
  }

  return (
    <section className="overflow-hidden rounded-[12px] border border-white/[0.07] bg-panel">
      <div className="flex flex-wrap items-center justify-between gap-3 border-b border-white/[0.07] px-5 py-3.5">
        <div>
          <p className="font-display text-[15px] font-semibold text-ink">Match Archive</p>
          <p className="mt-0.5 text-[11px] tabular-nums text-ink-muted">
            {filtered.length} of {matches.length} matches
          </p>
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <input
            className="a-input !min-h-[34px] !w-[185px] !rounded-[9px] !py-1 text-[12px]"
            type="search"
            aria-label="Filter matches by map, agent or queue"
            placeholder="Filter map or agent…"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
          />
          <div
            className="inline-flex rounded-[9px] border border-white/[0.07] bg-app p-0.5"
            role="group"
            aria-label="Filter match result"
          >
            {(
              [
                { id: 'all', label: 'All' },
                { id: 'win', label: 'Wins' },
                { id: 'loss', label: 'Losses' },
              ] as const
            ).map((opt) => (
              <button
                key={opt.id}
                type="button"
                aria-pressed={outcome === opt.id}
                onClick={() => setOutcome(opt.id)}
                className={
                  'rounded-[7px] px-2.5 py-1 text-[11px] font-medium transition-colors ' +
                  (outcome === opt.id
                    ? 'bg-panel text-ink shadow-sm'
                    : 'text-ink-muted hover:text-ink')
                }
              >
                {opt.label}
              </button>
            ))}
          </div>
        </div>
      </div>

      {filtered.length === 0 ? (
        <p className="px-5 py-8 text-center text-[12px] text-ink-muted">
          No recorded matches match these filters.
        </p>
      ) : (
        <div className="divide-y divide-white/[0.05]">
          {filtered.map((m, i) => {
            const result = String(m.result || '').toLowerCase();
            const isWin = result === 'win';
            const isLoss = result === 'loss';
            const barTone = isWin ? 'bg-win' : isLoss ? 'bg-loss' : 'bg-white/20';
            const textTone = isWin ? 'text-win' : isLoss ? 'text-loss' : 'text-ink-muted';
            const mArt = mapArt(art, m.map);
            const kd = kdString(m.kills, m.deaths);

            return (
              <div
                key={m.id || i}
                className="relative flex flex-wrap items-center gap-3.5 overflow-hidden px-4 py-3 transition-colors hover:bg-white/[0.02] sm:flex-nowrap"
              >
                <span
                  className={`absolute inset-y-1.5 left-0 w-[3px] rounded-r ${barTone}`}
                  aria-hidden="true"
                />
                {mArt?.banner && (
                  <img
                    src={mArt.banner}
                    alt=""
                    aria-hidden="true"
                    className="pointer-events-none absolute inset-y-0 right-0 h-full w-[34%] object-cover opacity-[0.1] [mask-image:linear-gradient(90deg,transparent,black_80%)]"
                    draggable={false}
                    loading="lazy"
                  />
                )}

                <div className="relative shrink-0 pl-1">
                  <AgentFace agent={m.agent || null} art={art} size={40} />
                </div>

                <div className="relative min-w-[140px] flex-1">
                  <div className="flex items-center gap-2">
                    <p className="truncate text-[13px] font-semibold text-ink">
                      {m.map || 'Unknown map'}
                    </p>
                    {m.score && (
                      <span
                        className={`font-mono text-[11px] font-semibold tabular-nums ${textTone}`}
                      >
                        {m.score}
                      </span>
                    )}
                  </div>
                  <p className="mt-0.5 truncate text-[11px] text-ink-muted">
                    {m.agent || 'Unknown agent'}
                    {m.queue ? ` · ${m.queue}` : ''}
                    {' · '}
                    {formatStamp(m.playedAt)}
                  </p>
                </div>

                <div className="relative min-w-[96px] text-right">
                  <p className="font-mono text-[13px] font-semibold tabular-nums text-ink">
                    {[m.kills, m.deaths, m.assists].map((v) => formatMetric(v)).join(' / ')}
                  </p>
                  <p className="text-[10px] tabular-nums text-ink-muted">
                    {kd ? `${kd} K/D` : 'K / D / A'}
                  </p>
                </div>

                <div className="relative min-w-[50px] text-right">
                  <p className="font-mono text-[13px] font-semibold tabular-nums text-ink">
                    {formatMetric(m.acs)}
                  </p>
                  <p className="text-[10px] text-ink-muted">ACS</p>
                </div>

                <div className="relative hidden min-w-[48px] text-right sm:block">
                  <p className="font-mono text-[13px] tabular-nums text-ink">
                    {formatMetric(m.headshotPercent, 1, '%')}
                  </p>
                  <p className="text-[10px] text-ink-muted">HS%</p>
                </div>

                <div className="relative min-w-[60px] text-right">
                  {typeof m.rrDelta === 'number' ? (
                    <span
                      className={`inline-block rounded-[6px] border px-2 py-0.5 font-mono text-[11px] font-semibold tabular-nums ${
                        m.rrDelta >= 0
                          ? 'border-win/30 bg-win/10 text-win'
                          : 'border-loss/30 bg-loss/10 text-loss'
                      }`}
                    >
                      {m.rrDelta >= 0 ? `+${m.rrDelta}` : m.rrDelta} RR
                    </span>
                  ) : (
                    <span
                      className={`inline-block rounded-[6px] border px-2 py-0.5 text-[10px] font-semibold ${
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
      )}
    </section>
  );
}

function Breakdown({
  data,
  type,
  art,
}: {
  data: Ranked[];
  type: 'agent' | 'map';
  art: AssetIndex | null;
}) {
  const sorted = [...data].sort((a, b) => (b.games || 0) - (a.games || 0));
  if (!sorted.length) {
    return (
      <EmptyWorkspace
        kicker="Performance breakdown"
        title={'No ' + type + ' records yet.'}
        detail="These performance breakdowns are computed by the Aventas website from verified match history."
      />
    );
  }

  return (
    <div className="overflow-hidden rounded-[12px] border border-white/[0.07] bg-panel">
      <div className="overflow-x-auto">
        <div className="min-w-[460px]">
          <div className="grid grid-cols-[1.3fr_70px_140px_75px_75px_75px] gap-3 border-b border-white/[0.07] px-5 py-3 text-[11.5px] font-semibold text-ink-muted">
            <span>{type === 'agent' ? 'Agent' : 'Map'}</span>
            <span className="text-right">Games</span>
            <span>Win Rate</span>
            <span className="text-right">ACS</span>
            <span className="text-right">K/D</span>
            <span className="text-right">HS%</span>
          </div>
          <div className="divide-y divide-white/[0.05]">
            {sorted.map((entry, i) => {
              const mArt = type === 'map' ? mapArt(art, entry.map) : null;
              const wr = typeof entry.winRate === 'number' ? entry.winRate : 0;
              const barColor = wr >= 50 ? 'bg-win' : 'bg-accent';
              return (
                <div
                  className="grid grid-cols-[1.3fr_70px_140px_75px_75px_75px] items-center gap-3 px-5 py-3 transition-colors hover:bg-white/[0.02]"
                  key={String(entry[type] || i)}
                >
                  <div className="flex min-w-0 items-center gap-3">
                    {type === 'agent' ? (
                      <AgentFace agent={entry.agent ?? null} art={art} size={36} />
                    ) : mArt?.banner || mArt?.splash ? (
                      <span className="inline-flex h-9 w-14 shrink-0 overflow-hidden rounded-[7px] border border-white/[0.08] bg-app">
                        <img
                          src={mArt.banner ?? mArt.splash ?? ''}
                          alt=""
                          className="h-full w-full object-cover"
                          draggable={false}
                          loading="lazy"
                        />
                      </span>
                    ) : (
                      <span className="workspace-avatar !size-9">
                        {String(entry[type] || '?')
                          .slice(0, 1)
                          .toUpperCase()}
                      </span>
                    )}
                    <div className="min-w-0">
                      <p className="truncate text-[13px] font-semibold text-ink">
                        {entry[type] || 'Unknown'}
                      </p>
                      <p className="text-[10px] text-ink-muted">Competitive split</p>
                    </div>
                  </div>
                  <span className="text-right font-mono text-[13px] tabular-nums text-ink">
                    {formatMetric(entry.games)}
                  </span>
                  <div className="min-w-0">
                    <div className="flex items-center justify-between text-[12px]">
                      <span
                        className={`font-mono font-semibold tabular-nums ${
                          wr >= 50 ? 'text-win' : 'text-ink'
                        }`}
                      >
                        {formatMetric(entry.winRate, 1, '%')}
                      </span>
                    </div>
                    <div className="mt-1.5 h-1.5 w-full overflow-hidden rounded-full bg-white/[0.07]">
                      <div
                        className={`h-full rounded-full ${barColor}`}
                        style={{ width: `${Math.max(0, Math.min(100, wr))}%` }}
                      />
                    </div>
                  </div>
                  <span className="text-right font-mono text-[13px] tabular-nums text-ink">
                    {formatMetric(entry.acs)}
                  </span>
                  <span className="text-right font-mono text-[13px] tabular-nums text-ink">
                    {formatMetric(entry.kd, 2)}
                  </span>
                  <span className="text-right font-mono text-[13px] tabular-nums text-ink-muted">
                    {formatMetric(entry.headshotPercent, 1, '%')}
                  </span>
                </div>
              );
            })}
          </div>
        </div>
      </div>
    </div>
  );
}

function TrackerContent({
  tab,
  data,
  verified,
  art,
  onTab,
}: {
  tab: Tab;
  data: Data;
  verified: boolean;
  art: AssetIndex | null;
  onTab: (next: Tab) => void;
}) {
  if (tab === 'matches') return <MatchList matches={asArray<Game>(data.matches)} art={art} />;
  if (tab === 'agents' || tab === 'maps')
    return (
      <Breakdown
        data={asArray<Ranked>(data[tab])}
        type={tab === 'agents' ? 'agent' : 'map'}
        art={art}
      />
    );
  if (tab === 'progress') {
    const compared = asRecord(data.comparison),
      current = asRecord(compared.current);
    const games = Number(current.games || 0);
    return (
      <div className="space-y-5">
        <MetricGrid
          values={[
            {
              label: 'RECENT GAMES',
              value: formatMetric(current.games),
              hint: 'Latest comparison window',
            },
            {
              label: 'WIN RATE',
              value: games ? formatMetric(current.winRate, 1, '%') : '—',
              hint: 'Current period',
            },
            {
              label: 'ACS CHANGE',
              value: formatMetric(compared.acsDeltaPct, 1, '%'),
              hint: 'Versus previous period',
            },
            {
              label: 'K/D CHANGE',
              value: formatMetric(compared.kdDelta, 2),
              hint: 'Versus previous period',
            },
          ]}
        />
        <EmptyWorkspace
          kicker="Progress"
          title="Your improvement, not a guess."
          detail="The website computes comparisons from your own finished matches. Until there are enough samples, comparisons may be unavailable."
        />
      </div>
    );
  }
  if (tab === 'insights') {
    const insights = asArray<Data>(data.insights);
    if (!insights.length)
      return (
        <EmptyWorkspace
          kicker="Coaching notes"
          title="Not enough match evidence."
          detail="Evidence-backed insights will appear after your website has sufficient authorized match and round history."
        />
      );
    return (
      <div className="grid gap-4 lg:grid-cols-2">
        {insights.map((item, i) => (
          <article
            className="rounded-[12px] border border-white/[0.07] bg-panel p-5"
            key={String(item.id || i)}
          >
            <p className="page-kicker">{String(item.category || 'Performance insight')}</p>
            <h3 className="mt-3 font-display text-[17px] font-semibold text-ink">
              {String(item.title || 'Analysis')}
            </h3>
            <p className="mt-2 text-[12px] leading-6 text-ink-muted">{String(item.body || '')}</p>
            {item.stat != null && (
              <div className="mt-4 border-t border-white/[0.07] pt-3 font-mono text-[12px] text-accent">
                {String(item.stat)}
              </div>
            )}
          </article>
        ))}
      </div>
    );
  }

  const stats = asRecord(data.statistics),
    rank = asRecord(asRecord(data.rank).current);
  const games = Number(stats.games || 0);
  const parsedRank = verified && games ? (readRank(data) ?? readRank(rank)) : null;

  return (
    <div className="space-y-5">
      <section className="relative overflow-hidden rounded-[12px] border border-white/[0.07] bg-panel p-5">
        {parsedRank && (
          <div
            className="pointer-events-none absolute -right-12 -top-12 size-44 rounded-full opacity-[0.12]"
            style={{ background: `radial-gradient(circle, ${parsedRank.color}, transparent 70%)` }}
            aria-hidden="true"
          />
        )}
        <div className="relative flex flex-wrap items-center justify-between gap-5">
          <div>
            <p className="a-eyebrow mb-2">COMPETITIVE RANK</p>
            {parsedRank ? (
              <RankBadge rank={parsedRank} art={art} size="lg" showRR />
            ) : (
              <div className="flex items-center gap-3">
                <RankBadge rank={null} art={art} size="md" />
                <div>
                  <p className="font-display text-[15px] font-semibold text-ink">
                    {verified ? 'Unranked / awaiting calibration' : 'Riot link pending'}
                  </p>
                  <p className="text-[11px] text-ink-muted">
                    {verified
                      ? 'Play competitive matches to record your division and RR.'
                      : 'Connect your Riot identity on the Aventas website.'}
                  </p>
                </div>
              </div>
            )}
          </div>
          <div className="flex flex-wrap items-center gap-6 text-[12px]">
            <div>
              <p className="a-eyebrow">SOURCE</p>
              <p className="mt-1 font-medium text-ink">
                {verified ? 'Website-linked Riot data' : 'Riot link pending'}
              </p>
            </div>
            {parsedRank && (
              <div>
                <p className="a-eyebrow">RANK RATING</p>
                <p className="mt-1 font-mono text-[17px] font-semibold tabular-nums text-ink">
                  {parsedRank.radiant ? `${parsedRank.rr} RR` : `${parsedRank.rr} / 100 RR`}
                </p>
              </div>
            )}
          </div>
        </div>
      </section>

      <MetricGrid
        values={[
          { label: 'MATCHES RECORDED', value: formatMetric(stats.games), hint: 'Website history' },
          {
            label: 'WIN RATE',
            value: games ? formatMetric(stats.winRate, 1, '%') : '—',
            hint: 'Recorded matches only',
            tone: 'positive',
          },
          {
            label: 'K/D RATIO',
            value: games ? formatMetric(stats.kd, 2) : '—',
            hint: 'Kills per death',
          },
          {
            label: 'AVERAGE ACS',
            value: games ? formatMetric(stats.acs) : '—',
            hint: 'Combat score',
          },
          {
            label: 'HEADSHOT RATE',
            value: games ? formatMetric(stats.headshotPercent, 1, '%') : '—',
            hint: 'Verified results',
          },
          {
            label: 'AVERAGE ADR',
            value: games ? formatMetric(stats.adr) : '—',
            hint: 'Damage per round',
          },
        ]}
      />

      <MapAdvisorCard
        matches={
          asArray<Game>(data.matches).length > 0
            ? asArray<Game>(data.matches)
            : asArray<Game>(data.recentMatches)
        }
        art={art}
        signedIn
      />

      <div className="space-y-3">
        <SectionHeading
          title="Latest performances"
          detail="Recent match records returned by the authenticated website."
          trailing={
            <button type="button" onClick={() => onTab('matches')} className="workspace-link">
              Open full archive ↗
            </button>
          }
        />
        <MatchList matches={asArray<Game>(data.recentMatches).slice(0, 10)} art={art} />
      </div>
    </div>
  );
}

export function LiveTrackerPage() {
  const { phase, account, offline, error: accountError, logout, refresh } = useAventasAccount();
  const art = useValorantAssets();
  const [tab, setTab] = useState<Tab>('dashboard');
  const [revision, setRevision] = useState(0);
  useOnMatchesUpdated(() => setRevision((v) => v + 1));
  const [view, setView] = useState<View>({ phase: 'loading', data: null, message: '' });
  const [profile, setProfile] = useState<Data | null>(null);
  const [lastSync, setLastSync] = useState<number | null>(null);

  useEffect(() => {
    if (phase !== 'signed-in') return;
    const timer = window.setInterval(() => setRevision((n) => n + 1), 60000);
    return () => window.clearInterval(timer);
  }, [phase]);

  const accountId = account?.id;
  useEffect(() => {
    if (phase !== 'signed-in' || !accountId) {
      setView({ phase: 'loading', data: null, message: '' });
      setProfile(null);
      setLastSync(null);
      return;
    }
    let cancelled = false;
    setView({ phase: 'loading', data: null, message: '' });
    void Promise.all([
      invoke<Data>('desktop_companion_data', { endpoint: tab }),
      invoke<Data>('desktop_companion_data', { endpoint: 'profile' }),
    ])
      .then(([value, person]) => {
        if (!cancelled) {
          setView({ phase: 'ready', data: value, message: '' });
          setProfile(person);
          setLastSync(Date.now());
        }
      })
      .catch((cause: unknown) => {
        if (cancelled) return;
        const message = String(cause);
        if (message.includes('Session expired') || message.includes('Sign in to your Aventas')) {
          void refresh();
          return;
        }
        setView({
          phase: 'error',
          data: null,
          message:
            'We could not retrieve this account view. Your records have not been replaced with sample data.',
        });
      });
    return () => {
      cancelled = true;
    };
  }, [phase, accountId, tab, revision, refresh]);

  const meta = asRecord(profile?.meta),
    player = asRecord(profile?.player);
  const verified = meta.hasRiotLink === true && meta.isDemo !== true;
  const profileRank = verified ? readRank(profile) : null;
  const tagline = typeof player.tagline === 'string' ? player.tagline.trim() : '';
  const refreshing = view.phase === 'loading';

  return (
    <div className="page-stage space-y-5">
      <PageHeader
        eyebrow="Aventas / Live Tracker"
        title="Live Tracker"
        description="Verified competitive history, agent & map splits, and rank rating synced with Aventas."
        action={
          phase === 'signed-in' ? (
            <div className="flex items-center gap-2">
              {offlineSince(view.data) !== null && (
                <Signal tone="warning">{offlineLabel(offlineSince(view.data)!)}</Signal>
              )}
              <button
                className="a-button !rounded-[10px] !py-1.5 !text-[12px] disabled:cursor-not-allowed disabled:opacity-60"
                type="button"
                disabled={refreshing}
                aria-busy={refreshing}
                onClick={() => setRevision((n) => n + 1)}
              >
                {refreshing ? 'Refreshing…' : 'Refresh'}
              </button>
              <button
                className="a-button !rounded-[10px] !py-1.5 !text-[12px]"
                type="button"
                onClick={() => void logout()}
              >
                Sign out
              </button>
            </div>
          ) : undefined
        }
      />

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
                {offline ? 'Aventas website unreachable: ' : 'Account notice: '}
              </span>
              {accountError ||
                'Could not reach aventasgaming.com. Check your connection and try again.'}
            </p>
          </div>
          <button
            type="button"
            className="a-button !rounded-[8px] !py-1 !text-[11px]"
            onClick={() => void refresh()}
          >
            Retry
          </button>
        </div>
      )}

      {phase === 'checking' && <LoadingWorkspace label="Verifying Aventas account session…" />}
      {phase === 'signed-out' && <AccountLogin />}
      {phase === 'signed-in' && (
        <>
          <section className="flex flex-wrap items-center justify-between gap-5 rounded-[12px] border border-white/[0.07] bg-panel p-5">
            <div className="flex items-center gap-4">
              <span className="workspace-avatar !size-14 !rounded-[11px] !text-[22px]">
                {String(player.riotId || account?.name || 'A')
                  .slice(0, 1)
                  .toUpperCase()}
              </span>
              <div>
                <div className="flex flex-wrap items-center gap-2">
                  <h2 className="font-display text-[20px] font-semibold tracking-[-.02em] text-ink">
                    {String(player.riotId || account?.name || 'Player')}
                    {meta.hasRiotLink === true && tagline && (
                      <span className="font-mono text-ink-muted">#{tagline}</span>
                    )}
                  </h2>
                  <Signal tone={verified ? 'live' : 'warning'}>
                    {verified ? 'Riot linked' : 'Riot link pending'}
                  </Signal>
                </div>
                <p className="mt-1 text-[12px] text-ink-muted">
                  {account?.email || 'Account connected'}
                  {lastSync && ' · Synced ' + new Date(lastSync).toLocaleTimeString()}
                </p>
              </div>
            </div>
            <div className="flex flex-wrap items-center gap-3">
              {profileRank && (
                <div className="rounded-[10px] border border-white/[0.07] bg-app/70 px-3 py-1.5">
                  <RankBadge rank={profileRank} art={art} size="sm" showRR />
                </div>
              )}
            </div>
          </section>

          <div className="flex flex-wrap items-center justify-between gap-3">
            <WorkspaceTabs items={TABS} value={tab} onChange={setTab} label="Tracker sections" />
            <span className="font-mono text-[11px] text-ink-muted">Auto-sync 60s</span>
          </div>

          {view.phase === 'loading' && (
            <LoadingWorkspace label="Fetching authenticated Aventas records…" />
          )}
          {view.phase === 'error' && (
            <ErrorWorkspace detail={view.message} onRetry={() => setRevision((n) => n + 1)} />
          )}
          {view.phase === 'ready' && view.data && (
            <TrackerContent
              tab={tab}
              data={view.data}
              verified={verified}
              art={art}
              onTab={setTab}
            />
          )}
        </>
      )}
    </div>
  );
}
