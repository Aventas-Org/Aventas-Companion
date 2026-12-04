import { describe, it } from 'node:test';
import assert from 'node:assert/strict';
import { buildGrind, matchScore, normalizeMatches, levelFromXp, weekStart } from '../src/services/grind.mjs';

const NOW = Date.UTC(2026, 11, 4, 18);
const game = (hoursAgo, result = 'victory', extra = {}) => ({
  id: 'g' + hoursAgo, playedAt: NOW - hoursAgo * 3_600_000, result,
  kills: 20, deaths: 14, assists: 6, acs: 240, adr: 150, headshotPercent: 24, map: 'Ascent', agent: 'Jett', ...extra,
});

describe('grind engine', () => {
  it('normalizes mixed sources and drops unusable rows', () => {
    const rows = normalizeMatches([
      { id: 'a', date: new Date(NOW).toISOString(), result: 'Victory', kills: 1, deaths: 1, assists: 0 },
      { id: 'b', playedAt: NOW / 1000, result: 'loss' },
      { id: 'c', result: 'victory' },
      null,
    ]);
    assert.deepEqual(rows.map(r => [r.id, r.result]), [['a', 'victory'], ['b', 'defeat']]);
  });

  it('scores standout games above weak ones within 0..100', () => {
    const [poor, great] = normalizeMatches([game(1, 'victory', { acs: 360, kills: 30, deaths: 10 }), game(2, 'defeat', { acs: 110, kills: 6, deaths: 18, adr: 70, headshotPercent: 8 })]);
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
    const a = buildGrind([game(1)], NOW), b = buildGrind([game(1), game(24 * 9)], NOW);
    assert.equal(a.missions.length, 4);
    assert.deepEqual(a.missions.map(m => m.id), b.missions.map(m => m.id));
    assert.ok(weekStart(NOW) <= NOW);
  });

  it('is empty-safe', () => {
    const g = buildGrind([], NOW);
    assert.equal(g.matches, 0); assert.equal(g.session, null); assert.equal(g.records.acs, null);
    assert.ok(g.badges.every(b => b.tier === 0));
  });
});
