export const LINEUP_AGENTS = [
  'Brimstone',
  'Sova',
  'Viper',
  'Killjoy',
  'Cypher',
  'Fade',
  'Gekko',
] as const;

export const LINEUP_MAPS = ['Ascent', 'Bind', 'Haven', 'Lotus', 'Split', 'Abyss'] as const;

export type LineupAgent = (typeof LINEUP_AGENTS)[number];
export type LineupMap = (typeof LINEUP_MAPS)[number];

export interface LineupEntry {
  id: string;
  map: string;
  agent: LineupAgent;
  side: 'Attack' | 'Defense';
  site: string;
  ability: string;
  title: string;
  standSpot: string;
  aimCue: string;
  notes: string;
  difficulty: 'Easy' | 'Medium' | 'Technical';
  custom?: boolean;
}

export const CURATED_LINEUPS: ReadonlyArray<LineupEntry> = [
  // Ascent
  {
    id: 'ascent-sova-a-god',
    map: 'Ascent',
    agent: 'Sova',
    side: 'Defense',
    site: 'A Site',
    ability: 'Recon Bolt (E)',
    title: 'A Main Early Info God Arrow',
    standSpot: 'Back of A Heaven next to the wooden crate corner',
    aimCue: 'Aim at the top corner of the rooftop chimney above A Main, 2-bar charge, 0 bounce.',
    notes: 'Lands high on the A Main archway wall and scans full A Lobby + Wine.',
    difficulty: 'Easy',
  },
  {
    id: 'ascent-brim-a-gen',
    map: 'Ascent',
    agent: 'Brimstone',
    side: 'Attack',
    site: 'A Site',
    ability: 'Incendiary (Q)',
    title: 'A Generator Post-Plant Molly',
    standSpot: 'A Lobby tucked into the back corner behind the bike',
    aimCue: 'Place the top edge of the Stim Beacon HUD icon on the tip of the A Main roof spire.',
    notes: 'Denies defuse on default Generator plant for 7 seconds; pair with Orbital Strike.',
    difficulty: 'Medium',
  },
  {
    id: 'ascent-kj-b-default',
    map: 'Ascent',
    agent: 'Killjoy',
    side: 'Attack',
    site: 'B Site',
    ability: 'Nanoswarm (C)',
    title: 'B Default Lane Post-Plant Swarm',
    standSpot: 'B Lobby corner beside the wooden door frame',
    aimCue:
      'Align HUD left mouse-click icon tip with the upper-right roof tile notch above B Main.',
    notes: 'Throw after spike plant at B Default; pop on tap sound.',
    difficulty: 'Medium',
  },
  {
    id: 'ascent-cypher-b-oneway',
    map: 'Ascent',
    agent: 'Cypher',
    side: 'Defense',
    site: 'B Site',
    ability: 'Cyber Cage (Q)',
    title: 'B Main Choke One-Way Cage',
    standSpot: 'B Site behind Switch / Lane box looking toward B Main',
    aimCue: 'Aim directly at the top ledge of the B Main archway beam and throw.',
    notes: 'Pop when enemies push past the first box to spot feet before they clear Lane.',
    difficulty: 'Easy',
  },

  // Bind
  {
    id: 'bind-viper-a-truck',
    map: 'Bind',
    agent: 'Viper',
    side: 'Attack',
    site: 'A Site',
    ability: 'Snake Bite (C)',
    title: 'A Default Truck Post-Plant Molly',
    standSpot: 'A Lobby corner by the wooden crates near Teleporter exit',
    aimCue: 'Place the tip of the Poison Orb HUD diamond on the antenna wire above A Short.',
    notes: 'Lands flush against A Truck default plant; hold Toxic Screen up to mask timing.',
    difficulty: 'Medium',
  },
  {
    id: 'bind-brim-b-default',
    map: 'Bind',
    agent: 'Brimstone',
    side: 'Attack',
    site: 'B Site',
    ability: 'Incendiary (Q)',
    title: 'B Tube Default Post-Plant Molly',
    standSpot: 'B Long fountain corner against the wall',
    aimCue: 'Align the bottom-right corner of the Sky Smoke HUD icon with the palm leaf tip.',
    notes: 'Covers both front and side of B Tube default plant.',
    difficulty: 'Easy',
  },
  {
    id: 'bind-gekko-a-lamps',
    map: 'Bind',
    agent: 'Gekko',
    side: 'Attack',
    site: 'A Site',
    ability: 'Mosh Pit (C)',
    title: 'A Lamps (U-Hall) Clear Mosh',
    standSpot: 'A Short behind the wooden double box',
    aimCue: 'Aim slightly above the Lamps doorway arch and jump-throw.',
    notes: 'Forces defenders out of U-Hall corner right as your duelist swings Truck.',
    difficulty: 'Easy',
  },
  {
    id: 'bind-fade-b-hookah',
    map: 'Bind',
    agent: 'Fade',
    side: 'Defense',
    site: 'B Site',
    ability: 'Haunt (E)',
    title: 'B Long + Hookah Roof Haunt',
    standSpot: 'B Site Elbow against the back wall',
    aimCue: 'Aim at the top rim of the Hookah rooftop overhang and throw without jumping.',
    notes: 'Reveals both B Long pushers and Hookah window control.',
    difficulty: 'Easy',
  },

  // Haven
  {
    id: 'haven-sova-c-long',
    map: 'Haven',
    agent: 'Sova',
    side: 'Defense',
    site: 'C Site',
    ability: 'Recon Bolt (E)',
    title: 'C Long Early Wall Recon',
    standSpot: 'C Site back platform behind Default box',
    aimCue: 'Aim at the upper-right stone brick above C Long arch, 1-bounce, 2-bar charge.',
    notes: 'Bounces onto the side wall out of immediate crosshair placement, clearing C Lobby.',
    difficulty: 'Easy',
  },
  {
    id: 'haven-kj-a-default',
    map: 'Haven',
    agent: 'Killjoy',
    side: 'Attack',
    site: 'A Site',
    ability: 'Nanoswarm (C)',
    title: 'A Default Post-Plant from A Lobby',
    standSpot: 'A Lobby corner by the flower planter',
    aimCue: 'Align the crosshair with the gap between the pagoda roof tiles above A Short.',
    notes: 'Safe post-plant from A Lobby; combine with Alarmbot on A Short flank.',
    difficulty: 'Medium',
  },
  {
    id: 'haven-viper-b-mid',
    map: 'Haven',
    agent: 'Viper',
    side: 'Attack',
    site: 'B Site',
    ability: 'Poison Cloud (Q)',
    title: 'A Heaven / Window One-Way Orb',
    standSpot: 'A Short cubby facing Heaven',
    aimCue: 'Aim at the lower wooden trim of the Heaven window frame and right-click/throw.',
    notes: 'Blocks Heaven sightline while letting attackers clear Back Site safely.',
    difficulty: 'Technical',
  },
  {
    id: 'haven-cypher-b-c',
    map: 'Haven',
    agent: 'Cypher',
    side: 'Defense',
    site: 'C Site',
    ability: 'Spycam (E)',
    title: 'C Site High Back-Wall Cam',
    standSpot: 'C Site Garage connector',
    aimCue: 'Jump-place high on the wooden pillar facing C Long.',
    notes: 'Spots C Long entry and Garage lurks without getting pre-aimed.',
    difficulty: 'Easy',
  },

  // Lotus
  {
    id: 'lotus-fade-a-rubble',
    map: 'Lotus',
    agent: 'Fade',
    side: 'Defense',
    site: 'A Site',
    ability: 'Haunt (E)',
    title: 'A Rubble / Root Early Reveal',
    standSpot: 'A Tree behind the stone pillar',
    aimCue: 'Aim above the broken temple arch in A Main and run-throw.',
    notes: 'Lands on top of the A Rubble stone ledge for instant round-start info.',
    difficulty: 'Easy',
  },
  {
    id: 'lotus-viper-c-mound',
    map: 'Lotus',
    agent: 'Viper',
    side: 'Attack',
    site: 'C Site',
    ability: 'Snake Bite (C)',
    title: 'C Default Waterfall Post-Plant',
    standSpot: 'C Lobby corner by the moss pillar',
    aimCue: 'Line up the right tip of the fuel bar with the overhanging vine above C Mound.',
    notes: 'Lands cleanly behind the C Site box for Waterfall/Default plants.',
    difficulty: 'Medium',
  },
  {
    id: 'lotus-gekko-b-upper',
    map: 'Lotus',
    agent: 'Gekko',
    side: 'Attack',
    site: 'B Site',
    ability: 'Mosh Pit (C)',
    title: 'B Upper / Heaven Clear Mosh',
    standSpot: 'B Main doorway behind the stone cover',
    aimCue: 'Aim at the upper temple carving above B Upper and throw.',
    notes: 'Flushes defenders off B Upper angle during fast B executes.',
    difficulty: 'Easy',
  },
  {
    id: 'lotus-kj-c-lockdown',
    map: 'Lotus',
    agent: 'Killjoy',
    side: 'Attack',
    site: 'C Site',
    ability: 'Lockdown (X)',
    title: 'C Mound Unbreakable Retake/Execute Ult',
    standSpot: 'C Mound corner tucked against the outer wall',
    aimCue: 'Place Lockdown flush against the Mound stone corner.',
    notes: 'Covers all of C Site and Waterfall while staying protected from C Hall spam.',
    difficulty: 'Easy',
  },

  // Split
  {
    id: 'split-viper-a-heaven',
    map: 'Split',
    agent: 'Viper',
    side: 'Attack',
    site: 'A Site',
    ability: 'Poison Cloud (Q)',
    title: 'A Heaven Screen + Ramps Orb',
    standSpot: 'A Lobby behind the coffee shop sign',
    aimCue: 'Aim at the upper corner of the A Screens billboard and throw.',
    notes: 'Cuts off A Heaven rotators while your team scales Ramps.',
    difficulty: 'Medium',
  },
  {
    id: 'split-cypher-b-garage',
    map: 'Split',
    agent: 'Cypher',
    side: 'Defense',
    site: 'B Site',
    ability: 'Trapwire (C)',
    title: 'B Main Unjumpable Entry Wire',
    standSpot: 'B Main entrance pillar',
    aimCue: 'Place crouch-height across the B Main choke just past the pillar.',
    notes: 'Catches Raze/Jett entries and pairs with a Cyber Cage on B Main.',
    difficulty: 'Easy',
  },
  {
    id: 'split-brim-b-default',
    map: 'Split',
    agent: 'Brimstone',
    side: 'Attack',
    site: 'B Site',
    ability: 'Incendiary (Q)',
    title: 'B Default Box Post-Plant Molly',
    standSpot: 'B Garage tucked into the back-left corner',
    aimCue: 'Align the top of the Incendiary HUD box with the rooftop AC unit edge.',
    notes: 'Lands behind B Default box; forces CT defusers off the spike.',
    difficulty: 'Medium',
  },
  {
    id: 'split-gekko-a-back',
    map: 'Split',
    agent: 'Gekko',
    side: 'Attack',
    site: 'A Site',
    ability: 'Dizzy (E)',
    title: 'A Main High Flash for Ramps & Site',
    standSpot: 'A Main behind the pillar',
    aimCue: 'Aim high into the skybox above A Ramps and throw.',
    notes: 'Blinds both A Ramps and A Back Site simultaneously without flashing teammates.',
    difficulty: 'Easy',
  },

  // Abyss
  {
    id: 'abyss-sova-a-main',
    map: 'Abyss',
    agent: 'Sova',
    side: 'Defense',
    site: 'A Site',
    ability: 'Recon Bolt (E)',
    title: 'A Main / Bridge Early Recon',
    standSpot: 'A Site Back corner near Security',
    aimCue: 'Aim at the upper steel girder above A Main, 2-bar charge, 0 bounce.',
    notes: 'Scans the entire A Main approach and Bridge jump-up.',
    difficulty: 'Easy',
  },
  {
    id: 'abyss-fade-b-main',
    map: 'Abyss',
    agent: 'Fade',
    side: 'Defense',
    site: 'B Site',
    ability: 'Haunt (E)',
    title: 'B Main High Arch Haunt',
    standSpot: 'B Tower behind the railing',
    aimCue: 'Aim at the top rim of the B Main doorway arch and throw.',
    notes: 'Lands on the high ledge, revealing attackers staging for B Danger.',
    difficulty: 'Easy',
  },
  {
    id: 'abyss-viper-b-danger',
    map: 'Abyss',
    agent: 'Viper',
    side: 'Attack',
    site: 'B Site',
    ability: 'Snake Bite (C)',
    title: 'B Default Post-Plant from B Main',
    standSpot: 'B Main corner before the Danger drop',
    aimCue: 'Place the Viper fuel icon corner on the overhead crane beam above B Site.',
    notes: 'Denies defuse on B Default without exposing yourself to B Heaven.',
    difficulty: 'Technical',
  },
  {
    id: 'abyss-kj-a-post',
    map: 'Abyss',
    agent: 'Killjoy',
    side: 'Attack',
    site: 'A Site',
    ability: 'Nanoswarm (C)',
    title: 'A Default Spike Swarm Pair',
    standSpot: 'On A Site default plant spot',
    aimCue: 'Tuck one Nanoswarm inside the crate seam and a second on the opposite edge.',
    notes: 'Trigger sequentially from A Main safety to burn 8+ seconds off the clock.',
    difficulty: 'Easy',
  },
];

const CUSTOM_LINEUPS_STORAGE_KEY = 'aventas.codex.customLineups.v1';

export function loadCustomLineups(): LineupEntry[] {
  try {
    const raw = window.localStorage.getItem(CUSTOM_LINEUPS_STORAGE_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed
      .filter(
        (item): item is LineupEntry =>
          Boolean(item) &&
          typeof item.id === 'string' &&
          typeof item.map === 'string' &&
          typeof item.agent === 'string' &&
          typeof item.title === 'string',
      )
      .map((item) => ({ ...item, custom: true }));
  } catch {
    return [];
  }
}

export function saveCustomLineups(items: LineupEntry[]): void {
  try {
    window.localStorage.setItem(CUSTOM_LINEUPS_STORAGE_KEY, JSON.stringify(items));
  } catch {
    // Ignore storage quota or private-mode errors
  }
}

export function addCustomLineup(input: Omit<LineupEntry, 'id' | 'custom'>): LineupEntry[] {
  const existing = loadCustomLineups();
  const nextItem: LineupEntry = {
    ...input,
    id: `custom-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`,
    custom: true,
  };
  const next = [nextItem, ...existing];
  saveCustomLineups(next);
  return next;
}

export function deleteCustomLineup(id: string): LineupEntry[] {
  const next = loadCustomLineups().filter((item) => item.id !== id);
  saveCustomLineups(next);
  return next;
}

export function getLineupsForMap(
  mapName: string,
  customLineups: LineupEntry[] = [],
): LineupEntry[] {
  const target = mapName.trim().toLowerCase();
  const combined = [...customLineups, ...CURATED_LINEUPS];
  return combined.filter((entry) => entry.map.toLowerCase() === target);
}
