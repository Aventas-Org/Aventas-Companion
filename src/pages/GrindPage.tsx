import { useEffect, useMemo, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useAventasAccount } from '../platform/AccountContext';
import { buildGrind } from '../services/grind.mjs';
import type { Badge, Grind, Mission, ScoredMatch } from '../services/grind.d.mts';
import { AgentFace, AgentMasteryGrid, MapPoolTable, RankCard, RoleSplitBars } from '../components/ValorantGrind';
import { useValorantAssets } from '../hooks/useValorantAssets';
import { MatchReviewPanel } from '../components/MatchReviewPanel';
import { SessionCoach } from '../components/SessionCoach';
import { listModes, filterByMode, readPeak, checkIn } from '../services/daily.mjs';
import type { AssetIndex } from '../services/valorant-assets.d.mts';
import { EmptyWorkspace, ErrorWorkspace, LoadingWorkspace, PageHeader, SectionHeading, Signal } from '../components/WorkspaceUI';
import type { NavId } from '../components/nav';

type Source = { phase: 'loading' } | { phase: 'error'; message: string } | { phase: 'ready'; rows: unknown[]; rank: unknown; sample: boolean; pro: ProState };

type ProState = { active: boolean; prefs: { accent: string | null; title: string | null; showcaseBadge: string | null } };
const FREE: ProState = { active: false, prefs: { accent: null, title: null, showcaseBadge: null } };
const ACCENTS: Record<string, string> = { coral: '#f16f63', crimson: '#e0465c', amber: '#e6b84a', jade: '#3fc48a', teal: '#4fb7c4', azure: '#5b8def', violet: '#9b8cf0', ivory: '#f1f2f0' };
const SEEN_KEY = 'aventas.grind.seen';
const HOUR = 3_600_000;

/** Clearly-labelled sample record so guests can see how the Grind works. Seeded, not random. */
function sampleRows(now: number): unknown[] {
  const maps = ['Ascent', 'Bind', 'Haven', 'Lotus', 'Sunset', 'Split', 'Icebox'];
  const agents = ['Jett', 'Omen', 'Sova', 'Killjoy', 'Jett', 'Raze', 'Jett', 'Clove'];
  const offsets = [0.6, 1.4, 2.3, 25, 26.1, 49, 50.2, 51.1, 74, 75, 98, 99.3, 123, 147, 148, 172, 196, 197, 221, 245];
  return offsets.map((h, i) => {
    const s = (i * 37) % 11;
    const win = (i * 7) % 5 !== 1 && (i * 3) % 7 !== 4;
    return { id: 'sample-' + i, playedAt: now - h * HOUR, result: win ? 'victory' : 'defeat',
      kills: 12 + s + (win ? 4 : 0), deaths: 11 + ((i * 5) % 7), assists: 3 + (i % 6),
      acs: 170 + s * 14 + (win ? 25 : 0), adr: 115 + s * 8, headshotPercent: 17 + (i * 13) % 17,
      map: maps[i % maps.length], agent: agents[(i * 3) % agents.length], mode: i % 4 === 3 ? 'unrated' : 'competitive',
      rrChange: win ? 17 + (s % 8) : -(13 + (s % 7)) };
  });
}

function useCountdown(target: number) {
  const [now, setNow] = useState(Date.now());
  useEffect(() => { const t = window.setInterval(() => setNow(Date.now()), 30_000); return () => window.clearInterval(t); }, []);
  const left = Math.max(0, target - now);
  const d = Math.floor(left / (24 * HOUR)), h = Math.floor((left % (24 * HOUR)) / HOUR);
  return d ? `${d}d ${h}h` : `${h}h ${Math.floor((left % HOUR) / 60_000)}m`;
}

const fmt = (v: number | null | undefined, d = 0) => (typeof v === 'number' && Number.isFinite(v) ? v.toFixed(d) : '—');
const gradeTone: Record<string, string> = {
  S: 'text-amber-300 border-amber-300/40 bg-amber-300/[.08]', A: 'text-emerald-300 border-emerald-300/35 bg-emerald-300/[.07]',
  B: 'text-sky-300 border-sky-300/30 bg-sky-300/[.06]', C: 'text-ink border-line bg-line/30', D: 'text-ink-muted border-line bg-transparent',
};

function Grade({ grade, large = false }: { grade: string; large?: boolean }) {
  return <span className={'grind-grade ' + (large ? 'grind-grade-lg ' : '') + (gradeTone[grade] ?? gradeTone.C)} aria-label={'Grade ' + grade}>{grade}</span>;
}

/** Level ring: the one memorable signal on this page. */
function LevelRing({ grind, accent }: { grind: Grind; accent?: string }) {
  const r = 92, c = 2 * Math.PI * r, p = grind.level.progress;
  return <div className="relative mx-auto size-[220px] shrink-0" role="img"
    aria-label={`Level ${grind.level.level}, ${Math.round(p * 100)} percent to next level`}>
    <svg viewBox="0 0 220 220" className="absolute inset-0 size-full -rotate-90" fill="none" aria-hidden="true">
      <circle cx="110" cy="110" r="106" stroke="rgb(var(--color-line))" strokeOpacity=".5" strokeDasharray="2 7"/>
      <circle cx="110" cy="110" r={r} stroke="rgb(var(--color-line))" strokeWidth="10"/>
      <circle cx="110" cy="110" r={r} stroke={accent ?? 'rgb(var(--color-accent))'} strokeWidth="10" strokeLinecap="round"
        strokeDasharray={`${c * p} ${c}`} className="grind-ring-fill"/>
    </svg>
    <div className="absolute inset-0 flex flex-col items-center justify-center">
      <span className="a-eyebrow tracking-[.14em]">LEVEL</span>
      <span className="a-number text-[64px] leading-none text-ink">{grind.level.level}</span>
      <span className="mt-1 font-mono text-[11px] text-ink-muted">{grind.level.into} / {grind.level.needed} XP</span>
    </div>
  </div>;
}

function Flame({ lit }: { lit: boolean }) {
  return <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" className={lit ? 'text-accent' : 'text-ink-muted/50'}>
    <path fill="currentColor" d="M12 2c1 3.5 5 5.6 5 10.5A5 5 0 0 1 12 22a5 5 0 0 1-5-5c0-2.3 1.2-3.7 2.3-4.8.3 1.4 1 2.3 2 2.6-.6-3.8.2-8.3.7-12.8Z"/>
  </svg>;
}

function MissionRow({ m }: { m: Mission }) {
  const pct = Math.round((m.value / m.target) * 100);
  return <li className={'grind-mission ' + (m.done ? 'is-done' : '')}>
    <div className="flex items-center justify-between gap-3">
      <span className="flex min-w-0 items-center gap-2.5">
        <span className="grind-check" aria-hidden="true">{m.done && <svg viewBox="0 0 24 24" width="12" height="12" fill="none" stroke="currentColor" strokeWidth="3"><path d="m5 12 5 5 9-10"/></svg>}</span>
        <span className="truncate text-[13px] font-medium text-ink">{m.title}</span>
      </span>
      <span className="shrink-0 font-mono text-[11px] text-ink-muted">+{m.xp} XP</span>
    </div>
    <div className="mt-2.5 flex items-center gap-3">
      <div className="grind-bar flex-1" role="progressbar" aria-valuemin={0} aria-valuemax={m.target} aria-valuenow={m.value} aria-label={m.title}>
        <span style={{ width: pct + '%' }}/>
      </div>
      <span className="w-[52px] text-right font-mono text-[11px] text-ink-muted">{m.value}/{m.target}</span>
    </div>
  </li>;
}

const tierColor = ['rgb(var(--color-line))', '#C8875A', '#B9C3CE', '#E7C35A', 'rgb(var(--color-accent))'];
function BadgeTile({ b }: { b: Badge }) {
  const r = 20, c = 2 * Math.PI * r;
  return <div className={'grind-badge ' + (b.tier ? '' : 'is-locked')}>
    <svg viewBox="0 0 48 48" width="48" height="48" className="-rotate-90 shrink-0" aria-hidden="true">
      <circle cx="24" cy="24" r={r} fill="none" stroke="rgb(var(--color-line))" strokeWidth="4"/>
      <circle cx="24" cy="24" r={r} fill="none" stroke={tierColor[Math.min(b.tier + 1, 4)]} strokeWidth="4" strokeLinecap="round"
        strokeDasharray={`${c * b.progress} ${c}`}/>
      <circle cx="24" cy="24" r="12" fill={tierColor[b.tier]} fillOpacity={b.tier ? .9 : .4}/>
    </svg>
    <div className="min-w-0">
      <p className="truncate text-[13px] font-semibold text-ink">{b.name}</p>
      <p className="truncate text-[11px] text-ink-muted">{b.tierName} · {b.detail} {b.value}</p>
      <p className="mt-0.5 font-mono text-[10px] text-ink-muted">{b.next === null ? 'Maxed' : `Next at ${b.next}`}</p>
    </div>
  </div>;
}

/** The single most reachable goal, so there is always one obvious reason to queue again. */
function nextGoal(g: Grind): string {
  const open = g.missions.filter(m => !m.done).sort((a, b) => (b.value / b.target) - (a.value / a.target))[0];
  if (open) return `${open.target - open.value} more toward “${open.title}” for +${open.xp} XP`;
  const badge = g.badges.filter(b => b.next !== null).sort((a, b) => b.progress - a.progress)[0];
  if (badge) return `${badge.next! - badge.value} more to reach the next ${badge.name} tier`;
  return `${g.level.needed - g.level.into} XP to level ${g.level.level + 1}`;
}

function MatchLedger({ list, art, onOpen }: { list: ScoredMatch[]; art: AssetIndex | null; onOpen: (id: string) => void }) {
  return <ol className="divide-y divide-line/60">
    {list.map(m => <li key={m.id}><button type="button" onClick={() => onOpen(m.id)} aria-label={`Review ${m.agent ?? 'match'} on ${m.map ?? 'unknown map'}`}
      className="a-press grid w-full grid-cols-[36px_36px_1fr_auto_auto] items-center gap-4 px-5 py-3 text-left hover:bg-line/30 active:!scale-[.995]">
      <Grade grade={m.grade}/>
      <AgentFace agent={m.agent} art={art} size={36}/>
      <div className="min-w-0">
        <p className="flex items-center gap-1.5 truncate text-[13px] font-medium text-ink">{m.agent ?? '—'} <span className="text-ink-muted">on {m.map ?? 'unknown map'}</span></p>
        <p className="font-mono text-[11px] text-ink-muted">{m.kills}/{m.deaths}/{m.assists} · {fmt(m.acs)} ACS · {new Date(m.playedAt).toLocaleDateString(undefined, { day: 'numeric', month: 'short' })}</p>
      </div>
      <span className={'text-[11px] font-semibold ' + (m.result === 'victory' ? 'text-emerald-400' : 'text-ink-muted')}>{m.result === 'victory' ? 'WIN' : m.result === 'draw' ? 'DRAW' : 'LOSS'}</span>
      <span className="w-[96px] text-right font-mono text-[11px]"><span className="text-accent">+{m.xp} XP</span>{m.rrChange !== null && <span className={'block ' + (m.rrChange >= 0 ? 'text-emerald-400' : 'text-amber-300')}>{m.rrChange >= 0 ? '+' : ''}{m.rrChange} RR</span>}</span>
    </button></li>)}
  </ol>;
}

export function GrindPage({ onNavigate }: { onNavigate?: (id: NavId) => void }) {
  const { phase, account } = useAventasAccount();
  const [source, setSource] = useState<Source>({ phase: 'loading' });
  const [revision, setRevision] = useState(0);
  const [levelUp, setLevelUp] = useState<number | null>(null);
  const now = useRef(Date.now()).current;
  const art = useValorantAssets();
  const [reviewing, setReviewing] = useState<string | null>(null);

  useEffect(() => {
    if (phase === 'checking') return;
    if (phase !== 'signed-in' || !account) { setSource({ phase: 'ready', rows: sampleRows(now), rank: { tier: 'Platinum', division: 2, rr: 64 }, sample: true, pro: FREE }); return; }
    let cancelled = false;
    setSource({ phase: 'loading' });
    Promise.all([
      invoke<Record<string, unknown>>('desktop_companion_data', { endpoint: 'matches' }),
      invoke<Record<string, unknown>>('desktop_companion_data', { endpoint: 'profile' }).catch(() => null),
      invoke<ProState>('desktop_companion_data', { endpoint: 'pro' }).catch(() => FREE),
    ])
      .then(([data, profile, pro]) => { if (!cancelled) setSource({ phase: 'ready', rows: Array.isArray(data.matches) ? data.matches : [], rank: profile, sample: false, pro: pro?.prefs ? pro : FREE }); })
      .catch(error => { if (!cancelled) setSource({ phase: 'error', message: String(error) }); });
    return () => { cancelled = true; };
  }, [phase, account, revision, now]);

  const [mode, setMode] = useState<string>(() => localStorage.getItem('aventas.grind.mode') ?? 'all');
  const modes = useMemo(() => source.phase === 'ready' ? listModes(source.rows) : [], [source]);
  const activeMode = mode === 'all' || modes.some(m => m.id === mode) ? mode : 'all';
  const rows = useMemo(() => source.phase === 'ready' ? filterByMode(source.rows, activeMode) : [], [source, activeMode]);
  const peak = source.phase === 'ready' ? readPeak(source.rank) : null;
  const [visit] = useState(() => {
    let stored: unknown = [];
    try { stored = JSON.parse(localStorage.getItem('aventas.checkins') ?? '[]'); } catch { /* corrupt: start over */ }
    const c = checkIn(stored, Date.now(), -new Date().getTimezoneOffset());
    try { localStorage.setItem('aventas.checkins', JSON.stringify(c.days)); } catch { /* storage full or blocked */ }
    return c;
  });
  const pickMode = (id: string) => { setMode(id); try { localStorage.setItem('aventas.grind.mode', id); } catch { /* ignore */ } };
  const grind = useMemo(() => source.phase === 'ready' ? buildGrind(rows, now, source.rank) : null, [source, rows, now]);
  const countdown = useCountdown(grind?.weekEndsAt ?? now);

  // Level-up moment: compare with the level seen on the last visit (real data only).
  useEffect(() => {
    if (!grind || source.phase !== 'ready' || source.sample || !grind.matches) return;
    const seen = Number(localStorage.getItem(SEEN_KEY) ?? 0);
    if (seen && grind.level.level > seen) setLevelUp(grind.level.level);
    localStorage.setItem(SEEN_KEY, String(grind.level.level));
  }, [grind, source]);

  const header = <PageHeader eyebrow="Progression" title="The Grind"
    description="Your VALORANT climb: rank and RR, agent mastery, roles and maps. Every finished match earns XP, an Aventas Score and progress toward weekly missions and badges. Same numbers on the website tracker."
    action={source.phase === 'ready' && source.sample
      ? <Signal tone="warning">Sample record · sign in for yours</Signal>
      : <Signal tone="live">Synced with website</Signal>}/>;

  if (source.phase === 'loading' || !grind) return <div className="page-stage space-y-8">{header}
    {source.phase === 'error' ? <ErrorWorkspace detail={source.message} onRetry={() => setRevision(v => v + 1)}/> : <LoadingWorkspace label="Loading your match record…"/>}</div>;

  if (!grind.matches) return <div className="page-stage space-y-8">{header}
    <EmptyWorkspace kicker="Level 1" title="Your first match starts the climb."
      detail="Once a verified match lands on your website account, it is scored here, earns XP and starts your streak. Nothing is invented while you wait."
      action={<button type="button" className="a-button" onClick={() => onNavigate?.('live')}>Open Live Tracker</button>}/></div>;

  const delta = grind.form.score !== null && grind.form.previousScore !== null ? grind.form.score - grind.form.previousScore : null;
  const done = grind.missions.filter(m => m.done).length;

  return <div className="page-stage space-y-8">
    {header}

    {levelUp && <div className="grind-levelup" role="status">
      <span className="a-number text-[22px] text-accent">LEVEL {levelUp}</span>
      <span className="text-[13px] text-ink">You levelled up since your last visit.</span>
      <button type="button" className="ml-auto text-[12px] text-ink-muted hover:text-ink" onClick={() => setLevelUp(null)}>Dismiss</button>
    </div>}

    <div className="flex flex-wrap items-center gap-3">
      <p className="text-[12px] text-ink" role="status"><span className="a-number mr-1.5 text-accent">DAY {visit.streak}</span>
        {visit.isNew ? 'Checked in for today.' : 'Already checked in today.'}{visit.best > visit.streak ? <span className="text-ink-muted"> Best: {visit.best} days.</span> : null}</p>
      {peak && <p className="text-[12px] text-ink-muted">Peak <span className="text-ink">{peak.radiant ? 'Radiant' : `${peak.tier} ${peak.division}`}</span>{peak.when ? ` in ${peak.when}` : ''}</p>}
      {modes.length > 1 && <div className="ml-auto flex gap-1" role="radiogroup" aria-label="Match type">
        {[{ id: 'all', label: 'All', games: 0 }, ...modes].map(m => <button key={m.id} type="button" role="radio" aria-checked={activeMode === m.id} onClick={() => pickMode(m.id)}
          className={'a-press rounded-md px-2.5 py-1 text-[11px] ' + (activeMode === m.id ? 'bg-accent text-[#141a20]' : 'text-ink-muted hover:bg-line/40 hover:text-ink')}>{m.label}</button>)}
      </div>}
    </div>

    {/* Hero: level, form and the next reason to queue */}
    <section className="a-panel grid gap-8 overflow-hidden p-6 md:p-8 lg:grid-cols-[auto_1fr]">
      <div className="flex flex-col items-center gap-3"><LevelRing grind={grind} accent={source.phase === 'ready' && source.pro.active && source.pro.prefs.accent ? ACCENTS[source.pro.prefs.accent] : undefined}/>
      {source.phase === 'ready' && source.pro.active && <p className="text-center text-[12px] text-ink-muted"><span className="mr-1.5 rounded bg-accent px-1.5 py-px text-[9px] font-bold text-[#141a20]">PRO</span>{source.pro.prefs.title ?? 'Aventas Pro'}{source.pro.prefs.showcaseBadge ? ` · ${grind.badges.find(b => b.id === source.pro.prefs.showcaseBadge)?.name ?? ''}` : ''}</p>}</div>
      <div className="flex min-w-0 flex-col justify-center gap-6">
        <div className="grid grid-cols-2 gap-x-8 gap-y-5 sm:grid-cols-4">
          <div><p className="a-eyebrow">AVENTAS SCORE</p>
            <p className="a-number mt-1.5 text-[34px] leading-none text-ink">{fmt(grind.form.score)}</p>
            <p className={'mt-1.5 text-[11px] ' + (delta === null ? 'text-ink-muted' : delta >= 0 ? 'text-emerald-400' : 'text-amber-300')}>
              {delta === null ? 'Last 20 matches' : `${delta >= 0 ? '▲' : '▼'} ${Math.abs(delta).toFixed(1)} vs previous 20`}</p></div>
          <div><p className="a-eyebrow">DAY STREAK</p>
            <p className="a-number mt-1.5 flex items-center gap-1.5 text-[34px] leading-none text-ink"><Flame lit={grind.streaks.playedToday}/>{grind.streaks.days}</p>
            <p className="mt-1.5 text-[11px] text-ink-muted">{grind.streaks.days && !grind.streaks.playedToday ? 'Play today to keep it' : `Best ${grind.streaks.bestDays}`}</p></div>
          <div><p className="a-eyebrow">WIN STREAK</p>
            <p className="a-number mt-1.5 text-[34px] leading-none text-ink">{grind.streaks.wins}</p>
            <p className="mt-1.5 text-[11px] text-ink-muted">Best {grind.streaks.bestWins}</p></div>
          <div><p className="a-eyebrow">TOTAL XP</p>
            <p className="a-number mt-1.5 text-[34px] leading-none text-ink">{grind.totalXp.toLocaleString()}</p>
            <p className="mt-1.5 text-[11px] text-ink-muted">{grind.matches} matches</p></div>
        </div>
        <div>
          <p className="a-eyebrow mb-2">LAST 10</p>
          <div className="flex flex-wrap gap-1.5">
            {grind.form.lastTen.map(m => <span key={m.id} title={`${m.result} · score ${m.score}`}
              className={'grind-pip ' + (m.result === 'victory' ? 'is-win' : '')}>{m.grade}</span>)}
          </div>
        </div>
        <div className="grind-next">
          <span className="a-eyebrow shrink-0 text-accent">NEXT UP</span>
          <span className="text-[13px] text-ink">{nextGoal(grind)}</span>
        </div>
      </div>
    </section>

    <div className="grid gap-8 xl:grid-cols-[minmax(320px,.8fr)_1.2fr]">
      <RankCard art={art} rank={grind.rank} sample={source.phase === 'ready' && source.sample}/>
      <section className="a-panel p-6">
        <SectionHeading title="Role split" detail="Where your games go and how each role performs"/>
        <RoleSplitBars roles={grind.roles} art={art}/>
      </section>
    </div>

    <section className="a-panel p-6">
      <SectionHeading title="Agent mastery" detail="XP earned on each agent levels its mastery from M1 to M10"/>
      <AgentMasteryGrid agents={grind.agents} art={art}/>
    </section>

    <div className="grid gap-8 xl:grid-cols-[1.15fr_.85fr]">
      <section className="a-panel p-6">
        <SectionHeading title="Weekly missions" detail={`${done} of ${grind.missions.length} complete · resets in ${countdown}`}/>
        <ul className="mt-5 space-y-3">{grind.missions.map(m => <MissionRow key={m.id} m={m}/>)}</ul>
      </section>
      <section className="a-panel p-6">
        <SectionHeading title="Last session" detail={grind.session ? new Date(grind.session.endedAt).toLocaleString(undefined, { weekday: 'short', hour: '2-digit', minute: '2-digit' }) : 'No session yet'}/>
        {grind.session && <div className="mt-5 flex items-center gap-6">
          <Grade grade={grind.session.bestGrade} large/>
          <div className="grid flex-1 grid-cols-3 gap-4">
            <div><p className="a-eyebrow">RECORD</p><p className="a-number mt-1 text-[24px] text-ink">{grind.session.wins}–{grind.session.losses}</p></div>
            <div><p className="a-eyebrow">AVG SCORE</p><p className="a-number mt-1 text-[24px] text-ink">{fmt(grind.session.score)}</p></div>
            <div><p className="a-eyebrow">XP EARNED</p><p className="a-number mt-1 text-[24px] text-accent">+{grind.session.xp}</p></div>
          </div>
        </div>}
        <div className="a-subtle-rule my-6"/>
        <p className="a-eyebrow mb-3">PERSONAL BESTS</p>
        <dl className="grid grid-cols-2 gap-x-6 gap-y-3 sm:grid-cols-3">
          {([['Score', grind.records.score, 0], ['ACS', grind.records.acs, 0], ['Kills', grind.records.kills, 0], ['HS %', grind.records.headshotPercent, 0], ['ADR', grind.records.adr, 0]] as const)
            .map(([label, rec]) => <div key={label}>
              <dt className="text-[11px] text-ink-muted">{label}</dt>
              <dd className="a-number text-[20px] text-ink">{fmt(rec?.value)}<span className="ml-1.5 font-sans text-[10px] font-normal text-ink-muted">{rec?.match.map ?? ''}</span></dd>
            </div>)}
        </dl>
      </section>
    </div>

    <section className="a-panel p-6">
      <SectionHeading title="Map pool" detail="Win rate and average Aventas Score per map"/>
      <MapPoolTable maps={grind.maps} art={art}/>
    </section>

    <section className="a-panel p-6">
      <SectionHeading title="Badges" detail={`${grind.badges.filter(b => b.tier).length} of ${grind.badges.length} unlocked · Bronze → Silver → Gold → Apex`}/>
      <div className="mt-5 grid gap-3 sm:grid-cols-2 xl:grid-cols-4">{grind.badges.map(b => <BadgeTile key={b.id} b={b}/>)}</div>
    </section>

    {source.phase === 'ready' && <SessionCoach rows={rows}/>}

    <section className="a-panel overflow-hidden">
      <div className="p-6 pb-3"><SectionHeading title="Recent matches" detail="Aventas Score grade and XP earned per match"/></div>
      <MatchLedger list={grind.history} art={art} onOpen={setReviewing}/>
      {reviewing && source.phase === 'ready' && <MatchReviewPanel rows={rows} matchId={reviewing} pro={source.pro.active} art={art} onClose={() => setReviewing(null)}/>}
    </section>
    <p className="text-[10px] leading-5 text-ink-muted">Agent and rank artwork © Riot Games, loaded from valorant-api.com. Aventas is not affiliated with or endorsed by Riot Games.</p>
  </div>;
}
