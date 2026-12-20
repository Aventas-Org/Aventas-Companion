import { useEffect, useId, useMemo, useState } from 'react';
import { useLiveGame } from '../platform/LiveGame';
import {
  adviseAgentsForMap,
  COMPETITIVE_MAPS,
  normalizeMapName,
} from '../services/map-advisor.mjs';
import { mapArt } from '../services/valorant-assets.mjs';
import type { AssetIndex } from '../services/valorant-assets.d.mts';
import { AgentFace, RoleMark } from './ValorantGrind';

function defaultMapFromMatches(matches: unknown): string {
  if (Array.isArray(matches)) {
    const counts = new Map<string, number>();
    for (const raw of matches) {
      if (!raw || typeof raw !== 'object') continue;
      const name = normalizeMapName((raw as Record<string, unknown>).map as string | undefined);
      if (!name) continue;
      counts.set(name, (counts.get(name) ?? 0) + 1);
    }
    let best: string | null = null;
    let bestCount = 0;
    for (const [name, count] of counts.entries()) {
      if (count > bestCount) {
        best = name;
        bestCount = count;
      }
    }
    if (best) return best;
  }
  return 'Ascent';
}

export function MapAdvisorCard({
  matches,
  art,
  signedIn = false,
  className = '',
}: {
  matches: unknown;
  art: AssetIndex | null;
  signedIn?: boolean;
  className?: string;
}) {
  const headingId = useId();
  const selectId = useId();
  const game = useLiveGame(signedIn);

  const isLivePhase = game?.phase === 'pregame' || game?.phase === 'ingame';
  const liveMap = isLivePhase ? normalizeMapName(game?.map) : null;

  const [selectedMap, setSelectedMap] = useState<string>(
    () => liveMap ?? defaultMapFromMatches(matches),
  );
  const [userPicked, setUserPicked] = useState(false);

  // Auto-focus whenever a live pregame/ingame map becomes active or changes.
  useEffect(() => {
    if (liveMap) {
      setSelectedMap(liveMap);
      setUserPicked(false);
    }
  }, [liveMap]);

  // Update default map when matches load if the user hasn't picked one and no live map is active.
  useEffect(() => {
    if (!liveMap && !userPicked) {
      setSelectedMap(defaultMapFromMatches(matches));
    }
  }, [matches, liveMap, userPicked]);

  const mapOptions = useMemo(() => {
    const set = new Set<string>(COMPETITIVE_MAPS);
    if (liveMap) set.add(liveMap);
    if (Array.isArray(matches)) {
      for (const raw of matches) {
        if (!raw || typeof raw !== 'object') continue;
        const name = normalizeMapName((raw as Record<string, unknown>).map as string | undefined);
        if (name) set.add(name);
      }
    }
    return [...set].sort((a, b) => a.localeCompare(b));
  }, [matches, liveMap]);

  const advisor = useMemo(
    () => adviseAgentsForMap(matches, selectedMap, { limit: 3 }),
    [matches, selectedMap],
  );

  const activeMap = advisor.map ?? selectedMap;
  const mArt = mapArt(art, activeMap);
  const focusingLive = Boolean(liveMap && activeMap.toLowerCase() === liveMap.toLowerCase());

  return (
    <section
      aria-labelledby={headingId}
      className={`hud-panel hud-stripe relative overflow-hidden ${className}`}
    >
      {mArt?.banner && (
        <img
          src={mArt.banner}
          alt=""
          aria-hidden="true"
          className="pointer-events-none absolute inset-x-0 top-0 h-20 w-full object-cover opacity-[0.12] [mask-image:linear-gradient(180deg,black,transparent)]"
          draggable={false}
          loading="lazy"
        />
      )}

      <div className="relative flex flex-wrap items-center justify-between gap-3 border-b border-white/[0.07] px-5 py-3.5">
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2">
            <p className="hud-label">Map Advisor</p>
            {focusingLive ? (
              <span className="inline-flex items-center gap-1.5 border border-win/30 bg-win/10 px-2 py-0.5 font-display text-[11px] font-semibold uppercase tracking-[0.08em] text-win">
                <span className="size-1.5 rounded-full bg-win" aria-hidden="true" />
                {game?.phase === 'pregame' ? 'Agent Select' : 'Live Match'}
              </span>
            ) : (
              <span className="font-mono text-[10.5px] text-ink-muted">
                Own history · Riot-ToS safe
              </span>
            )}
          </div>
          <h2
            id={headingId}
            className="mt-0.5 font-display text-[20px] font-bold uppercase tracking-[0.06em] text-ink"
          >
            {activeMap}
          </h2>
        </div>

        <div className="flex items-center gap-2">
          {liveMap && !focusingLive && (
            <button
              type="button"
              onClick={() => {
                setSelectedMap(liveMap);
                setUserPicked(false);
              }}
              className="border border-win/30 bg-win/10 px-2 py-1 font-display text-[11.5px] font-semibold uppercase tracking-[0.08em] text-win transition-colors hover:bg-win/20"
            >
              Focus {liveMap}
            </button>
          )}
          <label htmlFor={selectId} className="sr-only">
            Select map
          </label>
          <select
            id={selectId}
            aria-label="Select map"
            value={activeMap}
            onChange={(event) => {
              setSelectedMap(event.target.value);
              setUserPicked(true);
            }}
            className="border border-white/[0.12] bg-app px-2.5 py-1.5 text-[12.5px] font-medium text-ink transition-colors hover:border-white/25 focus:border-accent focus:outline-none"
          >
            {mapOptions.map((mapName) => (
              <option key={mapName} value={mapName} className="bg-app text-ink">
                {mapName}
              </option>
            ))}
          </select>
        </div>
      </div>

      <div className="relative">
        {advisor.recommendations.length > 0 ? (
          <ul className="divide-y divide-white/[0.06]">
            {advisor.recommendations.map((rec, index) => (
              <li
                key={rec.agent}
                className={
                  'flex items-center gap-3 px-5 py-3 transition-colors hover:bg-white/[0.02] ' +
                  (index === 0 ? 'border-l-[3px] border-l-accent pl-[17px]' : '')
                }
              >
                <span
                  className={
                    'w-5 shrink-0 font-display text-[14px] font-bold tabular-nums ' +
                    (index === 0 ? 'text-accent' : 'text-ink-muted')
                  }
                >
                  #{index + 1}
                </span>

                <AgentFace agent={rec.agent} art={art} size={36} />

                <div className="min-w-0 flex-1">
                  <div className="flex items-center gap-2">
                    <span className="truncate font-display text-[17px] font-semibold uppercase tracking-[0.04em] text-ink">
                      {rec.agent}
                    </span>
                    <span className="inline-flex items-center gap-1 text-[11px] text-ink-muted">
                      <RoleMark role={rec.role} art={art} size={13} />
                      <span>{rec.role}</span>
                    </span>
                  </div>
                  <p className="text-[11.5px] tabular-nums text-ink-muted">
                    {rec.matches} {rec.matches === 1 ? 'match' : 'matches'} · {rec.wins}W-
                    {rec.losses}L
                  </p>
                </div>

                <div className="flex shrink-0 items-center gap-4 text-right tabular-nums">
                  <div>
                    <p
                      className={
                        'font-display text-[18px] font-semibold leading-tight ' +
                        (rec.winRate >= 50 ? 'text-win' : 'text-loss')
                      }
                    >
                      {rec.winRate.toFixed(0)}%
                    </p>
                    <p className="text-[10.5px] uppercase tracking-[0.08em] text-ink-muted">WR</p>
                  </div>
                  <div>
                    <p className="font-mono text-[13px] font-semibold leading-tight text-ink">
                      {rec.kd.toFixed(2)}
                    </p>
                    <p className="text-[10.5px] uppercase tracking-[0.08em] text-ink-muted">K/D</p>
                  </div>
                  <div className="min-w-[38px]">
                    <p className="font-mono text-[13px] font-semibold leading-tight text-ink">
                      {rec.acs !== null ? rec.acs : '—'}
                    </p>
                    <p className="text-[10.5px] uppercase tracking-[0.08em] text-ink-muted">ACS</p>
                  </div>
                </div>
              </li>
            ))}
          </ul>
        ) : (
          <div className="px-5 py-6 text-[13px] text-ink-muted">
            <p className="font-medium text-ink">No recorded matches on {activeMap} yet.</p>
            <p className="mt-1 text-[12px]">
              Play a match on {activeMap} or pick another map above to see your top agents.
            </p>
          </div>
        )}
      </div>
    </section>
  );
}
