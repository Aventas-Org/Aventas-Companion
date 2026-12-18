import { useOverlayAnalysis } from '../hooks/useAnalysis';
import { useValorantAssets } from '../hooks/useValorantAssets';
import { AgentFace, RankBadge } from '../components/ValorantGrind';
import { useOverlayPrefs, type OverlayCorner } from '../services/overlayPrefs';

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

const CORNER_CLASSES: Record<OverlayCorner, string> = {
  'top-left': 'top-6 left-6',
  'top-right': 'top-6 right-6',
  'bottom-left': 'bottom-6 left-6',
  'bottom-right': 'bottom-6 right-6',
};

/** Uses a low-contrast "--" placeholder rather than a bright dash for missing data. */
function pct(value: number | null): string {
  return value === null ? '--' : `${Math.round(value)}%`;
}

function StatRow({ label, value, hint }: { label: string; value: string; hint?: string }) {
  return (
    <div className="flex items-baseline justify-between gap-3">
      <span className="text-[11px] text-ink-muted">{label}</span>
      <span className="text-right">
        <span className="tr-num text-sm font-semibold text-ink">{value}</span>
        {hint && <span className="ml-1.5 text-[11px] text-ink-muted">{hint}</span>}
      </span>
    </div>
  );
}

export function OverlayPage() {
  const { session, recent, isLive } = useOverlayAnalysis();
  const art = useValorantAssets();
  const { prefs } = useOverlayPrefs();
  const { record, openingDuels, clutch, economy, utility, insights } = recent;
  const focus = insights[0];
  const isCompact = prefs.layout === 'compact';

  const hasAnyPrimaryWidget =
    prefs.showSessionWL || prefs.showKD || prefs.showACS || prefs.showHS || prefs.showRR;

  return (
    <div className="pointer-events-none fixed inset-0 select-none p-6">
      <div
        style={{ opacity: prefs.opacity / 100 }}
        className={`pointer-events-auto absolute ${CORNER_CLASSES[prefs.corner]} ${
          isCompact ? 'w-64 p-3' : 'w-80 p-4'
        } rounded-xl border border-line bg-app shadow-2xl backdrop-blur-md transition-all`}
      >
        <div className="flex items-center justify-between gap-2">
          <span className="text-xs font-semibold tracking-tight text-ink">Aventas Overlay</span>
          <div className="flex items-center gap-1.5">
            {!isCompact && (
              <span
                className="inline-flex items-center gap-1.5 rounded border border-line bg-panel/80 px-1.5 py-0.5 text-[10px] font-medium text-ink-muted"
                title="Click-through post-match HUD"
              >
                <span className="size-1.5 rounded-full bg-info" aria-hidden="true" />
                Post-match HUD
              </span>
            )}
            <span
              className={`rounded px-1.5 py-0.5 text-[10px] font-medium ${
                isLive ? 'bg-win/15 text-win' : 'bg-warn/15 text-warn'
              }`}
            >
              {isLive ? 'Live data' : 'Sample data'}
            </span>
          </div>
        </div>

        <div
          className={`${isCompact ? 'mt-2 px-2 py-1.5' : 'mt-3 px-2.5 py-2'} flex items-center justify-between gap-2.5 rounded-lg border border-line/80 bg-panel/70`}
        >
          <div className="flex min-w-0 items-center gap-2">
            <AgentFace agent={session.player.mainAgent} art={art} size={isCompact ? 24 : 30} />
            <div className="min-w-0">
              <p className="truncate text-xs font-semibold text-ink">{session.player.mainAgent}</p>
              {!isCompact && (
                <p className="truncate text-[10px] text-ink-muted">{session.player.mainRole}</p>
              )}
            </div>
          </div>
          {prefs.showRR && <RankBadge rank={session.player.currentRank} art={art} size="sm" />}
        </div>

        {hasAnyPrimaryWidget ? (
          isCompact ? (
            <div className="mt-2.5 grid grid-cols-2 gap-1.5">
              {prefs.showSessionWL && (
                <div className="rounded-md border border-line/70 bg-panel/60 px-2 py-1.5">
                  <p className="text-[9px] uppercase tracking-wider text-ink-muted">Session W-L</p>
                  <p className="tr-num text-xs font-semibold text-ink">
                    {record.wins}W {record.losses}L
                  </p>
                </div>
              )}
              {prefs.showKD && (
                <div className="rounded-md border border-line/70 bg-panel/60 px-2 py-1.5">
                  <p className="text-[9px] uppercase tracking-wider text-ink-muted">K/D</p>
                  <p className="tr-num text-xs font-semibold text-ink">
                    {session.aimProfile.kdRatio.toFixed(2)}
                  </p>
                </div>
              )}
              {prefs.showACS && (
                <div className="rounded-md border border-line/70 bg-panel/60 px-2 py-1.5">
                  <p className="text-[9px] uppercase tracking-wider text-ink-muted">ACS</p>
                  <p className="tr-num text-xs font-semibold text-ink">
                    {Math.round(session.aimProfile.acs)}
                  </p>
                </div>
              )}
              {prefs.showHS && (
                <div className="rounded-md border border-line/70 bg-panel/60 px-2 py-1.5">
                  <p className="text-[9px] uppercase tracking-wider text-ink-muted">HS%</p>
                  <p className="tr-num text-xs font-semibold text-ink">
                    {Math.round(session.aimProfile.headshotPercent)}%
                  </p>
                </div>
              )}
              {prefs.showRR && (
                <div className="col-span-2 rounded-md border border-line/70 bg-panel/60 px-2 py-1.5">
                  <div className="flex items-center justify-between">
                    <span className="text-[9px] uppercase tracking-wider text-ink-muted">
                      Rank Goal
                    </span>
                    <span className="text-[11px] font-semibold text-ink">
                      {session.player.currentRank} → {session.player.targetRank}
                    </span>
                  </div>
                </div>
              )}
            </div>
          ) : (
            <div className="mt-3 flex flex-col gap-2">
              {prefs.showSessionWL && (
                <StatRow
                  label="Session W-L"
                  value={`${record.wins}W ${record.losses}L`}
                  hint={pct(record.winRate)}
                />
              )}
              {prefs.showKD && (
                <StatRow label="K/D Ratio" value={session.aimProfile.kdRatio.toFixed(2)} />
              )}
              {prefs.showACS && (
                <StatRow label="ACS" value={Math.round(session.aimProfile.acs).toString()} />
              )}
              {prefs.showHS && (
                <StatRow
                  label="Headshot %"
                  value={`${Math.round(session.aimProfile.headshotPercent)}%`}
                />
              )}
              {prefs.showRR && (
                <StatRow
                  label="Rank / RR"
                  value={session.player.currentRank}
                  hint={`→ ${session.player.targetRank}`}
                />
              )}
            </div>
          )
        ) : (
          <p className="mt-3 rounded-lg border border-line/70 bg-panel/50 px-2.5 py-2 text-[11px] text-ink-muted">
            All stat widgets are hidden. Enable widgets in Overlay Customization.
          </p>
        )}

        {!isCompact && (
          <>
            <div className="mt-3 flex flex-col gap-2 border-t border-line/70 pt-2.5">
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
              <StatRow
                label="Utility"
                value={utility.castsPerRound.toFixed(2)}
                hint="casts / round"
              />
            </div>

            {focus && (
              <div className="mt-3 rounded-lg border border-line bg-panel p-2.5">
                <p className="text-[10px] uppercase tracking-wider text-ink-muted">
                  Focus before next queue
                </p>
                <p className="mt-1 text-xs font-medium leading-snug text-warn">{focus.title}</p>
              </div>
            )}

            <p className="mt-3 border-t border-line pt-2.5 text-[10px] leading-relaxed text-ink-muted">
              Your own post-match stats only. Live opponent intel is intentionally not shown —
              Riot’s third-party policy prohibits overlays that deliver real-time competitive
              information.
            </p>
          </>
        )}
      </div>
    </div>
  );
}
