import { describe, it } from 'node:test';
import assert from 'node:assert/strict';
import {
  buildGrind,
  matchScore,
  normalizeMatches,
  levelFromXp,
  weekStart,
} from '../src/services/grind.mjs';

const NOW = Date.UTC(2026, 11, 4, 18);
const game = (hoursAgo, result = 'victory', extra = {}) => ({
  id: 'g' + hoursAgo,
  playedAt: NOW - hoursAgo * 3_600_000,
  result,
  kills: 20,
  deaths: 14,
  assists: 6,
  acs: 240,
  adr: 150,
  headshotPercent: 24,
  map: 'Ascent',
  agent: 'Jett',
  ...extra,
});

describe('grind engine', () => {
  it('normalizes mixed sources and drops unusable rows', () => {
    const rows = normalizeMatches([
      {
        id: 'a',
        date: new Date(NOW).toISOString(),
        result: 'Victory',
        kills: 1,
        deaths: 1,
        assists: 0,
      },
      { id: 'b', playedAt: NOW / 1000, result: 'loss' },
      { id: 'c', result: 'victory' },
      null,
    ]);
    assert.deepEqual(
      rows.map((r) => [r.id, r.result]),
      [
        ['a', 'victory'],
        ['b', 'defeat'],
      ],
    );
  });

  it('scores standout games above weak ones within 0..100', () => {
    const [poor, great] = normalizeMatches([
      game(1, 'victory', { acs: 360, kills: 30, deaths: 10 }),
      game(2, 'defeat', { acs: 110, kills: 6, deaths: 18, adr: 70, headshotPercent: 8 }),
    ]);
    assert.ok(matchScore(great) > 80 && matchScore(great) <= 100);
    assert.ok(matchScore(poor) < 20 && matchScore(poor) >= 0);
  });

  it('levels up with a growing XP curve', () => {
    assert.equal(levelFromXp(0).level, 1);
    assert.equal(levelFromXp(460).level, 2);
    assert.ok(levelFromXp(10_000).level > levelFromXp(5_000).level);
  });

  it('tracks live day streaks and win streaks', () => {
    const g = buildGrind([game(1), game(2), game(26), game(50, 'defeat')], NOW);
    assert.equal(g.streaks.wins, 3);
    assert.equal(g.streaks.days, 3);
    assert.equal(g.session.games, 2);
  });

  it('picks four stable weekly missions and counts only this week', () => {
    const a = buildGrind([game(1)], NOW),
      b = buildGrind([game(1), game(24 * 9)], NOW);
    assert.equal(a.missions.length, 4);
    assert.deepEqual(
      a.missions.map((m) => m.id),
      b.missions.map((m) => m.id),
    );
    assert.ok(weekStart(NOW) <= NOW);
  });

  it('is empty-safe', () => {
    const g = buildGrind([], NOW);
    assert.equal(g.matches, 0);
    assert.equal(g.session, null);
    assert.equal(g.records.acs, null);
    assert.ok(g.badges.every((b) => b.tier === 0));
  });
});

describe('valorant layer', () => {
  it('knows agent roles and canonicalizes names', async () => {
    const { agentRole, canonicalAgent } = await import('../src/services/grind.mjs');
    assert.equal(canonicalAgent('kayo'), 'KAY/O');
    assert.equal(agentRole('Omen'), 'Controller');
    assert.equal(agentRole('Brand New Agent'), 'Unknown');
  });

  it('reads ranks from profile payloads and estimates wins to rank up', () => {
    const rows = [
      game(1, 'victory', { rrChange: 20 }),
      game(2, 'defeat', { rrChange: -15 }),
      game(3, 'victory', { rrChange: 22 }),
    ];
    const g = buildGrind(rows, NOW, {
      player: { currentRank: { tier: 'Gold', division: 3, rr: 60 } },
    });
    assert.equal(g.rank.label, 'Gold 3');
    assert.equal(g.rank.next, 'Platinum 1');
    assert.equal(g.rank.rrToNext, 40);
    assert.equal(g.rank.winsToNext, 2);
    assert.equal(g.rank.recentNet, 27);
    assert.equal(buildGrind(rows, NOW, { tier: 'Radiant', rr: 550 }).rank.next, null);
    assert.equal(buildGrind(rows, NOW).rank, null);
  });

  it('builds agent mastery, role split and map pool', () => {
    const g = buildGrind(
      [game(1), game(2, 'defeat', { agent: 'Omen', map: 'Bind' }), game(3)],
      NOW,
    );
    assert.equal(g.agents[0].agent, 'Jett');
    assert.equal(g.agents[0].games, 2);
    assert.equal(g.roles.find((r) => r.role === 'Controller').games, 1);
    assert.equal(g.maps[0].map, 'Ascent');
  });

  it('rotates four distinct missions', () => {
    for (let w = 0; w < 10; w += 1) {
      const ids = buildGrind([], NOW + w * 7 * 86_400_000).missions.map((m) => m.id);
      assert.equal(new Set(ids).size, 4);
    }
  });

  it('parses and progresses Diamond 1, 2, 3 and exposes rank helpers', async () => {
    const { readRank, nextDivision, rankTierColor, formatRank } =
      await import('../src/services/grind.mjs');
    const d1 = readRank({ tier: 'Diamond 1', rr: 42 });
    const d2 = readRank({ player: { currentRank: 'Diamond 2' } });
    const d3 = readRank({ tier: 'Diamond', division: 3, rr: 85 });
    assert.equal(d1.tier, 'Diamond');
    assert.equal(d1.division, 1);
    assert.equal(d1.rr, 42);
    assert.equal(d2.tier, 'Diamond');
    assert.equal(d2.division, 2);
    assert.equal(d3.tier, 'Diamond');
    assert.equal(d3.division, 3);
    assert.equal(nextDivision(d1), 'Diamond 2');
    assert.equal(nextDivision(d2), 'Diamond 3');
    assert.equal(nextDivision(d3), 'Ascendant 1');
    assert.equal(rankTierColor('Diamond 2'), '#C58CF0');
    assert.equal(formatRank(d2), 'Diamond 2');
    assert.equal(formatRank(null), 'Unranked');

    const g = buildGrind([game(1, 'victory', { rrChange: 25 })], NOW, {
      tier: 'Diamond 2',
      rr: 70,
    });
    assert.equal(g.rank.label, 'Diamond 2');
    assert.equal(g.rank.next, 'Diamond 3');
    assert.equal(g.rank.rrToNext, 30);
    assert.equal(g.rank.winsToNext, 2);
  });
});
