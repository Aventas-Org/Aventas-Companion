import { useEffect, useMemo, useState } from 'react';
import { useValorantAssets } from '../hooks/useValorantAssets';
import type { AgentArt, AssetIndex, MapArt, WeaponArt } from '../services/valorant-assets.d.mts';
import { rankArt } from '../services/valorant-assets.mjs';
import { RANK_TIERS, ROLES } from '../services/grind.mjs';
import { getLayoutMaps, getMapLayout } from '../services/mapLayouts';
import { AgentFace, RankBadge, RankEmblem, RoleMark } from '../components/ValorantGrind';
import { MapHeatmap } from '../components/MapHeatmap';
import {
  EmptyWorkspace,
  PageHeader,
  SectionHeading,
  Signal,
  WorkspaceTabs,
} from '../components/WorkspaceUI';

type CodexTab = 'weapons' | 'agents' | 'maps' | 'ranks';

const CODEX_TABS: ReadonlyArray<{ id: CodexTab; name: string }> = [
  { id: 'weapons', name: 'Weapons' },
  { id: 'agents', name: 'Agents' },
  { id: 'maps', name: 'Maps' },
  { id: 'ranks', name: 'Ranks' },
];

const WEAPON_CATEGORIES = [
  'All',
  'Rifle',
  'Sniper',
  'SMG',
  'Shotgun',
  'Sidearm',
  'Heavy',
  'Melee',
] as const;

const AGENT_ROLES = ['All', ...ROLES] as const;

const ABILITY_KEY_MAP: Record<string, string> = {
  Ability1: 'Q',
  Ability2: 'E',
  Grenade: 'C',
  Ultimate: 'X',
  Passive: 'P',
};

function formatAbilitySlot(slot: string): string {
  return ABILITY_KEY_MAP[slot] ?? slot.slice(0, 1).toUpperCase();
}

function WeaponSilhouette() {
  return (
    <svg
      viewBox="0 0 96 32"
      width={84}
      height={28}
      fill="none"
      stroke="currentColor"
      strokeWidth={1.6}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      className="text-ink-muted/60"
    >
      <path d="M8 14h54l8-4h16v5h-10l-4 5h-14l-3 7h-7l2-7H26l-5 6h-8l3-7H8z" />
      <path d="M40 19v6h7v-6" />
    </svg>
  );
}

function WeaponCard({ weapon }: { weapon: WeaponArt }) {
  const artSrc = weapon.killStreamIcon || weapon.icon;
  const [imgFailed, setImgFailed] = useState(false);

  useEffect(() => {
    setImgFailed(false);
  }, [artSrc]);

  const categoryLabel = weapon.category || 'Weapon';
  const costLabel = weapon.cost > 0 ? `${weapon.cost.toLocaleString()} CR` : 'Free';

  return (
    <article className="workspace-panel flex flex-col justify-between gap-4 p-4 transition-colors hover:border-accent/40">
      <div className="flex items-start justify-between gap-3">
        <div className="min-w-0">
          <h3 className="truncate font-display text-[16px] font-semibold tracking-[-.02em] text-ink">
            {weapon.name}
          </h3>
          <div className="mt-1 flex flex-wrap items-center gap-1.5">
            <span className="a-chip text-[10px]">{categoryLabel}</span>
            <span className="a-chip border-info/30 text-[10px] text-info">{costLabel}</span>
          </div>
        </div>
      </div>

      <div className="flex h-20 items-center justify-center rounded-[8px] border border-line/70 bg-app/60 px-4 py-2">
        {artSrc && !imgFailed ? (
          <img
            src={artSrc}
            alt={weapon.name}
            loading="lazy"
            draggable={false}
            onError={() => setImgFailed(true)}
            className="max-h-14 w-auto max-w-full object-contain drop-shadow-[0_4px_10px_rgba(0,0,0,0.35)]"
          />
        ) : (
          <WeaponSilhouette />
        )}
      </div>

      <dl className="grid grid-cols-3 gap-2 rounded-[8px] border border-line/60 bg-app/45 px-3 py-2 text-[11px]">
        <div>
          <dt className="text-[10px] uppercase tracking-[.08em] text-ink-muted">Fire rate</dt>
          <dd className="a-number mt-0.5 text-[13px] font-semibold text-ink">
            {weapon.fireRate !== null ? `${weapon.fireRate.toFixed(1)}/s` : '—'}
          </dd>
        </div>
        <div>
          <dt className="text-[10px] uppercase tracking-[.08em] text-ink-muted">Magazine</dt>
          <dd className="a-number mt-0.5 text-[13px] font-semibold text-ink">
            {weapon.magazineSize !== null ? weapon.magazineSize : '—'}
          </dd>
        </div>
        <div>
          <dt className="text-[10px] uppercase tracking-[.08em] text-ink-muted">Reload</dt>
          <dd className="a-number mt-0.5 text-[13px] font-semibold text-ink">
            {weapon.reloadTimeSeconds !== null ? `${weapon.reloadTimeSeconds.toFixed(2)}s` : '—'}
          </dd>
        </div>
      </dl>

      {weapon.damageRanges.length > 0 ? (
        <div className="space-y-1.5">
          <p className="text-[10px] font-semibold uppercase tracking-[.08em] text-ink-muted">
            Damage ranges (Head / Body / Leg)
          </p>
          <div className="space-y-1">
            {weapon.damageRanges.map((range, idx) => (
              <div
                key={`${range.rangeStartMeters}-${range.rangeEndMeters}-${idx}`}
                className="flex items-center justify-between rounded-[6px] border border-line/50 bg-app/35 px-2.5 py-1 text-[11px]"
              >
                <span className="font-mono text-ink-muted">
                  {range.rangeStartMeters}–{range.rangeEndMeters}m
                </span>
                <span className="a-number flex items-center gap-1.5 font-semibold">
                  <span className="text-win">{Math.round(range.headDamage)}</span>
                  <span className="text-ink-muted">/</span>
                  <span className="text-accent-ink">{Math.round(range.bodyDamage)}</span>
                  <span className="text-ink-muted">/</span>
                  <span className="text-ink-muted">{Math.round(range.legDamage)}</span>
                </span>
              </div>
            ))}
          </div>
        </div>
      ) : (
        <p className="text-[11px] text-ink-muted">No ballistic damage profile.</p>
      )}
    </article>
  );
}

function WeaponsTab({ assets }: { assets: AssetIndex | null }) {
  const [category, setCategory] = useState<string>('All');
  const [query, setQuery] = useState('');

  const allWeapons = useMemo(() => {
    if (!assets?.weapons) return [];
    const unique = new Map<string, WeaponArt>();
    for (const w of Object.values(assets.weapons)) {
      if (w?.name && !unique.has(w.name)) unique.set(w.name, w);
    }
    return [...unique.values()].sort((a, b) => a.cost - b.cost || a.name.localeCompare(b.name));
  }, [assets]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return allWeapons.filter((w) => {
      if (category !== 'All' && (w.category ?? '').toLowerCase() !== category.toLowerCase()) {
        return false;
      }
      if (!q) return true;
      return w.name.toLowerCase().includes(q) || (w.category ?? '').toLowerCase().includes(q);
    });
  }, [allWeapons, category, query]);

  if (!assets || allWeapons.length === 0) {
    return (
      <EmptyWorkspace
        kicker="Arsenal offline"
        title="Weapon catalog unavailable"
        detail="Live weapon stats and gun art load from valorant-api.com when connected. Check your connection or clear the asset cache in Settings to retry."
      />
    );
  }

  return (
    <div className="space-y-5">
      <div className="workspace-panel flex flex-col gap-4 p-4 lg:flex-row lg:items-center lg:justify-between">
        <div className="flex flex-wrap gap-1.5" role="group" aria-label="Weapon categories">
          {WEAPON_CATEGORIES.map((cat) => {
            const active = category === cat;
            return (
              <button
                key={cat}
                type="button"
                aria-pressed={active}
                onClick={() => setCategory(cat)}
                className={
                  'rounded-[7px] border px-2.5 py-1.5 text-[12px] font-medium transition-colors ' +
                  (active
                    ? 'border-accent/50 bg-accent/15 text-accent-ink'
                    : 'border-line bg-app/50 text-ink-muted hover:text-ink')
                }
              >
                {cat}
              </button>
            );
          })}
        </div>
        <div className="relative w-full lg:w-64">
          <input
            type="search"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Search weapons…"
            aria-label="Search weapons"
            className="w-full rounded-[8px] border border-line bg-app/70 px-3 py-1.5 text-[12px] text-ink placeholder:text-ink-muted focus:border-accent focus:outline-none"
          />
        </div>
      </div>

      {filtered.length === 0 ? (
        <EmptyWorkspace
          kicker="No matches"
          title="No weapons match your filter"
          detail="Try clearing the search query or switching back to All categories."
          action={
            <button
              type="button"
              onClick={() => {
                setCategory('All');
                setQuery('');
              }}
              className="a-button"
            >
              Reset filters
            </button>
          }
        />
      ) : (
        <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
          {filtered.map((weapon) => (
            <WeaponCard key={weapon.name} weapon={weapon} />
          ))}
        </div>
      )}
    </div>
  );
}

function AbilityRow({
  slot,
  displayName,
  description,
  icon,
}: {
  slot: string;
  displayName: string;
  description: string;
  icon: string | null;
}) {
  const [imgFailed, setImgFailed] = useState(false);

  useEffect(() => {
    setImgFailed(false);
  }, [icon]);

  const keyLabel = formatAbilitySlot(slot);

  return (
    <div className="flex items-start gap-3 rounded-[8px] border border-line/70 bg-app/55 p-3">
      <div className="flex size-11 shrink-0 items-center justify-center rounded-[8px] border border-line bg-panel">
        {icon && !imgFailed ? (
          <img
            src={icon}
            alt={displayName}
            width={28}
            height={28}
            loading="lazy"
            draggable={false}
            onError={() => setImgFailed(true)}
            className="size-7 object-contain"
          />
        ) : (
          <span className="font-mono text-[12px] font-semibold text-accent-ink">{keyLabel}</span>
        )}
      </div>
      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-2">
          <span className="rounded border border-accent/35 bg-accent/10 px-1.5 py-0.5 font-mono text-[10px] font-semibold text-accent-ink">
            {keyLabel}
          </span>
          <h4 className="truncate font-display text-[13px] font-semibold text-ink">
            {displayName}
          </h4>
        </div>
        <p className="mt-1 text-[12px] leading-5 text-ink-muted">{description}</p>
      </div>
    </div>
  );
}

function AgentsTab({ assets }: { assets: AssetIndex | null }) {
  const [roleFilter, setRoleFilter] = useState<string>('All');
  const [query, setQuery] = useState('');
  const [selectedName, setSelectedName] = useState<string | null>(null);
  const [portraitFailed, setPortraitFailed] = useState(false);

  const allAgents = useMemo(() => {
    if (!assets?.agents) return [];
    const unique = new Map<string, AgentArt>();
    for (const a of Object.values(assets.agents)) {
      if (a?.name && !unique.has(a.name)) unique.set(a.name, a);
    }
    return [...unique.values()].sort((a, b) => a.name.localeCompare(b.name));
  }, [assets]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return allAgents.filter((a) => {
      if (roleFilter !== 'All' && (a.role ?? '').toLowerCase() !== roleFilter.toLowerCase()) {
        return false;
      }
      if (!q) return true;
      return a.name.toLowerCase().includes(q) || (a.role ?? '').toLowerCase().includes(q);
    });
  }, [allAgents, roleFilter, query]);

  const selectedAgent = useMemo(() => {
    if (filtered.length === 0) return null;
    return filtered.find((a) => a.name === selectedName) ?? filtered[0];
  }, [filtered, selectedName]);

  useEffect(() => {
    setPortraitFailed(false);
  }, [selectedAgent?.name]);

  if (!assets || allAgents.length === 0) {
    return (
      <EmptyWorkspace
        kicker="Roster offline"
        title="Agent dossier unavailable"
        detail="Official agent portraits, role icons, and ability kits load from valorant-api.com when connected."
      />
    );
  }

  return (
    <div className="space-y-5">
      <div className="workspace-panel flex flex-col gap-4 p-4 lg:flex-row lg:items-center lg:justify-between">
        <div className="flex flex-wrap gap-1.5" role="group" aria-label="Agent roles">
          {AGENT_ROLES.map((role) => {
            const active = roleFilter === role;
            return (
              <button
                key={role}
                type="button"
                aria-pressed={active}
                onClick={() => setRoleFilter(role)}
                className={
                  'inline-flex items-center gap-1.5 rounded-[7px] border px-2.5 py-1.5 text-[12px] font-medium transition-colors ' +
                  (active
                    ? 'border-accent/50 bg-accent/15 text-accent-ink'
                    : 'border-line bg-app/50 text-ink-muted hover:text-ink')
                }
              >
                {role !== 'All' && <RoleMark role={role} art={assets} size={14} />}
                {role}
              </button>
            );
          })}
        </div>
        <div className="relative w-full lg:w-64">
          <input
            type="search"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Search agents…"
            aria-label="Search agents"
            className="w-full rounded-[8px] border border-line bg-app/70 px-3 py-1.5 text-[12px] text-ink placeholder:text-ink-muted focus:border-accent focus:outline-none"
          />
        </div>
      </div>

      {filtered.length === 0 ? (
        <EmptyWorkspace
          kicker="No matches"
          title="No agents match your filter"
          detail="Try clearing the search query or selecting All roles."
          action={
            <button
              type="button"
              onClick={() => {
                setRoleFilter('All');
                setQuery('');
              }}
              className="a-button"
            >
              Reset filters
            </button>
          }
        />
      ) : (
        <div className="grid gap-5 lg:grid-cols-[minmax(0,1fr)_minmax(340px,440px)]">
          <div className="grid content-start gap-2.5 sm:grid-cols-2 xl:grid-cols-3">
            {filtered.map((agent) => {
              const isSelected = selectedAgent?.name === agent.name;
              return (
                <button
                  key={agent.name}
                  type="button"
                  onClick={() => setSelectedName(agent.name)}
                  aria-pressed={isSelected}
                  className={
                    'workspace-panel flex items-center gap-3 p-3 text-left transition-colors ' +
                    (isSelected ? 'border-accent/60 bg-accent/10' : 'hover:border-ink-muted/50')
                  }
                >
                  <AgentFace agent={agent.name} art={assets} size={40} />
                  <div className="min-w-0 flex-1">
                    <p className="truncate font-display text-[14px] font-semibold text-ink">
                      {agent.name}
                    </p>
                    <p className="mt-0.5 flex items-center gap-1.5 text-[11px] text-ink-muted">
                      {agent.role && <RoleMark role={agent.role} art={assets} size={13} />}
                      <span className="truncate">{agent.role ?? 'Agent'}</span>
                    </p>
                  </div>
                </button>
              );
            })}
          </div>

          {selectedAgent && (
            <aside className="workspace-panel h-fit space-y-4 p-5">
              <div className="flex items-start gap-4">
                {selectedAgent.portrait && !portraitFailed ? (
                  <img
                    src={selectedAgent.portrait}
                    alt={selectedAgent.name}
                    width={72}
                    height={72}
                    loading="lazy"
                    draggable={false}
                    onError={() => setPortraitFailed(true)}
                    className="size-[72px] shrink-0 rounded-[10px] border border-line bg-app/60 object-cover object-top"
                  />
                ) : (
                  <AgentFace agent={selectedAgent.name} art={assets} size={64} />
                )}
                <div className="min-w-0 flex-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <h3 className="font-display text-[20px] font-semibold tracking-[-.02em] text-ink">
                      {selectedAgent.name}
                    </h3>
                    {selectedAgent.role && (
                      <span className="a-chip inline-flex items-center gap-1.5 text-[11px]">
                        <RoleMark role={selectedAgent.role} art={assets} size={13} />
                        {selectedAgent.role}
                      </span>
                    )}
                  </div>
                  {selectedAgent.description && (
                    <p className="mt-2 text-[12px] leading-5 text-ink-muted">
                      {selectedAgent.description}
                    </p>
                  )}
                </div>
              </div>

              <div className="space-y-2.5 border-t border-line/70 pt-4">
                <p className="text-[11px] font-semibold uppercase tracking-[.08em] text-ink-muted">
                  Abilities
                </p>
                {selectedAgent.abilities.length > 0 ? (
                  <div className="space-y-2">
                    {selectedAgent.abilities.map((ab) => (
                      <AbilityRow
                        key={`${selectedAgent.name}-${ab.slot}-${ab.displayName}`}
                        slot={ab.slot}
                        displayName={ab.displayName}
                        description={ab.description}
                        icon={ab.icon}
                      />
                    ))}
                  </div>
                ) : (
                  <p className="text-[12px] text-ink-muted">
                    No ability metadata available for this agent.
                  </p>
                )}
              </div>
            </aside>
          )}
        </div>
      )}
    </div>
  );
}

function MapsTab({ assets }: { assets: AssetIndex | null }) {
  const [selectedName, setSelectedName] = useState<string | null>(null);
  const [bannerFailed, setBannerFailed] = useState(false);
  const [minimapFailed, setMinimapFailed] = useState(false);

  const layoutMapNames = useMemo(() => new Set(getLayoutMaps().map((m) => m.toLowerCase())), []);

  const allMaps = useMemo(() => {
    if (!assets?.maps) return [];
    const unique = new Map<string, MapArt>();
    for (const m of Object.values(assets.maps)) {
      if (m?.name && !unique.has(m.name)) unique.set(m.name, m);
    }
    return [...unique.values()].sort((a, b) => a.name.localeCompare(b.name));
  }, [assets]);

  const selectedMap = useMemo(() => {
    if (allMaps.length === 0) return null;
    return allMaps.find((m) => m.name === selectedName) ?? allMaps[0];
  }, [allMaps, selectedName]);

  useEffect(() => {
    setBannerFailed(false);
    setMinimapFailed(false);
  }, [selectedMap?.name]);

  const hasSchematic = selectedMap ? layoutMapNames.has(selectedMap.name.toLowerCase()) : false;
  const schematicLayout = selectedMap && hasSchematic ? getMapLayout(selectedMap.name) : null;
  const heroArt = selectedMap?.splash || selectedMap?.banner;

  const groupedCallouts = useMemo(() => {
    if (!selectedMap?.callouts?.length) return [];
    const seen = new Set<string>();
    const list: Array<{ region: string; superRegion: string }> = [];
    for (const c of selectedMap.callouts) {
      const region = c.regionName?.trim();
      const superRegion = c.superRegionName?.trim() || 'General';
      if (!region) continue;
      const key = `${superRegion}:${region}`;
      if (seen.has(key)) continue;
      seen.add(key);
      list.push({ region, superRegion });
    }
    return list.sort(
      (a, b) => a.superRegion.localeCompare(b.superRegion) || a.region.localeCompare(b.region),
    );
  }, [selectedMap]);

  if (!assets || allMaps.length === 0) {
    return (
      <EmptyWorkspace
        kicker="Atlas offline"
        title="Map atlas unavailable"
        detail="Map banners, top-down minimaps, and callout coordinates load from valorant-api.com when connected."
      />
    );
  }

  return (
    <div className="space-y-5">
      <div className="flex flex-wrap gap-2" role="group" aria-label="Select map">
        {allMaps.map((map) => {
          const active = selectedMap?.name === map.name;
          return (
            <button
              key={map.name}
              type="button"
              aria-pressed={active}
              onClick={() => setSelectedName(map.name)}
              className={
                'rounded-[8px] border px-3 py-1.5 text-[12px] font-medium transition-colors ' +
                (active
                  ? 'border-accent/60 bg-accent/15 text-accent-ink'
                  : 'border-line bg-panel text-ink-muted hover:text-ink')
              }
            >
              {map.name}
            </button>
          );
        })}
      </div>

      {selectedMap && (
        <div className="space-y-5">
          <div className="workspace-panel overflow-hidden">
            <div className="relative h-48 w-full bg-app sm:h-56">
              {heroArt && !bannerFailed ? (
                <img
                  src={heroArt}
                  alt={selectedMap.name}
                  draggable={false}
                  onError={() => setBannerFailed(true)}
                  className="h-full w-full object-cover"
                />
              ) : (
                <div className="flex h-full items-center justify-center text-[12px] text-ink-muted">
                  Map preview unavailable
                </div>
              )}
              <div
                className="pointer-events-none absolute inset-0 bg-gradient-to-t from-panel via-panel/35 to-transparent"
                aria-hidden="true"
              />
              <div className="absolute bottom-4 left-5 right-5 flex flex-wrap items-end justify-between gap-3">
                <div>
                  <p className="a-eyebrow">Tactical Map</p>
                  <h3 className="mt-1 font-display text-[24px] font-semibold tracking-[-.025em] text-ink">
                    {selectedMap.name}
                  </h3>
                </div>
                <div className="flex items-center gap-2">
                  <span className="a-chip">{groupedCallouts.length} callouts</span>
                  {hasSchematic && (
                    <span className="a-chip border-win/35 text-win">Schematic ready</span>
                  )}
                </div>
              </div>
            </div>
          </div>

          <div className="grid gap-5 lg:grid-cols-2">
            <section className="workspace-panel space-y-3 p-5">
              <SectionHeading title="Top-down Minimap" detail="Official minimap radar geometry" />
              <div className="flex aspect-[4/3] items-center justify-center overflow-hidden rounded-[8px] border border-line bg-app p-3">
                {selectedMap.minimap && !minimapFailed ? (
                  <img
                    src={selectedMap.minimap}
                    alt={`${selectedMap.name} minimap`}
                    draggable={false}
                    onError={() => setMinimapFailed(true)}
                    className="h-full w-full object-contain"
                  />
                ) : (
                  <p className="text-[12px] text-ink-muted">Minimap artwork unavailable.</p>
                )}
              </div>
            </section>

            <section className="workspace-panel space-y-3 p-5">
              {hasSchematic && schematicLayout ? (
                <>
                  <SectionHeading
                    title="Zone Schematic"
                    detail={`${schematicLayout.zones.length} tactical zones overlaid on minimap`}
                  />
                  <MapHeatmap
                    map={selectedMap.name}
                    cells={[]}
                    mode="both"
                    minimapUrl={selectedMap.minimap}
                  />
                </>
              ) : (
                <>
                  <SectionHeading title="Map Callouts" detail="Named sectors for team comms" />
                  {groupedCallouts.length > 0 ? (
                    <div className="grid max-h-[340px] gap-2 overflow-y-auto pr-1 sm:grid-cols-2">
                      {groupedCallouts.map((c) => (
                        <div
                          key={`${c.superRegion}-${c.region}`}
                          className="flex items-center justify-between rounded-[7px] border border-line/70 bg-app/50 px-3 py-2 text-[12px]"
                        >
                          <span className="font-medium text-ink">{c.region}</span>
                          <span className="text-[10px] uppercase tracking-[.06em] text-ink-muted">
                            {c.superRegion}
                          </span>
                        </div>
                      ))}
                    </div>
                  ) : (
                    <p className="text-[12px] text-ink-muted">No callout data published.</p>
                  )}
                </>
              )}
            </section>
          </div>

          {hasSchematic && groupedCallouts.length > 0 && (
            <section className="workspace-panel space-y-3 p-5">
              <SectionHeading
                title="Callouts Directory"
                detail={`${groupedCallouts.length} official sector names for ${selectedMap.name}`}
              />
              <div className="grid gap-2 sm:grid-cols-2 md:grid-cols-3 xl:grid-cols-4">
                {groupedCallouts.map((c) => (
                  <div
                    key={`${c.superRegion}-${c.region}`}
                    className="flex items-center justify-between rounded-[7px] border border-line/70 bg-app/50 px-3 py-2 text-[12px]"
                  >
                    <span className="truncate font-medium text-ink">{c.region}</span>
                    <span className="ml-2 shrink-0 text-[10px] uppercase tracking-[.06em] text-ink-muted">
                      {c.superRegion}
                    </span>
                  </div>
                ))}
              </div>
            </section>
          )}
        </div>
      )}
    </div>
  );
}

function RanksTab({ assets }: { assets: AssetIndex | null }) {
  return (
    <div className="space-y-5">
      <div className="workspace-panel flex flex-wrap items-center justify-between gap-3 p-4">
        <div>
          <h2 className="font-display text-[16px] font-semibold text-ink">
            Competitive Rank Ladder
          </h2>
          <p className="mt-0.5 text-[12px] text-ink-muted">
            All 9 tiers from Iron 1 through Radiant. Diamond 1–3 is highlighted as the high-elo
            gate.
          </p>
        </div>
        <Signal tone={assets ? 'live' : 'neutral'}>
          {assets ? 'Official tier art' : 'Vector emblem fallback'}
        </Signal>
      </div>

      <div className="space-y-3">
        {RANK_TIERS.map((tier, tierIndex) => {
          const isRadiant = tier.tier === 'Radiant';
          const isDiamond = tier.tier === 'Diamond';
          const divisions = isRadiant ? [1] : [1, 2, 3];

          return (
            <section
              key={tier.tier}
              className={
                'workspace-panel p-4 transition-colors ' +
                (isDiamond ? 'border-accent/55 bg-accent/5' : '')
              }
            >
              <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                <div className="flex items-center gap-2.5">
                  <span
                    className="size-2.5 rounded-full"
                    style={{ backgroundColor: tier.color }}
                    aria-hidden="true"
                  />
                  <h3
                    className="font-display text-[15px] font-semibold"
                    style={{ color: tier.color }}
                  >
                    {tier.tier}
                  </h3>
                  {isDiamond && (
                    <span className="a-chip border-accent/40 text-[10px] text-accent-ink">
                      Highlighted tier
                    </span>
                  )}
                </div>
                <span className="font-mono text-[11px] text-ink-muted">
                  Tier {tierIndex + 1} of {RANK_TIERS.length}
                </span>
              </div>

              <div
                className={isRadiant ? 'grid gap-3 sm:grid-cols-1' : 'grid gap-3 sm:grid-cols-3'}
              >
                {divisions.map((division) => {
                  const art = rankArt(assets, {
                    tier: tier.tier,
                    division,
                    radiant: isRadiant,
                  });
                  const label = isRadiant ? 'Radiant' : `${tier.tier} ${division}`;

                  return (
                    <div
                      key={label}
                      className={
                        'flex items-center justify-between gap-3 rounded-[8px] border px-3.5 py-2.5 ' +
                        (isDiamond ? 'border-accent/35 bg-app/75' : 'border-line/70 bg-app/50')
                      }
                    >
                      <div className="flex items-center gap-3">
                        <RankEmblem
                          index={tierIndex}
                          division={division}
                          radiant={isRadiant}
                          size={34}
                        />
                        <div>
                          <p className="font-display text-[13px] font-semibold text-ink">{label}</p>
                          <p className="text-[11px] text-ink-muted">
                            {isRadiant ? 'Top 500 Immortal+' : `Division ${division}`}
                          </p>
                        </div>
                      </div>
                      <RankBadge
                        tier={tier.tier}
                        division={division}
                        artUrl={art?.icon ?? null}
                        art={assets}
                        color={art?.color ?? tier.color}
                        size="sm"
                      />
                    </div>
                  );
                })}
              </div>
            </section>
          );
        })}
      </div>
    </div>
  );
}

export function CodexPage() {
  const assets = useValorantAssets();
  const [tab, setTab] = useState<CodexTab>('weapons');

  return (
    <div className="page-stage space-y-6">
      <PageHeader
        eyebrow="Tactical Reference"
        title="Arsenal & Codex"
        description="Browse live Valorant weapons, agent abilities, map callouts, and the competitive rank ladder."
        action={
          <Signal tone={assets ? 'live' : 'warning'}>
            {assets ? 'Asset index synced' : 'Offline fallback'}
          </Signal>
        }
      />

      <WorkspaceTabs items={CODEX_TABS} value={tab} onChange={setTab} label="Codex sections" />

      {tab === 'weapons' && <WeaponsTab assets={assets} />}
      {tab === 'agents' && <AgentsTab assets={assets} />}
      {tab === 'maps' && <MapsTab assets={assets} />}
      {tab === 'ranks' && <RanksTab assets={assets} />}
    </div>
  );
}
