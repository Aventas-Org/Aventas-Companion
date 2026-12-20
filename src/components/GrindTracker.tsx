import { useEffect, useState, type ReactNode } from 'react';
import type {
  AgentMastery,
  MapPool,
  Mission,
  RankProgress,
  RoleSplit,
  ScoredMatch,
  LevelState,
} from '../services/grind.d.mts';
import { RANK_TIERS } from '../services/grind.mjs';
import type { AssetIndex } from '../services/valorant-assets.d.mts';
import { agentArt, mapArt, rankArt } from '../services/valorant-assets.mjs';
import { AgentFace, RankBadge, RankEmblem, RoleMark } from './ValorantGrind';

const fmt = (v: number | null | undefined, d = 0) =>
  typeof v === 'number' && Number.isFinite(v) ? v.toFixed(d) : '—';
const avg = (a: number[]) => (a.length ? a.reduce((s, v) => s + v, 0) / a.length : null);

function formatQueue(mode: string | null | undefined): string {
  if (!mode) return 'Competitive';
  const clean = mode.trim();
  if (!clean) return 'Competitive';
  return clean.charAt(0).toUpperCase() + clean.slice(1);
}

function statQualityTone(label: string, val: number | null): 'text-win' | 'text-loss' | 'text-ink' {
  if (val === null) return 'text-ink';
  switch (label) {
    case 'Win %':
      return val >= 52 ? 'text-win' : val < 48 ? 'text-loss' : 'text-ink';
    case 'K/D':
      return val >= 1.15 ? 'text-win' : val < 0.9 ? 'text-loss' : 'text-ink';
    case 'ACS':
      return val >= 225 ? 'text-win' : val < 175 ? 'text-loss' : 'text-ink';
    case 'HS %':
      return val >= 24 ? 'text-win' : val < 15 ? 'text-loss' : 'text-ink';
    case 'ADR':
      return val >= 145 ? 'text-win' : val < 115 ? 'text-loss' : 'text-ink';
    default:
      return 'text-ink';
  }
}

function rankLadderSteps(rank: RankProgress): string[] {
  if (rank.radiant) return [rank.label];
  const steps = [rank.label];
  if (rank.next) steps.push(rank.next);
  if (rank.division === 1 && rank.index < RANK_TIERS.length - 1) {
    steps.push(`${rank.tier} 3`);
  } else if (rank.division === 2 && rank.index < RANK_TIERS.length - 1) {
    steps.push(
      rank.index === RANK_TIERS.length - 2 ? 'Radiant' : `${RANK_TIERS[rank.index + 1].tier} 1`,
    );
  } else if (rank.division === 3 && rank.index < RANK_TIERS.length - 2) {
    steps.push(`${RANK_TIERS[rank.index + 1].tier} 2`);
  }
  return steps;
}

/** Core stats over a slice of matches, the numbers every tracker leads with. */
export function coreStats(list: ScoredMatch[]) {
  const k = list.reduce((s, m) => s + m.kills, 0),
    d = list.reduce((s, m) => s + m.deaths, 0);
  const nums = (f: (m: ScoredMatch) => number | null) =>
    list.map(f).filter((v): v is number => typeof v === 'number');
  return {
    games: list.length,
    wins: list.filter((m) => m.result === 'victory').length,
    losses: list.filter((m) => m.result === 'defeat').length,
    winRate: list.length
      ? (list.filter((m) => m.result === 'victory').length / list.length) * 100
      : null,
    kd: list.length ? k / Math.max(1, d) : null,
    acs: avg(nums((m) => m.acs)),
    hs: avg(nums((m) => m.headshotPercent)),
    adr: avg(nums((m) => m.adr)),
  };
}

function Delta({
  now,
  before,
  digits = 0,
  suffix = '',
}: {
  now: number | null;
  before: number | null;
  digits?: number;
  suffix?: string;
}) {
  if (now === null || before === null) return <span className="text-ink-muted">—</span>;
  const d = now - before;
  if (Math.abs(d) < 10 ** -digits / 2) return <span className="text-ink-muted">even vs prev</span>;
  return (
    <span className={d > 0 ? 'text-win' : 'text-loss'}>
      {d > 0 ? '▲' : '▼'} {Math.abs(d).toFixed(digits)}
      {suffix}
    </span>
  );
}

export interface PeakRankInfo {
  tier: string;
  division: number;
  radiant?: boolean;
  when?: string | null;
}

/** Authoritative Career & Rank Hero: Rank crest + RR progress + Peak Rank + 5-stat grid + faded right splash art. */
export function PlayerBanner({
  name,
  tag,
  rank,
  peak,
  level,
  history,
  topAgent,
  art,
  badge,
  accent,
}: {
  name: string;
  tag: string | null;
  rank: RankProgress | null;
  peak?: PeakRankInfo | null;
  level: LevelState;
  history: ScoredMatch[];
  topAgent: string | null;
  art: AssetIndex | null;
  badge?: ReactNode;
  accent?: string;
}) {
  const cur = coreStats(history.slice(0, 20)),
    prev = coreStats(history.slice(20, 40));
  const splash = agentArt(art, topAgent)?.portrait ?? null;
  const tier = rank ? rankArt(art, rank) : null;
  const [rankImgFailed, setRankImgFailed] = useState(false);
  useEffect(() => {
    setRankImgFailed(false);
  }, [tier?.icon]);
  const ladder = rank ? rankLadderSteps(rank) : [];
  const stats: Array<[string, number | null, number | null, number, string]> = [
    ['Win %', cur.winRate, prev.winRate, 0, '%'],
    ['K/D', cur.kd, prev.kd, 2, ''],
    ['ACS', cur.acs, prev.acs, 0, ''],
    ['HS %', cur.hs, prev.hs, 0, '%'],
    ['ADR', cur.adr, prev.adr, 0, ''],
  ];

  return (
    <section
      className="hud-panel relative overflow-hidden px-7 py-6"
      style={rank ? { ['--rank-color' as string]: rank.color } : undefined}
      aria-label="Career and rank overview"
    >
      {/* Top-left rank accent hairline */}
      <div
        className="pointer-events-none absolute left-0 top-0 z-10 h-[3px] w-28"
        style={{ background: rank?.color ?? accent ?? 'rgb(var(--color-accent))' }}
        aria-hidden="true"
      />

      {/* Right-side faded agent splash behind gradient mask so it never collides with text */}
      {splash && (
        <div
          className="pointer-events-none absolute inset-y-0 right-0 z-0 w-[260px] overflow-hidden sm:w-[340px]"
          aria-hidden="true"
        >
          <img
            src={splash}
            alt=""
            draggable={false}
            loading="lazy"
            decoding="async"
            className="h-full w-full scale-110 object-cover object-top opacity-[0.3]"
            style={{
              WebkitMaskImage:
                'linear-gradient(90deg, transparent 0%, rgba(0,0,0,0.45) 45%, #000 100%)',
              maskImage: 'linear-gradient(90deg, transparent 0%, rgba(0,0,0,0.45) 45%, #000 100%)',
            }}
            onError={(e) => {
              e.currentTarget.style.display = 'none';
            }}
          />
          <div className="absolute inset-0 bg-gradient-to-r from-panel via-panel/50 to-transparent" />
        </div>
      )}

      <div className="relative z-10 grid items-center gap-x-8 gap-y-6 lg:grid-cols-[auto_1fr]">
        {/* Left: Rank crest + Tier/Division + RR bar + Peak Rank */}
        <div className="flex items-center gap-4 sm:gap-5">
          {tier?.icon && !rankImgFailed ? (
            <img
              src={tier.icon}
              alt={rank?.label ?? ''}
              width={104}
              height={104}
              loading="lazy"
              decoding="async"
              className="size-[104px] shrink-0 object-contain drop-shadow-[0_6px_16px_rgba(0,0,0,0.5)]"
              draggable={false}
              onError={() => setRankImgFailed(true)}
            />
          ) : rank ? (
            <RankEmblem
              index={rank.index}
              division={rank.division}
              radiant={rank.radiant}
              size={104}
            />
          ) : (
            <div className="size-[104px] shrink-0 rounded-full border border-white/10 bg-app/50" />
          )}

          <div className="min-w-0">
            <div className="flex flex-wrap items-center gap-2">
              <span className="hud-label">
                {name}
                {tag && <span className="text-ink-muted/70">#{tag}</span>}
              </span>
              {badge}
              {peak && (
                <span className="inline-flex items-center gap-1.5 rounded-none border border-white/[0.08] bg-app/60 px-2 py-0.5 text-[11px] text-ink-muted">
                  <span className="text-[11.5px] text-ink-muted/80">Peak</span>
                  <RankBadge
                    rank={{ tier: peak.tier, division: peak.division, radiant: peak.radiant }}
                    art={art}
                    size="sm"
                    className="!border-0 !bg-transparent !p-0 !shadow-none"
                  />
                  {peak.when && <span className="text-[10px] text-ink-muted/70">{peak.when}</span>}
                </span>
              )}
            </div>

            <div className="mt-1 flex flex-wrap items-baseline gap-2.5">
              <p
                className="font-display text-[44px] font-bold uppercase leading-[0.9] tracking-[0.01em] sm:text-[56px]"
                style={{ color: rank?.color }}
              >
                {rank ? rank.label : 'Unranked'}
              </p>
              {rank && rank.recentNet !== null && (
                <span
                  className={
                    'border px-2 py-0.5 font-display text-[14px] font-semibold uppercase tracking-[0.06em] tabular-nums ' +
                    (rank.recentNet >= 0
                      ? 'border-win/25 bg-win/10 text-win'
                      : 'border-loss/25 bg-loss/10 text-loss')
                  }
                >
                  {rank.recentNet >= 0 ? '+' : ''}
                  {rank.recentNet} RR ({rank.recentGames}G)
                </span>
              )}
            </div>

            {rank && (
              <div className="mt-2.5 space-y-2">
                <div className="flex flex-wrap items-center gap-2.5">
                  <div
                    className="h-1.5 w-[220px] overflow-hidden bg-white/[0.08]"
                    role="progressbar"
                    aria-label="Rank rating"
                    aria-valuemin={0}
                    aria-valuemax={100}
                    aria-valuenow={rank.rr}
                  >
                    <div
                      className="a-meter-fill h-full"
                      style={{
                        width: `${rank.radiant ? 100 : rank.rr}%`,
                        background: rank.color,
                      }}
                    />
                  </div>
                  <span className="font-display text-[18px] font-semibold tabular-nums text-ink">
                    {rank.rr} RR
                  </span>
                  {rank.rrToNext !== null && (
                    <span className="text-[11px] tabular-nums text-ink-muted">
                      {rank.rrToNext} RR to {rank.next ?? 'rank up'}
                    </span>
                  )}
                </div>

                {ladder.length > 1 && (
                  <div
                    className="flex flex-wrap items-center gap-1.5 text-[11px]"
                    aria-label="Rank progression"
                  >
                    {ladder.map((step, idx) => (
                      <span key={step} className="inline-flex items-center gap-1.5">
                        {idx > 0 && (
                          <span className="text-ink-muted/50" aria-hidden="true">
                            →
                          </span>
                        )}
                        <span
                          className={'av-ladder-step ' + (idx === 0 ? 'is-current' : '')}
                          style={
                            idx === 0
                              ? {
                                  color: rank.color,
                                  borderColor: `color-mix(in srgb, ${rank.color} 45%, transparent)`,
                                }
                              : undefined
                          }
                        >
                          {step}
                        </span>
                      </span>
                    ))}
                  </div>
                )}
              </div>
            )}
          </div>
        </div>

        {/* Center: Clean 5-stat grid with tabular numerals & subtle quality coloring */}
        <dl className="grid grid-cols-2 sm:grid-cols-5 lg:border-l lg:border-white/[0.07]">
          {stats.map(([label, v, p, d, s]) => (
            <div
              key={label}
              className="hud-stat px-5 py-2 [&+&]:border-l [&+&]:border-white/[0.07]"
            >
              <dt className="hud-label">{label}</dt>
              <dd className={'hud-stat-value ' + statQualityTone(label, v)}>
                {fmt(v, d)}
                {s && <span className="hud-stat-unit">{s}</span>}
              </dd>
              {prev.games > 0 && (
                <dd className="mt-1.5 text-[11px] tabular-nums">
                  <Delta now={v} before={p} digits={d} suffix={s} />
                </dd>
              )}
            </div>
          ))}
        </dl>
      </div>

      {/* Bottom meta bar: Level, XP, W/L, sample window */}
      <div className="relative z-10 mt-5 flex flex-wrap items-center gap-3 border-t border-white/[0.06] pt-3.5 text-[12px] text-ink-muted">
        <span className="font-display text-[16px] font-semibold uppercase tracking-[0.08em] text-ink">
          Level {level.level}
        </span>
        <div className="h-1 w-[160px] overflow-hidden bg-white/[0.08]">
          <div
            className="h-full bg-accent"
            style={{ width: `${level.progress * 100}%`, background: accent }}
          />
        </div>
        <span className="font-mono text-[11px] tabular-nums">
          {level.into}/{level.needed} XP
        </span>
        {cur.games > 0 && (
          <span className="font-mono text-[12px] tabular-nums text-ink-muted">
            · <span className="text-win">{cur.wins}W</span>{' '}
            <span className="text-loss">{cur.losses}L</span>
          </span>
        )}
        <span className="ml-auto text-[11px] text-ink-muted">
          Last {cur.games} games{prev.games ? ` · vs prev ${prev.games}` : ''}
        </span>
      </div>
    </section>
  );
}

/** Last results as plain win/loss blocks. */
export function FormStrip({ list }: { list: ScoredMatch[] }) {
  const last = list.slice(0, 20).reverse();
  const w = last.filter((m) => m.result === 'victory').length;
  return (
    <div
      className="flex items-center gap-3"
      aria-label={`Last ${last.length}: ${w} wins, ${last.length - w} losses`}
    >
      <div className="flex gap-[3px]">
        {last.map((m) => (
          <span
            key={m.id}
            title={`${m.result === 'victory' ? 'Win' : m.result === 'draw' ? 'Draw' : 'Loss'} · ${m.agent ?? ''} ${m.map ?? ''}`}
            className={
              'h-6 w-2 -skew-x-12 ' +
              (m.result === 'victory'
                ? 'bg-win'
                : m.result === 'draw'
                  ? 'bg-ink-muted/40'
                  : 'bg-loss/80')
            }
          />
        ))}
      </div>
      <span className="font-display text-[16px] font-semibold tabular-nums text-ink">
        {w}W {last.length - w}L
      </span>
    </div>
  );
}

/** Tracker.gg-style match history rows: 3px outcome bar, 44px AgentFace, Map+Queue+Time, K/D/A, K/D, ACS, HS%, RR pill, Score/MVP. */
export function MatchHistory({
  list,
  art,
  onOpen,
}: {
  list: ScoredMatch[];
  art: AssetIndex | null;
  onOpen: (id: string) => void;
}) {
  const byDay = new Map<string, ScoredMatch[]>();
  for (const m of list) {
    const key = new Date(m.playedAt).toLocaleDateString(undefined, {
      weekday: 'long',
      day: 'numeric',
      month: 'long',
    });
    byDay.set(key, [...(byDay.get(key) ?? []), m]);
  }
  return (
    <div className="space-y-5">
      {[...byDay].map(([day, ms]) => {
        const w = ms.filter((m) => m.result === 'victory').length;
        const rr = ms.reduce((s, m) => s + (m.rrChange ?? 0), 0);
        const hasRR = ms.some((m) => m.rrChange !== null);
        return (
          <div key={day}>
            <div className="mb-2 flex items-baseline justify-between px-1 text-[12px]">
              <span className="hud-label !text-ink">{day}</span>
              <span className="font-display text-[14px] font-semibold uppercase tracking-[0.06em] tabular-nums text-ink-muted">
                {w}W {ms.length - w}L
                {hasRR && (
                  <>
                    {' '}
                    ·{' '}
                    <span className={rr >= 0 ? 'text-win' : 'text-loss'}>
                      {rr >= 0 ? '+' : ''}
                      {rr} RR
                    </span>
                  </>
                )}
              </span>
            </div>
            <ol className="space-y-1">
              {ms.map((m) => {
                const win = m.result === 'victory';
                const draw = m.result === 'draw';
                const kd = m.kills / Math.max(1, m.deaths);
                const isMvp = m.grade === 'S' || m.score >= 85;
                const banner = mapArt(art, m.map)?.banner;

                return (
                  <li key={m.id} className="cv-auto">
                    <button
                      type="button"
                      onClick={() => onOpen(m.id)}
                      className={
                        'group relative grid w-full grid-cols-[44px_minmax(0,1fr)_auto] items-center gap-x-4 gap-y-2 overflow-hidden border border-white/[0.07] bg-panel/90 py-3 pl-5 pr-4 [clip-path:polygon(0_0,100%_0,100%_calc(100%-10px),calc(100%-10px)_100%,0_100%)] text-left transition-colors hover:border-white/[0.16] hover:bg-white/[0.03] md:grid-cols-[44px_minmax(110px,1fr)_96px_100px_48px_44px_76px_58px] 2xl:grid-cols-[44px_minmax(130px,1fr)_96px_104px_52px_48px_48px_76px_62px]'
                      }
                    >
                      {/* 3px left outcome bar */}
                      <span
                        className={
                          'absolute inset-y-0 left-0 w-[4px] ' +
                          (win ? 'bg-win' : draw ? 'bg-ink-muted/40' : 'bg-loss')
                        }
                        aria-hidden="true"
                      />

                      {/* Subtle map banner watermark on right */}
                      {banner && (
                        <img
                          src={banner}
                          alt=""
                          draggable={false}
                          loading="lazy"
                          decoding="async"
                          className="pointer-events-none absolute inset-y-0 right-0 z-0 h-full w-[42%] object-cover opacity-[0.10] transition-opacity group-hover:opacity-[0.18]"
                          style={{
                            WebkitMaskImage: 'linear-gradient(90deg, transparent 0%, #000 75%)',
                            maskImage: 'linear-gradient(90deg, transparent 0%, #000 75%)',
                          }}
                          onError={(e) => {
                            e.currentTarget.style.display = 'none';
                          }}
                        />
                      )}

                      {/* 44px AgentFace */}
                      <div className="relative z-10">
                        <AgentFace agent={m.agent} art={art} size={44} />
                      </div>

                      {/* Map + Queue + Time */}
                      <div className="relative z-10 min-w-0">
                        <div className="flex items-center gap-2">
                          <span className="truncate font-display text-[18px] font-bold uppercase tracking-[0.04em] text-ink">
                            {m.map ?? 'Unknown map'}
                          </span>
                          <span className="hidden border border-white/[0.1] px-1.5 py-px font-display text-[10.5px] font-semibold uppercase tracking-[0.1em] text-ink-muted 2xl:inline-block">
                            {formatQueue(m.mode)}
                          </span>
                        </div>
                        <p className="mt-0.5 truncate text-[11px] text-ink-muted">
                          {m.agent ?? 'Agent'} ·{' '}
                          {new Date(m.playedAt).toLocaleTimeString(undefined, {
                            hour: '2-digit',
                            minute: '2-digit',
                          })}
                        </p>
                      </div>

                      {/* Outcome */}
                      <div className="relative z-10 hidden md:block">
                        <p
                          className={
                            'hud-result ' +
                            (win ? 'text-win' : draw ? 'text-ink-muted' : 'text-loss')
                          }
                        >
                          {win ? 'Victory' : draw ? 'Draw' : 'Defeat'}
                        </p>
                        <p className="mt-1 font-display text-[10.5px] font-semibold uppercase tracking-[0.12em] text-ink-muted">
                          Result
                        </p>
                      </div>

                      {/* K / D / A */}
                      <div className="relative z-10 hidden md:block">
                        <p className="font-display text-[19px] font-semibold leading-none tabular-nums text-ink">
                          {m.kills}
                          <span className="text-ink-muted/60"> / </span>
                          <span className="text-loss/90">{m.deaths}</span>
                          <span className="text-ink-muted/60"> / </span>
                          {m.assists}
                        </p>
                        <p className="mt-1 font-display text-[10.5px] font-semibold uppercase tracking-[0.12em] text-ink-muted">
                          K / D / A
                        </p>
                      </div>

                      {/* Color-coded K/D */}
                      <div className="relative z-10 hidden md:block">
                        <p
                          className={
                            'font-display text-[19px] font-semibold leading-none tabular-nums ' +
                            (kd >= 1.2 ? 'text-win' : kd < 0.9 ? 'text-loss' : 'text-ink')
                          }
                        >
                          {fmt(kd, 2)}
                        </p>
                        <p className="mt-1 font-display text-[10.5px] font-semibold uppercase tracking-[0.12em] text-ink-muted">
                          K/D
                        </p>
                      </div>

                      {/* ACS */}
                      <div className="relative z-10 hidden md:block">
                        <p className="font-display text-[19px] font-semibold leading-none tabular-nums text-ink">
                          {fmt(m.acs)}
                        </p>
                        <p className="mt-1 font-display text-[10.5px] font-semibold uppercase tracking-[0.12em] text-ink-muted">
                          ACS
                        </p>
                      </div>

                      {/* HS% */}
                      <div className="relative z-10 hidden 2xl:block">
                        <p className="font-display text-[19px] font-semibold leading-none tabular-nums text-ink">
                          {fmt(m.headshotPercent)}%
                        </p>
                        <p className="mt-1 font-display text-[10.5px] font-semibold uppercase tracking-[0.12em] text-ink-muted">
                          HS%
                        </p>
                      </div>

                      {/* RR delta pill */}
                      <div className="relative z-10 flex justify-end">
                        {m.rrChange !== null ? (
                          <span
                            className={
                              'whitespace-nowrap border px-1.5 py-0.5 font-display text-[13.5px] font-semibold uppercase tracking-[0.04em] tabular-nums ' +
                              (m.rrChange >= 0
                                ? 'border-win/25 bg-win/10 text-win'
                                : 'border-loss/25 bg-loss/10 text-loss')
                            }
                          >
                            {m.rrChange >= 0 ? '+' : ''}
                            {m.rrChange} RR
                          </span>
                        ) : (
                          <span className="font-mono text-[12px] text-ink-muted">—</span>
                        )}
                      </div>

                      {/* Score / MVP tag */}
                      <div className="relative z-10 hidden text-right md:block">
                        <div className="inline-flex items-center justify-end gap-1.5">
                          <span className="font-display text-[19px] font-semibold leading-none tabular-nums text-ink">
                            {m.score}
                          </span>
                          <span
                            className={
                              'px-1 py-px font-display text-[10.5px] font-bold uppercase tracking-[0.08em] ' +
                              (isMvp
                                ? 'border border-accent/35 bg-accent/15 text-accent'
                                : 'bg-white/[0.06] text-ink-muted')
                            }
                          >
                            {isMvp ? 'MVP' : m.grade}
                          </span>
                        </div>
                        <p className="mt-1 font-display text-[10.5px] font-semibold uppercase tracking-[0.12em] text-ink-muted">
                          Score
                        </p>
                      </div>
                    </button>
                  </li>
                );
              })}
            </ol>
          </div>
        );
      })}
    </div>
  );
}

export function Rail({
  title,
  action,
  children,
}: {
  title: string;
  action?: ReactNode;
  children: ReactNode;
}) {
  return (
    <section className="hud-panel p-5">
      <div className="mb-4 flex items-baseline justify-between">
        <h2 className="font-display text-[18px] font-bold uppercase tracking-[0.06em] text-ink">
          {title}
        </h2>
        {action && <span className="hud-label !text-[11px]">{action}</span>}
      </div>
      {children}
    </section>
  );
}

export function TopAgents({ agents, art }: { agents: AgentMastery[]; art: AssetIndex | null }) {
  return (
    <ul className="space-y-1.5">
      {agents.slice(0, 5).map((a) => (
        <li
          key={a.agent}
          className="grid grid-cols-[32px_minmax(0,1fr)_auto_auto_auto] items-center gap-2.5 rounded-none px-2 py-1.5 transition-colors hover:bg-white/[0.04]"
        >
          <AgentFace agent={a.agent} art={art} size={32} />
          <div className="min-w-0">
            <p className="truncate font-display text-[16px] font-semibold uppercase tracking-[0.04em] text-ink">
              {a.agent}
            </p>
            <div className="mt-1 flex items-center gap-2">
              <span className="shrink-0 text-[10px] tabular-nums text-ink-muted">{a.games}G</span>
              <div className="h-1 flex-1 overflow-hidden bg-white/[0.08]">
                <div
                  className={
                    'h-full rounded-full ' + (a.winRate >= 50 ? 'bg-win/85' : 'bg-loss/75')
                  }
                  style={{ width: `${Math.max(4, Math.min(100, a.winRate))}%` }}
                />
              </div>
            </div>
          </div>
          <p
            className={
              'w-[40px] text-right font-display text-[16px] font-semibold tabular-nums ' +
              (a.winRate >= 50 ? 'text-win' : 'text-loss')
            }
          >
            {fmt(a.winRate)}%
            <span className="block font-display text-[9.5px] font-semibold uppercase tracking-[0.1em] text-ink-muted">
              WIN
            </span>
          </p>
          <p className="w-[36px] text-right font-display text-[16px] font-semibold tabular-nums text-ink">
            {fmt(a.kd, 2)}
            <span className="block font-display text-[9.5px] font-semibold uppercase tracking-[0.1em] text-ink-muted">
              K/D
            </span>
          </p>
          <p className="w-[34px] text-right font-display text-[16px] font-semibold tabular-nums text-ink">
            {fmt(a.acs)}
            <span className="block font-display text-[9.5px] font-semibold uppercase tracking-[0.1em] text-ink-muted">
              ACS
            </span>
          </p>
        </li>
      ))}
    </ul>
  );
}

export function MapList({ maps, art = null }: { maps: MapPool[]; art?: AssetIndex | null }) {
  return (
    <ul className="space-y-2">
      {maps.slice(0, 7).map((m) => {
        const banner = mapArt(art, m.map)?.banner;
        return (
          <li
            key={m.map}
            className="flex items-center gap-3 rounded-none px-2 py-1.5 transition-colors hover:bg-white/[0.04]"
          >
            {banner ? (
              <img
                src={banner}
                alt=""
                draggable={false}
                loading="lazy"
                decoding="async"
                className="h-7 w-11 shrink-0 rounded border border-white/10 object-cover"
                onError={(e) => {
                  e.currentTarget.style.display = 'none';
                }}
              />
            ) : (
              <span className="flex h-7 w-11 shrink-0 items-center justify-center rounded border border-white/10 bg-app/60 text-[10px] font-semibold text-ink-muted">
                {m.map.slice(0, 3).toUpperCase()}
              </span>
            )}
            <div className="min-w-0 flex-1">
              <div className="flex items-baseline justify-between text-[12px]">
                <span className="truncate font-medium text-ink">{m.map}</span>
                <span className="font-mono tabular-nums text-ink-muted">
                  <span
                    className={
                      m.winRate >= 50 ? 'font-semibold text-win' : 'font-semibold text-loss'
                    }
                  >
                    {fmt(m.winRate)}%
                  </span>{' '}
                  · {m.wins}W-{m.games - m.wins}L
                </span>
              </div>
              <div className="mt-1.5 h-1 overflow-hidden bg-white/[0.08]">
                <div
                  className={
                    'h-full rounded-full transition-[width] duration-300 ' +
                    (m.winRate >= 50 ? 'bg-win/80' : 'bg-loss/75')
                  }
                  style={{ width: `${Math.max(4, m.winRate)}%` }}
                />
              </div>
            </div>
          </li>
        );
      })}
    </ul>
  );
}

export function MissionList({ missions }: { missions: Mission[] }) {
  return (
    <ul className="space-y-3">
      {missions.map((m) => (
        <li key={m.id}>
          <div className="flex items-baseline justify-between gap-3 text-[12px]">
            <span
              className={
                m.done ? 'text-ink-muted line-through decoration-ink-muted/50' : 'text-ink'
              }
            >
              {m.title}
            </span>
            <span className="shrink-0 font-mono text-[11px] tabular-nums text-ink-muted">
              {Math.min(m.value, m.target)}/{m.target}
            </span>
          </div>
          <div className="mt-1.5 h-1 overflow-hidden bg-white/[0.08]">
            <div
              className={'h-full rounded-full ' + (m.done ? 'bg-win/80' : 'bg-accent')}
              style={{ width: `${Math.min(100, (m.value / m.target) * 100)}%` }}
            />
          </div>
        </li>
      ))}
    </ul>
  );
}

export function RoleList({ roles, art }: { roles: RoleSplit[]; art: AssetIndex | null }) {
  return (
    <ul className="space-y-2.5">
      {roles
        .filter((r) => r.games)
        .map((r) => (
          <li key={r.role}>
            <div className="flex items-center justify-between text-[12px]">
              <span className="flex items-center gap-2 font-medium text-ink">
                <RoleMark role={r.role} art={art} size={14} />
                {r.role}
              </span>
              <span className="font-mono tabular-nums text-ink-muted">
                {r.games}G ·{' '}
                <span className={(r.winRate ?? 0) >= 50 ? 'text-win' : 'text-loss'}>
                  {fmt(r.winRate)}%
                </span>
              </span>
            </div>
            <div className="mt-1.5 h-1 overflow-hidden bg-white/[0.08]">
              <div
                className="h-full rounded-full bg-ink-muted/45"
                style={{ width: `${Math.max(4, r.share * 100)}%` }}
              />
            </div>
          </li>
        ))}
    </ul>
  );
}
