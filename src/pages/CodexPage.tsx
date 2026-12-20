import { memo, useCallback, useEffect, useMemo, useState } from 'react';
import { useValorantAssets } from '../hooks/useValorantAssets';
import type { AgentArt, AssetIndex, MapArt, WeaponArt } from '../services/valorant-assets.d.mts';
import { rankArt } from '../services/valorant-assets.mjs';
import { RANK_TIERS, ROLES } from '../services/grind.mjs';
import { getLayoutMaps, getMapLayout } from '../services/mapLayouts';
import {
  LINEUP_AGENTS,
  addCustomLineup,
  deleteCustomLineup,
  getLineupsForMap,
  loadCustomLineups,
  type LineupAgent,
  type LineupEntry,
} from '../services/lineups';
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
      className="text-ink-muted/50"
    >
      <path d="M8 14h54l8-4h16v5h-10l-4 5h-14l-3 7h-7l2-7H26l-5 6h-8l3-7H8z" />
      <path d="M40 19v6h7v-6" />
    </svg>
  );
}

const WeaponCard = memo(function WeaponCard({ weapon }: { weapon: WeaponArt }) {
  const artSrc = weapon.killStreamIcon || weapon.icon;
  const [imgFailed, setImgFailed] = useState(false);

  useEffect(() => {
    setImgFailed(false);
  }, [artSrc]);

  const categoryLabel = weapon.category || 'Weapon';
  const costLabel = weapon.cost > 0 ? `${weapon.cost.toLocaleString()} CR` : 'Free';

  return (
    <article className="cv-auto group flex flex-col justify-between gap-3.5 rounded-[10px] border border-white/[0.07] bg-panel p-4 transition-colors hover:border-white/[0.16] hover:bg-white/[0.02]">
      <div className="flex items-baseline justify-between gap-3">
        <div className="min-w-0">
          <p className="text-[11.5px] font-semibold text-ink-muted">{categoryLabel}</p>
          <h3 className="mt-0.5 truncate font-display text-[16px] font-semibold tracking-tight text-ink">
            {weapon.name}
          </h3>
        </div>
        <span className="shrink-0 font-display text-xs font-semibold tabular-nums text-info">
          {costLabel}
        </span>
      </div>

      <div className="flex h-20 items-center justify-center rounded-[8px] border border-white/[0.06] bg-[#090D14]/75 px-4 py-2">
        {artSrc && !imgFailed ? (
          <img
            src={artSrc}
            alt={weapon.name}
            loading="lazy"
            decoding="async"
            draggable={false}
            onError={() => setImgFailed(true)}
            className="max-h-14 w-auto max-w-full object-contain drop-shadow-[0_4px_12px_rgba(0,0,0,0.45)] transition-transform duration-200 group-hover:scale-[1.03]"
          />
        ) : (
          <WeaponSilhouette />
        )}
      </div>

      <dl className="grid grid-cols-3 divide-x divide-white/[0.06] rounded-[8px] border border-white/[0.06] bg-[#090D14]/55 py-2 text-center text-[11px]">
        <div className="px-2">
          <dt className="text-[11.5px] text-ink-muted">Fire rate</dt>
          <dd className="mt-0.5 font-display text-[13px] font-semibold tabular-nums text-ink">
            {weapon.fireRate !== null ? `${weapon.fireRate.toFixed(1)}/s` : '—'}
          </dd>
        </div>
        <div className="px-2">
          <dt className="text-[11.5px] text-ink-muted">Magazine</dt>
          <dd className="mt-0.5 font-display text-[13px] font-semibold tabular-nums text-ink">
            {weapon.magazineSize !== null ? weapon.magazineSize : '—'}
          </dd>
        </div>
        <div className="px-2">
          <dt className="text-[11.5px] text-ink-muted">Reload</dt>
          <dd className="mt-0.5 font-display text-[13px] font-semibold tabular-nums text-ink">
            {weapon.reloadTimeSeconds !== null ? `${weapon.reloadTimeSeconds.toFixed(2)}s` : '—'}
          </dd>
        </div>
      </dl>

      {weapon.damageRanges.length > 0 ? (
        <div>
          <div className="mb-1.5 flex items-center justify-between text-[11.5px] font-semibold text-ink-muted">
            <span>Range</span>
            <span>Head / Body / Leg</span>
          </div>
          <div className="divide-y divide-white/[0.05] rounded-[8px] border border-white/[0.06] bg-[#090D14]/45">
            {weapon.damageRanges.map((range, idx) => (
              <div
                key={`${range.rangeStartMeters}-${range.rangeEndMeters}-${idx}`}
                className="flex items-center justify-between px-3 py-1.5 text-[11px] tabular-nums"
              >
                <span className="font-mono text-ink-muted">
                  {range.rangeStartMeters}–{range.rangeEndMeters}m
                </span>
                <span className="flex items-center gap-1.5 font-display font-semibold">
                  <span className="text-win">{Math.round(range.headDamage)}</span>
                  <span className="text-white/20">/</span>
                  <span className="text-ink">{Math.round(range.bodyDamage)}</span>
                  <span className="text-white/20">/</span>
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
});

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
    <div className="space-y-4">
      <div className="flex flex-col gap-3 rounded-[10px] border border-white/[0.07] bg-panel px-4 py-3 lg:flex-row lg:items-center lg:justify-between">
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
                  'rounded-[6px] border px-2.5 py-1.5 text-xs font-medium transition-colors ' +
                  (active
                    ? 'border-accent/50 bg-accent/15 text-ink'
                    : 'border-white/[0.07] bg-[#090D14]/60 text-ink-muted hover:border-white/[0.15] hover:text-ink')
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
            className="w-full rounded-[7px] border border-white/[0.08] bg-[#090D14]/80 px-3 py-1.5 text-xs text-ink placeholder:text-ink-muted focus:border-accent focus:outline-none"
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

const AbilityRow = memo(function AbilityRow({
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
    <div className="flex items-start gap-3 rounded-[8px] border border-white/[0.06] bg-[#090D14]/55 p-3">
      <div className="flex size-10 shrink-0 items-center justify-center rounded-[7px] border border-white/[0.07] bg-panel">
        {icon && !imgFailed ? (
          <img
            src={icon}
            alt={displayName}
            width={24}
            height={24}
            loading="lazy"
            decoding="async"
            draggable={false}
            onError={() => setImgFailed(true)}
            className="size-6 object-contain"
          />
        ) : (
          <span className="font-mono text-xs font-semibold text-accent">{keyLabel}</span>
        )}
      </div>
      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-2">
          <span className="rounded-[4px] border border-accent/35 bg-accent/10 px-1.5 py-0.5 font-mono text-[10px] font-semibold text-accent">
            {keyLabel}
          </span>
          <h4 className="truncate font-display text-[13px] font-semibold text-ink">
            {displayName}
          </h4>
        </div>
        <p className="mt-1 text-xs leading-relaxed text-ink-muted">{description}</p>
      </div>
    </div>
  );
});

const AgentCard = memo(function AgentCard({
  agent,
  assets,
  isSelected,
  onSelect,
}: {
  agent: AgentArt;
  assets: AssetIndex;
  isSelected: boolean;
  onSelect: (name: string) => void;
}) {
  return (
    <button
      type="button"
      onClick={() => onSelect(agent.name)}
      aria-pressed={isSelected}
      className={
        'cv-auto flex items-center gap-3 rounded-[10px] border bg-panel p-3 text-left transition-colors ' +
        (isSelected
          ? 'border-accent/60 bg-accent/[0.08] ring-1 ring-accent/25'
          : 'border-white/[0.07] hover:border-white/[0.16] hover:bg-white/[0.02]')
      }
    >
      <AgentFace agent={agent.name} art={assets} size={40} />
      <div className="min-w-0 flex-1">
        <p className="truncate font-display text-[14px] font-semibold text-ink">{agent.name}</p>
        <p className="mt-0.5 flex items-center gap-1.5 text-[11px] text-ink-muted">
          {agent.role && <RoleMark role={agent.role} art={assets} size={12} />}
          <span className="truncate">{agent.role ?? 'Agent'}</span>
        </p>
      </div>
    </button>
  );
});

function AgentsTab({ assets }: { assets: AssetIndex | null }) {
  const [roleFilter, setRoleFilter] = useState<string>('All');
  const [query, setQuery] = useState('');
  const [selectedName, setSelectedName] = useState<string | null>(null);
  const [portraitFailed, setPortraitFailed] = useState(false);

  const handleSelectAgent = useCallback((name: string) => {
    setSelectedName(name);
  }, []);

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
    <div className="space-y-4">
      <div className="flex flex-col gap-3 rounded-[10px] border border-white/[0.07] bg-panel px-4 py-3 lg:flex-row lg:items-center lg:justify-between">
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
                  'inline-flex items-center gap-1.5 rounded-[6px] border px-2.5 py-1.5 text-xs font-medium transition-colors ' +
                  (active
                    ? 'border-accent/50 bg-accent/15 text-ink'
                    : 'border-white/[0.07] bg-[#090D14]/60 text-ink-muted hover:border-white/[0.15] hover:text-ink')
                }
              >
                {role !== 'All' && <RoleMark role={role} art={assets} size={13} />}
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
            className="w-full rounded-[7px] border border-white/[0.08] bg-[#090D14]/80 px-3 py-1.5 text-xs text-ink placeholder:text-ink-muted focus:border-accent focus:outline-none"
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
            {filtered.map((agent) => (
              <AgentCard
                key={agent.name}
                agent={agent}
                assets={assets}
                isSelected={selectedAgent?.name === agent.name}
                onSelect={handleSelectAgent}
              />
            ))}
          </div>

          {selectedAgent && (
            <aside className="h-fit space-y-4 rounded-[10px] border border-white/[0.07] bg-panel p-5">
              <div className="flex items-start gap-4">
                {selectedAgent.portrait && !portraitFailed ? (
                  <img
                    src={selectedAgent.portrait}
                    alt={selectedAgent.name}
                    width={72}
                    height={72}
                    loading="lazy"
                    decoding="async"
                    draggable={false}
                    onError={() => setPortraitFailed(true)}
                    className="size-[72px] shrink-0 rounded-[8px] border border-white/[0.08] bg-[#090D14]/70 object-cover object-top"
                  />
                ) : (
                  <AgentFace agent={selectedAgent.name} art={assets} size={64} />
                )}
                <div className="min-w-0 flex-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <h3 className="font-display text-xl font-bold tracking-tight text-ink">
                      {selectedAgent.name}
                    </h3>
                    {selectedAgent.role && (
                      <span className="inline-flex items-center gap-1.5 rounded-[5px] border border-white/[0.08] bg-[#090D14]/70 px-2 py-0.5 text-[11px] font-medium text-ink-muted">
                        <RoleMark role={selectedAgent.role} art={assets} size={12} />
                        {selectedAgent.role}
                      </span>
                    )}
                  </div>
                  {selectedAgent.description && (
                    <p className="mt-2 text-xs leading-relaxed text-ink-muted">
                      {selectedAgent.description}
                    </p>
                  )}
                </div>
              </div>

              <div className="space-y-2.5 border-t border-white/[0.07] pt-4">
                <p className="av-eyebrow">Abilities</p>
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
                  <p className="text-xs text-ink-muted">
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

function MapLineupsSection({
  mapName,
  assets,
  callouts,
}: {
  mapName: string;
  assets: AssetIndex | null;
  callouts: Array<{ region: string; superRegion: string }>;
}) {
  const [customLineups, setCustomLineups] = useState<LineupEntry[]>(() => loadCustomLineups());
  const [agentFilter, setAgentFilter] = useState<'All' | LineupAgent>('All');
  const [sideFilter, setSideFilter] = useState<'All' | 'Attack' | 'Defense'>('All');
  const [composerOpen, setComposerOpen] = useState(false);

  const [formAgent, setFormAgent] = useState<LineupAgent>('Sova');
  const [formSide, setFormSide] = useState<'Attack' | 'Defense'>('Attack');
  const [formSite, setFormSite] = useState('A Site');
  const [formAbility, setFormAbility] = useState('');
  const [formTitle, setFormTitle] = useState('');
  const [formStandSpot, setFormStandSpot] = useState('');
  const [formAimCue, setFormAimCue] = useState('');
  const [formNotes, setFormNotes] = useState('');
  const [formError, setFormError] = useState<string | null>(null);

  const mapLineups = useMemo(
    () => getLineupsForMap(mapName, customLineups),
    [mapName, customLineups],
  );

  const filteredLineups = useMemo(
    () =>
      mapLineups.filter((entry) => {
        if (agentFilter !== 'All' && entry.agent !== agentFilter) return false;
        if (sideFilter !== 'All' && entry.side !== sideFilter) return false;
        return true;
      }),
    [mapLineups, agentFilter, sideFilter],
  );

  function handleAddLineup(e: React.FormEvent) {
    e.preventDefault();
    if (!formTitle.trim() || !formStandSpot.trim() || !formAimCue.trim()) {
      setFormError('Title, stand spot, and aim cue are required.');
      return;
    }
    const next = addCustomLineup({
      map: mapName,
      agent: formAgent,
      side: formSide,
      site: formSite.trim() || 'A Site',
      ability: formAbility.trim() || 'Utility',
      title: formTitle.trim(),
      standSpot: formStandSpot.trim(),
      aimCue: formAimCue.trim(),
      notes: formNotes.trim() || 'Custom callout note.',
      difficulty: 'Medium',
    });
    setCustomLineups(next);
    setFormTitle('');
    setFormAbility('');
    setFormStandSpot('');
    setFormAimCue('');
    setFormNotes('');
    setFormError(null);
    setComposerOpen(false);
  }

  function handleDeleteLineup(id: string) {
    setCustomLineups(deleteCustomLineup(id));
  }

  return (
    <section className="space-y-4 rounded-[10px] border border-white/[0.07] bg-panel p-5">
      <SectionHeading
        title="Agent Lineups & Callout Notes"
        detail={`Curated utility lineups and personal callout notes for ${mapName}.`}
        trailing={
          <button
            type="button"
            onClick={() => setComposerOpen((v) => !v)}
            className={
              'rounded-[6px] border px-3 py-1.5 text-xs font-semibold transition-colors ' +
              (composerOpen
                ? 'border-white/[0.15] bg-white/[0.06] text-ink'
                : 'border-[#FF4655]/50 bg-[#FF4655]/15 text-ink hover:bg-[#FF4655]/25')
            }
          >
            {composerOpen ? 'Close Note Form' : '+ Add Lineup Note'}
          </button>
        }
      />

      {/* Filters */}
      <div className="flex flex-col gap-2.5 rounded-[8px] border border-white/[0.06] bg-[#090D14]/65 p-3 lg:flex-row lg:items-center lg:justify-between">
        <div className="flex flex-wrap gap-1.5" role="group" aria-label="Filter lineups by agent">
          <button
            type="button"
            aria-pressed={agentFilter === 'All'}
            onClick={() => setAgentFilter('All')}
            className={
              'rounded-[6px] border px-2.5 py-1 text-xs font-medium transition-colors ' +
              (agentFilter === 'All'
                ? 'border-accent/55 bg-accent/15 text-ink'
                : 'border-white/[0.07] bg-[#101622] text-ink-muted hover:text-ink')
            }
          >
            All Agents
          </button>
          {LINEUP_AGENTS.map((agent) => {
            const active = agentFilter === agent;
            return (
              <button
                key={agent}
                type="button"
                aria-pressed={active}
                onClick={() => setAgentFilter(agent)}
                className={
                  'inline-flex items-center gap-1.5 rounded-[6px] border px-2.5 py-1 text-xs font-medium transition-colors ' +
                  (active
                    ? 'border-accent/55 bg-accent/15 text-ink'
                    : 'border-white/[0.07] bg-[#101622] text-ink-muted hover:text-ink')
                }
              >
                <AgentFace agent={agent} art={assets} size={15} />
                {agent}
              </button>
            );
          })}
        </div>

        <div className="flex gap-1" role="group" aria-label="Filter lineups by side">
          {(['All', 'Attack', 'Defense'] as const).map((side) => (
            <button
              key={side}
              type="button"
              aria-pressed={sideFilter === side}
              onClick={() => setSideFilter(side)}
              className={
                'rounded-[6px] border px-2.5 py-1 text-[11px] font-medium transition-colors ' +
                (sideFilter === side
                  ? 'border-white/20 bg-white/10 text-ink'
                  : 'border-white/[0.06] bg-[#101622] text-ink-muted hover:text-ink')
              }
            >
              {side}
            </button>
          ))}
        </div>
      </div>

      {/* Add Custom Lineup Form */}
      {composerOpen && (
        <form
          onSubmit={handleAddLineup}
          className="space-y-3 rounded-[9px] border border-[#FF4655]/30 bg-[#090D14]/85 p-4"
        >
          <div className="flex items-center justify-between">
            <p className="font-display text-xs font-semibold uppercase tracking-[0.08em] text-ink">
              New {mapName} Lineup / Callout Note
            </p>
            <span className="font-mono text-[10px] text-ink-muted">Saved locally</span>
          </div>

          <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
            <label className="space-y-1 text-[11px] text-ink-muted">
              <span>Agent</span>
              <select
                value={formAgent}
                onChange={(e) => setFormAgent(e.target.value as LineupAgent)}
                className="w-full rounded-[6px] border border-white/[0.08] bg-[#101622] px-2.5 py-1.5 text-xs text-ink focus:border-[#FF4655] focus:outline-none"
              >
                {LINEUP_AGENTS.map((a) => (
                  <option key={a} value={a}>
                    {a}
                  </option>
                ))}
              </select>
            </label>

            <label className="space-y-1 text-[11px] text-ink-muted">
              <span>Side</span>
              <select
                value={formSide}
                onChange={(e) => setFormSide(e.target.value as 'Attack' | 'Defense')}
                className="w-full rounded-[6px] border border-white/[0.08] bg-[#101622] px-2.5 py-1.5 text-xs text-ink focus:border-[#FF4655] focus:outline-none"
              >
                <option value="Attack">Attack</option>
                <option value="Defense">Defense</option>
              </select>
            </label>

            <label className="space-y-1 text-[11px] text-ink-muted">
              <span>Site / Callout</span>
              <input
                type="text"
                list={`callouts-${mapName}`}
                value={formSite}
                onChange={(e) => setFormSite(e.target.value)}
                placeholder="e.g. A Site / Heaven"
                className="w-full rounded-[6px] border border-white/[0.08] bg-[#101622] px-2.5 py-1.5 text-xs text-ink placeholder:text-ink-muted focus:border-[#FF4655] focus:outline-none"
              />
              <datalist id={`callouts-${mapName}`}>
                {callouts.map((c) => (
                  <option
                    key={`${c.superRegion}-${c.region}`}
                    value={`${c.superRegion} ${c.region}`}
                  />
                ))}
              </datalist>
            </label>

            <label className="space-y-1 text-[11px] text-ink-muted">
              <span>Ability</span>
              <input
                type="text"
                value={formAbility}
                onChange={(e) => setFormAbility(e.target.value)}
                placeholder="e.g. Shock Bolt (Q)"
                className="w-full rounded-[6px] border border-white/[0.08] bg-[#101622] px-2.5 py-1.5 text-xs text-ink placeholder:text-ink-muted focus:border-[#FF4655] focus:outline-none"
              />
            </label>
          </div>

          <div className="grid gap-3 sm:grid-cols-2">
            <label className="space-y-1 text-[11px] text-ink-muted">
              <span>Lineup Title *</span>
              <input
                type="text"
                value={formTitle}
                onChange={(e) => setFormTitle(e.target.value)}
                placeholder="e.g. A Default Post-Plant Molly"
                className="w-full rounded-[6px] border border-white/[0.08] bg-[#101622] px-2.5 py-1.5 text-xs text-ink placeholder:text-ink-muted focus:border-[#FF4655] focus:outline-none"
              />
            </label>

            <label className="space-y-1 text-[11px] text-ink-muted">
              <span>Stand Spot *</span>
              <input
                type="text"
                value={formStandSpot}
                onChange={(e) => setFormStandSpot(e.target.value)}
                placeholder="e.g. Corner behind A Lobby bike"
                className="w-full rounded-[6px] border border-white/[0.08] bg-[#101622] px-2.5 py-1.5 text-xs text-ink placeholder:text-ink-muted focus:border-[#FF4655] focus:outline-none"
              />
            </label>
          </div>

          <div className="grid gap-3 sm:grid-cols-2">
            <label className="space-y-1 text-[11px] text-ink-muted">
              <span>Aim Cue / HUD Reference *</span>
              <input
                type="text"
                value={formAimCue}
                onChange={(e) => setFormAimCue(e.target.value)}
                placeholder="e.g. Align HUD diamond on rooftop spire"
                className="w-full rounded-[6px] border border-white/[0.08] bg-[#101622] px-2.5 py-1.5 text-xs text-ink placeholder:text-ink-muted focus:border-[#FF4655] focus:outline-none"
              />
            </label>

            <label className="space-y-1 text-[11px] text-ink-muted">
              <span>Execution Notes</span>
              <input
                type="text"
                value={formNotes}
                onChange={(e) => setFormNotes(e.target.value)}
                placeholder="Timing, bounce count, or callout context"
                className="w-full rounded-[6px] border border-white/[0.08] bg-[#101622] px-2.5 py-1.5 text-xs text-ink placeholder:text-ink-muted focus:border-[#FF4655] focus:outline-none"
              />
            </label>
          </div>

          {formError && <p className="text-[11px] text-loss">{formError}</p>}

          <div className="flex justify-end gap-2">
            <button
              type="button"
              onClick={() => setComposerOpen(false)}
              className="rounded-[6px] border border-white/[0.08] px-3 py-1.5 text-xs text-ink-muted hover:text-ink"
            >
              Cancel
            </button>
            <button
              type="submit"
              className="rounded-[6px] border border-[#FF4655]/60 bg-[#FF4655]/20 px-3.5 py-1.5 text-xs font-semibold text-ink transition-colors hover:bg-[#FF4655]/30"
            >
              Save Note
            </button>
          </div>
        </form>
      )}

      {/* Lineups Grid */}
      {filteredLineups.length === 0 ? (
        <div className="rounded-[8px] border border-white/[0.06] bg-[#090D14]/55 p-5 text-center">
          <p className="text-xs font-medium text-ink">
            No lineups match the current filter on {mapName}.
          </p>
          <p className="mt-1 text-[11px] text-ink-muted">
            Switch to All Agents or click &ldquo;+ Add Lineup Note&rdquo; to save your own callout
            setup.
          </p>
        </div>
      ) : (
        <div className="grid gap-3 md:grid-cols-2">
          {filteredLineups.map((entry) => (
            <article
              key={entry.id}
              className="cv-auto flex flex-col justify-between gap-3 rounded-[9px] border border-white/[0.07] bg-[#090D14]/65 p-4 transition-colors hover:border-white/[0.15]"
            >
              <div className="space-y-2.5">
                <div className="flex items-start justify-between gap-2">
                  <div className="flex items-center gap-2.5">
                    <AgentFace agent={entry.agent} art={assets} size={30} />
                    <div>
                      <div className="flex flex-wrap items-center gap-1.5">
                        <span className="font-display text-[13px] font-semibold text-ink">
                          {entry.agent}
                        </span>
                        <span
                          className={
                            'rounded-[4px] border px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-wider ' +
                            (entry.side === 'Attack'
                              ? 'border-[#FF4655]/35 bg-[#FF4655]/10 text-[#FF4655]'
                              : 'border-info/35 bg-info/10 text-info')
                          }
                        >
                          {entry.side}
                        </span>
                        <span className="rounded-[4px] border border-white/[0.08] bg-[#101622] px-1.5 py-0.5 text-[10px] text-ink-muted">
                          {entry.site}
                        </span>
                        {entry.custom && (
                          <span className="rounded-[4px] border border-win/35 bg-win/10 px-1.5 py-0.5 text-[10px] font-medium text-win">
                            Custom
                          </span>
                        )}
                      </div>
                      <h4 className="mt-1 font-display text-[14px] font-semibold text-ink">
                        {entry.title}
                      </h4>
                    </div>
                  </div>
                  <span className="shrink-0 font-mono text-[10px] text-ink-muted">
                    {entry.ability}
                  </span>
                </div>

                <dl className="space-y-1.5 rounded-[7px] border border-white/[0.05] bg-[#101622]/75 p-2.5 text-[11px]">
                  <div>
                    <dt className="inline font-semibold uppercase tracking-[0.06em] text-ink-muted">
                      Stand:{' '}
                    </dt>
                    <dd className="inline text-ink">{entry.standSpot}</dd>
                  </div>
                  <div>
                    <dt className="inline font-semibold uppercase tracking-[0.06em] text-ink-muted">
                      Aim:{' '}
                    </dt>
                    <dd className="inline text-ink">{entry.aimCue}</dd>
                  </div>
                </dl>

                <p className="text-[11px] leading-relaxed text-ink-muted">{entry.notes}</p>
              </div>

              {entry.custom && (
                <div className="flex justify-end border-t border-white/[0.05] pt-2">
                  <button
                    type="button"
                    onClick={() => handleDeleteLineup(entry.id)}
                    className="text-[11px] font-medium text-loss/85 transition-colors hover:text-loss"
                  >
                    Delete note
                  </button>
                </div>
              )}
            </article>
          ))}
        </div>
      )}
    </section>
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
    <div className="space-y-4">
      <div
        className="flex flex-wrap gap-1.5 rounded-[10px] border border-white/[0.07] bg-panel px-4 py-3"
        role="group"
        aria-label="Select map"
      >
        {allMaps.map((map) => {
          const active = selectedMap?.name === map.name;
          return (
            <button
              key={map.name}
              type="button"
              aria-pressed={active}
              onClick={() => setSelectedName(map.name)}
              className={
                'rounded-[6px] border px-3 py-1.5 text-xs font-medium transition-colors ' +
                (active
                  ? 'border-accent/55 bg-accent/15 text-ink'
                  : 'border-white/[0.07] bg-[#090D14]/60 text-ink-muted hover:border-white/[0.15] hover:text-ink')
              }
            >
              {map.name}
            </button>
          );
        })}
      </div>

      {selectedMap && (
        <div className="space-y-4">
          <div className="overflow-hidden rounded-[10px] border border-white/[0.07] bg-panel">
            <div className="relative h-44 w-full bg-[#090D14] sm:h-52">
              {heroArt && !bannerFailed ? (
                <img
                  src={heroArt}
                  alt={selectedMap.name}
                  loading="lazy"
                  decoding="async"
                  draggable={false}
                  onError={() => setBannerFailed(true)}
                  className="h-full w-full object-cover opacity-85"
                />
              ) : (
                <div className="flex h-full items-center justify-center text-xs text-ink-muted">
                  Map preview unavailable
                </div>
              )}
              <div
                className="pointer-events-none absolute inset-0 bg-gradient-to-t from-panel via-panel/45 to-transparent"
                aria-hidden="true"
              />
              <div className="absolute bottom-4 left-5 right-5 flex flex-wrap items-end justify-between gap-3">
                <div>
                  <p className="av-eyebrow">Tactical Map</p>
                  <h3 className="mt-1 font-display text-2xl font-bold tracking-tight text-ink">
                    {selectedMap.name}
                  </h3>
                </div>
                <div className="flex items-center gap-2 text-xs tabular-nums">
                  <span className="rounded-[5px] border border-white/[0.08] bg-[#090D14]/80 px-2.5 py-1 font-medium text-ink-muted">
                    {groupedCallouts.length} callouts
                  </span>
                  {hasSchematic && (
                    <span className="rounded-[5px] border border-win/30 bg-win/10 px-2.5 py-1 font-medium text-win">
                      Schematic ready
                    </span>
                  )}
                </div>
              </div>
            </div>
          </div>

          <div className="grid gap-4 lg:grid-cols-2">
            <section className="space-y-3 rounded-[10px] border border-white/[0.07] bg-panel p-5">
              <SectionHeading title="Top-down Minimap" detail="Official minimap radar geometry" />
              <div className="flex aspect-[4/3] items-center justify-center overflow-hidden rounded-[8px] border border-white/[0.06] bg-[#090D14]/80 p-3">
                {selectedMap.minimap && !minimapFailed ? (
                  <img
                    src={selectedMap.minimap}
                    alt={`${selectedMap.name} minimap`}
                    loading="lazy"
                    decoding="async"
                    draggable={false}
                    onError={() => setMinimapFailed(true)}
                    className="h-full w-full object-contain"
                  />
                ) : (
                  <p className="text-xs text-ink-muted">Minimap artwork unavailable.</p>
                )}
              </div>
            </section>

            <section className="space-y-3 rounded-[10px] border border-white/[0.07] bg-panel p-5">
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
                          className="flex items-center justify-between rounded-[7px] border border-white/[0.06] bg-[#090D14]/55 px-3 py-2 text-xs"
                        >
                          <span className="font-medium text-ink">{c.region}</span>
                          <span className="text-[11.5px] text-ink-muted">{c.superRegion}</span>
                        </div>
                      ))}
                    </div>
                  ) : (
                    <p className="text-xs text-ink-muted">No callout data published.</p>
                  )}
                </>
              )}
            </section>
          </div>

          {hasSchematic && groupedCallouts.length > 0 && (
            <section className="space-y-3 rounded-[10px] border border-white/[0.07] bg-panel p-5">
              <SectionHeading
                title="Callouts Directory"
                detail={`${groupedCallouts.length} official sector names for ${selectedMap.name}`}
              />
              <div className="grid gap-2 sm:grid-cols-2 md:grid-cols-3 xl:grid-cols-4">
                {groupedCallouts.map((c) => (
                  <div
                    key={`${c.superRegion}-${c.region}`}
                    className="flex items-center justify-between rounded-[7px] border border-white/[0.06] bg-[#090D14]/55 px-3 py-2 text-xs"
                  >
                    <span className="truncate font-medium text-ink">{c.region}</span>
                    <span className="ml-2 shrink-0 text-[11.5px] text-ink-muted">
                      {c.superRegion}
                    </span>
                  </div>
                ))}
              </div>
            </section>
          )}

          <MapLineupsSection
            mapName={selectedMap.name}
            assets={assets}
            callouts={groupedCallouts}
          />
        </div>
      )}
    </div>
  );
}

function RanksTab({ assets }: { assets: AssetIndex | null }) {
  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3 rounded-[10px] border border-white/[0.07] bg-panel px-4 py-3.5">
        <div>
          <h2 className="font-display text-[15px] font-semibold text-ink">
            Competitive Rank Ladder
          </h2>
          <p className="mt-0.5 text-xs text-ink-muted">
            All 9 tiers from Iron 1 through Radiant. Diamond 1–3 marks the high-elo gate.
          </p>
        </div>
        <Signal tone={assets ? 'live' : 'neutral'}>
          {assets ? 'Official tier art' : 'Vector emblem fallback'}
        </Signal>
      </div>

      <div className="space-y-2.5">
        {RANK_TIERS.map((tier, tierIndex) => {
          const isRadiant = tier.tier === 'Radiant';
          const isDiamond = tier.tier === 'Diamond';
          const divisions = isRadiant ? [1] : [1, 2, 3];

          return (
            <section
              key={tier.tier}
              className={
                'rounded-[10px] border bg-panel p-4 transition-colors ' +
                (isDiamond ? 'border-accent/45 bg-accent/[0.03]' : 'border-white/[0.07]')
              }
            >
              <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                <div className="flex items-center gap-2.5">
                  <span
                    className="size-2 rounded-full"
                    style={{ backgroundColor: tier.color }}
                    aria-hidden="true"
                  />
                  <h3
                    className="font-display text-[15px] font-semibold tracking-tight"
                    style={{ color: tier.color }}
                  >
                    {tier.tier}
                  </h3>
                  {isDiamond && (
                    <span className="rounded-[4px] border border-accent/35 bg-accent/10 px-2 py-0.5 text-[11.5px] font-semibold text-accent">
                      High-elo gate
                    </span>
                  )}
                </div>
                <span className="font-mono text-[11px] tabular-nums text-ink-muted">
                  Tier {tierIndex + 1} / {RANK_TIERS.length}
                </span>
              </div>

              <div
                className={
                  isRadiant ? 'grid gap-2.5 sm:grid-cols-1' : 'grid gap-2.5 sm:grid-cols-3'
                }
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
                        'flex items-center justify-between gap-3 rounded-[8px] border px-3.5 py-2.5 transition-colors ' +
                        (isDiamond
                          ? 'border-accent/25 bg-[#090D14]/75 hover:border-accent/45'
                          : 'border-white/[0.06] bg-[#090D14]/55 hover:border-white/[0.14]')
                      }
                    >
                      <div className="flex items-center gap-3">
                        <RankEmblem
                          index={tierIndex}
                          division={division}
                          radiant={isRadiant}
                          size={32}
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
