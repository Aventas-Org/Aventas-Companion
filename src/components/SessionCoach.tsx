import { buildSessionCoach } from '../services/session-coach.mjs';

const tone = { idle: 'text-ink-muted', go: 'text-emerald-400', warn: 'text-amber-300', stop: 'text-rose-400' } as const;
const bar = { idle: 'bg-line', go: 'bg-emerald-400', warn: 'bg-amber-300', stop: 'bg-rose-400' } as const;

/** Today's session at a glance: tilt meter, stop/keep-going call, and your best time to queue. Free for everyone. */
export function SessionCoach({ rows }: { rows: unknown[] }) {
  const c = buildSessionCoach(rows, Date.now(), -new Date().getTimezoneOffset());
  const maxScore = Math.max(1, ...c.blocks.map(b => b.score ?? 0));
  return <section className="a-panel p-5" aria-label="Session coach">
    <div className="flex items-baseline justify-between"><p className="a-eyebrow">SESSION COACH</p>
      {c.live && <p className="font-mono text-[11px] text-ink-muted">{c.games} games · {c.wins}W {c.losses}L{c.netRR !== null ? ` · ${c.netRR >= 0 ? '+' : ''}${c.netRR} RR` : ''}</p>}</div>
    <div className="mt-3 flex items-end justify-between gap-4">
      <div><p className={'font-display text-[26px] font-semibold ' + tone[c.verdict.tone]}>{c.verdict.label}</p>
        <p className="mt-1 max-w-[440px] text-[12px] leading-5 text-ink-muted">{c.verdict.text}</p></div>
      {c.live && <div className="w-[120px] shrink-0 text-right"><p className="a-eyebrow">TILT</p>
        <div className="mt-1.5 h-1.5 rounded-full bg-line/60" role="meter" aria-valuenow={c.tilt} aria-valuemin={0} aria-valuemax={100} aria-label="Tilt">
          <div className={'a-meter-fill h-full rounded-full ' + bar[c.verdict.tone]} style={{ width: `${Math.max(4, c.tilt)}%` }}/></div>
        <p className="mt-1 font-mono text-[11px] text-ink">{c.tilt}/100</p></div>}
    </div>
    {c.signals.length > 0 && <ul className="mt-3 space-y-1">{c.signals.map(s => <li key={s} className="text-[12px] text-ink-muted">· {s}</li>)}</ul>}
    {c.form.length > 1 && <div className="mt-4 flex h-10 items-end gap-1" aria-label="Score per game this session">
      {c.form.map((v, i) => <div key={i} className={'w-3 rounded-sm ' + (c.baseline !== null && v < c.baseline ? 'bg-amber-300/70 opacity-80 [background-image:repeating-linear-gradient(135deg,transparent_0_3px,rgb(0_0_0/.25)_3px_5px)]' : 'bg-accent')} style={{ height: `${Math.max(8, v)}%` }} title={`Game ${i + 1}: ${v}${c.baseline !== null && v < c.baseline ? ' (below usual)' : ''}`}/>)}
      {c.baseline !== null && <span className="ml-2 self-center font-mono text-[10px] text-ink-muted">usual {c.baseline}</span>}</div>}
    <div className="a-subtle-rule my-4"/>
    <p className="a-eyebrow">WHEN YOU PLAY BEST</p>
    <div className="mt-3 grid grid-cols-4 gap-2">{c.blocks.map(b => <div key={b.label} className={'rounded-md border p-2.5 ' + (b.label === c.bestBlock ? 'border-accent' : 'border-line/60')}>
      <p className="text-[11px] text-ink-muted">{b.label}</p>
      <p className="a-number text-[18px] text-ink">{b.winRate === null ? '—' : `${b.winRate}%`}</p>
      <div className="mt-1 h-1 rounded-full bg-line/50"><div className="h-full rounded-full bg-accent" style={{ width: `${((b.score ?? 0) / maxScore) * 100}%` }}/></div>
      <p className="mt-1 font-mono text-[10px] text-ink-muted">{b.games} games</p></div>)}</div>
    <p className="mt-3 text-[12px] text-ink-muted">
      {c.bestBlock ? `You play best in the ${c.bestBlock.toLowerCase()}${c.worstBlock ? `, worst in the ${c.worstBlock.toLowerCase()}` : ''}.` : 'Play a few more games at different times to find your best window.'}
      {c.sweetSpot ? ` Your form usually holds for about ${c.sweetSpot} games per session.` : ''}</p>
  </section>;
}
