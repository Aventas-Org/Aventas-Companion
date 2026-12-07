import { describe, it } from 'node:test';
import assert from 'node:assert/strict';
import { reviewMatch } from '../src/services/match-review.mjs';

const T = Date.UTC(2026, 11, 1);
const base = (i) => ({
  id: 'm' + i,
  playedAt: T + i * 3_600_000,
  result: i % 2 ? 'victory' : 'defeat',
  kills: 15,
  deaths: 15,
  assists: 5,
  acs: 200,
  adr: 130,
  headshotPercent: 20,
  map: 'Ascent',
  agent: 'Jett',
});

describe('match review', () => {
  const rows = [
    ...Array.from({ length: 10 }, (_, i) => base(i)),
    {
      ...base(10),
      id: 'great',
      result: 'victory',
      kills: 28,
      deaths: 10,
      acs: 330,
      adr: 190,
      headshotPercent: 31,
    },
    {
      ...base(11),
      id: 'poor',
      result: 'victory',
      kills: 8,
      deaths: 18,
      assists: 1,
      acs: 120,
      adr: 80,
      headshotPercent: 12,
      map: 'Bind',
      agent: 'Omen',
    },
  ];

  it('calls a standout game a standout with strengths and a high percentile', () => {
    const r = reviewMatch(rows, 'great');
    assert.match(r.verdict, /standout/);
    assert.equal(r.focus.length, 0);
    assert.ok(r.strengths.length === 2);
    assert.equal(r.percentile, 100);
    assert.equal(r.agentContext.games, 10);
  });

  it('flags focus points, notes a carried win and sets a next-game goal', () => {
    const r = reviewMatch(rows, 'poor');
    assert.match(r.verdict, /well below.*carried/);
    assert.equal(r.focus.length, 2);
    assert.match(r.goal, /^Next game: bring /);
    assert.equal(r.role, 'Controller');
    assert.equal(r.agentContext, null);
  });

  it('handles a first game and unknown ids', () => {
    assert.match(reviewMatch([base(0)], 'm0').verdict, /baseline/);
    assert.equal(reviewMatch(rows, 'nope'), null);
  });
});
