import { useEffect, useRef, useState } from 'react';
import type { FormEvent } from 'react';
import { PageHeader, SectionHeading, Signal } from '../components/WorkspaceUI';
import { useValorantAssets } from '../hooks/useValorantAssets';
import { AgentFace, RankBadge, RoleMark } from '../components/ValorantGrind';
import { agentArt, mapArt } from '../services/valorant-assets.mjs';
import { AGENT_ROLES, RANK_TIERS, ROLES } from '../services/grind.mjs';
import {
  DEFAULT_PROFILE,
  isValidHexColor,
  resetProfile,
  saveProfile,
  useProfile,
  type PlayerProfile,
  type ProfileRole,
} from '../services/profile';

interface ProfileErrors {
  displayName?: string;
  riotIdName?: string;
  riotIdTagline?: string;
  cardAccent?: string;
}

const REGIONS = [
  { value: 'na', label: 'North America (NA)' },
  { value: 'ap', label: 'Asia Pacific (AP)' },
  { value: 'br', label: 'Brazil (BR)' },
  { value: 'eu', label: 'Europe (EU)' },
  { value: 'kr', label: 'Korea (KR)' },
  { value: 'latam', label: 'Latin America (LATAM)' },
  { value: 'mena', label: 'Middle East & North Africa (MENA)' },
  { value: 'tr', label: 'Turkey (TR)' },
] as const;

const AGENTS = Object.keys(AGENT_ROLES);

const MAPS = [
  'Ascent',
  'Bind',
  'Haven',
  'Split',
  'Icebox',
  'Breeze',
  'Fracture',
  'Pearl',
  'Lotus',
  'Sunset',
  'Abyss',
  'Corrode',
] as const;

const RANK_OPTIONS: string[] = RANK_TIERS.flatMap(({ tier }) =>
  tier === 'Radiant' ? ['Radiant'] : [`${tier} 1`, `${tier} 2`, `${tier} 3`],
);

const ACCENT_SWATCHES = [
  { label: 'Sky', hex: '#38BDF8' },
  { label: 'Crimson', hex: '#E11D48' },
  { label: 'Emerald', hex: '#34D399' },
  { label: 'Amber', hex: '#F59E0B' },
  { label: 'Violet', hex: '#A78BFA' },
  { label: 'Coral', hex: '#FB7185' },
] as const;

function validateForm(data: PlayerProfile): ProfileErrors {
  const errors: ProfileErrors = {};

  if (data.displayName.trim().length > 28) {
    errors.displayName = 'Display name must be 28 characters or fewer.';
  }

  const name = data.riotIdName.trim();
  const tagline = data.riotIdTagline.trim();

  if (name && !/^[\p{L}\p{N} _.-]{3,16}$/u.test(name)) {
    errors.riotIdName = 'Riot ID name must be 3–16 characters (letters, numbers, spaces, _, ., -).';
  } else if (!name && tagline) {
    errors.riotIdName = 'Enter a Riot ID name to pair with your tagline.';
  }

  if (tagline && !/^[A-Za-z0-9]{1,5}$/.test(tagline)) {
    errors.riotIdTagline = 'Tagline must be 1–5 characters (letters and numbers only).';
  } else if (name && !tagline) {
    errors.riotIdTagline = 'Enter a tagline (e.g. NA1) to pair with your Riot ID.';
  }

  if (!isValidHexColor(data.cardAccent)) {
    errors.cardAccent = 'Use a valid 3- or 6-digit hex color (e.g. #38BDF8).';
  }

  return errors;
}

function getRegionLabel(value: string): string {
  return REGIONS.find((r) => r.value === value)?.label ?? 'No region selected';
}

export function ProfilePage() {
  const art = useValorantAssets();
  const stored = useProfile();

  const [draft, setDraft] = useState<PlayerProfile>(() => stored);
  const [errors, setErrors] = useState<ProfileErrors>({});
  const [statusNote, setStatusNote] = useState<'saved' | 'reset' | null>(null);

  const nameRef = useRef<HTMLInputElement>(null);
  const taglineRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    setDraft(stored);
  }, [stored]);

  const isDirty = JSON.stringify(draft) !== JSON.stringify(stored);

  const updateField = <K extends keyof PlayerProfile>(field: K, value: PlayerProfile[K]) => {
    setStatusNote(null);
    setDraft((prev) => {
      const next = { ...prev, [field]: value };
      if (Object.keys(errors).length > 0) {
        setErrors(validateForm(next));
      }
      return next;
    });
  };

  const handleSubmit = (e: FormEvent<HTMLFormElement>) => {
    e.preventDefault();
    const cleaned: PlayerProfile = {
      ...draft,
      displayName: draft.displayName.trim(),
      riotIdName: draft.riotIdName.trim(),
      riotIdTagline: draft.riotIdTagline.trim(),
      bio: draft.bio.trim(),
      cardAccent: draft.cardAccent.trim(),
    };

    const errs = validateForm(cleaned);
    setErrors(errs);
    if (Object.keys(errs).length > 0) {
      if (errs.riotIdName) nameRef.current?.focus();
      else if (errs.riotIdTagline) taglineRef.current?.focus();
      return;
    }

    const saved = saveProfile(cleaned);
    setDraft(saved);
    setStatusNote('saved');
  };

  const handleReset = () => {
    const fresh = resetProfile();
    setDraft(fresh);
    setErrors({});
    setStatusNote('reset');
  };

  const inputClass = (hasError: boolean) =>
    ['a-input w-full', hasError ? '!border-loss/60' : ''].join(' ');

  const cardAccent = isValidHexColor(draft.cardAccent)
    ? draft.cardAccent.trim()
    : DEFAULT_PROFILE.cardAccent;
  const cardTitle = draft.displayName.trim() || draft.riotIdName.trim() || 'PhoenixMain';
  const cardRiotId =
    draft.riotIdName.trim() && draft.riotIdTagline.trim()
      ? `${draft.riotIdName.trim()}#${draft.riotIdTagline.trim()}`
      : draft.riotIdName.trim()
        ? `${draft.riotIdName.trim()}#NA1`
        : 'PhoenixMain#NA1';
  const cardRegion = getRegionLabel(draft.region);
  const cardMap = mapArt(art, draft.favoriteMap);
  const cardBackdrop = cardMap?.splash ?? cardMap?.banner ?? null;
  const agentRole = agentArt(art, draft.favoriteAgent)?.role ?? draft.role;

  return (
    <div className="page-stage space-y-7">
      <PageHeader
        eyebrow="Aventas / Identity"
        title="Profile Studio"
        description="Customize your local player card, preferred role, favorite agent, map banner, and competitive rank targets."
      />

      <div className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_minmax(340px,430px)] lg:items-start">
        <form noValidate onSubmit={handleSubmit} className="space-y-6">
          <section className="workspace-panel p-6">
            <SectionHeading
              title="Identity & Riot ID"
              detail="Display name appears across your local workspace; Riot ID and region are optional."
            />

            <div className="mt-5 grid gap-4 sm:grid-cols-2">
              <div className="sm:col-span-2">
                <label htmlFor="display-name" className="block text-[13px] font-medium text-ink">
                  Display name
                </label>
                <input
                  id="display-name"
                  type="text"
                  maxLength={28}
                  value={draft.displayName}
                  onChange={(e) => updateField('displayName', e.target.value)}
                  className={`mt-1.5 ${inputClass(!!errors.displayName)}`}
                  placeholder="e.g., Aventas Ace"
                />
                {errors.displayName && (
                  <p role="alert" className="mt-1.5 text-xs text-loss">
                    {errors.displayName}
                  </p>
                )}
              </div>

              <div>
                <label htmlFor="riot-id-name" className="block text-[13px] font-medium text-ink">
                  Riot ID name
                </label>
                <input
                  ref={nameRef}
                  id="riot-id-name"
                  type="text"
                  value={draft.riotIdName}
                  onChange={(e) => updateField('riotIdName', e.target.value)}
                  className={`mt-1.5 ${inputClass(!!errors.riotIdName)}`}
                  placeholder="e.g., PhoenixMain"
                  aria-invalid={errors.riotIdName ? 'true' : 'false'}
                />
                {errors.riotIdName && (
                  <p role="alert" className="mt-1.5 text-xs text-loss">
                    {errors.riotIdName}
                  </p>
                )}
              </div>

              <div>
                <label htmlFor="riot-id-tagline" className="block text-[13px] font-medium text-ink">
                  Tagline
                </label>
                <input
                  ref={taglineRef}
                  id="riot-id-tagline"
                  type="text"
                  maxLength={5}
                  value={draft.riotIdTagline}
                  onChange={(e) => updateField('riotIdTagline', e.target.value)}
                  className={`mt-1.5 ${inputClass(!!errors.riotIdTagline)}`}
                  placeholder="e.g., NA1"
                  aria-invalid={errors.riotIdTagline ? 'true' : 'false'}
                />
                {errors.riotIdTagline && (
                  <p role="alert" className="mt-1.5 text-xs text-loss">
                    {errors.riotIdTagline}
                  </p>
                )}
              </div>

              <div className="sm:col-span-2">
                <label htmlFor="region" className="block text-[13px] font-medium text-ink">
                  Region
                </label>
                <select
                  id="region"
                  value={draft.region}
                  onChange={(e) => updateField('region', e.target.value)}
                  className="a-input mt-1.5 w-full"
                >
                  <option value="">Select a region…</option>
                  {REGIONS.map((region) => (
                    <option key={region.value} value={region.value}>
                      {region.label}
                    </option>
                  ))}
                </select>
              </div>

              <div className="sm:col-span-2">
                <div className="flex items-center justify-between">
                  <label htmlFor="profile-bio" className="block text-[13px] font-medium text-ink">
                    Player bio
                  </label>
                  <span className="text-[11px] text-ink-muted">{draft.bio.length}/160</span>
                </div>
                <textarea
                  id="profile-bio"
                  rows={2}
                  maxLength={160}
                  value={draft.bio}
                  onChange={(e) => updateField('bio', e.target.value)}
                  className="a-input mt-1.5 w-full resize-none"
                  placeholder="Short note, playstyle, or duo queue goal…"
                />
              </div>
            </div>
          </section>

          <section className="workspace-panel p-6">
            <SectionHeading
              title="Role & favorite agent"
              detail="Pick your main role and featured agent for your player card."
            />

            <div className="mt-4">
              <p className="mb-2 text-[12px] font-medium text-ink-muted">Preferred role</p>
              <div className="grid grid-cols-2 gap-2 sm:grid-cols-4">
                {ROLES.map((r) => {
                  const role = r as ProfileRole;
                  const active = draft.role === role;
                  return (
                    <button
                      key={role}
                      type="button"
                      onClick={() => updateField('role', role)}
                      aria-pressed={active}
                      className={[
                        'flex items-center gap-2 rounded-[8px] border px-3 py-2 text-[12px] font-medium transition-colors',
                        active
                          ? 'border-accent/60 bg-accent/15 text-ink'
                          : 'border-line bg-app/50 text-ink-muted hover:border-ink-muted/50 hover:text-ink',
                      ].join(' ')}
                    >
                      <RoleMark role={role} art={art} size={15} />
                      <span>{role}</span>
                    </button>
                  );
                })}
              </div>
            </div>

            <div className="mt-5">
              <div className="mb-2 flex items-center justify-between">
                <p className="text-[12px] font-medium text-ink-muted">Favorite agent</p>
                <span className="text-[12px] font-semibold text-ink">{draft.favoriteAgent}</span>
              </div>
              <div className="grid grid-cols-4 gap-2 sm:grid-cols-7">
                {AGENTS.map((agent) => {
                  const active = draft.favoriteAgent === agent;
                  return (
                    <button
                      key={agent}
                      type="button"
                      onClick={() => updateField('favoriteAgent', agent)}
                      aria-pressed={active}
                      title={agent}
                      className={[
                        'flex flex-col items-center gap-1.5 rounded-[8px] border p-2 text-center transition-colors',
                        active
                          ? 'border-accent/70 bg-accent/15 text-ink'
                          : 'border-line bg-app/45 text-ink-muted hover:border-ink-muted/50 hover:text-ink',
                      ].join(' ')}
                    >
                      <AgentFace agent={agent} art={art} size={32} />
                      <span className="w-full truncate text-[10px] font-medium">{agent}</span>
                    </button>
                  );
                })}
              </div>
            </div>
          </section>

          <section className="workspace-panel p-6">
            <SectionHeading
              title="Map banner & rank targets"
              detail="Choose your card backdrop and track where you are aiming this act."
            />

            <div className="mt-4">
              <div className="mb-2 flex items-center justify-between">
                <p className="text-[12px] font-medium text-ink-muted">Favorite map / banner</p>
                <span className="text-[12px] font-semibold text-ink">{draft.favoriteMap}</span>
              </div>
              <div className="grid grid-cols-3 gap-2 sm:grid-cols-4">
                {MAPS.map((map) => {
                  const active = draft.favoriteMap === map;
                  const mArt = mapArt(art, map);
                  const thumb = mArt?.banner ?? mArt?.splash ?? null;
                  return (
                    <button
                      key={map}
                      type="button"
                      onClick={() => updateField('favoriteMap', map)}
                      aria-pressed={active}
                      className={[
                        'group relative h-14 overflow-hidden rounded-[8px] border text-left transition-all',
                        active
                          ? 'border-accent ring-1 ring-accent/40'
                          : 'border-line hover:border-ink-muted/60',
                      ].join(' ')}
                    >
                      {thumb ? (
                        <img
                          src={thumb}
                          alt=""
                          className="h-full w-full object-cover opacity-55 transition-opacity group-hover:opacity-75"
                          draggable={false}
                        />
                      ) : (
                        <div className="h-full w-full bg-app/80" />
                      )}
                      <div className="absolute inset-0 bg-gradient-to-t from-panel/90 via-panel/35 to-transparent" />
                      <span className="absolute bottom-1.5 left-2 text-[11px] font-semibold text-ink">
                        {map}
                      </span>
                    </button>
                  );
                })}
              </div>
            </div>

            <div className="mt-5 grid gap-4 border-t border-line pt-5 sm:grid-cols-2">
              <div>
                <label htmlFor="showcase-rank" className="block text-[13px] font-medium text-ink">
                  Showcase rank
                </label>
                <select
                  id="showcase-rank"
                  value={draft.showcaseRank}
                  onChange={(e) => updateField('showcaseRank', e.target.value)}
                  className="a-input mt-1.5 w-full"
                >
                  {RANK_OPTIONS.map((rank) => (
                    <option key={rank} value={rank}>
                      {rank}
                    </option>
                  ))}
                </select>
                <div className="mt-2">
                  <RankBadge rank={draft.showcaseRank} art={art} size="sm" />
                </div>
              </div>

              <div>
                <label htmlFor="target-rank" className="block text-[13px] font-medium text-ink">
                  Target rank
                </label>
                <select
                  id="target-rank"
                  value={draft.targetRank}
                  onChange={(e) => updateField('targetRank', e.target.value)}
                  className="a-input mt-1.5 w-full"
                >
                  {RANK_OPTIONS.map((rank) => (
                    <option key={rank} value={rank}>
                      {rank}
                    </option>
                  ))}
                </select>
                <div className="mt-2">
                  <RankBadge rank={draft.targetRank} art={art} size="sm" />
                </div>
              </div>
            </div>
          </section>

          <section className="workspace-panel p-6">
            <SectionHeading
              title="Card appearance"
              detail="Pick an accent color and choose what details appear on your card."
            />

            <div className="mt-4 flex flex-wrap items-center gap-3">
              {ACCENT_SWATCHES.map((swatch) => {
                const active = cardAccent.toLowerCase() === swatch.hex.toLowerCase();
                return (
                  <button
                    key={swatch.hex}
                    type="button"
                    onClick={() => updateField('cardAccent', swatch.hex)}
                    aria-label={`${swatch.label} (${swatch.hex})`}
                    aria-pressed={active}
                    title={swatch.label}
                    className={[
                      'flex h-8 w-8 items-center justify-center rounded-full border-2 transition-transform',
                      active ? 'scale-110 border-ink' : 'border-transparent hover:scale-105',
                    ].join(' ')}
                    style={{ backgroundColor: swatch.hex }}
                  />
                );
              })}

              <div className="ml-auto flex items-center gap-2">
                <label htmlFor="card-accent-hex" className="text-[12px] text-ink-muted">
                  Custom hex
                </label>
                <input
                  id="card-accent-hex"
                  type="text"
                  maxLength={7}
                  value={draft.cardAccent}
                  onChange={(e) => updateField('cardAccent', e.target.value)}
                  className={`w-24 font-mono text-[12px] ${inputClass(!!errors.cardAccent)}`}
                  placeholder="#38BDF8"
                />
              </div>
            </div>
            {errors.cardAccent && (
              <p role="alert" className="mt-2 text-xs text-loss">
                {errors.cardAccent}
              </p>
            )}

            <div className="mt-5 grid gap-3 border-t border-line pt-4 sm:grid-cols-2">
              <label className="flex cursor-pointer items-center justify-between rounded-[8px] border border-line bg-app/45 px-3.5 py-2.5 text-[12px] text-ink">
                <span>Show ranks on card</span>
                <input
                  type="checkbox"
                  checked={draft.showRankOnCard}
                  onChange={(e) => updateField('showRankOnCard', e.target.checked)}
                  className="h-4 w-4 accent-accent"
                />
              </label>
              <label className="flex cursor-pointer items-center justify-between rounded-[8px] border border-line bg-app/45 px-3.5 py-2.5 text-[12px] text-ink">
                <span>Show bio on card</span>
                <input
                  type="checkbox"
                  checked={draft.showBioOnCard}
                  onChange={(e) => updateField('showBioOnCard', e.target.checked)}
                  className="h-4 w-4 accent-accent"
                />
              </label>
            </div>

            <div className="mt-6 flex flex-wrap items-center gap-3 border-t border-line pt-5">
              <button type="submit" className="a-button a-button-primary !px-5">
                Save profile
              </button>
              <button type="button" onClick={handleReset} className="a-button !px-4">
                Reset to defaults
              </button>
              {statusNote === 'saved' && !isDirty && <Signal tone="accent">Saved locally</Signal>}
              {statusNote === 'reset' && !isDirty && (
                <Signal tone="neutral">Reset to defaults</Signal>
              )}
              {isDirty && <span className="text-[11px] text-ink-muted">Unsaved changes</span>}
            </div>
          </section>
        </form>

        <aside
          className="workspace-panel sticky top-6 overflow-hidden"
          style={{ borderColor: `${cardAccent}55` }}
          aria-label="Live Valorant Player Card preview"
        >
          <div className="relative h-36 w-full overflow-hidden border-b border-line bg-app">
            {cardBackdrop ? (
              <img
                src={cardBackdrop}
                alt=""
                className="h-full w-full object-cover opacity-65"
                draggable={false}
              />
            ) : (
              <div
                className="h-full w-full"
                style={{
                  background: `linear-gradient(135deg, ${cardAccent}33 0%, transparent 70%)`,
                }}
              />
            )}
            <div className="absolute inset-0 bg-gradient-to-t from-panel via-panel/45 to-transparent" />
            <div className="absolute left-4 right-4 top-3 flex items-center justify-between gap-2">
              <span
                className="inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-[10px] font-semibold backdrop-blur-sm"
                style={{
                  borderColor: `${cardAccent}66`,
                  backgroundColor: `${cardAccent}22`,
                  color: cardAccent,
                }}
              >
                <RoleMark role={draft.role} art={art} size={11} />
                {draft.role}
              </span>
              <span className="rounded bg-app/75 px-2 py-0.5 text-[10px] font-medium text-ink-muted backdrop-blur-sm">
                {draft.favoriteMap}
              </span>
            </div>
          </div>

          <div className="space-y-4 p-5">
            <div className="relative -mt-11 flex items-end gap-3.5">
              <div
                className="rounded-[10px] border-2 bg-app p-0.5 shadow-lg"
                style={{ borderColor: cardAccent }}
              >
                <AgentFace agent={draft.favoriteAgent} art={art} size={56} />
              </div>
              <div className="min-w-0 pb-0.5">
                <h2 className="truncate font-display text-[20px] font-semibold tracking-[-.025em] text-ink">
                  {cardTitle}
                </h2>
                <p className="mt-0.5 truncate text-[11px] text-ink-muted">
                  {cardRiotId} · {cardRegion}
                </p>
              </div>
            </div>

            {draft.showBioOnCard && draft.bio.trim() && (
              <p className="rounded-[8px] border border-line/80 bg-app/45 px-3 py-2.5 text-[12px] leading-relaxed text-ink-muted">
                {draft.bio.trim()}
              </p>
            )}

            {draft.showRankOnCard && (
              <div className="grid grid-cols-2 gap-3 rounded-[8px] border border-line bg-app/55 p-3.5">
                <div>
                  <p className="a-eyebrow mb-1.5">SHOWCASE</p>
                  <RankBadge rank={draft.showcaseRank} art={art} size="sm" />
                </div>
                <div>
                  <p className="a-eyebrow mb-1.5">TARGET</p>
                  <RankBadge rank={draft.targetRank} art={art} size="sm" />
                </div>
              </div>
            )}

            <div className="flex items-center justify-between rounded-[8px] border border-line/80 bg-app/40 px-3.5 py-2.5">
              <span className="a-eyebrow">FEATURED AGENT</span>
              <span className="inline-flex items-center gap-1.5 text-[12px] font-semibold text-ink">
                {agentRole && <RoleMark role={agentRole} art={art} size={13} />}
                {draft.favoriteAgent}
              </span>
            </div>

            <p className="border-t border-line pt-3 text-[11px] leading-5 text-ink-muted">
              Saved locally in this browser. Connect your official Riot account on the Aventas
              website to sync verified rank and match history.
            </p>
          </div>
        </aside>
      </div>
    </div>
  );
}
