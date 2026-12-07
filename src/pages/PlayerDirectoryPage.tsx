import { useEffect, useRef, useState, type FormEvent } from 'react';
import { invoke } from '@tauri-apps/api/core';
import {
  PageHeader,
  Signal,
  MetricGrid,
  EmptyWorkspace,
  ErrorWorkspace,
  LoadingWorkspace,
  formatMetric,
  formatStamp,
} from '../components/WorkspaceUI';
import { useValorantAssets } from '../hooks/useValorantAssets';
import { AgentFace, RankBadge, RoleMark } from '../components/ValorantGrind';
import { agentArt, mapArt } from '../services/valorant-assets.mjs';

interface Rank {
  tier: string;
  division: number;
  rr: number;
}
interface PublicPlayer {
  handle: string;
  riotId: string;
  tagline: string;
  region: string;
  accountLevel: number;
  currentRank?: Rank;
  peakRank?: Rank;
  lastUpdated?: number;
  statistics?: {
    games: number;
    wins: number;
    losses: number;
    winRate: number;
    kd: number;
    acs: number;
    adr: number;
    headshotPercent: number;
  } | null;
  topAgents?: Array<{ agent: string; games: number; winRate: number }>;
  topMaps?: Array<{ map: string; games: number; winRate: number }>;
}
type Status = 'idle' | 'invalid' | 'loading' | 'ready' | 'error';

function isRank(value: unknown): value is Rank {
  if (!value || typeof value !== 'object') return false;
  const r = value as Record<string, unknown>;
  return (
    typeof r.tier === 'string' &&
    r.tier.length > 0 &&
    typeof r.division === 'number' &&
    Number.isFinite(r.division) &&
    typeof r.rr === 'number' &&
    Number.isFinite(r.rr)
  );
}

function isPlayer(value: unknown): value is PublicPlayer {
  if (!value || typeof value !== 'object') return false;
  const p = value as Record<string, unknown>;
  if (typeof p.handle !== 'string' || !/^[0-9a-f]{18}$/.test(p.handle)) return false;
  if (typeof p.riotId !== 'string' || p.riotId.trim().length === 0) return false;
  if (typeof p.tagline !== 'string' || p.tagline.trim().length === 0) return false;
  if (typeof p.region !== 'string') return false;
  if (typeof p.accountLevel !== 'number' || !Number.isFinite(p.accountLevel)) return false;
  if (p.currentRank !== undefined && !isRank(p.currentRank)) return false;
  if (p.peakRank !== undefined && !isRank(p.peakRank)) return false;
  if (
    p.lastUpdated !== undefined &&
    (typeof p.lastUpdated !== 'number' || !Number.isFinite(p.lastUpdated))
  )
    return false;
  if (p.topAgents !== undefined && !Array.isArray(p.topAgents)) return false;
  if (p.topMaps !== undefined && !Array.isArray(p.topMaps)) return false;
  return true;
}

export function PlayerDirectoryPage() {
  const art = useValorantAssets();
  const [query, setQuery] = useState('');
  const [status, setStatus] = useState<Status>('idle');
  const [searchError, setSearchError] = useState('');
  const [players, setPlayers] = useState<PublicPlayer[]>([]);
  const [active, setActive] = useState<PublicPlayer | null>(null);
  const [profileStatus, setProfileStatus] = useState<Status>('idle');
  const [profileError, setProfileError] = useState('');
  const searchEpoch = useRef(0);
  const profileEpoch = useRef(0);
  const lastSelected = useRef<PublicPlayer | null>(null);

  useEffect(
    () => () => {
      ++searchEpoch.current;
      ++profileEpoch.current;
    },
    [],
  );

  async function runSearch(term: string) {
    if (term.length < 2 || term.length > 40) {
      setStatus('invalid');
      return;
    }
    const epoch = ++searchEpoch.current;
    ++profileEpoch.current;
    setActive(null);
    setProfileStatus('idle');
    setSearchError('');
    setStatus('loading');
    try {
      const response = await invoke<{ players: unknown[] }>('search_public_players', {
        query: term,
      });
      if (!Array.isArray(response.players)) throw Error('Invalid public directory');
      if (epoch !== searchEpoch.current) return;
      setPlayers(response.players.filter(isPlayer));
      setStatus('ready');
    } catch (cause: unknown) {
      if (epoch === searchEpoch.current) {
        const raw =
          cause instanceof Error
            ? cause.message.trim()
            : typeof cause === 'string'
              ? cause.trim()
              : '';
        setSearchError(
          raw ||
            'This search could not be completed. Check your connection to aventasgaming.com and try again.',
        );
        setPlayers([]);
        setStatus('error');
      }
    }
  }

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    await runSearch(query.trim());
  }

  async function select(player: PublicPlayer) {
    lastSelected.current = player;
    const epoch = ++profileEpoch.current;
    setProfileStatus('loading');
    setProfileError('');
    setActive(null);
    try {
      const response = await invoke<{ player: unknown }>('fetch_public_player', {
        handle: player.handle,
      });
      if (!isPlayer(response.player)) throw Error('Unverified public profile');
      if (epoch !== profileEpoch.current) return;
      setActive(response.player);
      setProfileStatus('ready');
    } catch (cause: unknown) {
      if (epoch === profileEpoch.current) {
        const raw =
          cause instanceof Error
            ? cause.message.trim()
            : typeof cause === 'string'
              ? cause.trim()
              : '';
        const isNotFound = /not found|404/i.test(raw);
        setProfileError(
          isNotFound
            ? 'This profile is no longer public or could not be found. Public consent may have been turned off on the website.'
            : raw
              ? `${raw} Check your connection to aventasgaming.com and try again.`
              : 'Could not reach the Aventas website to load this profile. Check your connection and try again.',
        );
        setProfileStatus('error');
      }
    }
  }

  return (
    <div className="page-stage space-y-5">
      <PageHeader
        eyebrow="Aventas / Community"
        title="Player Directory"
        description="Search public competitive profiles from the Aventas network. Only opted-in accounts appear."
      />

      {/* Compact Obsidian Search Bar */}
      <section className="rounded-[12px] border border-white/[0.07] bg-panel p-5">
        <div className="flex flex-col gap-4 lg:flex-row lg:items-center lg:justify-between">
          <div className="max-w-[480px]">
            <div className="flex items-center gap-2.5">
              <Signal tone="accent">Privacy by default</Signal>
              <span className="text-[11px] text-ink-muted">Opted-in Riot profiles only</span>
            </div>
            <p className="mt-2 text-[12px] leading-5 text-ink-muted">
              Search by Riot name. Private match lists, emails, and hidden accounts are excluded.
            </p>
          </div>
          <form
            onSubmit={(event) => void submit(event)}
            noValidate
            className="flex w-full max-w-[480px] flex-wrap gap-2"
          >
            <label className="sr-only" htmlFor="directory-search">
              Search public Riot name
            </label>
            <input
              id="directory-search"
              className="a-input min-w-[180px] flex-1 !rounded-[10px]"
              type="search"
              placeholder="Search Riot ID (e.g. PlayerName)"
              autoComplete="off"
              minLength={2}
              maxLength={40}
              value={query}
              onChange={(event) => setQuery(event.target.value)}
            />
            <button
              type="submit"
              disabled={status === 'loading'}
              className="a-button a-button-primary !rounded-[10px] !px-5"
            >
              {status === 'loading' ? 'Searching…' : 'Find players'}
            </button>
          </form>
        </div>
      </section>

      {/* Results & Player Report Split */}
      <div className="grid gap-5 xl:grid-cols-[minmax(300px,.82fr)_minmax(0,1.18fr)]">
        {/* Left: Public Profiles List */}
        <section className="self-start overflow-hidden rounded-[12px] border border-white/[0.07] bg-panel">
          <div className="flex items-center justify-between gap-3 border-b border-white/[0.07] px-5 py-3.5">
            <div>
              <h2 className="font-display text-[15px] font-semibold text-ink">Public Profiles</h2>
              <p className="mt-0.5 text-[11px] text-ink-muted">Opted-in results</p>
            </div>
            {status === 'ready' && (
              <span className="rounded-[7px] border border-white/[0.08] bg-app px-2.5 py-0.5 font-mono text-[11px] tabular-nums text-ink-muted">
                {players.length} found
              </span>
            )}
          </div>

          {status === 'idle' && (
            <div className="p-5">
              <EmptyWorkspace
                title="Ready to search."
                detail="Enter at least two characters of a player’s Riot name to search the opted-in directory."
              />
            </div>
          )}

          {status === 'invalid' && (
            <p role="status" className="px-5 py-8 text-[12px] text-warn">
              Enter 2–40 characters to search.
            </p>
          )}

          {status === 'loading' && (
            <div className="p-4">
              <LoadingWorkspace label="Searching the website directory…" />
            </div>
          )}

          {status === 'error' && (
            <div className="p-4">
              <ErrorWorkspace
                detail={
                  searchError ||
                  'This search could not be completed. Try a shorter Riot name or check your connection.'
                }
                onRetry={() => void runSearch(query.trim())}
              />
            </div>
          )}

          {status === 'ready' && players.length === 0 && (
            <p className="px-5 py-8 text-[12px] leading-5 text-ink-muted">
              No opted-in players matched. Hidden accounts will never appear in public search.
            </p>
          )}

          {status === 'ready' && players.length > 0 && (
            <div className="divide-y divide-white/[0.05]">
              {players.map((p) => {
                const isSelected = active?.handle === p.handle;
                return (
                  <button
                    key={p.handle}
                    type="button"
                    onClick={() => void select(p)}
                    aria-pressed={isSelected}
                    className={
                      'group flex w-full items-center gap-3 px-4 py-3 text-left transition-colors ' +
                      (isSelected ? 'bg-accent/[0.09]' : 'hover:bg-white/[0.025]')
                    }
                  >
                    <AgentFace agent={p.topAgents?.[0]?.agent ?? null} art={art} size={38} />
                    <span className="min-w-0 flex-1">
                      <span className="block truncate font-display text-[13px] font-semibold text-ink">
                        {p.riotId}
                        <span className="font-mono text-ink-muted">#{p.tagline}</span>
                      </span>
                      <span className="mt-0.5 block truncate font-mono text-[11px] tabular-nums text-ink-muted">
                        {p.region || '—'}
                        {p.statistics && p.statistics.games > 0
                          ? ` · ADR ${formatMetric(p.statistics.adr)} · HS ${formatMetric(p.statistics.headshotPercent, 1, '%')}`
                          : ''}
                      </span>
                    </span>
                    <RankBadge
                      rank={p.currentRank ?? null}
                      art={art}
                      size="sm"
                      className="hidden sm:inline-flex"
                    />
                    <span
                      className={
                        'text-[15px] transition-colors ' +
                        (isSelected ? 'text-accent' : 'text-ink-muted group-hover:text-ink')
                      }
                      aria-hidden="true"
                    >
                      ›
                    </span>
                  </button>
                );
              })}
            </div>
          )}
        </section>

        {/* Right: Selected Player Report */}
        <section className="min-w-0 space-y-4">
          {profileStatus === 'idle' && (
            <EmptyWorkspace
              kicker="Player report"
              title="Select a public profile."
              detail="A player’s opted-in aggregate report appears here. Private match data and personal details are never exposed."
            />
          )}

          {profileStatus === 'loading' && (
            <LoadingWorkspace label="Fetching this player’s opted-in report…" />
          )}

          {profileStatus === 'error' && (
            <ErrorWorkspace
              detail={profileError || 'This profile could not be loaded.'}
              onRetry={() => {
                if (lastSelected.current) void select(lastSelected.current);
              }}
            />
          )}

          {profileStatus === 'ready' && active && (
            <>
              <div className="space-y-4 rounded-[12px] border border-white/[0.07] bg-panel p-5">
                <div className="flex flex-wrap items-center justify-between gap-4">
                  <div className="flex items-center gap-3.5">
                    <div className="rounded-[10px] border border-white/[0.1] bg-app p-0.5">
                      <AgentFace agent={active.topAgents?.[0]?.agent ?? null} art={art} size={52} />
                    </div>
                    <div>
                      <p className="page-kicker uppercase">Verified public profile</p>
                      <h2 className="mt-0.5 font-display text-[20px] font-semibold tracking-[-.02em] text-ink">
                        {active.riotId}
                        <span className="font-mono text-ink-muted">#{active.tagline}</span>
                      </h2>
                      <p className="mt-0.5 font-mono text-[11px] tabular-nums text-ink-muted">
                        {active.region || 'Region unknown'} · Level{' '}
                        {formatMetric(active.accountLevel)}
                      </p>
                    </div>
                  </div>
                  <Signal tone="live">Visibility enabled</Signal>
                </div>

                <div className="grid gap-3 border-t border-white/[0.07] pt-4 sm:grid-cols-2">
                  <div className="rounded-[10px] border border-white/[0.07] bg-app/60 px-4 py-3">
                    <p className="a-eyebrow mb-2">CURRENT RANK</p>
                    <RankBadge rank={active.currentRank ?? null} art={art} size="md" showRR />
                  </div>
                  <div className="rounded-[10px] border border-white/[0.07] bg-app/60 px-4 py-3">
                    <p className="a-eyebrow mb-2">PEAK RANK</p>
                    <RankBadge rank={active.peakRank ?? null} art={art} size="md" />
                  </div>
                </div>
              </div>

              {active.statistics && active.statistics.games > 0 ? (
                <MetricGrid
                  values={[
                    {
                      label: 'MATCHES',
                      value: formatMetric(active.statistics.games),
                      hint: 'Public aggregate',
                    },
                    {
                      label: 'WIN RATE',
                      value: formatMetric(active.statistics.winRate, 1, '%'),
                      hint: 'Competitive',
                      tone: 'positive',
                    },
                    {
                      label: 'K/D RATIO',
                      value: formatMetric(active.statistics.kd, 2),
                      hint: 'Competitive',
                    },
                    {
                      label: 'AVERAGE ACS',
                      value: formatMetric(active.statistics.acs),
                      hint: 'Recorded data',
                    },
                    {
                      label: 'AVERAGE ADR',
                      value: formatMetric(active.statistics.adr, 1),
                      hint: 'Damage / round',
                    },
                    {
                      label: 'HEADSHOT %',
                      value: formatMetric(active.statistics.headshotPercent, 1, '%'),
                      hint: 'Accuracy',
                      tone: 'accent',
                    },
                  ]}
                />
              ) : (
                <EmptyWorkspace
                  kicker="Player performance"
                  title="No public match aggregates yet."
                  detail="This player chose to be listed, but no public competitive history has been synchronized."
                />
              )}

              {!!active.topAgents?.length && (
                <div className="overflow-hidden rounded-[12px] border border-white/[0.07] bg-panel">
                  <div className="flex items-center justify-between border-b border-white/[0.07] px-5 py-3.5">
                    <h3 className="font-display text-[14px] font-semibold text-ink">
                      Most-Played Agents
                    </h3>
                    <span className="text-[11px] text-ink-muted">Competitive aggregate</span>
                  </div>
                  <div className="divide-y divide-white/[0.05]">
                    {active.topAgents.map((agent, i) => {
                      const role = agentArt(art, agent.agent)?.role ?? null;
                      const wr = typeof agent.winRate === 'number' ? agent.winRate : 0;
                      return (
                        <div key={agent.agent || i} className="flex items-center gap-3 px-5 py-3">
                          <span className="w-5 font-mono text-[11px] tabular-nums text-ink-muted">
                            {String(i + 1).padStart(2, '0')}
                          </span>
                          <AgentFace agent={agent.agent} art={art} size={34} />
                          <div className="min-w-0 flex-1">
                            <span className="block truncate text-[13px] font-semibold text-ink">
                              {agent.agent}
                            </span>
                            {role && (
                              <span className="mt-0.5 inline-flex items-center gap-1 text-[10px] text-ink-muted">
                                <RoleMark role={role} art={art} size={11} />
                                {role}
                              </span>
                            )}
                          </div>
                          <span className="font-mono text-[11px] tabular-nums text-ink-muted">
                            {formatMetric(agent.games)}G
                          </span>
                          <div className="w-24">
                            <div className="flex justify-end font-mono text-[12px] font-semibold tabular-nums">
                              <span className={wr >= 50 ? 'text-win' : 'text-ink'}>
                                {formatMetric(agent.winRate, 1, '%')}
                              </span>
                            </div>
                            <div className="mt-1 h-1 w-full overflow-hidden rounded-full bg-white/[0.07]">
                              <div
                                className={`h-full rounded-full ${wr >= 50 ? 'bg-win' : 'bg-accent'}`}
                                style={{ width: `${Math.max(0, Math.min(100, wr))}%` }}
                              />
                            </div>
                          </div>
                        </div>
                      );
                    })}
                  </div>
                </div>
              )}

              {!!active.topMaps?.length && (
                <div className="overflow-hidden rounded-[12px] border border-white/[0.07] bg-panel">
                  <div className="flex items-center justify-between border-b border-white/[0.07] px-5 py-3.5">
                    <h3 className="font-display text-[14px] font-semibold text-ink">
                      Most-Played Maps
                    </h3>
                    <span className="text-[11px] text-ink-muted">Competitive map pool</span>
                  </div>
                  <div className="divide-y divide-white/[0.05]">
                    {active.topMaps.map((entry, i) => {
                      const mArt = mapArt(art, entry.map);
                      const thumb = mArt?.banner ?? mArt?.splash ?? null;
                      const wr = typeof entry.winRate === 'number' ? entry.winRate : 0;
                      return (
                        <div key={entry.map || i} className="flex items-center gap-3 px-5 py-3">
                          <span className="w-5 font-mono text-[11px] tabular-nums text-ink-muted">
                            {String(i + 1).padStart(2, '0')}
                          </span>
                          {thumb ? (
                            <span className="inline-flex h-8 w-14 shrink-0 overflow-hidden rounded-[7px] border border-white/[0.08] bg-app">
                              <img
                                src={thumb}
                                alt=""
                                className="h-full w-full object-cover"
                                draggable={false}
                                loading="lazy"
                              />
                            </span>
                          ) : (
                            <span className="workspace-avatar !h-8 !w-14 !rounded-[7px] !text-[11px]">
                              {entry.map.slice(0, 2).toUpperCase()}
                            </span>
                          )}
                          <span className="min-w-0 flex-1 truncate text-[13px] font-semibold text-ink">
                            {entry.map}
                          </span>
                          <span className="font-mono text-[11px] tabular-nums text-ink-muted">
                            {formatMetric(entry.games)}G
                          </span>
                          <div className="w-24">
                            <div className="flex justify-end font-mono text-[12px] font-semibold tabular-nums">
                              <span className={wr >= 50 ? 'text-win' : 'text-ink'}>
                                {formatMetric(entry.winRate, 1, '%')}
                              </span>
                            </div>
                            <div className="mt-1 h-1 w-full overflow-hidden rounded-full bg-white/[0.07]">
                              <div
                                className={`h-full rounded-full ${wr >= 50 ? 'bg-win' : 'bg-accent'}`}
                                style={{ width: `${Math.max(0, Math.min(100, wr))}%` }}
                              />
                            </div>
                          </div>
                        </div>
                      );
                    })}
                  </div>
                </div>
              )}

              <p className="text-[11px] text-ink-muted">
                Aggregate last updated {formatStamp(active.lastUpdated)}. Visibility is controlled
                by the account owner on aventasgaming.com.
              </p>
            </>
          )}
        </section>
      </div>
    </div>
  );
}
