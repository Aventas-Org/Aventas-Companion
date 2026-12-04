import type { AgentMastery, MapPool, RankProgress, RoleSplit } from '../services/grind.d.mts';
import { RANK_TIERS } from '../services/grind.mjs';
import { agentArt, rankArt, roleArt } from '../services/valorant-assets.mjs';
import type { AssetIndex } from '../services/valorant-assets.d.mts';

/** Official role icon when the asset index is loaded, original glyph otherwise. */
export function RoleMark({ role, art, size = 16 }: { role: string; art: AssetIndex | null; size?: number }) {
  const icon = roleArt(art, role);
  return icon ? <img src={icon} alt="" width={size} height={size} className="shrink-0 opacity-90" draggable={false} style={{ filter: 'brightness(0) invert(1)' }}/> : <RoleGlyph role={role} size={size}/>;
}

/** Agent face (square icon) with an initial as the offline fallback. */
export function AgentFace({ agent, art, size = 32 }: { agent: string | null; art: AssetIndex | null; size?: number }) {
  const a = agentArt(art, agent);
  const icon = a?.small ?? a?.icon;
  return <span className="grind-face" style={{ width: size, height: size }}>
    {icon ? <img src={icon} alt="" draggable={false} loading="lazy"/> : <span className="font-display text-[12px] font-semibold text-ink-muted">{(agent ?? '?').slice(0, 1)}</span>}
  </span>;
}

const fmt = (v: number | null | undefined, d = 0) => (typeof v === 'number' && Number.isFinite(v) ? v.toFixed(d) : '—');

/** Original role glyphs (not Riot assets): blade, radar, smoke, shield. */
export function RoleGlyph({ role, size = 16 }: { role: string; size?: number }) {
  const p = { width: size, height: size, viewBox: '0 0 24 24', fill: 'none', stroke: 'currentColor', strokeWidth: 1.8, strokeLinecap: 'round' as const, strokeLinejoin: 'round' as const, 'aria-hidden': true };
  if (role === 'Duelist') return <svg {...p}><path d="M5 19 19 5M14 5h5v5M5 14l5 5"/></svg>;
  if (role === 'Initiator') return <svg {...p}><circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3.5"/><path d="M12 12 18 6"/></svg>;
  if (role === 'Controller') return <svg {...p}><path d="M7 16a4 4 0 0 1 .5-8 5 5 0 0 1 9.5 1.5A3.5 3.5 0 0 1 17 16Z"/><path d="M8 20h8"/></svg>;
  if (role === 'Sentinel') return <svg {...p}><path d="M12 3 5 6v5c0 4.5 3 8 7 10 4-2 7-5.5 7-10V6Z"/><path d="m9 12 2 2 4-4"/></svg>;
  return <svg {...p}><circle cx="12" cy="12" r="8"/></svg>;
}

/** Geometric tier emblem in the tier colour, division pips underneath. Original artwork. */
export function RankEmblem({ index, division, radiant, size = 88 }: { index: number; division: number; radiant: boolean; size?: number }) {
  const color = RANK_TIERS[index]?.color ?? '#888';
  const facets = Math.min(index, 6);
  return <svg width={size} height={size} viewBox="0 0 100 100" aria-hidden="true">
    <defs><linearGradient id={'rk' + index} x1="0" y1="0" x2="0" y2="1"><stop offset="0" stopColor={color}/><stop offset="1" stopColor={color} stopOpacity=".55"/></linearGradient></defs>
    <path d="M50 6 88 34 74 84H26L12 34Z" fill={'url(#rk' + index + ')'} fillOpacity=".18" stroke={color} strokeWidth="2.5"/>
    <path d="M50 22 72 38 64 70H36L28 38Z" fill={'url(#rk' + index + ')'}/>
    {Array.from({ length: facets }, (_, i) => <path key={i} d={`M50 ${28 + i * 6} L${60 - i} ${42 + i * 3}`} stroke="#0d1118" strokeOpacity=".35" strokeWidth="1.5"/>)}
    {radiant ? <circle cx="50" cy="48" r="7" fill="#fff" fillOpacity=".9"/> :
      [0, 1, 2].map(i => <rect key={i} x={35 + i * 11} y="91" width="8" height="5" rx="1.5" fill={color} fillOpacity={i < division ? 1 : .2}/>)}
  </svg>;
}

export function RankCard({ rank, sample, art }: { rank: RankProgress | null; sample: boolean; art: AssetIndex | null }) {
  if (!rank) return <section className="a-panel flex flex-col justify-center p-6">
    <p className="a-eyebrow">COMPETITIVE RANK</p>
    <p className="mt-2 font-display text-[17px] font-semibold text-ink">Rank appears after your Riot link</p>
    <p className="mt-1.5 text-[12px] leading-5 text-ink-muted">Once your website account has a verified competitive rank, your division, RR and wins-to-rank-up show here.</p>
  </section>;
  const pct = rank.radiant ? 100 : rank.rr;
  return <section className="a-panel relative overflow-hidden p-6" style={{ ['--rank' as string]: rank.color }}>
    <div className="pointer-events-none absolute -right-16 -top-16 size-56 rounded-full opacity-[.10]" style={{ background: `radial-gradient(circle, ${rank.color}, transparent 70%)` }} aria-hidden="true"/>
    <div className="flex items-center justify-between gap-2">
      <p className="a-eyebrow">COMPETITIVE RANK</p>
      {sample && <span className="font-mono text-[10px] text-amber-300">SAMPLE</span>}
    </div>
    <div className="mt-3 flex items-center gap-5">
      {(() => { const tier = rankArt(art, rank); return tier?.icon
        ? <img src={tier.icon} alt={rank.label} width={88} height={88} className="size-[88px] shrink-0 object-contain drop-shadow-[0_6px_18px_rgba(0,0,0,.45)]" draggable={false}/>
        : <RankEmblem index={rank.index} division={rank.division} radiant={rank.radiant}/>; })()}
      <div className="min-w-0">
        <p className="a-number text-[30px] leading-none" style={{ color: rank.color }}>{rank.label}</p>
        <p className="mt-1.5 font-mono text-[12px] text-ink">{rank.rr} RR{rank.next && <span className="text-ink-muted"> · next {rank.next}</span>}</p>
      </div>
    </div>
    {!rank.radiant && <div className="mt-5">
      <div className="grind-bar !h-2" role="progressbar" aria-label="Rank rating" aria-valuemin={0} aria-valuemax={100} aria-valuenow={rank.rr}>
        <span style={{ width: pct + '%', background: rank.color }}/>
      </div>
      <div className="mt-2 flex justify-between font-mono text-[10px] text-ink-muted"><span>0</span><span>{rank.rrToNext} RR to go</span><span>100</span></div>
    </div>}
    <dl className="mt-5 grid grid-cols-3 gap-3 border-t border-line/60 pt-4">
      <div><dt className="text-[10px] text-ink-muted">WINS TO RANK UP</dt><dd className="a-number mt-1 text-[20px] text-ink">{rank.winsToNext ?? '—'}</dd></div>
      <div><dt className="text-[10px] text-ink-muted">NET RR · LAST {rank.recentGames || '—'}</dt>
        <dd className={'a-number mt-1 text-[20px] ' + ((rank.recentNet ?? 0) >= 0 ? 'text-emerald-400' : 'text-amber-300')}>{rank.recentNet === null ? '—' : (rank.recentNet >= 0 ? '+' : '') + rank.recentNet}</dd></div>
      <div><dt className="text-[10px] text-ink-muted">AVG WIN / LOSS</dt><dd className="a-number mt-1 text-[20px] text-ink">+{fmt(rank.avgWinRR)}<span className="text-ink-muted"> / {fmt(rank.avgLossRR)}</span></dd></div>
    </dl>
  </section>;
}

const roleTone: Record<string, string> = { Duelist: '#F16F63', Initiator: '#5CC8B4', Controller: '#9B8CF0', Sentinel: '#E6B84A', Unknown: '#A0ADBA' };

export function AgentMasteryGrid({ agents, art }: { agents: AgentMastery[]; art: AssetIndex | null }) {
  if (!agents.length) return <p className="mt-5 text-[12px] text-ink-muted">Agent mastery starts with your first recorded match.</p>;
  return <div className="mt-5 grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
    {agents.slice(0, 6).map((a, i) => {
      const r = 21, c = 2 * Math.PI * r, face = agentArt(art, a.agent);
      const tone = face?.gradient[0]?.slice(0, 7) ?? roleTone[a.role];
      return <article key={a.agent} className={'grind-agent' + (face?.portrait ? ' has-portrait' : '')} style={{ ['--role' as string]: tone }}>
        {face?.portrait && <img src={face.portrait} alt="" aria-hidden="true" className="grind-portrait" draggable={false} loading="lazy"/>}
        <div className="flex items-start justify-between gap-3">
          <div className="min-w-0">
            <p className="flex items-center gap-1.5 text-[11px] font-medium" style={{ color: tone }}><RoleMark role={a.role} art={art} size={13}/>{a.role}{i === 0 && <span className="ml-1 rounded bg-line/70 px-1.5 py-px text-[9px] text-ink">MAIN</span>}</p>
            <p className="mt-1 truncate font-display text-[22px] font-semibold tracking-[-.02em] text-ink">{a.agent}</p>
          </div>
          <div className="relative size-[52px] shrink-0" role="img" aria-label={`Mastery ${a.mastery.level}`}>
            <svg viewBox="0 0 52 52" className="size-full -rotate-90" aria-hidden="true">
              <circle cx="26" cy="26" r={r} fill="none" stroke="rgb(var(--color-line))" strokeWidth="4"/>
              <circle cx="26" cy="26" r={r} fill="none" stroke={tone} strokeWidth="4" strokeLinecap="round" strokeDasharray={`${c * a.mastery.progress} ${c}`}/>
            </svg>
            <span className="a-number absolute inset-0 flex items-center justify-center text-[15px] text-ink">M{a.mastery.level}</span>
          </div>
        </div>
        <dl className="mt-4 grid grid-cols-4 gap-2 font-mono text-[11px]">
          {[['GAMES', String(a.games)], ['WIN', fmt(a.winRate) + '%'], ['K/D', fmt(a.kd, 2)], ['ACS', fmt(a.acs)]].map(([k, v]) =>
            <div key={k}><dt className="text-[9px] text-ink-muted">{k}</dt><dd className="mt-0.5 text-ink">{v}</dd></div>)}
        </dl>
        <p className="mt-3 text-[10px] text-ink-muted">{a.mastery.next === null ? 'Mastery maxed' : `${a.mastery.next - a.xp} XP to M${a.mastery.level + 1}`}</p>
      </article>;
    })}
  </div>;
}

export function RoleSplitBars({ roles, art }: { roles: RoleSplit[]; art: AssetIndex | null }) {
  return <ul className="mt-5 space-y-3.5">
    {roles.map(r => <li key={r.role}>
      <div className="flex items-center justify-between text-[12px]">
        <span className="flex items-center gap-2 text-ink" style={{ color: roleTone[r.role] }}><RoleMark role={r.role} art={art} size={14}/><span className="text-ink">{r.role}</span></span>
        <span className="font-mono text-[11px] text-ink-muted">{r.games} games · {r.winRate === null ? '—' : fmt(r.winRate) + '% WR'} · score {fmt(r.score)}</span>
      </div>
      <div className="grind-bar mt-1.5"><span style={{ width: r.share * 100 + '%', background: roleTone[r.role] }}/></div>
    </li>)}
  </ul>;
}

export function MapPoolTable({ maps, art }: { maps: MapPool[]; art: AssetIndex | null }) {
  if (!maps.length) return <p className="mt-5 text-[12px] text-ink-muted">Map pool fills in as you play.</p>;
  const best = [...maps].filter(m => m.games >= 2).sort((a, b) => b.winRate - a.winRate)[0]?.map;
  const worst = [...maps].filter(m => m.games >= 2).sort((a, b) => a.winRate - b.winRate)[0]?.map;
  return <table className="mt-4 w-full text-[12px]">
    <thead><tr className="text-left text-[10px] text-ink-muted"><th className="py-2 font-medium">MAP</th><th className="font-medium">WIN RATE</th><th className="text-right font-medium">SCORE</th><th className="hidden text-right font-medium sm:table-cell">BEST AGENT</th></tr></thead>
    <tbody className="divide-y divide-line/50">
      {maps.map(m => <tr key={m.map}>
        <td className="py-2.5 pr-3"><span className="font-medium text-ink">{m.map}</span>
          {m.map === best && best !== worst && <span className="ml-2 rounded bg-emerald-400/15 px-1.5 py-px text-[9px] font-semibold text-emerald-300">BEST</span>}
          {m.map === worst && best !== worst && <span className="ml-2 rounded bg-amber-300/15 px-1.5 py-px text-[9px] font-semibold text-amber-300">FOCUS</span>}
          <span className="block font-mono text-[10px] text-ink-muted">{m.wins}W {m.games - m.wins}L</span></td>
        <td className="w-[40%] pr-4"><div className="flex items-center gap-2"><div className="grind-bar flex-1"><span style={{ width: m.winRate + '%', background: m.winRate >= 50 ? 'rgb(52 211 153)' : 'rgb(var(--color-accent))' }}/></div><span className="w-9 text-right font-mono text-[11px] text-ink">{fmt(m.winRate)}%</span></div></td>
        <td className="text-right font-mono text-ink">{fmt(m.score)}</td>
        <td className="hidden text-right text-ink-muted sm:table-cell"><span className="inline-flex items-center gap-2">{m.topAgent ?? '—'}{m.topAgent && <AgentFace agent={m.topAgent} art={art} size={24}/>}</span></td>
      </tr>)}
    </tbody>
  </table>;
}
