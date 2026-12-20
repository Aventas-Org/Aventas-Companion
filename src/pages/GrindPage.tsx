import { useOnMatchesUpdated } from '../platform/LiveGame';
import { useEffect, useMemo, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useAventasAccount } from '../platform/AccountContext';
import { buildGrind } from '../services/grind.mjs';
import type { Badge } from '../services/grind.d.mts';
import { AgentMasteryGrid, MapPoolTable } from '../components/ValorantGrind';
import { useValorantAssets } from '../hooks/useValorantAssets';
import { MatchReviewPanel } from '../components/MatchReviewPanel';
import { SessionCoach } from '../components/SessionCoach';
import {
  RoleList,
  FormStrip,
  MapList,
  MatchHistory,
  MissionList,
  PlayerBanner,
  Rail,
  TopAgents,
} from '../components/GrindTracker';
import { listModes, filterByMode, readPeak, checkIn } from '../services/daily.mjs';
import { offlineLabel, offlineSince } from '../platform/offline';
import {
  EmptyWorkspace,
  ErrorWorkspace,
  LoadingWorkspace,
  PageHeader,
  Signal,
} from '../components/WorkspaceUI';
import type { NavId } from '../components/nav';

type Source =
  | { phase: 'loading' }
  | { phase: 'error'; message: string }
  | {
      phase: 'ready';
      rows: unknown[];
      rank: unknown;
      sample: boolean;
      pro: ProState;
      offline?: number | null;
    };

type ProState = {
  active: boolean;
  prefs: { accent: string | null; title: string | null; showcaseBadge: string | null };
};
const FREE: ProState = { active: false, prefs: { accent: null, title: null, showcaseBadge: null } };
const ACCENTS: Record<string, string> = {
  coral: '#f16f63',
  crimson: '#e0465c',
  amber: '#e6b84a',
  jade: '#3fc48a',
  teal: '#4fb7c4',
  azure: '#5b8def',
  violet: '#9b8cf0',
  ivory: '#f1f2f0',
};
const SEEN_KEY = 'aventas.grind.seen';
const HOUR = 3_600_000;

/** Clearly-labelled sample record so guests can see how the Grind works. Seeded, not random. */
function sampleRows(now: number): unknown[] {
  const maps = ['Ascent', 'Bind', 'Haven', 'Lotus', 'Sunset', 'Split', 'Icebox'];
  const agents = ['Jett', 'Omen', 'Sova', 'Killjoy', 'Jett', 'Raze', 'Jett', 'Clove'];
  const offsets = [
    0.6, 1.4, 2.3, 25, 26.1, 49, 50.2, 51.1, 74, 75, 98, 99.3, 123, 147, 148, 172, 196, 197, 221,
    245,
  ];
  return offsets.map((h, i) => {
    const s = (i * 37) % 11;
    const win = (i * 7) % 5 !== 1 && (i * 3) % 7 !== 4;
    return {
      id: 'sample-' + i,
      playedAt: now - h * HOUR,
      result: win ? 'victory' : 'defeat',
      kills: 12 + s + (win ? 4 : 0),
      deaths: 11 + ((i * 5) % 7),
      assists: 3 + (i % 6),
      acs: 170 + s * 14 + (win ? 25 : 0),
      adr: 115 + s * 8,
      headshotPercent: 17 + ((i * 13) % 17),
      map: maps[i % maps.length],
      agent: agents[(i * 3) % agents.length],
      mode: i % 4 === 3 ? 'unrated' : 'competitive',
      rrChange: win ? 17 + (s % 8) : -(13 + (s % 7)),
    };
  });
}

function useCountdown(target: number) {
  const [now, setNow] = useState(Date.now());
  useEffect(() => {
    const t = window.setInterval(() => setNow(Date.now()), 30_000);
    return () => window.clearInterval(t);
  }, []);
  const left = Math.max(0, target - now);
  const d = Math.floor(left / (24 * HOUR)),
    h = Math.floor((left % (24 * HOUR)) / HOUR);
  return d ? `${d}d ${h}h` : `${h}h ${Math.floor((left % HOUR) / 60_000)}m`;
}

function ResetCountdown({ target }: { target: number }) {
  const countdown = useCountdown(target);
  return <>resets in {countdown}</>;
}

const tierColor = [
  'rgb(var(--color-line))',
  '#C8875A',
  '#B9C3CE',
  '#E7C35A',
  'rgb(var(--color-accent))',
];
function BadgeTile({ b }: { b: Badge }) {
  const r = 20,
    c = 2 * Math.PI * r;
  return (
    <div className={'grind-badge ' + (b.tier ? '' : 'is-locked')}>
      <svg
        viewBox="0 0 48 48"
        width="48"
        height="48"
        className="-rotate-90 shrink-0"
        aria-hidden="true"
      >
        <circle cx="24" cy="24" r={r} fill="none" stroke="rgb(var(--color-line))" strokeWidth="4" />
        <circle
          cx="24"
          cy="24"
          r={r}
          fill="none"
          stroke={tierColor[Math.min(b.tier + 1, 4)]}
          strokeWidth="4"
          strokeLinecap="round"
          strokeDasharray={`${c * b.progress} ${c}`}
        />
        <circle cx="24" cy="24" r="12" fill={tierColor[b.tier]} fillOpacity={b.tier ? 0.9 : 0.4} />
      </svg>
      <div className="min-w-0">
        <p className="truncate text-[13px] font-semibold text-ink">{b.name}</p>
        <p className="truncate text-[11px] text-ink-muted">
          {b.tierName} · {b.detail} {b.value}
        </p>
        <p className="mt-0.5 font-mono text-[10px] text-ink-muted">
          {b.next === null ? 'Maxed' : `Next at ${b.next}`}
        </p>
      </div>
    </div>
  );
}

export function GrindPage({ onNavigate }: { onNavigate?: (id: NavId) => void }) {
  const { phase, account } = useAventasAccount();
  const [source, setSource] = useState<Source>({ phase: 'loading' });
  const [revision, setRevision] = useState(0);
  useOnMatchesUpdated(() => setRevision((v) => v + 1));
  const [levelUp, setLevelUp] = useState<number | null>(null);
  const now = useRef(Date.now()).current;
  const art = useValorantAssets();
  const [reviewing, setReviewing] = useState<string | null>(null);

  useEffect(() => {
    if (phase === 'checking') return;
    if (phase !== 'signed-in' || !account) {
      setSource({
        phase: 'ready',
        rows: sampleRows(now),
        rank: { tier: 'Platinum', division: 2, rr: 64 },
        sample: true,
        pro: FREE,
      });
      return;
    }
    let cancelled = false;
    setSource({ phase: 'loading' });
    Promise.all([
      invoke<Record<string, unknown>>('desktop_companion_data', { endpoint: 'matches' }),
      invoke<Record<string, unknown>>('desktop_companion_data', { endpoint: 'profile' }).catch(
        () => null,
      ),
      invoke<ProState>('desktop_companion_data', { endpoint: 'pro' }).catch(() => FREE),
    ])
      .then(([data, profile, pro]) => {
        if (!cancelled)
          setSource({
            phase: 'ready',
            rows: Array.isArray(data.matches) ? data.matches : [],
            rank: profile,
            sample: false,
            pro: pro?.prefs ? pro : FREE,
            offline: offlineSince(data),
          });
      })
      .catch(() => {
        if (!cancelled)
          setSource({
            phase: 'error',
            message:
              'We could not load your Grind record right now. Check your connection and try again.',
          });
      });
    return () => {
      cancelled = true;
    };
  }, [phase, account, revision, now]);

  const [mode, setMode] = useState<string>(() => {
    try {
      return localStorage.getItem('aventas.grind.mode') ?? 'all';
    } catch {
      return 'all';
    }
  });
  const modes = useMemo(() => (source.phase === 'ready' ? listModes(source.rows) : []), [source]);
  const activeMode = mode === 'all' || modes.some((m) => m.id === mode) ? mode : 'all';
  const rows = useMemo(
    () => (source.phase === 'ready' ? filterByMode(source.rows, activeMode) : []),
    [source, activeMode],
  );
  const peak = source.phase === 'ready' ? readPeak(source.rank) : null;
  const [visit] = useState(() => {
    let stored: unknown = [];
    try {
      stored = JSON.parse(localStorage.getItem('aventas.checkins') ?? '[]');
    } catch {
      /* corrupt: start over */
    }
    const c = checkIn(stored, Date.now(), -new Date().getTimezoneOffset());
    try {
      localStorage.setItem('aventas.checkins', JSON.stringify(c.days));
    } catch {
      /* storage full or blocked */
    }
    return c;
  });
  const pickMode = (id: string) => {
    setMode(id);
    try {
      localStorage.setItem('aventas.grind.mode', id);
    } catch {
      /* ignore */
    }
  };
  const grind = useMemo(
    () => (source.phase === 'ready' ? buildGrind(rows, now, source.rank) : null),
    [source, rows, now],
  );

  // Level-up moment: compare with the level seen on the last visit (real data only).
  useEffect(() => {
    if (!grind || source.phase !== 'ready' || source.sample || !grind.matches) return;
    try {
      const seen = Number(localStorage.getItem(SEEN_KEY) ?? 0);
      let notifyLevelUp = true;
      try {
        const rawPrefs = localStorage.getItem('aventas.prefs');
        if (rawPrefs) {
          const parsed = JSON.parse(rawPrefs) as { notifyLevelUp?: unknown };
          if (typeof parsed.notifyLevelUp === 'boolean') {
            notifyLevelUp = parsed.notifyLevelUp;
          }
        }
      } catch {
        notifyLevelUp = true;
      }
      if (seen && grind.level.level > seen && notifyLevelUp) setLevelUp(grind.level.level);
      localStorage.setItem(SEEN_KEY, String(grind.level.level));
    } catch {
      /* storage full or blocked */
    }
  }, [grind, source]);

  const header = (
    <PageHeader
      eyebrow="Progression"
      title="The Grind"
      action={
        source.phase === 'ready' && source.sample ? (
          <Signal tone="warning">Sample record · sign in for yours</Signal>
        ) : source.phase === 'ready' && source.offline ? (
          <Signal tone="warning">{offlineLabel(source.offline)}</Signal>
        ) : (
          <Signal tone="live">Synced with website</Signal>
        )
      }
    />
  );

  if (source.phase === 'loading' || !grind)
    return (
      <div className="page-stage space-y-6">
        {header}
        {source.phase === 'error' ? (
          <ErrorWorkspace detail={source.message} onRetry={() => setRevision((v) => v + 1)} />
        ) : (
          <LoadingWorkspace label="Loading your match record…" />
        )}
      </div>
    );

  if (!grind.matches)
    return (
      <div className="page-stage space-y-6">
        {header}
        <EmptyWorkspace
          kicker="Level 1"
          title="Your first match starts the climb."
          detail="Once a verified match lands on your website account, it is scored here, earns XP and starts your streak. Nothing is invented while you wait."
          action={
            <button type="button" className="a-button" onClick={() => onNavigate?.('live')}>
              Open Live Tracker
            </button>
          }
        />
      </div>
    );

  const proOn = source.phase === 'ready' && source.pro.active;
  return (
    <div className="page-stage space-y-6">
      {header}

      {levelUp && (
        <div className="grind-levelup" role="status">
          <span className="tr-num text-[18px] text-accent">Level {levelUp}</span>
          <span className="text-[13px] text-ink">You levelled up since your last visit.</span>
          <button
            type="button"
            className="ml-auto text-[12px] text-ink-muted hover:text-ink"
            onClick={() => setLevelUp(null)}
          >
            Dismiss
          </button>
        </div>
      )}

      <PlayerBanner
        name={
          source.phase === 'ready' && source.sample ? 'Sample player' : (account?.name ?? 'You')
        }
        tag={null}
        rank={grind.rank}
        peak={peak}
        level={grind.level}
        accent={
          proOn && source.phase === 'ready' && source.pro.prefs.accent
            ? ACCENTS[source.pro.prefs.accent]
            : undefined
        }
        history={grind.history}
        topAgent={grind.agents[0]?.agent ?? null}
        art={art}
        badge={
          proOn ? (
            <span className="rounded bg-accent px-1.5 py-px align-middle text-[9px] font-bold text-accent-ink">
              {source.phase === 'ready' && source.pro.prefs.title
                ? source.pro.prefs.title.toUpperCase()
                : 'PRO'}
            </span>
          ) : null
        }
      />

      <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3 rounded-[10px] border border-white/[0.07] bg-panel/80 px-4 py-2.5">
        <div className="flex flex-wrap items-center gap-4">
          {modes.length > 1 && (
            <div className="flex" role="radiogroup" aria-label="Match type">
              {[{ id: 'all', label: 'All modes', games: 0 }, ...modes].map((m) => (
                <button
                  key={m.id}
                  type="button"
                  role="radio"
                  aria-checked={activeMode === m.id}
                  onClick={() => pickMode(m.id)}
                  className={
                    'border-b-2 px-3 py-1.5 font-display text-[13.5px] font-semibold uppercase tracking-[0.08em] transition-colors ' +
                    (activeMode === m.id
                      ? 'border-accent text-ink'
                      : 'border-transparent text-ink-muted hover:text-ink')
                  }
                >
                  {m.label}
                </button>
              ))}
            </div>
          )}
          <FormStrip list={grind.history} />
        </div>
        <div className="flex items-center gap-3 text-[12px] text-ink-muted" role="status">
          <span>
            <span className="font-display text-[15px] font-semibold uppercase tracking-[0.06em] tabular-nums text-ink">
              {visit.streak}-day streak
            </span>
            {visit.best > visit.streak ? ` · best ${visit.best}` : ''}
          </span>
        </div>
      </div>

      <div className="grid items-start gap-6 xl:grid-cols-[minmax(0,1fr)_340px]">
        <div className="min-w-0 space-y-5">
          {source.phase === 'ready' && <SessionCoach rows={rows} />}
          <section aria-label="Match history">
            <div className="mb-3 flex items-baseline justify-between">
              <h2 className="font-display text-[20px] font-bold uppercase tracking-[0.06em] text-ink">
                Match history
              </h2>
              <span className="font-mono text-[11px] tabular-nums text-ink-muted">
                {grind.history.length} recorded games
              </span>
            </div>
            <MatchHistory list={grind.history} art={art} onOpen={setReviewing} />
          </section>
        </div>
        <aside className="space-y-4">
          <Rail title="Top agents" action={`${grind.agents.length} played`}>
            <TopAgents agents={grind.agents} art={art} />
          </Rail>
          <Rail title="Map pool">
            <MapList maps={grind.maps} art={art} />
          </Rail>
          <Rail title="Missions" action={<ResetCountdown target={grind.weekEndsAt} />}>
            <MissionList missions={grind.missions} />
          </Rail>
          <Rail title="Roles">
            <RoleList roles={grind.roles} art={art} />
          </Rail>
        </aside>
      </div>

      <section
        className="space-y-5 rounded-[10px] border border-white/[0.07] bg-panel/85 p-5"
        aria-label="Map pool breakdown"
      >
        <div className="flex flex-wrap items-baseline justify-between gap-2">
          <div>
            <h2 className="font-display text-[20px] font-bold uppercase tracking-[0.06em] text-ink">
              Map pool & best agents
            </h2>
            <p className="mt-0.5 text-[11px] text-ink-muted">
              Win rate, score, and top-performing agent per map
            </p>
          </div>
          <span className="font-mono text-[11px] tabular-nums text-ink-muted">
            {grind.maps.length} maps played
          </span>
        </div>
        <MapPoolTable maps={grind.maps} art={art} />
      </section>

      <details className="group rounded-[10px] border border-white/[0.07] bg-panel/85 p-5" open>
        <summary className="flex cursor-pointer list-none items-baseline justify-between font-display text-[20px] font-bold uppercase tracking-[0.06em] text-ink">
          Badges and agent mastery
          <span className="text-[12px] font-normal text-ink-muted">
            {grind.badges.filter((b) => b.tier).length} of {grind.badges.length} badges ·{' '}
            <span className="group-open:hidden">show</span>
            <span className="hidden group-open:inline">hide</span>
          </span>
        </summary>
        <div className="mt-5 grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
          {grind.badges.map((b) => (
            <BadgeTile key={b.id} b={b} />
          ))}
        </div>
        <div className="mt-6">
          <AgentMasteryGrid agents={grind.agents} art={art} />
        </div>
      </details>

      {reviewing && source.phase === 'ready' && (
        <MatchReviewPanel
          rows={rows}
          matchId={reviewing}
          pro={source.pro.active}
          art={art}
          onClose={() => setReviewing(null)}
        />
      )}
      <p className="text-[10px] leading-5 text-ink-muted">
        Agent and rank artwork © Riot Games, loaded from valorant-api.com. Aventas is not affiliated
        with or endorsed by Riot Games.
      </p>
    </div>
  );
}
