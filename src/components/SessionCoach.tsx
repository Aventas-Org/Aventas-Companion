import { buildSessionCoach } from '../services/session-coach.mjs';

const tone = {
  idle: 'text-ink',
  go: 'text-win',
  warn: 'text-amber-300',
  stop: 'text-loss',
} as const;
const bar = { idle: 'bg-white/20', go: 'bg-win', warn: 'bg-amber-300', stop: 'bg-loss' } as const;

/** Today's session in one card: the call, the tilt meter, form per game and your best window. Free for everyone. */
export function SessionCoach({ rows }: { rows: unknown[] }) {
  const c = buildSessionCoach(rows, Date.now(), -new Date().getTimezoneOffset());
  const best = c.blocks.find((b) => b.label === c.bestBlock);
  return (
    <section className="tr-rail av-notch-sm cw-enter" aria-label="Session coach">
      <div className="flex flex-wrap items-start gap-x-8 gap-y-4">
        <div className="min-w-[220px] flex-1">
          <p className="av-eyebrow">
            Today&apos;s session{c.live ? ` · ${c.games} games · ${c.wins}W ${c.losses}L` : ''}
            {c.live && c.netRR !== null ? (
              <>
                {' '}
                ·{' '}
                <span className={c.netRR >= 0 ? 'text-win' : 'text-loss'}>
                  {c.netRR >= 0 ? '+' : ''}
                  {c.netRR} RR
                </span>
              </>
            ) : null}
          </p>
          <p className={'tr-display mt-1 text-[26px] leading-tight ' + tone[c.verdict.tone]}>
            {c.verdict.label}
          </p>
          <p className="mt-1 max-w-[460px] text-[13px] leading-5 text-ink-muted">
            {c.verdict.text}
          </p>
          {c.signals.length > 0 && (
            <p className="mt-2 text-[12px] text-ink-muted">{c.signals.join(' · ')}</p>
          )}
        </div>
        {c.live && (
          <div className="w-[150px]">
            <div className="flex items-baseline justify-between text-[12px]">
              <span className="text-ink-muted">Tilt</span>
              <span className="tr-num text-ink">{c.tilt}</span>
            </div>
            <div
              className="mt-1.5 h-1.5 overflow-hidden rounded-full bg-white/10"
              role="meter"
              aria-valuenow={c.tilt}
              aria-valuemin={0}
              aria-valuemax={100}
              aria-label="Tilt"
            >
              <div
                className={'a-meter-fill h-full rounded-full ' + bar[c.verdict.tone]}
                style={{ width: `${Math.max(3, c.tilt)}%` }}
              />
            </div>
            {c.form.length > 1 && (
              <div
                className="mt-3 flex h-8 items-end gap-[3px]"
                aria-label="Score per game this session"
              >
                {c.form.map((v, i) => (
                  <div
                    key={i}
                    className={
                      'w-2.5 rounded-[2px] ' +
                      (c.baseline !== null && v < c.baseline
                        ? 'cw-below bg-amber-300/70'
                        : 'bg-white/50')
                    }
                    style={{ height: `${Math.max(10, v)}%` }}
                    title={`Game ${i + 1}: score ${v}${c.baseline !== null && v < c.baseline ? ' (below usual)' : ''}`}
                  />
                ))}
              </div>
            )}
          </div>
        )}
      </div>
      <p className="mt-4 border-t border-white/[.06] pt-3 text-[12px] text-ink-muted">
        {best ? (
          <>
            You win most in the <span className="text-ink">{best.label.toLowerCase()}</span> (
            {best.winRate}% over {best.games} games)
            {c.worstBlock && c.worstBlock !== best.label
              ? `, least in the ${c.worstBlock.toLowerCase()}`
              : ''}
            .
          </>
        ) : (
          'Play at a few different times of day to find your best window.'
        )}
        {c.sweetSpot ? ` Your form usually holds for about ${c.sweetSpot} games.` : ''}
      </p>
    </section>
  );
}
