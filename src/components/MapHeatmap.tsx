import { useState } from 'react';
import type { FirstDuelCell } from '../services/analysisStats';
import { getMapLayout } from '../services/mapLayouts';
import type { MapZone } from '../types/analysis';

/** Which opening duels to plot. */
export type HeatMode = 'bloods' | 'deaths' | 'both';

const BLOOD_COLOR = '#34d399';
const DEATH_COLOR = '#f87171';

/**
 * Zone fills read from the palette variables so the schematic follows the
 * active theme instead of staying charcoal on a light preset. They have to be
 * applied as inline styles: `var()` inside an SVG presentation attribute is not
 * resolved, while the same value in `style` is.
 */
const ZONE_STYLES: Record<string, { fill: string; stroke: string }> = {
  site: {
    fill: 'rgb(var(--color-accent) / 0.12)',
    stroke: 'rgb(var(--color-accent) / 0.34)',
  },
  lane: { fill: 'rgb(var(--color-line) / 0.56)', stroke: 'rgb(var(--color-line))' },
  spawn: { fill: 'rgb(var(--color-panel) / 0.78)', stroke: 'rgb(var(--color-line))' },
};

export interface MapHeatmapProps {
  map: string;
  cells: FirstDuelCell[];
  mode: HeatMode;
  minimapUrl?: string | null;
  className?: string;
}

function isVisible(cell: FirstDuelCell, mode: HeatMode): boolean {
  if (mode === 'both') return true;
  return mode === 'bloods' ? cell.kind === 'first-blood' : cell.kind === 'first-death';
}

function inZone(cell: FirstDuelCell, zone: MapZone): boolean {
  const { x, y } = cell.point;
  return x >= zone.x && x <= zone.x + zone.w && y >= zone.y && y <= zone.y + zone.h;
}

/**
 * Plots opening-duel coordinates onto a schematic top-down layout, with an
 * optional Riot minimap image underlay beneath the zones and callouts.
 *
 * Coordinates are normalized 0..1 in the same space the Riot API reports kill
 * positions, so swapping or layering real map art is a rendering change only.
 */
export function MapHeatmap({ map, cells, mode, minimapUrl, className = '' }: MapHeatmapProps) {
  const layout = getMapLayout(map);
  const [hoveredZoneId, setHoveredZoneId] = useState<string | null>(null);
  const [selectedZoneId, setSelectedZoneId] = useState<string | null>(null);
  const [minimapFailed, setMinimapFailed] = useState(false);

  const activeZoneId = selectedZoneId ?? hoveredZoneId;
  const activeZone = activeZoneId
    ? (layout.zones.find((z) => z.id === activeZoneId) ?? null)
    : null;

  const modeCells = cells.filter((cell) => isVisible(cell, mode));
  const visible =
    selectedZoneId && activeZone ? modeCells.filter((cell) => inZone(cell, activeZone)) : modeCells;

  const bloods = visible.filter((cell) => cell.kind === 'first-blood').length;
  const deaths = visible.length - bloods;
  const hasMinimap = Boolean(minimapUrl) && !minimapFailed;

  const activeZoneStats = activeZone
    ? {
        bloods: modeCells.filter((c) => c.kind === 'first-blood' && inZone(c, activeZone)).length,
        deaths: modeCells.filter((c) => c.kind === 'first-death' && inZone(c, activeZone)).length,
      }
    : null;

  return (
    <div className={`flex flex-col gap-3 ${className}`}>
      <div
        className="relative w-full overflow-hidden rounded-lg border border-line bg-app"
        style={{ aspectRatio: '4 / 3' }}
      >
        {hasMinimap && (
          <img
            src={minimapUrl!}
            alt=""
            aria-hidden="true"
            draggable={false}
            loading="lazy"
            onError={() => setMinimapFailed(true)}
            className="pointer-events-none absolute inset-0 h-full w-full object-contain opacity-[0.22] contrast-125 saturate-0 transition-opacity duration-300"
          />
        )}

        <svg
          viewBox="0 0 100 100"
          preserveAspectRatio="xMidYMid meet"
          role="group"
          aria-label={`Opening duel heatmap for ${map}`}
          className="relative z-10 h-full w-full"
        >
          <defs>
            <filter id="aventas-heat-blur" x="-60%" y="-60%" width="220%" height="220%">
              <feGaussianBlur stdDeviation="3.4" />
            </filter>
          </defs>

          {/* Schematic zones */}
          {layout.zones.map((zone) => {
            const baseStyle = ZONE_STYLES[zone.kind] ?? ZONE_STYLES.lane;
            const isSelected = selectedZoneId === zone.id;
            const isHovered = hoveredZoneId === zone.id;
            const isDimmed = Boolean(selectedZoneId && !isSelected);

            const fill = isSelected
              ? 'rgb(var(--color-accent) / 0.24)'
              : isHovered
                ? 'rgb(var(--color-accent) / 0.18)'
                : hasMinimap
                  ? zone.kind === 'site'
                    ? 'rgb(var(--color-accent) / 0.08)'
                    : 'rgb(var(--color-panel) / 0.34)'
                  : baseStyle.fill;

            const stroke =
              isSelected || isHovered ? 'rgb(var(--color-accent) / 0.85)' : baseStyle.stroke;

            return (
              <g
                key={zone.id}
                role="button"
                tabIndex={0}
                aria-pressed={isSelected}
                aria-label={`${zone.label} zone`}
                className="cursor-pointer focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent [&:focus-visible>rect]:!stroke-accent [&:focus-visible>rect]:stroke-[0.9]"
                style={{ opacity: isDimmed ? 0.48 : 1, transition: 'opacity 150ms ease' }}
                onMouseEnter={() => setHoveredZoneId(zone.id)}
                onMouseLeave={() => setHoveredZoneId((cur) => (cur === zone.id ? null : cur))}
                onClick={() => setSelectedZoneId((cur) => (cur === zone.id ? null : zone.id))}
                onKeyDown={(e) => {
                  if (e.key === 'Enter' || e.key === ' ') {
                    e.preventDefault();
                    setSelectedZoneId((cur) => (cur === zone.id ? null : zone.id));
                  }
                }}
              >
                <rect
                  x={zone.x * 100}
                  y={zone.y * 100}
                  width={zone.w * 100}
                  height={zone.h * 100}
                  rx={1.4}
                  style={{ fill, stroke, transition: 'fill 150ms ease, stroke 150ms ease' }}
                  strokeWidth={isSelected ? 0.65 : isHovered ? 0.5 : 0.35}
                />
                <text
                  x={(zone.x + zone.w / 2) * 100}
                  y={(zone.y + zone.h / 2) * 100}
                  textAnchor="middle"
                  dominantBaseline="middle"
                  style={{
                    fill:
                      isSelected || isHovered
                        ? 'rgb(var(--color-ink))'
                        : 'rgb(var(--color-ink-muted))',
                    letterSpacing: '0.02em',
                    fontWeight: isSelected || isHovered ? 600 : 400,
                  }}
                  fontSize={2.7}
                  fontFamily="ui-sans-serif, system-ui"
                >
                  {zone.label}
                </text>
              </g>
            );
          })}

          {/* Heat layer */}
          <g filter="url(#aventas-heat-blur)" className="pointer-events-none">
            {visible.map((cell, index) => (
              <circle
                key={`blur-${index}`}
                cx={cell.point.x * 100}
                cy={cell.point.y * 100}
                r={7}
                fill={cell.kind === 'first-blood' ? BLOOD_COLOR : DEATH_COLOR}
                opacity={0.32}
              />
            ))}
          </g>

          {/* Core markers */}
          {visible.map((cell, index) => (
            <g key={`core-${index}`}>
              <circle
                cx={cell.point.x * 100}
                cy={cell.point.y * 100}
                r={1.55}
                fill={cell.kind === 'first-blood' ? BLOOD_COLOR : DEATH_COLOR}
                style={{ stroke: 'rgb(var(--color-panel))' }}
                strokeWidth={0.35}
              >
                <title>
                  {`Round ${cell.round} · ${cell.zone} · ${cell.kind === 'first-blood' ? 'First blood' : 'First death'} · round ${cell.result}`}
                </title>
              </circle>
            </g>
          ))}

          {visible.length === 0 && (
            <text
              x={50}
              y={50}
              textAnchor="middle"
              dominantBaseline="middle"
              style={{ fill: 'rgb(var(--color-ink-muted))' }}
              fontSize={3.2}
              fontFamily="ui-sans-serif, system-ui"
            >
              {selectedZoneId && activeZone
                ? `No duels recorded in ${activeZone.label}`
                : 'No opening duels recorded for this view'}
            </text>
          )}
        </svg>

        {activeZone && activeZoneStats && (
          <div className="pointer-events-none absolute bottom-2.5 left-2.5 z-20 flex items-center gap-2.5 rounded-md border border-line/85 bg-panel/90 px-2.5 py-1 text-[11px] backdrop-blur-sm">
            <span className="font-medium text-ink">{activeZone.label}</span>
            <span className="font-mono text-win">+{activeZoneStats.bloods} FB</span>
            <span className="font-mono text-loss">-{activeZoneStats.deaths} FD</span>
          </div>
        )}
      </div>

      <div className="flex flex-wrap items-center gap-4 text-xs text-ink-muted">
        {(mode === 'both' || mode === 'bloods') && (
          <span className="flex items-center gap-2">
            <span
              className="h-2.5 w-2.5 rounded-full"
              style={{ backgroundColor: BLOOD_COLOR }}
              aria-hidden="true"
            />
            First bloods ({bloods})
          </span>
        )}
        {(mode === 'both' || mode === 'deaths') && (
          <span className="flex items-center gap-2">
            <span
              className="h-2.5 w-2.5 rounded-full"
              style={{ backgroundColor: DEATH_COLOR }}
              aria-hidden="true"
            />
            First deaths ({deaths})
          </span>
        )}
        <span className="text-ink-muted">
          {layout.zones.filter((zone) => zone.kind === 'site').length} sites ·{' '}
          {hasMinimap ? 'minimap + schematic' : 'schematic layout'}
        </span>
        {selectedZoneId && (
          <button
            type="button"
            onClick={() => setSelectedZoneId(null)}
            className="ml-auto rounded border border-line px-2 py-0.5 text-[11px] text-ink hover:border-ink-muted/60"
          >
            Clear zone
          </button>
        )}
      </div>
    </div>
  );
}
