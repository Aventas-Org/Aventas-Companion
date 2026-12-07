import { useRef, useState } from 'react';
import type { FormEvent } from 'react';
import { UserIcon } from '../components/icons';
import { PageHeader, SectionHeading, Signal } from '../components/WorkspaceUI';
import { useValorantAssets } from '../hooks/useValorantAssets';
import { AgentFace, RankBadge, RoleMark } from '../components/ValorantGrind';
import { agentArt, mapArt } from '../services/valorant-assets.mjs';

interface ProfileData {
  riotIdName: string;
  riotIdTagline: string;
  region: string;
}

interface ProfileErrors {
  riotIdName?: string;
  riotIdTagline?: string;
  region?: string;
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

const PREVIEW_AGENTS = [
  'Jett',
  'Reyna',
  'Omen',
  'Sova',
  'Killjoy',
  'Clove',
  'Iso',
  'Cypher',
] as const;
const PREVIEW_MAPS = [
  'Ascent',
  'Bind',
  'Haven',
  'Split',
  'Lotus',
  'Sunset',
  'Abyss',
  'Corrode',
] as const;
const PREVIEW_RANKS = [
  { label: 'Silver 3', tier: 'Silver', division: 3, rr: 64 },
  { label: 'Gold 2', tier: 'Gold', division: 2, rr: 48 },
  { label: 'Platinum 3', tier: 'Platinum', division: 3, rr: 72 },
  { label: 'Diamond 2', tier: 'Diamond', division: 2, rr: 55 },
  { label: 'Ascendant 1', tier: 'Ascendant', division: 1, rr: 34 },
  { label: 'Immortal 2', tier: 'Immortal', division: 2, rr: 120 },
  { label: 'Radiant', tier: 'Radiant', division: 1, rr: 450 },
] as const;

const PROFILE_SESSION_KEY = 'aventas.profile.v1';

function readSavedProfile(): ProfileData | null {
  if (typeof window === 'undefined') return null;
  try {
    const raw = window.sessionStorage.getItem(PROFILE_SESSION_KEY);
    if (!raw) return null;
    const parsed = JSON.parse(raw) as Partial<ProfileData>;
    if (
      typeof parsed.riotIdName === 'string' &&
      typeof parsed.riotIdTagline === 'string' &&
      typeof parsed.region === 'string'
    ) {
      return {
        riotIdName: parsed.riotIdName,
        riotIdTagline: parsed.riotIdTagline,
        region: parsed.region,
      };
    }
    return null;
  } catch {
    return null;
  }
}

function writeSavedProfile(profile: ProfileData): void {
  if (typeof window === 'undefined') return;
  try {
    window.sessionStorage.setItem(PROFILE_SESSION_KEY, JSON.stringify(profile));
  } catch {
    // Session storage may be unavailable in restricted contexts.
  }
}

function validateProfile(data: ProfileData): ProfileErrors {
  const errors: ProfileErrors = {};

  const name = data.riotIdName.trim();
  if (!name) {
    errors.riotIdName = 'Riot ID name is required.';
  } else if (!/^[\p{L}\p{N} _.-]{3,16}$/u.test(name)) {
    errors.riotIdName = 'Riot ID name must be 3–16 characters (letters, numbers, spaces, _, ., -).';
  }

  const tagline = data.riotIdTagline.trim();
  if (!tagline) {
    errors.riotIdTagline = 'Tagline is required.';
  } else if (!/^[A-Za-z0-9]{1,5}$/.test(tagline)) {
    errors.riotIdTagline =
      'Tagline must be 1–5 characters and can only contain letters and numbers.';
  }

  if (!data.region) {
    errors.region = 'Select your region.';
  }

  return errors;
}

function getRegionLabel(value: string): string {
  return REGIONS.find((r) => r.value === value)?.label ?? value;
}

export function ProfilePage() {
  const art = useValorantAssets();
  const [form, setForm] = useState<ProfileData>(
    () =>
      readSavedProfile() ?? {
        riotIdName: '',
        riotIdTagline: '',
        region: '',
      },
  );
  const [errors, setErrors] = useState<ProfileErrors>({});
  const [saved, setSaved] = useState<ProfileData | null>(() => readSavedProfile());
  const [hasAttempted, setHasAttempted] = useState(false);

  const [previewAgent, setPreviewAgent] = useState<string>('Jett');
  const [previewMap, setPreviewMap] = useState<string>('Ascent');
  const [previewRankIndex, setPreviewRankIndex] = useState<number>(3);

  const nameRef = useRef<HTMLInputElement>(null);
  const taglineRef = useRef<HTMLInputElement>(null);
  const regionRef = useRef<HTMLSelectElement>(null);

  const handleChange = (field: keyof ProfileData, value: string) => {
    setForm((p) => {
      const next = { ...p, [field]: value };
      if (hasAttempted) {
        setErrors((e) => ({ ...e, [field]: validateProfile(next)[field] }));
      }
      return next;
    });
  };

  const handleBlur = (field: keyof ProfileData) => {
    setHasAttempted(true);
    const fieldError = validateProfile(form)[field];
    setErrors((e) => ({ ...e, [field]: fieldError }));
  };

  const handleSubmit = (e: FormEvent<HTMLFormElement>) => {
    e.preventDefault();
    const trimmed: ProfileData = {
      riotIdName: form.riotIdName.trim(),
      riotIdTagline: form.riotIdTagline.trim(),
      region: form.region,
    };
    const errs = validateProfile(trimmed);
    setErrors(errs);
    setHasAttempted(true);
    if (Object.keys(errs).length > 0) {
      if (errs.riotIdName) nameRef.current?.focus();
      else if (errs.riotIdTagline) taglineRef.current?.focus();
      else if (errs.region) regionRef.current?.focus();
      return;
    }
    setSaved(trimmed);
    writeSavedProfile(trimmed);
  };

  const inputClass = (hasError: boolean) =>
    ['a-input w-full', hasError ? '!border-loss/60' : ''].join(' ');

  const displayName = form.riotIdName.trim() || 'PhoenixMain';
  const displayTag = form.riotIdTagline.trim() || 'NA1';
  const displayRegion = form.region ? getRegionLabel(form.region) : 'Region not selected';
  const cardMap = mapArt(art, previewMap);
  const cardBackdrop = cardMap?.splash ?? cardMap?.banner ?? null;
  const cardRole = agentArt(art, previewAgent)?.role ?? null;
  const previewRank = PREVIEW_RANKS[previewRankIndex] ?? PREVIEW_RANKS[3];

  return (
    <div className="page-stage space-y-7">
      <PageHeader
        eyebrow="Aventas / Identity"
        title="Player profile."
        description="Preview how a Riot ID and Valorant player card could appear locally. This form does not claim or verify an official Riot identity; use the website account for real data."
      />

      <div className="flex items-start gap-3 rounded-[10px] border border-warn/25 bg-warn/5 p-4">
        <UserIcon className="mt-0.5 shrink-0 text-warn" />
        <p className="text-[12px] leading-relaxed text-ink-muted">
          Local prototype: this form only stores your details in browser session storage for this
          session. It does not connect to, verify, or store any Riot account credentials.
        </p>
      </div>

      {saved && (
        <div className="a-panel border-accent/30 bg-accent/[0.06] p-5">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="flex items-center gap-3">
              <UserIcon className="text-accent" />
              <h2 className="font-display text-[15px] font-semibold text-accent">
                Profile saved locally
              </h2>
            </div>
            <Signal tone="accent">Session storage only</Signal>
          </div>
          <dl className="mt-4 grid gap-3 border-t border-line/70 pt-4 sm:grid-cols-3">
            <div>
              <dt className="a-eyebrow">RIOT ID</dt>
              <dd className="mt-1 font-display text-[14px] font-semibold text-ink">
                {saved.riotIdName}#{saved.riotIdTagline}
              </dd>
            </div>
            <div>
              <dt className="a-eyebrow">REGION</dt>
              <dd className="mt-1 text-[13px] text-ink">{getRegionLabel(saved.region)}</dd>
            </div>
            <div>
              <dt className="a-eyebrow">STATUS</dt>
              <dd className="mt-1 text-[13px] text-ink-muted">Local only — not verified</dd>
            </div>
          </dl>
        </div>
      )}

      <div className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_minmax(320px,430px)] lg:items-start">
        <form noValidate onSubmit={handleSubmit} className="workspace-panel p-6">
          <SectionHeading
            title="Riot ID & region"
            detail="Enter a Riot ID to update your local profile and live card preview."
          />
          <div className="mt-5 flex flex-col gap-5">
            <div>
              <label htmlFor="riot-id-name" className="block text-[13px] font-medium text-ink">
                Riot ID name
              </label>
              <p className="mt-1 text-[11px] text-ink-muted">
                3–16 characters. Letters, numbers, spaces, and _ . - allowed.
              </p>
              <input
                ref={nameRef}
                id="riot-id-name"
                type="text"
                value={form.riotIdName}
                onChange={(e) => handleChange('riotIdName', e.target.value)}
                onBlur={() => handleBlur('riotIdName')}
                className={`mt-2 ${inputClass(!!errors.riotIdName)}`}
                placeholder="e.g., PhoenixMain"
                aria-invalid={errors.riotIdName ? 'true' : 'false'}
                aria-describedby={errors.riotIdName ? 'riot-id-name-error' : undefined}
              />
              {errors.riotIdName && (
                <p id="riot-id-name-error" role="alert" className="mt-1.5 text-xs text-loss">
                  {errors.riotIdName}
                </p>
              )}
            </div>

            <div>
              <label htmlFor="riot-id-tagline" className="block text-[13px] font-medium text-ink">
                Riot ID tagline
              </label>
              <p className="mt-1 text-[11px] text-ink-muted">
                1–5 characters. Letters and numbers only.
              </p>
              <input
                ref={taglineRef}
                id="riot-id-tagline"
                type="text"
                value={form.riotIdTagline}
                onChange={(e) => handleChange('riotIdTagline', e.target.value)}
                onBlur={() => handleBlur('riotIdTagline')}
                className={`mt-2 ${inputClass(!!errors.riotIdTagline)}`}
                placeholder="e.g., NA1"
                maxLength={5}
                aria-invalid={errors.riotIdTagline ? 'true' : 'false'}
                aria-describedby={errors.riotIdTagline ? 'riot-id-tagline-error' : undefined}
              />
              {errors.riotIdTagline && (
                <p id="riot-id-tagline-error" role="alert" className="mt-1.5 text-xs text-loss">
                  {errors.riotIdTagline}
                </p>
              )}
            </div>

            <div>
              <label htmlFor="region" className="block text-[13px] font-medium text-ink">
                Region
              </label>
              <select
                ref={regionRef}
                id="region"
                value={form.region}
                onChange={(e) => handleChange('region', e.target.value)}
                onBlur={() => handleBlur('region')}
                className={`mt-2 ${inputClass(!!errors.region)}`}
                aria-invalid={errors.region ? 'true' : 'false'}
                aria-describedby={errors.region ? 'region-error' : undefined}
              >
                <option value="">Select a region…</option>
                {REGIONS.map((region) => (
                  <option key={region.value} value={region.value}>
                    {region.label}
                  </option>
                ))}
              </select>
              {errors.region && (
                <p id="region-error" role="alert" className="mt-1.5 text-xs text-loss">
                  {errors.region}
                </p>
              )}
            </div>

            <div className="grid gap-3 border-t border-line pt-4 sm:grid-cols-3">
              <div>
                <label
                  htmlFor="preview-agent"
                  className="block text-[11px] font-medium text-ink-muted"
                >
                  Card agent
                </label>
                <select
                  id="preview-agent"
                  value={previewAgent}
                  onChange={(e) => setPreviewAgent(e.target.value)}
                  className="a-input mt-1.5 w-full text-[12px]"
                >
                  {PREVIEW_AGENTS.map((agent) => (
                    <option key={agent} value={agent}>
                      {agent}
                    </option>
                  ))}
                </select>
              </div>
              <div>
                <label
                  htmlFor="preview-map"
                  className="block text-[11px] font-medium text-ink-muted"
                >
                  Card backdrop
                </label>
                <select
                  id="preview-map"
                  value={previewMap}
                  onChange={(e) => setPreviewMap(e.target.value)}
                  className="a-input mt-1.5 w-full text-[12px]"
                >
                  {PREVIEW_MAPS.map((map) => (
                    <option key={map} value={map}>
                      {map}
                    </option>
                  ))}
                </select>
              </div>
              <div>
                <label
                  htmlFor="preview-rank"
                  className="block text-[11px] font-medium text-ink-muted"
                >
                  Card rank
                </label>
                <select
                  id="preview-rank"
                  value={previewRankIndex}
                  onChange={(e) => setPreviewRankIndex(Number(e.target.value))}
                  className="a-input mt-1.5 w-full text-[12px]"
                >
                  {PREVIEW_RANKS.map((r, idx) => (
                    <option key={r.label} value={idx}>
                      {r.label}
                    </option>
                  ))}
                </select>
              </div>
            </div>

            <button type="submit" className="a-button a-button-primary mt-1 self-start !px-5">
              Save Profile
            </button>
          </div>
        </form>

        <aside
          className="workspace-panel overflow-hidden"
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
              <div className="h-full w-full bg-gradient-to-br from-accent/20 via-panel to-app" />
            )}
            <div className="absolute inset-0 bg-gradient-to-t from-panel via-panel/45 to-transparent" />
            <div className="absolute left-4 right-4 top-3 flex items-center justify-between gap-2">
              <Signal tone="neutral">Local card preview</Signal>
              <span className="rounded bg-app/75 px-2 py-0.5 text-[10px] font-medium text-ink-muted backdrop-blur-sm">
                {previewMap}
              </span>
            </div>
          </div>

          <div className="space-y-5 p-5">
            <div className="-mt-11 relative flex items-end gap-3.5">
              <div className="rounded-[10px] border-2 border-panel bg-app p-0.5 shadow-lg">
                <AgentFace agent={previewAgent} art={art} size={56} />
              </div>
              <div className="min-w-0 pb-0.5">
                <h2 className="truncate font-display text-[20px] font-semibold tracking-[-.025em] text-ink">
                  {displayName}
                  <span className="text-ink-muted">#{displayTag}</span>
                </h2>
                <p className="mt-0.5 truncate text-[11px] text-ink-muted">{displayRegion}</p>
              </div>
            </div>

            <div className="flex flex-wrap items-center justify-between gap-3 rounded-[8px] border border-line bg-app/55 p-3.5">
              <div>
                <p className="a-eyebrow mb-1.5">COMPETITIVE RANK</p>
                <RankBadge
                  rank={{
                    tier: previewRank.tier,
                    division: previewRank.division,
                    rr: previewRank.rr,
                  }}
                  art={art}
                  size="md"
                  showRR
                />
              </div>
              <div className="text-right">
                <p className="a-eyebrow mb-1.5">FEATURED AGENT</p>
                <p className="inline-flex items-center gap-1.5 text-[12px] font-semibold text-ink">
                  {cardRole && <RoleMark role={cardRole} art={art} size={13} />}
                  {previewAgent}
                </p>
              </div>
            </div>

            <p className="border-t border-line pt-3 text-[11px] leading-5 text-ink-muted">
              Visual preview only. Connect your official Riot account on the Aventas website to sync
              verified rank and match history.
            </p>
          </div>
        </aside>
      </div>
    </div>
  );
}
