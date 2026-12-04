import type { ReactNode } from 'react';
import type { AgentMastery, MapPool, Mission, RankProgress, ScoredMatch, LevelState } from '../services/grind.d.mts';
import type { AssetIndex } from '../services/valorant-assets.d.mts';
import { agentArt, mapArt, rankArt } from '../services/valorant-assets.mjs';
import { AgentFace, RankEmblem, RoleMark } from './ValorantGrind';

const fmt = (v: number | null | undefined, d = 0) => (typeof v === 'number' && Number.isFinite(v) ? v.toFixed(d) : '—');
const avg = (a: number[]) => (a.length ? a.reduce((s, v) => s + v, 0) / a.length : null);

/** Core stats over a slice of matches, the numbers every tracker leads with. */
export function coreStats(list: ScoredMatch[]) {
  const k = list.reduce((s, m) => s + m.kills, 0), d = list.reduce((s, m) => s + m.deaths, 0);
  const nums = (f: (m: ScoredMatch) => number | null) => list.map(f).filter((v): v is number => typeof v === 'number');
  return {
    games: list.length,
    winRate: list.length ? (list.filter(m => m.result === 'victory').length / list.length) * 100 : null,
    kd: list.length ? k / Math.max(1, d) : null,
    acs: avg(nums(m => m.acs)), hs: avg(nums(m => m.headshotPercent)), adr: avg(nums(m => m.adr)),
  };
}

function Delta({ now, before, digits = 0, suffix = '' }: { now: number | null; before: number | null; digits?: number; suffix?: string }) {
  if (now === null || before === null) return <span className="text-ink-muted">—</span>;
  const d = now - before;
  if (Math.abs(d) < 10 ** -digits / 2) return <span className="text-ink-muted">no change</span>;
  return <span className={d > 0 ? 'text-win' : 'text-loss'}>{d > 0 ? '▲' : '▼'} {Math.abs(d).toFixed(digits)}{suffix}</span>;
}

/** Player banner: identity, rank and the five core stats against the previous 20 games. */
export function PlayerBanner({ name, tag, rank, level, history, topAgent, art, badge, accent }: {
  name: string; tag: string | null; rank: RankProgress | null; level: LevelState; history: ScoredMatch[];
  topAgent: string | null; art: AssetIndex | null; badge?: ReactNode; accent?: string;
}) {
  const cur = coreStats(history.slice(0, 20)), prev = coreStats(history.slice(20, 40));
  const splash = agentArt(art, topAgent)?.portrait ?? null;
  const tier = rank ? rankArt(art, rank) : null;
  const stats: Array<[string, number | null, number | null, number, string]> = [
    ['Win rate', cur.winRate, prev.winRate, 0, '%'], ['K/D', cur.kd, prev.kd, 2, ''], ['ACS', cur.acs, prev.acs, 0, ''],
    ['Headshot', cur.hs, prev.hs, 0, '%'], ['ADR', cur.adr, prev.adr, 0, ''],
  ];
  return <section className="tr-banner av-notch">
    {splash && <img className="tr-banner-splash" src={splash} alt="" draggable={false}/>}
    <div className="relative flex flex-wrap items-center gap-x-10 gap-y-6">
      <div className="flex items-center gap-5">
        {tier?.icon ? <img src={tier.icon} alt="" width={84} height={84} draggable={false}/>
          : rank ? <RankEmblem index={rank.index} division={rank.division} radiant={rank.radiant} size={84}/> : <div className="size-[84px] rounded-full border border-line"/>}
        <div>
          <p className="av-eyebrow">Current rank</p><p className="mt-1 text-[13px] text-ink-muted">{name}{tag && <span className="text-ink-muted/70">#{tag}</span>} {badge}</p>
          <p className="tr-display mt-0.5 text-[38px] leading-none" style={{ color: rank?.color }}>{rank ? rank.label : 'Unranked'}</p>
          {rank && <div className="mt-2.5 flex items-center gap-3">
            <div className="h-1.5 w-[180px] overflow-hidden rounded-full bg-white/10"><div className="a-meter-fill h-full rounded-full" style={{ width: `${rank.radiant ? 100 : rank.rr}%`, background: rank.color }}/></div>
            <span className="tr-num text-[12px] text-ink">{rank.rr} RR</span>
          </div>}
        </div>
      </div>
      <dl className="grid flex-1 grid-cols-5 gap-6 min-w-[480px]">
        {stats.map(([label, v, p, d, s]) => <div key={label}>
          <dt className="text-[12px] text-ink-muted">{label}</dt>
          <dd className="tr-num mt-1 text-[28px] leading-none text-ink">{fmt(v, d)}<span className="text-[15px] text-ink-muted">{s}</span></dd>
          {prev.games > 0 && <dd className="mt-1.5 text-[11px]"><Delta now={v} before={p} digits={d} suffix={s}/></dd>}
        </div>)}
      </dl>
    </div>
    <div className="relative mt-6 flex items-center gap-3 border-t border-white/[.07] pt-4 text-[12px] text-ink-muted">
      <span className="text-ink">Level {level.level}</span>
      <div className="h-1 w-[140px] overflow-hidden rounded-full bg-white/10"><div className="h-full rounded-full bg-accent" style={{ width: `${level.progress * 100}%`, background: accent }}/></div>
      <span className="tr-num">{level.into}/{level.needed} XP</span>
      <span className="ml-auto">Last {cur.games} games{prev.games ? `, compared with the ${prev.games} before` : ''}</span>
    </div>
  </section>;
}

/** Last results as plain win/loss blocks: no letters, no rainbow. */
export function FormStrip({ list }: { list: ScoredMatch[] }) {
  const last = list.slice(0, 20).reverse();
  const w = last.filter(m => m.result === 'victory').length;
  return <div className="flex items-center gap-3" aria-label={`Last ${last.length}: ${w} wins, ${last.length - w} losses`}>
    <div className="flex gap-[3px]">{last.map(m => <span key={m.id} title={`${m.result === 'victory' ? 'Win' : m.result === 'draw' ? 'Draw' : 'Loss'} · ${m.agent ?? ''} ${m.map ?? ''}`}
      className={'h-5 w-2 rounded-[2px] ' + (m.result === 'victory' ? 'bg-win' : m.result === 'draw' ? 'bg-white/30' : 'bg-loss/80')}/>)}</div>
    <span className="tr-num text-[12px] text-ink">{w}W {last.length - w}L</span>
  </div>;
}

/** Match history: the screen people open a tracker for. One dense, scannable row per game. */
export function MatchHistory({ list, art, onOpen }: { list: ScoredMatch[]; art: AssetIndex | null; onOpen: (id: string) => void }) {
  const byDay = new Map<string, ScoredMatch[]>();
  for (const m of list) {
    const key = new Date(m.playedAt).toLocaleDateString(undefined, { weekday: 'long', day: 'numeric', month: 'long' });
    byDay.set(key, [...(byDay.get(key) ?? []), m]);
  }
  return <div className="space-y-5">{[...byDay].map(([day, ms]) => {
    const w = ms.filter(m => m.result === 'victory').length;
    const rr = ms.reduce((s, m) => s + (m.rrChange ?? 0), 0);
    return <div key={day}>
      <div className="mb-2 flex items-baseline justify-between px-1 text-[12px]">
        <span className="font-medium text-ink">{day}</span>
        <span className="tr-num text-ink-muted">{w}W {ms.length - w}L · <span className={rr >= 0 ? 'text-win' : 'text-loss'}>{rr >= 0 ? '+' : ''}{rr} RR</span></span>
      </div>
      <ol className="space-y-1.5">{ms.map(m => {
        const win = m.result === 'victory';
        return <li key={m.id}><button type="button" onClick={() => onOpen(m.id)} aria-label={`Review ${m.agent ?? 'match'} on ${m.map ?? 'unknown map'}`}
          className={'tr-match a-press ' + (win ? 'is-win' : m.result === 'draw' ? 'is-draw' : 'is-loss')}>
          {mapArt(art, m.map)?.banner && <img className="tr-match-map" src={mapArt(art, m.map)!.banner!} alt="" draggable={false} loading="lazy"/>}
          <AgentFace agent={m.agent} art={art} size={40}/>
          <div className="min-w-0">
            <p className={'text-[13px] font-semibold ' + (win ? 'text-win' : m.result === 'draw' ? 'text-ink-muted' : 'text-loss')}>{win ? 'Victory' : m.result === 'draw' ? 'Draw' : 'Defeat'}</p>
            <p className="truncate text-[12px] text-ink-muted">{m.map ?? 'Unknown map'} · {new Date(m.playedAt).toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit' })}</p>
          </div>
          <div><p className="tr-num text-[15px] text-ink">{m.kills} / <span className="text-loss/90">{m.deaths}</span> / {m.assists}</p><p className="text-[11px] text-ink-muted">K / D / A</p></div>
          <div><p className="tr-num text-[15px] text-ink">{fmt(m.kills / Math.max(1, m.deaths), 2)}</p><p className="text-[11px] text-ink-muted">K/D</p></div>
          <div><p className="tr-num text-[15px] text-ink">{fmt(m.acs)}</p><p className="text-[11px] text-ink-muted">ACS</p></div>
          <div><p className="tr-num text-[15px] text-ink">{fmt(m.headshotPercent)}%</p><p className="text-[11px] text-ink-muted">HS</p></div>
          <div className="text-right"><p className={'tr-num text-[15px] ' + (m.rrChange === null ? 'text-ink-muted' : m.rrChange >= 0 ? 'text-win' : 'text-loss')}>{m.rrChange === null ? '—' : `${m.rrChange >= 0 ? '+' : ''}${m.rrChange}`}</p><p className="text-[11px] text-ink-muted">RR</p></div>
          <div className="text-right"><p className="tr-num text-[15px] text-ink">{m.score}</p><p className="text-[11px] text-ink-muted">Score</p></div>
        </button></li>;
      })}</ol>
    </div>;
  })}</div>;
}

export function Rail({ title, action, children }: { title: string; action?: ReactNode; children: ReactNode }) {
  return <section className="tr-rail av-notch-sm"><div className="mb-3 flex items-baseline justify-between"><h2 className="av-eyebrow !text-ink">{title}</h2>{action && <span className="text-[12px] text-ink-muted">{action}</span>}</div>{children}</section>;
}

export function TopAgents({ agents, art }: { agents: AgentMastery[]; art: AssetIndex | null }) {
  return <ul className="space-y-1">{agents.slice(0, 5).map(a => <li key={a.agent} className="grid grid-cols-[32px_1fr_auto_auto] items-center gap-3 rounded-md px-1.5 py-1.5 hover:bg-white/[.03]">
    <AgentFace agent={a.agent} art={art} size={32}/>
    <div className="min-w-0"><p className="truncate text-[13px] text-ink">{a.agent}</p><p className="text-[11px] text-ink-muted">{a.games} games · M{a.mastery.level}</p></div>
    <p className="tr-num w-[46px] text-right text-[13px] text-ink">{fmt(a.winRate)}%<span className="block text-[10px] text-ink-muted">win</span></p>
    <p className="tr-num w-[40px] text-right text-[13px] text-ink">{fmt(a.kd, 2)}<span className="block text-[10px] text-ink-muted">K/D</span></p>
  </li>)}</ul>;
}

export function MapList({ maps }: { maps: MapPool[] }) {
  return <ul className="space-y-2.5">{maps.slice(0, 7).map(m => <li key={m.map}>
    <div className="flex items-baseline justify-between text-[13px]"><span className="text-ink">{m.map}</span>
      <span className="tr-num text-ink-muted"><span className={m.winRate >= 50 ? 'text-win' : 'text-loss'}>{fmt(m.winRate)}%</span> · {m.wins}W {m.games - m.wins}L</span></div>
    <div className="mt-1 h-1 overflow-hidden rounded-full bg-white/[.07]"><div className={'h-full rounded-full ' + (m.winRate >= 50 ? 'bg-win/70' : 'bg-loss/70')} style={{ width: `${Math.max(3, m.winRate)}%` }}/></div>
  </li>)}</ul>;
}

export function MissionList({ missions }: { missions: Mission[] }) {
  return <ul className="space-y-3">{missions.map(m => <li key={m.id}>
    <div className="flex items-baseline justify-between gap-3 text-[13px]"><span className={m.done ? 'text-ink-muted line-through decoration-white/30' : 'text-ink'}>{m.title}</span>
      <span className="tr-num shrink-0 text-[11px] text-ink-muted">{Math.min(m.value, m.target)}/{m.target}</span></div>
    <div className="mt-1 h-1 overflow-hidden rounded-full bg-white/[.07]"><div className={'h-full rounded-full ' + (m.done ? 'bg-win/70' : 'bg-accent')} style={{ width: `${Math.min(100, (m.value / m.target) * 100)}%` }}/></div>
  </li>)}</ul>;
}

export function RoleList({ roles, art }: { roles: import('../services/grind.d.mts').RoleSplit[]; art: AssetIndex | null }) {
  return <ul className="space-y-2.5">{roles.filter(r => r.games).map(r => <li key={r.role}>
    <div className="flex items-center justify-between text-[13px]"><span className="flex items-center gap-2 text-ink"><RoleMark role={r.role} art={art} size={14}/>{r.role}</span>
      <span className="tr-num text-ink-muted">{r.games} games · <span className={(r.winRate ?? 0) >= 50 ? 'text-win' : 'text-loss'}>{fmt(r.winRate)}%</span></span></div>
    <div className="mt-1 h-1 overflow-hidden rounded-full bg-white/[.07]"><div className="h-full rounded-full bg-white/40" style={{ width: `${Math.max(3, r.share * 100)}%` }}/></div>
  </li>)}</ul>;
}
