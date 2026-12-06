import type { Match, MatchFilter, MatchRoundBuyType, MatchRoundEvent } from '../types/match';

/**
 * Builds deterministic, realistic round-by-round events matching the final score
 * and total kill count for a demo match.
 */
function buildRoundEvents(
  wins: number,
  losses: number,
  totalKills: number,
  clutchRounds: number[] = [],
): MatchRoundEvent[] {
  const totalRounds = wins + losses;
  const events: MatchRoundEvent[] = [];
  const clutchSet = new Set(clutchRounds);

  let remainingWins = wins;
  let remainingLosses = losses;
  let remainingKills = totalKills;

  for (let round = 1; round <= totalRounds; round += 1) {
    const roundsLeft = totalRounds - round + 1;
    // Alternate realistically while guaranteeing exact final win/loss counts
    const shouldWin =
      remainingWins > 0 &&
      (remainingLosses === 0 || (round % 3 !== 0 && remainingWins / roundsLeft >= 0.4));

    const outcome = shouldWin ? 'win' : 'loss';
    if (outcome === 'win') {
      remainingWins -= 1;
    } else {
      remainingLosses -= 1;
    }

    let buyType: MatchRoundBuyType = 'full';
    if (round === 1 || round === 13) {
      buyType = 'eco';
    } else if (round === 2 || round === 14) {
      buyType = events[round - 2]?.outcome === 'win' ? 'bonus' : 'force';
    } else if (outcome === 'loss' && round % 4 === 0) {
      buyType = 'eco';
    } else if (round % 5 === 0) {
      buyType = 'force';
    }

    const roundsAfterThis = totalRounds - round;
    const avgNeeded = remainingKills / Math.max(1, roundsLeft);
    let kills = 0;
    if (remainingKills > 0) {
      if (roundsAfterThis === 0) {
        kills = Math.min(5, remainingKills);
      } else if (outcome === 'win') {
        kills = Math.min(4, Math.max(1, Math.round(avgNeeded + (round % 2 === 0 ? 1 : 0))));
      } else {
        kills = Math.min(2, Math.floor(avgNeeded));
      }
      kills = Math.min(kills, remainingKills);
      remainingKills -= kills;
    }

    const event: MatchRoundEvent = { round, outcome, buyType, kills };
    if (outcome === 'win' && clutchSet.has(round)) {
      event.clutch = true;
    }
    events.push(event);
  }

  return events;
}

/**
 * Sample/demo match data used to demonstrate the Match History layout.
 *
 * IMPORTANT: This is explicitly demo data only. It is NOT the user's real match
 * history. A real data source (e.g. Riot API integration) must be wired in
 * later to replace this.
 */
const DEMO_MATCHES: Match[] = [
  {
    id: 'demo-11',
    result: 'victory',
    score: '13 - 10',
    map: 'Corrode',
    date: '2026-10-10T21:00:00Z',
    kills: 23,
    deaths: 15,
    assists: 8,
    acs: 262,
    agent: 'Clove',
    mode: 'Competitive',
    durationMinutes: 39,
    headshotPercent: 29,
    bodyshotPercent: 61,
    legshotPercent: 10,
    rrChange: 21,
    topWeapon: 'Vandal',
    multikills: { threeK: 3, fourK: 1, ace: 0 },
    roundEvents: buildRoundEvents(13, 10, 23, [8, 19]),
  },
  {
    id: 'demo-1',
    result: 'victory',
    score: '13 - 9',
    map: 'Ascent',
    date: '2026-10-09T20:15:00Z',
    kills: 24,
    deaths: 14,
    assists: 6,
    acs: 248,
    agent: 'Jett',
    mode: 'Competitive',
    durationMinutes: 38,
    headshotPercent: 27,
    bodyshotPercent: 63,
    legshotPercent: 10,
    rrChange: 19,
    topWeapon: 'Operator',
    multikills: { threeK: 2, fourK: 1, ace: 0 },
    roundEvents: buildRoundEvents(13, 9, 24, [11]),
  },
  {
    id: 'demo-2',
    result: 'defeat',
    score: '9 - 13',
    map: 'Icebox',
    date: '2026-10-08T19:30:00Z',
    kills: 11,
    deaths: 18,
    assists: 9,
    acs: 156,
    agent: 'Killjoy',
    mode: 'Competitive',
    durationMinutes: 32,
    headshotPercent: 19,
    bodyshotPercent: 67,
    legshotPercent: 14,
    rrChange: -16,
    topWeapon: 'Phantom',
    multikills: { threeK: 1, fourK: 0, ace: 0 },
    roundEvents: buildRoundEvents(9, 13, 11),
  },
  {
    id: 'demo-3',
    result: 'victory',
    score: '13 - 11',
    map: 'Lotus',
    date: '2026-10-07T21:00:00Z',
    kills: 19,
    deaths: 16,
    assists: 12,
    acs: 210,
    agent: 'Omen',
    mode: 'Unrated',
    durationMinutes: 41,
    headshotPercent: 24,
    bodyshotPercent: 65,
    legshotPercent: 11,
    topWeapon: 'Phantom',
    multikills: { threeK: 2, fourK: 0, ace: 0 },
    roundEvents: buildRoundEvents(13, 11, 19, [16]),
  },
  {
    id: 'demo-4',
    result: 'victory',
    score: '13 - 6',
    map: 'Bind',
    date: '2026-10-05T18:45:00Z',
    kills: 27,
    deaths: 9,
    assists: 4,
    acs: 298,
    agent: 'Raze',
    mode: 'Competitive',
    durationMinutes: 28,
    headshotPercent: 31,
    bodyshotPercent: 60,
    legshotPercent: 9,
    rrChange: 25,
    topWeapon: 'Vandal',
    multikills: { threeK: 4, fourK: 1, ace: 1 },
    roundEvents: buildRoundEvents(13, 6, 27, [7]),
  },
  {
    id: 'demo-5',
    result: 'defeat',
    score: '8 - 13',
    map: 'Pearl',
    date: '2026-10-04T22:20:00Z',
    kills: 13,
    deaths: 20,
    assists: 7,
    acs: 142,
    agent: 'Sage',
    mode: 'Competitive',
    durationMinutes: 35,
    headshotPercent: 18,
    bodyshotPercent: 66,
    legshotPercent: 16,
    rrChange: -19,
    topWeapon: 'Spectre',
    multikills: { threeK: 0, fourK: 0, ace: 0 },
    roundEvents: buildRoundEvents(8, 13, 13),
  },
  {
    id: 'demo-6',
    result: 'defeat',
    score: '11 - 13',
    map: 'Fracture',
    date: '2026-10-02T20:00:00Z',
    kills: 15,
    deaths: 17,
    assists: 10,
    acs: 178,
    agent: 'Skye',
    mode: 'Unrated',
    durationMinutes: 40,
    headshotPercent: 22,
    bodyshotPercent: 64,
    legshotPercent: 14,
    topWeapon: 'Vandal',
    multikills: { threeK: 1, fourK: 0, ace: 0 },
    roundEvents: buildRoundEvents(11, 13, 15),
  },
  {
    id: 'demo-7',
    result: 'victory',
    score: '13 - 10',
    map: 'Ascent',
    date: '2026-09-30T19:15:00Z',
    kills: 22,
    deaths: 13,
    assists: 8,
    acs: 264,
    agent: 'Reyna',
    mode: 'Competitive',
    durationMinutes: 36,
    headshotPercent: 33,
    bodyshotPercent: 59,
    legshotPercent: 8,
    rrChange: 20,
    topWeapon: 'Vandal',
    multikills: { threeK: 3, fourK: 1, ace: 0 },
    roundEvents: buildRoundEvents(13, 10, 22, [21]),
  },
  {
    id: 'demo-8',
    result: 'victory',
    score: '13 - 8',
    map: 'Icebox',
    date: '2026-09-28T21:30:00Z',
    kills: 20,
    deaths: 11,
    assists: 5,
    acs: 251,
    agent: 'Jett',
    mode: 'Unrated',
    durationMinutes: 33,
    headshotPercent: 28,
    bodyshotPercent: 62,
    legshotPercent: 10,
    topWeapon: 'Operator',
    multikills: { threeK: 2, fourK: 0, ace: 0 },
    roundEvents: buildRoundEvents(13, 8, 20),
  },
  {
    id: 'demo-9',
    result: 'defeat',
    score: '10 - 13',
    map: 'Lotus',
    date: '2026-09-26T18:00:00Z',
    kills: 9,
    deaths: 19,
    assists: 11,
    acs: 134,
    agent: 'Omen',
    mode: 'Competitive',
    durationMinutes: 37,
    headshotPercent: 16,
    bodyshotPercent: 68,
    legshotPercent: 16,
    rrChange: -18,
    topWeapon: 'Phantom',
    multikills: { threeK: 0, fourK: 0, ace: 0 },
    roundEvents: buildRoundEvents(10, 13, 9),
  },
  {
    id: 'demo-10',
    result: 'victory',
    score: '13 - 12',
    map: 'Bind',
    date: '2026-09-24T20:45:00Z',
    kills: 25,
    deaths: 17,
    assists: 9,
    acs: 272,
    agent: 'Raze',
    mode: 'Competitive',
    durationMinutes: 44,
    headshotPercent: 26,
    bodyshotPercent: 64,
    legshotPercent: 10,
    rrChange: 17,
    topWeapon: 'Vandal',
    multikills: { threeK: 3, fourK: 0, ace: 0 },
    roundEvents: buildRoundEvents(13, 12, 25, [25]),
  },
];

/**
 * Returns demo match data filtered by the given filter option.
 * - 'all': returns all matches
 * - 'wins': returns only victories
 * - 'losses': returns only defeats
 *
 * @param filter The filter to apply.
 * @returns A new array of filtered matches.
 */
export function getDemoMatches(filter: MatchFilter = 'all'): Match[] {
  switch (filter) {
    case 'wins':
      return DEMO_MATCHES.filter((m) => m.result === 'victory');
    case 'losses':
      return DEMO_MATCHES.filter((m) => m.result === 'defeat');
    default:
      return DEMO_MATCHES.slice();
  }
}

/**
 * Returns a single demo match by its id, or undefined if not found.
 *
 * @param id The match id.
 * @returns The match or undefined.
 */
export function getDemoMatchById(id: string): Match | undefined {
  return DEMO_MATCHES.find((m) => m.id === id);
}
