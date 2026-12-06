import { useAnalysis } from '../hooks/useAnalysis';
import { useValorantAssets } from '../hooks/useValorantAssets';
import { useValorantStatus } from '../hooks/useValorantStatus';
import { AgentFace, RankBadge } from '../components/ValorantGrind';

/**
 * The in-game overlay HUD.
 *
 * SCOPE NOTE — this HUD is deliberately limited to the player's *own historical*
 * statistics. Riot's third-party application policy prohibits overlays that
 * deliver real-time competitive information or expose information the game
 * intentionally hides, so opponent economy/economy alerts, live ultimate timers
 * and live enemy positions are intentionally not implemented. What is shown here
 * is post-match data the player already owns, surfaced during downtime.
 *
 * The root element is pointer-transparent so the transparent regions never
 * swallow input; the panel itself opts back into pointer events.
 */

/** Uses a low-contrast "--" placeholder rather than a bright dash for missing data. */
function pct(value: number | null): string {
  return value === null ? '--' : `${Math.round(value)}%`;
}

function StatRow({ label, value, hint }: { label: string; value: string; hint?: string }) {
  return (
    <div className="flex items-baseline justify-between gap-3">
      <span className="text-[11px] uppercase tracking-wider text-ink-muted">{label}</span>
      <span className="text-right">
        <span className="text-sm font-semibold text-ink">{value}</span>
        {hint && <span className="ml-1.5 text-[11px] text-ink-muted">{hint}</span>}
      </span>
    </div>
  );
}

export function OverlayPage() {
  const { session, recent } = useAnalysis();
  const art = useValorantAssets();
  const game = useValorantStatus();
  const { record, openingDuels, clutch, economy, utility, insights } = recent;
  const focus = insights[0];

  const running = game.phase === 'ready' && game.response.status === 'running';
  const statusLabel =
    game.phase === 'loading'
      ? 'Scanning…'
      : game.phase === 'error'
        ? 'Detector N/A'
        : running
          ? 'VALORANT live'
          : 'Standby';
  const statusDotClass =
    running
      ? 'bg-emerald-400'
      : game.phase === 'error'
        ? 'bg-amber-400'
        : 'bg-ink-muted/60';

  return (
    <div className="pointer-events-none fixed inset-0 select-none p-6">
      <div className="pointer-events-auto absolute bottom-6 left-6 w-80 rounded-xl border border-line bg-app/90 p-4 shadow-2xl">
        <div className="flex items-center justify-between gap-2">
          <span className="text-xs font-semibold tracking-tight text-ink">Aventas Overlay</span>
          <div className="flex items-center gap-1.5">
            <span
              className="inline-flex items-center gap-1.5 rounded border border-line bg-panel/80 px-1.5 py-0.5 text-[10px] font-medium text-ink-muted"
              title={
                game.phase === 'ready' && game.response.processName
                  ? `Process: ${game.response.processName}`
                  : 'Windows process monitor'
              }
            >
              <span className={`size-1.5 rounded-full ${statusDotClass}`} aria-hidden="true" />
              {statusLabel}
            </span>
            <span className="rounded bg-amber-500/15 px-1.5 py-0.5 text-[10px] font-medium text-amber-300">
              Demo data
            </span>
          </div>
        </div>

        <div className="mt-3 flex items-center justify-between gap-2.5 rounded-lg border border-line/80 bg-panel/70 px-2.5 py-2">
          <div className="flex min-w-0 items-center gap-2">
            <AgentFace agent={session.player.mainAgent} art={art} size={30} />
            <div className="min-w-0">
              <p className="truncate text-xs font-semibold text-ink">{session.player.mainAgent}</p>
              <p className="truncate text-[10px] text-ink-muted">{session.player.mainRole}</p>
            </div>
          </div>
          <RankBadge rank={session.player.currentRank} art={art} size="sm" />
        </div>

        <div className="mt-3 flex flex-col gap-2.5">
          <StatRow
            label="Last 5 games"
            value={`${record.wins}W ${record.losses}L`}
            hint={pct(record.winRate)}
          />
          <StatRow
            label="Opening duels"
            value={pct(openingDuels.openingDuelWinRate)}
            hint={`${openingDuels.firstBloods} FB`}
          />
          <StatRow
            label="Clutches"
            value={pct(clutch.winRate)}
            hint={`${clutch.wins}/${clutch.attempts}`}
          />
          <StatRow
            label="Buy discipline"
            value={`${economy.overbuyCount} over`}
            hint={`${economy.underbuyCount} under`}
          />
          <StatRow label="Utility" value={utility.castsPerRound.toFixed(2)} hint="casts / round" />
        </div>

        {focus && (
          <div className="mt-3 rounded-lg border border-line bg-panel p-2.5">
            <p className="text-[10px] uppercase tracking-wider text-ink-muted">
              Focus before next queue
            </p>
            <p className="mt-1 text-xs font-medium leading-snug text-amber-200">{focus.title}</p>
          </div>
        )}

        <p className="mt-3 border-t border-line pt-2.5 text-[10px] leading-relaxed text-ink-muted">
          Your own post-match stats only. Live opponent intel is intentionally not shown — Riot’s
          third-party policy prohibits overlays that deliver real-time competitive information.
        </p>
      </div>
    </div>
  );
}
