/**
 * Valorant Dark theme catalog.
 *
 * Locked to a cohesive dark-only esports palette inspired by Tracker.gg,
 * Blitz.gg, and the Valorant client. Colours are stored as hex here and
 * converted to space-separated "R G B" channels when applied to `:root`.
 */

/** Panel surface style: crisp opaque dark vs frosted dark glass. */
export type ThemeStyle = 'flat' | 'glass';

export const THEME_STYLES: ReadonlyArray<{ value: ThemeStyle; label: string }> = [
  { value: 'flat', label: 'Crisp Dark' },
  { value: 'glass', label: 'Frosted Glass' },
];

export type PresetKind = 'dark';

export interface ThemePalette {
  /** Window backdrop behind every panel. */
  app: string;
  /** Raised surfaces: cards, sidebar, forms. */
  panel: string;
  /** Elevated nested surfaces and hover states. */
  elevated: string;
  /** Hairline borders and dividers. */
  line: string;
  /** Primary text. */
  ink: string;
  /** Secondary text and labels. */
  inkMuted: string;
  /** Single brand accent, used for active state and focus rings. */
  accent: string;
  /** Background artwork for the app shell (a CSS `background-image` value). */
  background: string;
  /** Always dark to keep native controls and scrollbars consistent. */
  scheme: 'dark';
}

export type PresetId = 'obsidian' | 'midnight-slate' | 'abyssal-glass';

export interface ThemePreset {
  id: PresetId;
  label: string;
  /** One-line description shown on the preset card. */
  description: string;
  kind: PresetKind;
  dark: ThemePalette;
}

export const THEME_PRESETS: ThemePreset[] = [
  {
    id: 'obsidian',
    label: 'Obsidian',
    description: 'Valorant Dark canvas with deep navy-black surfaces and crimson accent.',
    kind: 'dark',
    dark: {
      app: '#090D14',
      panel: '#101622',
      elevated: '#161E2E',
      line: '#1E293B',
      ink: '#F1F5F9',
      inkMuted: '#8E9BB0',
      accent: '#FF4655',
      background:
        'radial-gradient(80% 50% at 15% -10%, rgba(255, 70, 85, 0.08), transparent 60%), linear-gradient(180deg, #0B1018 0%, #090D14 60%, #070A10 100%)',
      scheme: 'dark',
    },
  },
  {
    id: 'midnight-slate',
    label: 'Midnight Slate',
    description: 'Cool tactical slate-blue surfaces with crisp contrast.',
    kind: 'dark',
    dark: {
      app: '#0B111B',
      panel: '#121A28',
      elevated: '#182234',
      line: '#223047',
      ink: '#F1F5F9',
      inkMuted: '#94A3B8',
      accent: '#FF4655',
      background:
        'radial-gradient(75% 55% at 85% 0%, rgba(56, 189, 248, 0.09), transparent 58%), radial-gradient(60% 45% at 12% 92%, rgba(255, 70, 85, 0.07), transparent 60%), linear-gradient(180deg, #0E1624 0%, #0B111B 60%, #080D15 100%)',
      scheme: 'dark',
    },
  },
  {
    id: 'abyssal-glass',
    label: 'Abyssal Glass',
    description: 'Deep abyssal obsidian with subtle crimson-steel ambient glow.',
    kind: 'dark',
    dark: {
      app: '#070A10',
      panel: '#0E1420',
      elevated: '#151D2E',
      line: '#1D273B',
      ink: '#F1F5F9',
      inkMuted: '#8B98AD',
      accent: '#FF4655',
      background:
        'radial-gradient(70% 55% at 80% 6%, rgba(255, 70, 85, 0.14), transparent 58%), radial-gradient(60% 50% at 12% 88%, rgba(56, 189, 248, 0.11), transparent 62%), linear-gradient(165deg, #0C121D 0%, #070A10 58%, #05070B 100%)',
      scheme: 'dark',
    },
  },
];

/** Accent overrides that sit on top of whichever dark preset is active. */
export interface AccentOption {
  id: string;
  label: string;
  /** `null` means "use the default Valorant Crimson accent". */
  value: string | null;
}

export const ACCENT_OPTIONS: ReadonlyArray<AccentOption> = [
  { id: 'preset', label: 'Valorant Crimson', value: null },
  { id: 'cyan', label: 'Ice Cyan', value: '#38BDF8' },
  { id: 'emerald', label: 'Teal Mint', value: '#16E5B4' },
  { id: 'violet', label: 'Astra Violet', value: '#8B5CF6' },
  { id: 'amber', label: 'Radiant Gold', value: '#FBBF24' },
];

export function getPreset(id: string): ThemePreset {
  const found = THEME_PRESETS.find((preset) => preset.id === id);
  return found ?? THEME_PRESETS[0];
}

export function resolvePalette(preset: ThemePreset, _systemPrefersDark?: boolean): ThemePalette {
  void _systemPrefersDark;
  return preset.dark;
}

/** `#RRGGBB` (or `#RGB`) to the "R G B" triplet CSS variables are written in. */
export function hexToChannels(hex: string): string {
  const value = hex.replace('#', '').trim();
  const full =
    value.length === 3
      ? value
          .split('')
          .map((char) => char + char)
          .join('')
      : value;

  const int = Number.parseInt(full, 16);
  if (full.length !== 6 || Number.isNaN(int)) return '0 0 0';

  return [(int >> 16) & 255, (int >> 8) & 255, int & 255].join(' ');
}
