export interface CrosshairProfile {
  colorIndex: number; // 0-7 standard, 8 custom
  customColor: string; // #RRGGBB
  outlines: boolean;
  outlineThickness: number; // 1-6
  outlineOpacity: number; // 0-1
  centerDot: boolean;
  centerDotThickness: number; // 1-6
  centerDotOpacity: number; // 0-1
  innerLines: boolean;
  innerLength: number; // 0-20
  innerThickness: number; // 1-10
  innerOffset: number; // 0-20
  innerOpacity: number; // 0-1
  outerLines: boolean;
  outerLength: number; // 0-10
  outerThickness: number; // 1-10
  outerOffset: number; // 0-40
  outerOpacity: number; // 0-1
  movementError: boolean;
  firingError: boolean;
}

export interface CrosshairPreset {
  id: string;
  name: string;
  player: string;
  description: string;
  code: string;
}

export interface CrosshairRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface CrosshairSvgGeometry {
  color: string;
  outline: {
    enabled: boolean;
    thickness: number;
    opacity: number;
  };
  centerDot: (CrosshairRect & { opacity: number }) | null;
  innerLines: Array<CrosshairRect & { opacity: number }>;
  outerLines: Array<CrosshairRect & { opacity: number }>;
}

export const RIOT_COLOR_PALETTE: ReadonlyArray<{
  index: number;
  name: string;
  hex: string;
}> = [
  { index: 0, name: 'White', hex: '#FFFFFF' },
  { index: 1, name: 'Green', hex: '#00FF00' },
  { index: 2, name: 'Yellow Green', hex: '#7FFF00' },
  { index: 3, name: 'Green Yellow', hex: '#DFFF00' },
  { index: 4, name: 'Yellow', hex: '#FFFF00' },
  { index: 5, name: 'Cyan', hex: '#00FFFF' },
  { index: 6, name: 'Pink', hex: '#FF00FF' },
  { index: 7, name: 'Red', hex: '#FF0000' },
];

export const DEFAULT_CROSSHAIR_PROFILE: CrosshairProfile = {
  colorIndex: 5,
  customColor: '#FF4655',
  outlines: false,
  outlineThickness: 1,
  outlineOpacity: 0.5,
  centerDot: false,
  centerDotThickness: 2,
  centerDotOpacity: 1,
  innerLines: true,
  innerLength: 4,
  innerThickness: 2,
  innerOffset: 2,
  innerOpacity: 1,
  outerLines: false,
  outerLength: 2,
  outerThickness: 2,
  outerOffset: 10,
  outerOpacity: 0.35,
  movementError: false,
  firingError: false,
};

export const CROSSHAIR_PRESETS: ReadonlyArray<CrosshairPreset> = [
  {
    id: 'tenz-cyan',
    name: 'TenZ Cyan',
    player: 'TenZ',
    description: 'Clean 1-4-2-2 cyan cross with no outlines for crisp micro-adjustments.',
    code: '0;P;c;5;h;0;0l;4;0t;2;0o;2;0a;1;0f;0;1b;0',
  },
  {
    id: 'aspas-dot',
    name: 'Aspas Dot',
    player: 'aspas',
    description: 'Minimalist white center dot with thin outline for head-level discipline.',
    code: '0;P;c;0;h;1;t;1;o;0.75;d;1;z;3;a;1;0b;0;1b;0',
  },
  {
    id: 'demon1-crisp',
    name: 'Demon1 Crisp',
    player: 'Demon1',
    description: 'Ultra-thin 1px white cross with tight 2px gap and zero visual clutter.',
    code: '0;P;c;0;h;0;0l;3;0t;1;0o;2;0a;1;0f;0;1b;0',
  },
  {
    id: 'classic-green',
    name: 'Classic Green',
    player: 'Tactical Standard',
    description: 'High-visibility green cross with dark outlines for bright map surfaces.',
    code: '0;P;c;1;h;1;t;1;o;0.85;0l;6;0t;2;0o;3;0a;1;0f;0;1b;0',
  },
  {
    id: 'avantas-crimson',
    name: 'Aventas Crimson',
    player: 'Aventas',
    description: 'Signature #FF4655 Valorant crimson with crisp 1px outline.',
    code: '0;P;c;8;u;FF4655FF;h;1;t;1;o;0.8;0l;4;0t;2;0o;2;0a;1;1b;0',
  },
  {
    id: 'yay-box',
    name: 'Yay Compact',
    player: 'yay',
    description: 'Tight 2-2-1 outlined cross favored for Chamber/Jett precision.',
    code: '0;P;c;0;h;1;t;1;o;0.7;0l;2;0t;2;0o;1;0a;1;1b;0',
  },
];

const STORAGE_KEY = 'aventas.crosshair.profile.v1';

function clamp(n: number, min: number, max: number): number {
  if (!Number.isFinite(n)) return min;
  return Math.min(max, Math.max(min, n));
}

function normalizeHex(raw: string): string {
  const cleaned = raw.replace(/[^0-9a-fA-F]/g, '');
  if (cleaned.length >= 6) {
    return `#${cleaned.slice(0, 6).toUpperCase()}`;
  }
  return '#FF4655';
}

export function resolveCrosshairColor(profile: CrosshairProfile): string {
  if (profile.colorIndex === 8) {
    return normalizeHex(profile.customColor);
  }
  const match = RIOT_COLOR_PALETTE.find((c) => c.index === profile.colorIndex);
  return match?.hex ?? '#FFFFFF';
}

export function parseCrosshairCode(rawCode: string): {
  profile: CrosshairProfile;
  error: string | null;
} {
  const trimmed = rawCode.trim();
  if (!trimmed) {
    return { profile: { ...DEFAULT_CROSSHAIR_PROFILE }, error: 'Enter a Riot crosshair code.' };
  }

  const tokens = trimmed.split(';').filter((t) => t.length > 0);
  if (tokens.length < 3 || tokens[0] !== '0') {
    return {
      profile: { ...DEFAULT_CROSSHAIR_PROFILE },
      error: 'Invalid Riot profile code. Codes must start with "0;P;" or "0;s;1;P;".',
    };
  }

  const pIndex = tokens.findIndex((t) => t === 'P' || t === 'p');
  if (pIndex === -1) {
    return {
      profile: { ...DEFAULT_CROSSHAIR_PROFILE },
      error: 'Missing primary profile section ("P") in crosshair code.',
    };
  }

  const profile: CrosshairProfile = {
    ...DEFAULT_CROSSHAIR_PROFILE,
    colorIndex: 0,
    outlines: true,
    innerLines: true,
    outerLines: false,
  };

  for (let i = pIndex + 1; i < tokens.length; i += 2) {
    const key = tokens[i];
    const val = tokens[i + 1];
    // Stop if another top-level profile section starts (e.g., S for sniper, A for ADS)
    if (key === 'S' || key === 'A' || key === 's') {
      if (key === 's') {
        continue;
      }
      break;
    }
    if (val === undefined) break;

    const num = Number(val);
    switch (key) {
      case 'c':
        profile.colorIndex = clamp(Math.round(num), 0, 8);
        break;
      case 'u':
        profile.customColor = normalizeHex(val);
        break;
      case 'h':
        profile.outlines = val === '1';
        break;
      case 't':
        profile.outlineThickness = clamp(Math.round(num), 1, 6);
        break;
      case 'o':
        profile.outlineOpacity = clamp(Number(num.toFixed(2)), 0, 1);
        break;
      case 'd':
        profile.centerDot = val === '1';
        break;
      case 'z':
        profile.centerDotThickness = clamp(Math.round(num), 1, 6);
        break;
      case 'a':
        profile.centerDotOpacity = clamp(Number(num.toFixed(2)), 0, 1);
        break;
      case '0b':
        profile.innerLines = val === '1';
        break;
      case '0l':
        profile.innerLength = clamp(Math.round(num), 0, 20);
        break;
      case '0t':
        profile.innerThickness = clamp(Math.round(num), 1, 10);
        break;
      case '0o':
        profile.innerOffset = clamp(Math.round(num), 0, 20);
        break;
      case '0a':
        profile.innerOpacity = clamp(Number(num.toFixed(2)), 0, 1);
        break;
      case '0m':
        profile.movementError = val === '1';
        break;
      case '0f':
        profile.firingError = val === '1';
        break;
      case '1b':
        profile.outerLines = val === '1';
        break;
      case '1l':
        profile.outerLength = clamp(Math.round(num), 0, 10);
        break;
      case '1t':
        profile.outerThickness = clamp(Math.round(num), 1, 10);
        break;
      case '1o':
        profile.outerOffset = clamp(Math.round(num), 0, 40);
        break;
      case '1a':
        profile.outerOpacity = clamp(Number(num.toFixed(2)), 0, 1);
        break;
      case 'm':
        profile.movementError = val === '1';
        break;
      case 'f':
        profile.firingError = val === '1';
        break;
      default:
        break;
    }
  }

  return { profile, error: null };
}

export function serializeCrosshairCode(profile: CrosshairProfile): string {
  const parts: string[] = ['0', 'P'];

  parts.push('c', String(clamp(Math.round(profile.colorIndex), 0, 8)));
  if (profile.colorIndex === 8) {
    parts.push('u', `${normalizeHex(profile.customColor).slice(1)}FF`);
  }

  parts.push('h', profile.outlines ? '1' : '0');
  if (profile.outlines) {
    parts.push('t', String(clamp(Math.round(profile.outlineThickness), 1, 6)));
    parts.push('o', String(Number(clamp(profile.outlineOpacity, 0, 1).toFixed(2))));
  }

  if (profile.centerDot) {
    parts.push('d', '1');
    parts.push('z', String(clamp(Math.round(profile.centerDotThickness), 1, 6)));
    parts.push('a', String(Number(clamp(profile.centerDotOpacity, 0, 1).toFixed(2))));
  }

  parts.push('0b', profile.innerLines ? '1' : '0');
  if (profile.innerLines) {
    parts.push('0l', String(clamp(Math.round(profile.innerLength), 0, 20)));
    parts.push('0t', String(clamp(Math.round(profile.innerThickness), 1, 10)));
    parts.push('0o', String(clamp(Math.round(profile.innerOffset), 0, 20)));
    parts.push('0a', String(Number(clamp(profile.innerOpacity, 0, 1).toFixed(2))));
  }

  parts.push('0f', profile.firingError ? '1' : '0');
  parts.push('0m', profile.movementError ? '1' : '0');

  parts.push('1b', profile.outerLines ? '1' : '0');
  if (profile.outerLines) {
    parts.push('1l', String(clamp(Math.round(profile.outerLength), 0, 10)));
    parts.push('1t', String(clamp(Math.round(profile.outerThickness), 1, 10)));
    parts.push('1o', String(clamp(Math.round(profile.outerOffset), 0, 40)));
    parts.push('1a', String(Number(clamp(profile.outerOpacity, 0, 1).toFixed(2))));
  }

  return parts.join(';');
}

export function getCrosshairSvgGeometry(
  profile: CrosshairProfile,
  center = 60,
): CrosshairSvgGeometry {
  const color = resolveCrosshairColor(profile);
  const innerLines: Array<CrosshairRect & { opacity: number }> = [];
  const outerLines: Array<CrosshairRect & { opacity: number }> = [];

  if (profile.innerLines && profile.innerLength > 0 && profile.innerOpacity > 0) {
    const t = profile.innerThickness;
    const l = profile.innerLength;
    const gap = profile.innerOffset;
    const halfT = t / 2;

    // Top, Bottom, Left, Right
    innerLines.push(
      {
        x: center - halfT,
        y: center - gap - l,
        width: t,
        height: l,
        opacity: profile.innerOpacity,
      },
      { x: center - halfT, y: center + gap, width: t, height: l, opacity: profile.innerOpacity },
      {
        x: center - gap - l,
        y: center - halfT,
        width: l,
        height: t,
        opacity: profile.innerOpacity,
      },
      { x: center + gap, y: center - halfT, width: l, height: t, opacity: profile.innerOpacity },
    );
  }

  if (profile.outerLines && profile.outerLength > 0 && profile.outerOpacity > 0) {
    const t = profile.outerThickness;
    const l = profile.outerLength;
    const gap = profile.outerOffset;
    const halfT = t / 2;

    outerLines.push(
      {
        x: center - halfT,
        y: center - gap - l,
        width: t,
        height: l,
        opacity: profile.outerOpacity,
      },
      { x: center - halfT, y: center + gap, width: t, height: l, opacity: profile.outerOpacity },
      {
        x: center - gap - l,
        y: center - halfT,
        width: l,
        height: t,
        opacity: profile.outerOpacity,
      },
      { x: center + gap, y: center - halfT, width: l, height: t, opacity: profile.outerOpacity },
    );
  }

  const centerDot =
    profile.centerDot && profile.centerDotOpacity > 0
      ? {
          x: center - profile.centerDotThickness / 2,
          y: center - profile.centerDotThickness / 2,
          width: profile.centerDotThickness,
          height: profile.centerDotThickness,
          opacity: profile.centerDotOpacity,
        }
      : null;

  return {
    color,
    outline: {
      enabled: profile.outlines && profile.outlineOpacity > 0,
      thickness: profile.outlineThickness,
      opacity: profile.outlineOpacity,
    },
    centerDot,
    innerLines,
    outerLines,
  };
}

export function loadSavedCrosshair(): CrosshairProfile {
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (!raw) return { ...DEFAULT_CROSSHAIR_PROFILE };
    const parsed = JSON.parse(raw) as Partial<CrosshairProfile>;
    return { ...DEFAULT_CROSSHAIR_PROFILE, ...parsed };
  } catch {
    return { ...DEFAULT_CROSSHAIR_PROFILE };
  }
}

export function saveCrosshair(profile: CrosshairProfile): void {
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(profile));
  } catch {
    // Ignore storage quota or private-mode errors
  }
}
