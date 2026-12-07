import { useEffect, useState } from 'react';
import { getVersion } from '@tauri-apps/api/app';
import { SectionCard } from '../components/SectionCard';
import {
  applyCloseToTray,
  applyLaunchOnStartup,
  readLaunchOnStartup,
} from '../platform/desktopPrefs';
import { AccountPrivacy } from '../components/AccountPrivacy';
import { UpdatesCard } from '../components/UpdatesCard';
import { CrashReportsCard } from '../components/CrashReportsCard';
import { DiscordPresenceCard } from '../components/DiscordPresenceCard';
import { SegmentedControl } from '../components/SegmentedControl';
import { ThemePreview } from '../components/ThemePreview';
import { PageHeader } from '../components/WorkspaceUI';
import { CheckIcon } from '../components/icons';
import { useTheme } from '../hooks/useTheme';
import { isDesktopShell } from '../services/overlayWindow';
import {
  clearAssetCache,
  exportLocalCompanionData,
  resetAllLocalData,
} from '../services/localData';
import { resetProfile } from '../services/profile';
import {
  ACCENT_OPTIONS,
  THEME_PRESETS,
  THEME_STYLES,
  hexToChannels,
  type ThemeStyle,
} from '../services/themePresets';

/** Filter shown next to the preset grid. */
type PresetFilter = 'all' | 'dark' | 'light';
type SettingsSectionId = 'appearance' | 'general' | 'notifications' | 'advanced';

const FILTER_OPTIONS = [
  { value: 'all' as const, label: 'All' },
  { value: 'dark' as const, label: 'Dark' },
  { value: 'light' as const, label: 'Light' },
];

const SETTINGS_SECTIONS: { id: SettingsSectionId; label: string }[] = [
  { id: 'appearance', label: 'Appearance' },
  { id: 'general', label: 'General' },
  { id: 'notifications', label: 'Notifications' },
  { id: 'advanced', label: 'Advanced' },
];

const PREFS_STORAGE_KEY = 'aventas.prefs';

interface CompanionPrefs {
  launchOnStartup: boolean;
  minimizeToTray: boolean;
  overlayAutoHide: boolean;
  notifyLevelUp: boolean;
  notifyMatchSummary: boolean;
  notifyTournament: boolean;
}

const DEFAULT_PREFS: CompanionPrefs = {
  launchOnStartup: false,
  minimizeToTray: true,
  overlayAutoHide: true,
  notifyLevelUp: true,
  notifyMatchSummary: true,
  notifyTournament: true,
};

function readPrefs(): CompanionPrefs {
  if (typeof window === 'undefined') return DEFAULT_PREFS;
  try {
    const raw = window.localStorage.getItem(PREFS_STORAGE_KEY);
    if (!raw) return DEFAULT_PREFS;
    const parsed = JSON.parse(raw) as Partial<CompanionPrefs>;
    return {
      launchOnStartup:
        typeof parsed.launchOnStartup === 'boolean'
          ? parsed.launchOnStartup
          : DEFAULT_PREFS.launchOnStartup,
      minimizeToTray:
        typeof parsed.minimizeToTray === 'boolean'
          ? parsed.minimizeToTray
          : DEFAULT_PREFS.minimizeToTray,
      overlayAutoHide:
        typeof parsed.overlayAutoHide === 'boolean'
          ? parsed.overlayAutoHide
          : DEFAULT_PREFS.overlayAutoHide,
      notifyLevelUp:
        typeof parsed.notifyLevelUp === 'boolean'
          ? parsed.notifyLevelUp
          : DEFAULT_PREFS.notifyLevelUp,
      notifyMatchSummary:
        typeof parsed.notifyMatchSummary === 'boolean'
          ? parsed.notifyMatchSummary
          : DEFAULT_PREFS.notifyMatchSummary,
      notifyTournament:
        typeof parsed.notifyTournament === 'boolean'
          ? parsed.notifyTournament
          : DEFAULT_PREFS.notifyTournament,
    };
  } catch {
    return DEFAULT_PREFS;
  }
}

function writePrefs(prefs: CompanionPrefs): void {
  if (typeof window === 'undefined') return;
  try {
    window.localStorage.setItem(PREFS_STORAGE_KEY, JSON.stringify(prefs));
  } catch {
    // Storage may be unavailable; keep preferences in memory for this session.
  }
}

function Swatch({ color, label }: { color: string; label: string }) {
  return (
    <div className="flex flex-col gap-1.5" title={`${label} — ${color}`}>
      <span
        className="h-8 w-16 rounded-md border border-line"
        style={{ backgroundColor: color }}
        aria-hidden="true"
      />
      <span className="text-[10px] uppercase tracking-wider text-ink-muted">{label}</span>
    </div>
  );
}

function ToggleRow({
  id,
  label,
  description,
  checked,
  onChange,
}: {
  id: string;
  label: string;
  description: string;
  checked: boolean;
  onChange: (next: boolean) => void;
}) {
  return (
    <div className="flex items-start justify-between gap-4 border-b border-line/70 py-3.5 first:pt-0 last:border-0 last:pb-0">
      <div className="min-w-0">
        <label htmlFor={id} className="block cursor-pointer text-[13px] font-medium text-ink">
          {label}
        </label>
        <p className="mt-1 text-[11px] leading-relaxed text-ink-muted">{description}</p>
      </div>
      <button
        id={id}
        type="button"
        role="switch"
        aria-checked={checked}
        onClick={() => onChange(!checked)}
        className={[
          'relative mt-0.5 inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full border transition-colors',
          'focus:outline-none focus-visible:ring-2 focus-visible:ring-accent/60',
          checked ? 'border-accent bg-accent' : 'border-line bg-app',
        ].join(' ')}
      >
        <span
          className={[
            'inline-block h-4 w-4 rounded-full transition-transform',
            checked ? 'translate-x-5 bg-accent-ink' : 'translate-x-1 bg-ink-muted',
          ].join(' ')}
        />
      </button>
    </div>
  );
}

export function SettingsPage() {
  const theme = useTheme();
  const [activeSection, setActiveSection] = useState<SettingsSectionId>('appearance');
  const [filter, setFilter] = useState<PresetFilter>('all');
  const [prefs, setPrefs] = useState<CompanionPrefs>(() => readPrefs());
  const [appVersion, setAppVersion] = useState<string>('0.1.0');
  const [advancedStatus, setAdvancedStatus] = useState<string | null>(null);
  const [confirmReset, setConfirmReset] = useState(false);

  useEffect(() => {
    let cancelled = false;
    if (!isDesktopShell()) return;
    getVersion()
      .then((version) => {
        if (!cancelled && version) setAppVersion(version);
      })
      .catch(() => {
        // Fallback version remains displayed outside Tauri desktop shell.
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const savePref = (key: keyof CompanionPrefs, value: boolean) => {
    setPrefs((prev) => {
      const next = { ...prev, [key]: value };
      writePrefs(next);
      return next;
    });
  };
  const updatePref = (key: keyof CompanionPrefs, value: boolean) => {
    savePref(key, value);
    if (key === 'minimizeToTray') void applyCloseToTray(value);
    if (key === 'launchOnStartup') {
      // Show what Windows actually accepted.
      void applyLaunchOnStartup(value).then((actual) => {
        if (actual !== null && actual !== value) savePref(key, actual);
      });
    }
  };

  useEffect(() => {
    let cancelled = false;
    void readLaunchOnStartup().then((actual) => {
      if (!cancelled && actual !== null) savePref('launchOnStartup', actual);
    });
    return () => {
      cancelled = true;
    };
  }, []);

  const handleExportData = () => {
    try {
      const payload = exportLocalCompanionData();
      const blob = new Blob([payload], { type: 'application/json' });
      const url = URL.createObjectURL(blob);
      const link = document.createElement('a');
      link.href = url;
      link.download = `aventas-companion-export-${new Date().toISOString().slice(0, 10)}.json`;
      document.body.appendChild(link);
      link.click();
      document.body.removeChild(link);
      URL.revokeObjectURL(url);
      setAdvancedStatus('Exported local Companion data as JSON.');
    } catch {
      setAdvancedStatus('Could not export local data in this browser context.');
    }
  };

  const handleClearAssetCache = () => {
    clearAssetCache();
    setAdvancedStatus('Cleared cached VALORANT asset index.');
  };

  const handleFullReset = () => {
    resetAllLocalData();
    resetProfile();
    theme.resetTheme();
    setPrefs(DEFAULT_PREFS);
    setConfirmReset(false);
    setAdvancedStatus('All local Companion data and preferences have been reset.');
  };

  const activePreset = THEME_PRESETS.find((preset) => preset.id === theme.presetId);
  // Auto matches both filters: it can resolve either way, so hiding it would be
  // more confusing than leaving it visible under both.
  const visiblePresets = THEME_PRESETS.filter(
    (preset) => filter === 'all' || preset.kind === filter || preset.kind === 'auto',
  );

  return (
    <div className="page-stage space-y-7">
      <PageHeader
        eyebrow="Aventas / Preferences"
        title="Settings"
        description="Make Aventas Companion look and feel the way you want. Changes apply instantly and are remembered on this device."
      />

      <AccountPrivacy />
      <div className="flex flex-col gap-6 lg:flex-row lg:items-start">
        <nav
          aria-label="Settings sections"
          className="flex shrink-0 flex-col gap-1 rounded-lg border border-line bg-panel p-2 lg:w-56"
        >
          {SETTINGS_SECTIONS.map((section) => {
            const active = activeSection === section.id;
            return (
              <button
                key={section.id}
                type="button"
                onClick={() => setActiveSection(section.id)}
                aria-current={active ? 'true' : undefined}
                className={[
                  'flex items-center gap-2 rounded-md px-3 py-2 text-left text-sm font-medium transition-colors',
                  'focus:outline-none focus-visible:ring-2 focus-visible:ring-accent/60',
                  active ? 'bg-line text-ink' : 'text-ink-muted hover:bg-line/50 hover:text-ink',
                ].join(' ')}
              >
                {section.label}
              </button>
            );
          })}
        </nav>

        <div className="flex min-w-0 flex-1 flex-col gap-6">
          {activeSection === 'appearance' && (
            <>
              <SectionCard
                title="Style"
                subtitle="How much depth panels get on top of the palette."
                action={
                  <SegmentedControl<ThemeStyle>
                    value={theme.style}
                    options={THEME_STYLES}
                    onChange={theme.setStyle}
                    ariaLabel="Panel style"
                  />
                }
              >
                <div className="flex flex-col gap-3">
                  <div className="h-40 overflow-hidden rounded-lg border border-line">
                    <ThemePreview palette={theme.palette} style={theme.style} />
                  </div>
                  <div className="flex flex-wrap gap-6">
                    <Swatch color={theme.palette.app} label="App" />
                    <Swatch color={theme.palette.panel} label="Panel" />
                    <Swatch color={theme.palette.line} label="Line" />
                    <Swatch color={theme.palette.ink} label="Ink" />
                    <Swatch color={theme.palette.inkMuted} label="Muted" />
                    <Swatch color={theme.palette.accent} label="Accent" />
                  </div>
                  <p className="text-[11px] leading-relaxed text-ink-muted">
                    {activePreset?.label ?? theme.presetId} ·{' '}
                    {THEME_STYLES.find((s) => s.value === theme.style)?.label ?? theme.style}
                    {theme.presetId === 'auto' &&
                      ` · following your system (${theme.systemPrefersDark ? 'dark' : 'light'})`}
                    {theme.accentOverride ? ` · accent ${theme.accentOverride}` : ''}
                  </p>
                </div>
              </SectionCard>

              <SectionCard
                title="Select a preset"
                subtitle={`${THEME_PRESETS.length} palettes, each with its own artwork behind the panels.`}
                action={
                  <SegmentedControl<PresetFilter>
                    value={filter}
                    options={FILTER_OPTIONS}
                    onChange={setFilter}
                    ariaLabel="Filter presets by brightness"
                  />
                }
              >
                <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
                  {visiblePresets.map((preset) => {
                    const selected = preset.id === theme.presetId;
                    // Fixed presets store their palette in `dark`; Auto needs the
                    // current OS setting to know which half to show.
                    const palette =
                      preset.kind === 'auto'
                        ? theme.systemPrefersDark
                          ? preset.dark
                          : (preset.light ?? preset.dark)
                        : preset.dark;

                    return (
                      <button
                        key={preset.id}
                        type="button"
                        onClick={() => theme.setPreset(preset.id)}
                        aria-pressed={selected}
                        title={preset.description}
                        className={[
                          'group flex flex-col gap-2 rounded-lg border p-2 text-left transition-colors',
                          'focus:outline-none focus-visible:ring-2 focus-visible:ring-accent/60',
                          selected
                            ? 'border-accent/60 bg-accent/[0.06]'
                            : 'border-line bg-panel hover:border-ink-muted/40',
                        ].join(' ')}
                      >
                        <span className="relative block h-24 overflow-hidden rounded-md border border-line">
                          <ThemePreview palette={palette} style={theme.style} />
                          {selected && (
                            <span className="absolute right-2 top-2 flex h-5 w-5 items-center justify-center rounded-full bg-accent text-[10px] text-accent-ink">
                              <CheckIcon width={12} height={12} strokeWidth={2.4} />
                            </span>
                          )}
                        </span>
                        <span className="flex items-center gap-2 px-1 pb-1">
                          <span
                            className={
                              selected ? 'text-xs font-semibold text-ink' : 'text-xs text-ink'
                            }
                          >
                            {preset.label}
                          </span>
                          {preset.kind === 'auto' && (
                            <span className="rounded-full border border-line px-2 py-0.5 text-[10px] text-ink-muted">
                              Auto
                            </span>
                          )}
                        </span>
                      </button>
                    );
                  })}
                </div>
              </SectionCard>

              <SectionCard
                title="Accent colour"
                subtitle="Overrides the accent from the preset. Everything else stays put."
              >
                <div className="flex flex-wrap gap-3">
                  {ACCENT_OPTIONS.map((option) => {
                    const selected = theme.accentOverride === option.value;
                    const color = option.value ?? theme.palette.accent;
                    return (
                      <button
                        key={option.id}
                        type="button"
                        onClick={() => theme.setAccentOverride(option.value)}
                        aria-pressed={selected}
                        className={[
                          'flex items-center gap-2 rounded-lg border px-3 py-2 text-xs font-medium transition-colors',
                          'focus:outline-none focus-visible:ring-2 focus-visible:ring-accent/60',
                          selected
                            ? 'border-accent/60 text-ink'
                            : 'border-line text-ink-muted hover:text-ink',
                        ].join(' ')}
                      >
                        <span
                          className="h-4 w-4 rounded-full border border-line"
                          style={{ backgroundColor: color }}
                          aria-hidden="true"
                        />
                        {option.label}
                      </button>
                    );
                  })}
                </div>
                <div className="mt-4 flex flex-wrap items-center justify-between gap-3 border-t border-line pt-3">
                  <p className="text-[11px] leading-relaxed text-ink-muted">
                    Stored locally as{' '}
                    <code className="text-ink-muted">
                      rgb({hexToChannels(theme.palette.accent)})
                    </code>{' '}
                    — no account or network needed.
                  </p>
                  <button
                    type="button"
                    onClick={theme.resetTheme}
                    className="rounded-lg border border-line px-3 py-1.5 text-xs font-medium text-ink hover:bg-line focus:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
                  >
                    Reset appearance
                  </button>
                </div>
              </SectionCard>
            </>
          )}

          {activeSection === 'general' && (
            <>
              <SectionCard
                title="Application"
                subtitle="Desktop build and runtime environment details."
              >
                <dl className="grid gap-4 sm:grid-cols-2">
                  <div>
                    <dt className="a-eyebrow">COMPANION VERSION</dt>
                    <dd className="mt-1 font-mono text-sm font-semibold text-ink">v{appVersion}</dd>
                  </div>
                  <div>
                    <dt className="a-eyebrow">RUNTIME SHELL</dt>
                    <dd className="mt-1 text-sm text-ink">
                      {isDesktopShell() ? 'Tauri Windows desktop' : 'Browser preview'}
                    </dd>
                  </div>
                </dl>
              </SectionCard>

              <UpdatesCard version={appVersion} />
              <DiscordPresenceCard />

              <SectionCard
                title="Startup & overlay"
                subtitle="Preferences are saved locally on this device."
              >
                <div>
                  <ToggleRow
                    id="pref-launch-startup"
                    label="Launch Companion on Windows startup"
                    description="Start Aventas Companion in the background when you sign in to Windows."
                    checked={prefs.launchOnStartup}
                    onChange={(next) => updatePref('launchOnStartup', next)}
                  />
                  <ToggleRow
                    id="pref-minimize-tray"
                    label="Minimize to system tray"
                    description="Keep Companion running quietly in the notification area when closed."
                    checked={prefs.minimizeToTray}
                    onChange={(next) => updatePref('minimizeToTray', next)}
                  />
                  <ToggleRow
                    id="pref-overlay-autohide"
                    label="Auto-hide overlay during active rounds"
                    description="Only show the click-through post-match HUD during queue and downtime."
                    checked={prefs.overlayAutoHide}
                    onChange={(next) => updatePref('overlayAutoHide', next)}
                  />
                </div>
              </SectionCard>

              <SectionCard
                title="About, privacy & legal"
                subtitle="How Aventas Companion handles local data, support, and Riot Games IP."
              >
                <div className="space-y-4 text-[12px] leading-6 text-ink-muted">
                  <div>
                    <p className="text-[12px] font-semibold text-ink">Privacy & local storage</p>
                    <p className="mt-1">
                      Preferences, theme presets, practice check-ins, and cached VALORANT artwork
                      metadata from <code className="text-ink">valorant-api.com</code> are stored
                      locally in browser <code className="text-ink">localStorage</code>. Your
                      Aventas session bearer token is held only in native app memory, never written
                      to disk, and cleared on sign-out or restart. Official account and match data
                      are fetched over HTTPS from{' '}
                      <code className="text-ink">aventasgaming.com</code>.
                    </p>
                  </div>

                  <div className="flex flex-wrap gap-4 border-t border-line/70 pt-3">
                    <a
                      href="https://github.com/Aventas-Org/Aventas-Companion/issues"
                      target="_blank"
                      rel="noreferrer"
                      className="font-medium text-accent hover:underline"
                    >
                      Report an issue on GitHub ↗
                    </a>
                    <a
                      href="https://aventasgaming.com/privacy"
                      target="_blank"
                      rel="noreferrer"
                      className="font-medium text-accent hover:underline"
                    >
                      Privacy policy ↗
                    </a>
                  </div>

                  <p className="border-t border-line/70 pt-3 text-[11px] leading-5 text-ink-muted">
                    Aventas Companion isn&apos;t endorsed by Riot Games and doesn&apos;t reflect the
                    views or opinions of Riot Games or anyone officially involved in producing or
                    managing Riot Games properties. Riot Games, and all associated properties are
                    trademarks or registered trademarks of Riot Games, Inc.
                  </p>
                </div>
              </SectionCard>
            </>
          )}

          {activeSection === 'notifications' && (
            <SectionCard
              title="Notification alerts"
              subtitle="Choose which Companion events surface desktop reminders."
            >
              <div>
                <ToggleRow
                  id="pref-notify-levelup"
                  label="Level-up & rank milestone alerts"
                  description="Show an alert when your grind streak or competitive rank reaches a new tier."
                  checked={prefs.notifyLevelUp}
                  onChange={(next) => updatePref('notifyLevelUp', next)}
                />
                <ToggleRow
                  id="pref-notify-match"
                  label="Post-match summary alerts"
                  description="Notify when a new match review and performance breakdown is ready."
                  checked={prefs.notifyMatchSummary}
                  onChange={(next) => updatePref('notifyMatchSummary', next)}
                />
                <ToggleRow
                  id="pref-notify-tournament"
                  label="Tournament schedule alerts"
                  description="Remind you before registered Aventas brackets or check-in windows open."
                  checked={prefs.notifyTournament}
                  onChange={(next) => updatePref('notifyTournament', next)}
                />
              </div>
            </SectionCard>
          )}

          {activeSection === 'advanced' && (
            <>
              <CrashReportsCard />
              <SectionCard
                title="Local data & cache"
                subtitle="Export your local settings, clear cached VALORANT artwork, or reset this device."
              >
                <div className="space-y-4">
                  <div className="flex flex-wrap items-center justify-between gap-3 border-b border-line/70 pb-4">
                    <div className="min-w-0">
                      <p className="text-[13px] font-medium text-ink">
                        Export local Companion data
                      </p>
                      <p className="mt-1 text-[11px] text-ink-muted">
                        Download a JSON snapshot of your local check-ins, theme, and preferences.
                      </p>
                    </div>
                    <button type="button" onClick={handleExportData} className="a-button">
                      Export JSON
                    </button>
                  </div>

                  <div className="flex flex-wrap items-center justify-between gap-3 border-b border-line/70 pb-4">
                    <div className="min-w-0">
                      <p className="text-[13px] font-medium text-ink">Clear VALORANT asset cache</p>
                      <p className="mt-1 text-[11px] text-ink-muted">
                        Removes the cached agent, map, and rank icon index so it refreshes on next
                        load.
                      </p>
                    </div>
                    <button type="button" onClick={handleClearAssetCache} className="a-button">
                      Clear asset cache
                    </button>
                  </div>

                  <div className="flex flex-wrap items-center justify-between gap-3">
                    <div className="min-w-0">
                      <p className="text-[13px] font-medium text-loss">Reset all local data</p>
                      <p className="mt-1 text-[11px] text-ink-muted">
                        Clears all locally stored check-ins, theme presets, preferences, and caches.
                      </p>
                    </div>
                    {!confirmReset ? (
                      <button
                        type="button"
                        onClick={() => setConfirmReset(true)}
                        className="rounded-lg border border-loss/40 bg-loss/10 px-3 py-1.5 text-xs font-medium text-loss hover:bg-loss/20 focus:outline-none focus-visible:ring-2 focus-visible:ring-loss/60"
                      >
                        Reset local data
                      </button>
                    ) : (
                      <div className="flex items-center gap-2">
                        <button
                          type="button"
                          onClick={handleFullReset}
                          className="rounded-lg border border-loss bg-loss/20 px-3 py-1.5 text-xs font-semibold text-loss hover:bg-loss/30 focus:outline-none focus-visible:ring-2 focus-visible:ring-loss/60"
                        >
                          Confirm full reset
                        </button>
                        <button
                          type="button"
                          onClick={() => setConfirmReset(false)}
                          className="a-button"
                        >
                          Cancel
                        </button>
                      </div>
                    )}
                  </div>

                  {advancedStatus && (
                    <p
                      role="status"
                      className="rounded-md border border-info/30 bg-info/10 px-3 py-2 text-xs text-info"
                    >
                      {advancedStatus}
                    </p>
                  )}
                </div>
              </SectionCard>
            </>
          )}
        </div>
      </div>
    </div>
  );
}
