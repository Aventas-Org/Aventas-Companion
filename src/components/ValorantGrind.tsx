import { useEffect, useId, useState } from 'react';
import type {
  AgentMastery,
  MapPool,
  RankProgress,
  RankState,
  RoleSplit,
} from '../services/grind.d.mts';
import { RANK_TIERS } from '../services/grind.mjs';
import { agentArt, mapArt, rankArt, roleArt, weaponArt } from '../services/valorant-assets.mjs';
import type { AssetIndex } from '../services/valorant-assets.d.mts';

/** Official role icon when the asset index is loaded, original glyph otherwise. */
export function RoleMark({
  role,
  art,
  size = 16,
}: {
  role: string;
  art: AssetIndex | null;
  size?: number;
}) {
  const icon = roleArt(art, role);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    setFailed(false);
  }, [icon]);
  return icon && !failed ? (
    <img
      src={icon}
      alt=""
      width={size}
      height={size}
      className="role-mark-img shrink-0 opacity-90"
      draggable={false}
      loading="lazy"
      decoding="async"
      onError={() => setFailed(true)}
    />
  ) : (
    <RoleGlyph role={role} size={size} />
  );
}

/** Agent face (square icon) with an initial as the offline fallback. */
export function AgentFace({
  agent,
  art,
  size = 32,
}: {
  agent: string | null;
  art: AssetIndex | null;
  size?: number;
}) {
  const a = agentArt(art, agent);
  const icon = a?.small ?? a?.icon;
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    setFailed(false);
  }, [icon]);
  return (
    <span className="grind-face" style={{ width: size, height: size }}>
      {icon && !failed ? (
        <img
          src={icon}
          alt=""
          draggable={false}
          loading="lazy"
          decoding="async"
          onError={() => setFailed(true)}
        />
      ) : (
        <span className="font-display text-[12px] font-semibold text-ink-muted">
          {(agent ?? '?').slice(0, 1)}
        </span>
      )}
    </span>
  );
}

/** Weapon killstream/display silhouette with an offline tactical badge fallback. */
export function WeaponArt({
  name,
  art,
  size = 'md',
  className = '',
}: {
  name: string | null | undefined;
  art: AssetIndex | null;
  size?: 'sm' | 'md';
  className?: string;
}) {
  const w = weaponArt(art, name);
  const icon = w?.killStreamIcon || w?.icon || null;
  const isKillStream = Boolean(w?.killStreamIcon);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    setFailed(false);
  }, [icon]);

  const dims = size === 'sm' ? 'h-5 w-12' : 'h-7 w-16';

  return (
    <span
      className={[
        'inline-flex shrink-0 items-center justify-center overflow-hidden rounded border border-line/60 bg-app/50 px-1.5',
        dims,
        className,
      ]
        .filter(Boolean)
        .join(' ')}
    >
      {icon && !failed ? (
        <img
          src={icon}
          alt={w?.name ?? name ?? ''}
          className={[
            'max-h-full max-w-full object-contain opacity-90',
            isKillStream ? 'role-mark-img' : '',
          ]
            .filter(Boolean)
            .join(' ')}
          draggable={false}
          loading="lazy"
          decoding="async"
          onError={() => setFailed(true)}
        />
      ) : (
        <svg
          viewBox="0 0 48 20"
          className="h-3.5 w-full text-ink-muted/75"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.6"
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden="true"
        >
          <path d="M4 11h26l4-3h9v3h-4v3h-7l-3 3h-5l1-3H14l-3 4H7l2-4H4z" />
          <path d="M18 8V6h6v2" />
        </svg>
      )}
    </span>
  );
}

const fmt = (v: number | null | undefined, d = 0) =>
  typeof v === 'number' && Number.isFinite(v) ? v.toFixed(d) : '—';

/** Original role glyphs (not Riot assets): blade, radar, smoke, shield. */
export function RoleGlyph({ role, size = 16 }: { role: string; size?: number }) {
  const p = {
    width: size,
    height: size,
    viewBox: '0 0 24 24',
    fill: 'none',
    stroke: 'currentColor',
    strokeWidth: 1.8,
    strokeLinecap: 'round' as const,
    strokeLinejoin: 'round' as const,
    'aria-hidden': true,
  };
  if (role === 'Duelist')
    return (
      <svg {...p}>
        <path d="M5 19 19 5M14 5h5v5M5 14l5 5" />
      </svg>
    );
  if (role === 'Initiator')
    return (
      <svg {...p}>
        <circle cx="12" cy="12" r="8" />
        <circle cx="12" cy="12" r="3.5" />
        <path d="M12 12 18 6" />
      </svg>
    );
  if (role === 'Controller')
    return (
      <svg {...p}>
        <path d="M7 16a4 4 0 0 1 .5-8 5 5 0 0 1 9.5 1.5A3.5 3.5 0 0 1 17 16Z" />
        <path d="M8 20h8" />
      </svg>
    );
  if (role === 'Sentinel')
    return (
      <svg {...p}>
        <path d="M12 3 5 6v5c0 4.5 3 8 7 10 4-2 7-5.5 7-10V6Z" />
        <path d="m9 12 2 2 4-4" />
      </svg>
    );
  return (
    <svg {...p}>
      <circle cx="12" cy="12" r="8" />
    </svg>
  );
}

/**
 * Distinct geometric SVG emblem for each of the 9 Valorant competitive tiers,
 * with crisp 1/2/3 division chevrons underneath (or radiant core for Radiant).
 */
export function RankEmblem({
  index,
  division = 1,
  radiant = false,
  size = 88,
}: {
  index: number;
  division?: number;
  radiant?: boolean;
  size?: number;
}) {
  const uid = useId().replace(/:/g, '');
  const safeIndex = Math.max(0, Math.min(RANK_TIERS.length - 1, index));
  const color = RANK_TIERS[safeIndex]?.color ?? '#8C8C8C';
  const div = radiant ? 3 : Math.max(1, Math.min(3, Math.round(division)));
  const gradId = `rk-${uid}-${safeIndex}`;
  const hiId = `rkhi-${uid}-${safeIndex}`;
  const glowId = `rkglow-${uid}-${safeIndex}`;

  return (
    <svg width={size} height={size} viewBox="0 0 100 100" aria-hidden="true" className="shrink-0">
      <defs>
        <linearGradient id={gradId} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor={color} stopOpacity="0.98" />
          <stop offset="1" stopColor={color} stopOpacity="0.42" />
        </linearGradient>
        <linearGradient id={hiId} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#ffffff" stopOpacity="0.72" />
          <stop offset="0.5" stopColor={color} stopOpacity="0.25" />
          <stop offset="1" stopColor="#000000" stopOpacity="0.35" />
        </linearGradient>
        <radialGradient id={glowId} cx="50%" cy="44%" r="48%">
          <stop offset="0" stopColor={color} stopOpacity="0.32" />
          <stop offset="1" stopColor={color} stopOpacity="0" />
        </radialGradient>
      </defs>

      {/* Subtle tier aura */}
      <circle cx="50" cy="44" r="40" fill={`url(#${glowId})`} />

      {/* Tier-specific geometric emblem */}
      {safeIndex === 0 && (
        /* Iron: heavy riveted industrial octagon plate */
        <g>
          <polygon
            points="33,12 67,12 85,30 85,58 67,76 33,76 15,58 15,30"
            fill={`url(#${gradId})`}
            fillOpacity="0.2"
            stroke={color}
            strokeWidth="2.4"
          />
          <polygon
            points="38,22 62,22 74,34 74,54 62,66 38,66 26,54 26,34"
            fill={`url(#${gradId})`}
          />
          <line
            x1="26"
            y1="44"
            x2="74"
            y2="44"
            stroke="#0d1118"
            strokeOpacity="0.45"
            strokeWidth="2"
          />
          <circle
            cx="50"
            cy="44"
            r="6"
            fill="#0d1118"
            fillOpacity="0.55"
            stroke={color}
            strokeWidth="1.5"
          />
        </g>
      )}

      {safeIndex === 1 && (
        /* Bronze: forged chevron shield */
        <g>
          <path
            d="M20 16H80L76 54L50 78L24 54Z"
            fill={`url(#${gradId})`}
            fillOpacity="0.2"
            stroke={color}
            strokeWidth="2.4"
            strokeLinejoin="round"
          />
          <path d="M30 24H70L67 49L50 67L33 49Z" fill={`url(#${gradId})`} />
          <path
            d="M33 38L50 54L67 38"
            fill="none"
            stroke="#0d1118"
            strokeOpacity="0.5"
            strokeWidth="3"
            strokeLinecap="round"
            strokeLinejoin="round"
          />
        </g>
      )}

      {safeIndex === 2 && (
        /* Silver: winged chamfered crest */
        <g>
          <polygon
            points="50,10 82,30 72,66 50,78 28,66 18,30"
            fill={`url(#${gradId})`}
            fillOpacity="0.2"
            stroke={color}
            strokeWidth="2.3"
          />
          <polygon points="50,19 72,33 64,60 50,69 36,60 28,33" fill={`url(#${gradId})`} />
          <polygon points="50,19 72,33 50,46" fill={`url(#${hiId})`} />
          <path
            d="M14 34L26 42L22 56"
            fill="none"
            stroke={color}
            strokeWidth="2"
            strokeLinecap="round"
          />
          <path
            d="M86 34L74 42L78 56"
            fill="none"
            stroke={color}
            strokeWidth="2"
            strokeLinecap="round"
          />
        </g>
      )}

      {safeIndex === 3 && (
        /* Gold: crowned hexagonal crest */
        <g>
          <polygon
            points="50,8 84,28 80,62 50,78 20,62 16,28"
            fill={`url(#${gradId})`}
            fillOpacity="0.2"
            stroke={color}
            strokeWidth="2.4"
          />
          <polygon points="50,18 74,32 70,58 50,70 30,58 26,32" fill={`url(#${gradId})`} />
          <polygon points="50,24 62,44 50,62 38,44" fill={`url(#${hiId})`} />
          <path
            d="M32 22L40 12L50 18L60 12L68 22"
            fill="none"
            stroke={color}
            strokeWidth="2.2"
            strokeLinejoin="round"
          />
        </g>
      )}

      {safeIndex === 4 && (
        /* Platinum: sharp teal prism & dual side blades */
        <g>
          <polygon
            points="50,7 79,34 66,74 50,80 34,74 21,34"
            fill={`url(#${gradId})`}
            fillOpacity="0.18"
            stroke={color}
            strokeWidth="2.3"
          />
          <polygon points="50,14 70,36 50,72 30,36" fill={`url(#${gradId})`} />
          <polygon points="50,14 70,36 50,46" fill={`url(#${hiId})`} />
          <polygon points="13,38 23,30 27,54 17,60" fill={color} fillOpacity="0.55" />
          <polygon points="87,38 77,30 73,54 83,60" fill={color} fillOpacity="0.55" />
        </g>
      )}

      {safeIndex === 5 && (
        /* Diamond: sharp faceted crystal geometry with crown & pavilion facets */
        <g>
          {/* Outer crystal frame */}
          <polygon
            points="50,6 84,34 70,76 50,82 30,76 16,34"
            fill={`url(#${gradId})`}
            fillOpacity="0.16"
            stroke={color}
            strokeWidth="2.2"
            strokeLinejoin="round"
          />
          {/* Side wing shards */}
          <polygon points="12,35 20,25 24,52 15,58" fill={color} fillOpacity="0.65" />
          <polygon points="88,35 80,25 76,52 85,58" fill={color} fillOpacity="0.65" />
          {/* Main cut gemstone body */}
          <polygon points="50,11 76,34 65,68 50,76 35,68 24,34" fill={`url(#${gradId})`} />
          {/* Top crown & table facets */}
          <polygon points="50,11 64,29 50,37 36,29" fill="#ffffff" fillOpacity="0.45" />
          <polygon points="36,29 50,37 35,68 24,34" fill="#ffffff" fillOpacity="0.16" />
          <polygon points="64,29 76,34 65,68 50,37" fill="#0d1118" fillOpacity="0.28" />
          {/* Inner pavilion core */}
          <polygon points="50,37 65,68 50,76 35,68" fill={`url(#${hiId})`} />
          {/* Crisp facet edge lines */}
          <path
            d="M24,34 L76,34 M36,29 L50,76 L64,29 M50,11 L50,76"
            stroke="#ffffff"
            strokeOpacity="0.42"
            strokeWidth="1.1"
          />
        </g>
      )}

      {safeIndex === 6 && (
        /* Ascendant: emerald spire with ascending wing blades */
        <g>
          <polygon
            points="50,6 82,36 68,74 50,81 32,74 18,36"
            fill={`url(#${gradId})`}
            fillOpacity="0.18"
            stroke={color}
            strokeWidth="2.3"
          />
          <path d="M12 44L26 24L30 56Z" fill={color} fillOpacity="0.72" />
          <path d="M88 44L74 24L70 56Z" fill={color} fillOpacity="0.72" />
          <polygon points="50,12 69,39 50,75 31,39" fill={`url(#${gradId})`} />
          <polygon points="50,24 60,41 50,61 40,41" fill="#ffffff" fillOpacity="0.35" />
        </g>
      )}

      {safeIndex === 7 && (
        /* Immortal: crimson angular horned crest with obsidian core */
        <g>
          <path
            d="M18 18L34 26L50 10L66 26L82 18L76 58L50 80L24 58Z"
            fill={`url(#${gradId})`}
            fillOpacity="0.22"
            stroke={color}
            strokeWidth="2.3"
            strokeLinejoin="round"
          />
          <polygon points="50,18 70,38 59,68 50,74 41,68 30,38" fill={`url(#${gradId})`} />
          <polygon
            points="50,30 60,43 50,60 40,43"
            fill="#12080c"
            fillOpacity="0.82"
            stroke={color}
            strokeWidth="1.2"
          />
          <path
            d="M22 26L34 42M78 26L66 42"
            stroke="#ffffff"
            strokeOpacity="0.35"
            strokeWidth="1.5"
          />
        </g>
      )}

      {safeIndex === 8 && (
        /* Radiant: golden-white sunburst star & crown */
        <g>
          <polygon
            points="50,5 59,28 84,22 68,42 86,58 61,60 50,82 39,60 14,58 32,42 16,22 41,28"
            fill={`url(#${gradId})`}
            fillOpacity="0.26"
            stroke={color}
            strokeWidth="2"
            strokeLinejoin="round"
          />
          <polygon
            points="50,14 62,35 80,44 62,53 50,74 38,53 20,44 38,35"
            fill={`url(#${gradId})`}
          />
          <circle cx="50" cy="44" r="9" fill="#ffffff" fillOpacity="0.92" />
          <circle cx="50" cy="44" r="4.5" fill={color} />
        </g>
      )}

      {/* Division chevrons / pips underneath */}
      {radiant ? (
        <polygon points="50,85 56,91 50,97 44,91" fill={color} fillOpacity="0.95" />
      ) : (
        [0, 1, 2].map((i) => {
          const active = i < div;
          const cx = 34 + i * 16;
          return (
            <polygon
              key={i}
              points={`${cx - 5},94 ${cx},87 ${cx + 5},94 ${cx + 3},96 ${cx},91 ${cx - 3},96`}
              fill={color}
              fillOpacity={active ? 1 : 0.22}
            />
          );
        })
      )}
    </svg>
  );
}

export interface RankInput {
  tier: string;
  division?: number;
  rr?: number;
  index?: number;
  color?: string;
  radiant?: boolean;
  label?: string;
}

export interface RankBadgeProps {
  rank?: RankInput | RankState | RankProgress | string | null;
  tier?: string;
  division?: number;
  rr?: number;
  artUrl?: string | null;
  art?: AssetIndex | null;
  color?: string;
  size?: 'sm' | 'md' | 'lg';
  showRR?: boolean;
  className?: string;
}

function resolveRankInfo(props: RankBadgeProps) {
  let tierName: string | null = props.tier ?? null;
  let division = props.division;
  let rr = props.rr;
  let explicitColor = props.color;
  let explicitIndex: number | undefined;
  let explicitRadiant: boolean | undefined;
  let explicitLabel: string | undefined;

  if (typeof props.rank === 'string') {
    const raw = props.rank.trim();
    if (raw) {
      const m = raw.match(/^(.*?)\s*([123])$/);
      if (m) {
        tierName = m[1].trim();
        division = division ?? Number(m[2]);
      } else {
        tierName = raw;
      }
    }
  } else if (props.rank && typeof props.rank === 'object') {
    tierName = tierName ?? props.rank.tier;
    division = division ?? props.rank.division;
    rr = rr ?? props.rank.rr;
    explicitColor = explicitColor ?? props.rank.color;
    explicitIndex = props.rank.index;
    explicitRadiant = props.rank.radiant;
    explicitLabel = 'label' in props.rank ? props.rank.label : undefined;
  }

  if (!tierName) return null;

  const foundIndex =
    typeof explicitIndex === 'number' && explicitIndex >= 0
      ? explicitIndex
      : RANK_TIERS.findIndex((t) => t.tier.toLowerCase() === tierName!.toLowerCase());
  const index = foundIndex >= 0 ? foundIndex : 0;
  const tierMeta = RANK_TIERS[index];
  const radiant = explicitRadiant ?? index === RANK_TIERS.length - 1;
  const safeDiv = radiant ? 1 : Math.max(1, Math.min(3, Math.round(division ?? 1)));
  const resolvedTier = foundIndex >= 0 ? tierMeta.tier : tierName;
  const label = explicitLabel ?? (radiant ? resolvedTier : `${resolvedTier} ${safeDiv}`);
  const color = explicitColor ?? (foundIndex >= 0 ? tierMeta.color : '#8C8C8C');

  return {
    tier: resolvedTier,
    index,
    division: safeDiv,
    radiant,
    rr: typeof rr === 'number' && Number.isFinite(rr) ? rr : null,
    label,
    color,
  };
}

const BADGE_SIZES = {
  sm: {
    icon: 20,
    text: 'text-[12px]',
    rrText: 'text-[10px]',
    pad: 'px-2 py-1 gap-1.5',
    barW: 'w-14',
  },
  md: {
    icon: 28,
    text: 'text-[13px]',
    rrText: 'text-[11px]',
    pad: 'px-2.5 py-1.5 gap-2',
    barW: 'w-20',
  },
  lg: {
    icon: 42,
    text: 'text-[15px]',
    rrText: 'text-[11px]',
    pad: 'px-3.5 py-2 gap-3',
    barW: 'w-28',
  },
} as const;

/**
 * Reusable Valorant rank badge: official artUrl icon (with RankEmblem fallback),
 * tier-colored label (e.g. "Diamond 2"), and optional compact RR progress bar.
 */
export function RankBadge(props: RankBadgeProps) {
  const { artUrl, art, size = 'md', showRR = false, className = '' } = props;
  const [imgFailed, setImgFailed] = useState(false);
  const info = resolveRankInfo(props);
  const resolvedArtUrl = info ? (artUrl ?? (art ? rankArt(art, info)?.icon : null)) : null;

  useEffect(() => {
    setImgFailed(false);
  }, [resolvedArtUrl]);

  const s = BADGE_SIZES[size];

  if (!info) {
    return (
      <span
        className={`rank-badge inline-flex items-center rounded-md border border-line bg-panel/70 ${s.pad} ${className}`}
      >
        <span
          className="inline-block rounded-full border border-line/80 bg-app/60"
          style={{ width: s.icon * 0.8, height: s.icon * 0.8 }}
          aria-hidden="true"
        />
        <span className={`${s.text} font-medium text-ink-muted`}>Unranked</span>
      </span>
    );
  }

  const showImg = Boolean(resolvedArtUrl) && !imgFailed;
  const rrPct = info.rr === null ? 0 : info.radiant ? 100 : Math.max(0, Math.min(100, info.rr));

  return (
    <span
      className={`rank-badge inline-flex items-center rounded-md ${s.pad} ${className}`}
      style={{ ['--rank-color' as string]: info.color }}
    >
      {showImg ? (
        <img
          src={resolvedArtUrl!}
          alt={info.label}
          width={s.icon}
          height={s.icon}
          className="shrink-0 object-contain drop-shadow-[0_2px_6px_rgba(0,0,0,0.45)]"
          draggable={false}
          loading="lazy"
          decoding="async"
          onError={() => setImgFailed(true)}
        />
      ) : (
        <RankEmblem
          index={info.index}
          division={info.division}
          radiant={info.radiant}
          size={s.icon}
        />
      )}
      <span className="min-w-0">
        <span
          className={`block truncate font-display font-semibold leading-tight tracking-[-.01em] ${s.text}`}
          style={{ color: info.color }}
        >
          {info.label}
        </span>
        {showRR && info.rr !== null && (
          <span className="mt-1 flex items-center gap-2">
            {!info.radiant && (
              <span className={`block h-1 overflow-hidden rounded-full bg-line/70 ${s.barW}`}>
                <span
                  className="block h-full rounded-full transition-[width] duration-300"
                  style={{ width: `${rrPct}%`, backgroundColor: info.color }}
                />
              </span>
            )}
            <span className={`font-mono leading-none text-ink-muted ${s.rrText}`}>
              {info.rr} RR
            </span>
          </span>
        )}
      </span>
    </span>
  );
}

export function RankCard({
  rank,
  sample,
  art,
}: {
  rank: RankProgress | null;
  sample: boolean;
  art: AssetIndex | null;
}) {
  const [imgFailed, setImgFailed] = useState(false);
  const tierIcon = rank ? rankArt(art, rank)?.icon : null;
  useEffect(() => {
    setImgFailed(false);
  }, [tierIcon]);
  if (!rank)
    return (
      <section className="a-panel flex flex-col justify-center p-6">
        <p className="a-eyebrow">COMPETITIVE RANK</p>
        <p className="mt-2 font-display text-[17px] font-semibold text-ink">
          Rank appears after your Riot link
        </p>
        <p className="mt-1.5 text-[12px] leading-5 text-ink-muted">
          Once your website account has a verified competitive rank, your division, RR and
          wins-to-rank-up show here.
        </p>
      </section>
    );
  const pct = rank.radiant ? 100 : rank.rr;
  return (
    <section
      className="a-panel rank-glow relative overflow-hidden p-6"
      style={{ ['--rank' as string]: rank.color, ['--rank-color' as string]: rank.color }}
    >
      <div
        className="pointer-events-none absolute -right-16 -top-16 size-56 rounded-full opacity-[.12]"
        style={{ background: `radial-gradient(circle, ${rank.color}, transparent 70%)` }}
        aria-hidden="true"
      />
      <div className="flex items-center justify-between gap-2">
        <p className="a-eyebrow">COMPETITIVE RANK</p>
        {sample && <span className="font-mono text-[10px] text-warn">SAMPLE</span>}
      </div>
      <div className="mt-3 flex items-center gap-5">
        {tierIcon && !imgFailed ? (
          <img
            src={tierIcon}
            alt={rank.label}
            width={88}
            height={88}
            className="size-[88px] shrink-0 object-contain drop-shadow-[0_6px_18px_rgba(0,0,0,.45)]"
            draggable={false}
            loading="lazy"
            decoding="async"
            onError={() => setImgFailed(true)}
          />
        ) : (
          <RankEmblem index={rank.index} division={rank.division} radiant={rank.radiant} />
        )}
        <div className="min-w-0">
          <p className="a-number text-[30px] leading-none" style={{ color: rank.color }}>
            {rank.label}
          </p>
          <p className="mt-1.5 font-mono text-[12px] text-ink">
            {rank.rr} RR{rank.next && <span className="text-ink-muted"> · next {rank.next}</span>}
          </p>
        </div>
      </div>
      {!rank.radiant && (
        <div className="mt-5">
          <div
            className="grind-bar !h-2"
            role="progressbar"
            aria-label="Rank rating"
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={rank.rr}
          >
            <span style={{ width: pct + '%', background: rank.color }} />
          </div>
          <div className="mt-2 flex justify-between font-mono text-[10px] text-ink-muted">
            <span>0</span>
            <span>{rank.rrToNext} RR to go</span>
            <span>100</span>
          </div>
        </div>
      )}
      <dl className="mt-5 grid grid-cols-3 gap-3 border-t border-line/60 pt-4">
        <div>
          <dt className="text-[10px] text-ink-muted">WINS TO RANK UP</dt>
          <dd className="a-number mt-1 text-[20px] text-ink">{rank.winsToNext ?? '—'}</dd>
        </div>
        <div>
          <dt className="text-[10px] text-ink-muted">NET RR · LAST {rank.recentGames || '—'}</dt>
          <dd
            className={
              'a-number mt-1 text-[20px] ' + ((rank.recentNet ?? 0) >= 0 ? 'text-win' : 'text-warn')
            }
          >
            {rank.recentNet === null ? '—' : (rank.recentNet >= 0 ? '+' : '') + rank.recentNet}
          </dd>
        </div>
        <div>
          <dt className="text-[10px] text-ink-muted">AVG WIN / LOSS</dt>
          <dd className="a-number mt-1 text-[20px] text-ink">
            +{fmt(rank.avgWinRR)}
            <span className="text-ink-muted"> / {fmt(rank.avgLossRR)}</span>
          </dd>
        </div>
      </dl>
    </section>
  );
}

const roleTone: Record<string, string> = {
  Duelist: '#F16F63',
  Initiator: '#5CC8B4',
  Controller: '#9B8CF0',
  Sentinel: '#E6B84A',
  Unknown: '#A0ADBA',
};

export function AgentMasteryGrid({
  agents,
  art,
}: {
  agents: AgentMastery[];
  art: AssetIndex | null;
}) {
  if (!agents.length)
    return (
      <p className="mt-5 text-[12px] text-ink-muted">
        Agent mastery starts with your first recorded match.
      </p>
    );
  return (
    <div className="mt-5 grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
      {agents.slice(0, 6).map((a, i) => {
        const r = 21,
          c = 2 * Math.PI * r,
          face = agentArt(art, a.agent);
        const tone = face?.gradient[0]?.slice(0, 7) ?? roleTone[a.role];
        return (
          <article
            key={a.agent}
            className={'grind-agent' + (face?.portrait ? ' has-portrait' : '')}
            style={{ ['--role' as string]: tone }}
          >
            {face?.portrait && (
              <img
                src={face.portrait}
                alt=""
                aria-hidden="true"
                className="grind-portrait"
                draggable={false}
                loading="lazy"
                decoding="async"
                onError={(e) => {
                  e.currentTarget.style.display = 'none';
                }}
              />
            )}
            <div className="flex items-start justify-between gap-3">
              <div className="min-w-0">
                <p
                  className="flex items-center gap-1.5 text-[11px] font-medium"
                  style={{ color: tone }}
                >
                  <RoleMark role={a.role} art={art} size={13} />
                  {a.role}
                  {i === 0 && (
                    <span className="ml-1 rounded bg-line/70 px-1.5 py-px text-[9px] text-ink">
                      MAIN
                    </span>
                  )}
                </p>
                <p className="mt-1 truncate font-display text-[22px] font-semibold tracking-[-.02em] text-ink">
                  {a.agent}
                </p>
              </div>
              <div
                className="relative size-[52px] shrink-0"
                role="img"
                aria-label={`Mastery ${a.mastery.level}`}
              >
                <svg viewBox="0 0 52 52" className="size-full -rotate-90" aria-hidden="true">
                  <circle
                    cx="26"
                    cy="26"
                    r={r}
                    fill="none"
                    stroke="rgb(var(--color-line))"
                    strokeWidth="4"
                  />
                  <circle
                    cx="26"
                    cy="26"
                    r={r}
                    fill="none"
                    stroke={tone}
                    strokeWidth="4"
                    strokeLinecap="round"
                    strokeDasharray={`${c * a.mastery.progress} ${c}`}
                  />
                </svg>
                <span className="a-number absolute inset-0 flex items-center justify-center text-[15px] text-ink">
                  M{a.mastery.level}
                </span>
              </div>
            </div>
            <dl className="mt-4 grid grid-cols-4 gap-2 font-mono text-[11px]">
              {[
                ['GAMES', String(a.games)],
                ['WIN', fmt(a.winRate) + '%'],
                ['K/D', fmt(a.kd, 2)],
                ['ACS', fmt(a.acs)],
              ].map(([k, v]) => (
                <div key={k}>
                  <dt className="text-[9px] text-ink-muted">{k}</dt>
                  <dd className="mt-0.5 text-ink">{v}</dd>
                </div>
              ))}
            </dl>
            <p className="mt-3 text-[10px] text-ink-muted">
              {a.mastery.next === null
                ? 'Mastery maxed'
                : `${a.mastery.next - a.xp} XP to M${a.mastery.level + 1}`}
            </p>
          </article>
        );
      })}
    </div>
  );
}

export function RoleSplitBars({ roles, art }: { roles: RoleSplit[]; art: AssetIndex | null }) {
  return (
    <ul className="mt-5 space-y-3.5">
      {roles.map((r) => (
        <li key={r.role}>
          <div className="flex items-center justify-between text-[12px]">
            <span className="flex items-center gap-2 text-ink" style={{ color: roleTone[r.role] }}>
              <RoleMark role={r.role} art={art} size={14} />
              <span className="text-ink">{r.role}</span>
            </span>
            <span className="font-mono text-[11px] text-ink-muted">
              {r.games} games · {r.winRate === null ? '—' : fmt(r.winRate) + '% WR'} · score{' '}
              {fmt(r.score)}
            </span>
          </div>
          <div className="grind-bar mt-1.5">
            <span style={{ width: r.share * 100 + '%', background: roleTone[r.role] }} />
          </div>
        </li>
      ))}
    </ul>
  );
}

export function MapPoolTable({ maps, art }: { maps: MapPool[]; art: AssetIndex | null }) {
  if (!maps.length)
    return <p className="mt-5 text-[12px] text-ink-muted">Map pool fills in as you play.</p>;
  const best = [...maps].filter((m) => m.games >= 2).sort((a, b) => b.winRate - a.winRate)[0]?.map;
  const worst = [...maps].filter((m) => m.games >= 2).sort((a, b) => a.winRate - b.winRate)[0]?.map;
  return (
    <div className="mt-4 overflow-x-auto">
      <table className="w-full text-[12px]">
        <thead>
          <tr className="border-b border-white/[0.07] text-left text-[11.5px] text-ink-muted">
            <th className="py-2 font-medium">Map</th>
            <th className="font-medium">Win rate</th>
            <th className="text-right font-medium">Score</th>
            <th className="hidden text-right font-medium sm:table-cell">Best agent</th>
          </tr>
        </thead>
        <tbody className="divide-y divide-white/[0.06]">
          {maps.map((m) => {
            const banner = mapArt(art, m.map)?.banner;
            return (
              <tr key={m.map} className="transition-colors hover:bg-white/[0.025]">
                <td className="py-2.5 pr-3">
                  <div className="flex items-center gap-3">
                    {banner ? (
                      <img
                        src={banner}
                        alt=""
                        draggable={false}
                        loading="lazy"
                        decoding="async"
                        className="h-7 w-12 shrink-0 rounded border border-white/10 object-cover"
                        onError={(e) => {
                          e.currentTarget.style.display = 'none';
                        }}
                      />
                    ) : null}
                    <div>
                      <div className="flex items-center gap-2">
                        <span className="font-medium text-ink">{m.map}</span>
                        {m.map === best && best !== worst && (
                          <span className="rounded border border-win/25 bg-win/10 px-1.5 py-px text-[9px] font-semibold text-win">
                            BEST
                          </span>
                        )}
                        {m.map === worst && best !== worst && (
                          <span className="rounded border border-warn/30 bg-warn/10 px-1.5 py-px text-[9px] font-semibold text-warn">
                            FOCUS
                          </span>
                        )}
                      </div>
                      <span className="block font-mono text-[10px] tabular-nums text-ink-muted">
                        {m.wins}W-{m.games - m.wins}L
                      </span>
                    </div>
                  </div>
                </td>
                <td className="w-[40%] pr-4">
                  <div className="flex items-center gap-2.5">
                    <div className="h-1.5 flex-1 overflow-hidden rounded-full bg-white/[0.08]">
                      <div
                        className={
                          'h-full rounded-full ' + (m.winRate >= 50 ? 'bg-win/85' : 'bg-loss/80')
                        }
                        style={{ width: `${Math.max(4, m.winRate)}%` }}
                      />
                    </div>
                    <span
                      className={
                        'w-10 text-right font-mono text-[11px] font-semibold tabular-nums ' +
                        (m.winRate >= 50 ? 'text-win' : 'text-loss')
                      }
                    >
                      {fmt(m.winRate)}%
                    </span>
                  </div>
                </td>
                <td className="text-right font-mono tabular-nums text-ink">{fmt(m.score)}</td>
                <td className="hidden text-right text-ink-muted sm:table-cell">
                  <span className="inline-flex items-center gap-2">
                    {m.topAgent ?? '—'}
                    {m.topAgent && <AgentFace agent={m.topAgent} art={art} size={24} />}
                  </span>
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
