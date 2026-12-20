import test from 'node:test';
import assert from 'node:assert/strict';
import {
  COMPETITIVE_MAPS,
  adviseAgentsForMap,
  normalizeMapName,
} from '../src/services/map-advisor.mjs';

const match = (overrides = {}) => ({
  map: 'Ascent',
  agent: 'Jett',
  result: 'victory',
  kills: 20,
  deaths: 10,
  assists: 4,
  acs: 240,
  ...overrides,
});

test('handles empty or invalid match history and empty map names', () => {
  assert.deepEqual(adviseAgentsForMap([], 'Ascent'), {
    map: 'Ascent',
    totalMatches: 0,
    recommendations: [],
  });
  assert.deepEqual(adviseAgentsForMap(null, 'Ascent'), {
    map: 'Ascent',
    totalMatches: 0,
    recommendations: [],
  });
  assert.deepEqual(adviseAgentsForMap([match()], ''), {
    map: null,
    totalMatches: 0,
    recommendations: [],
  });
  assert.deepEqual(adviseAgentsForMap([match()], null), {
    map: null,
    totalMatches: 0,
    recommendations: [],
  });
});

test('filters strictly to the target map and ignores malformed rows', () => {
  const history = [
    match({ map: 'Ascent', agent: 'Jett', result: 'victory', kills: 24, deaths: 12, acs: 280 }),
    match({ map: 'Bind', agent: 'Raze', result: 'victory', kills: 30, deaths: 10, acs: 340 }),
    match({ map: 'Haven', agent: 'Omen', result: 'victory' }),
    { map: 'Ascent', agent: '', result: 'victory' },
    { map: 'Ascent', agent: 'Sova', result: 'unknown' },
    null,
  ];

  const res = adviseAgentsForMap(history, 'Ascent');
  assert.equal(res.map, 'Ascent');
  assert.equal(res.totalMatches, 1);
  assert.equal(res.recommendations.length, 1);
  assert.equal(res.recommendations[0].agent, 'Jett');
  assert.equal(res.recommendations[0].role, 'Duelist');
  assert.equal(res.recommendations[0].winRate, 100);
  assert.equal(res.recommendations[0].kd, 2);
  assert.equal(res.recommendations[0].acs, 280);
});

test('matches map names case-insensitively and normalizes map paths', () => {
  assert.equal(normalizeMapName('  ascent  '), 'ascent');
  assert.equal(normalizeMapName('/Game/Maps/Ascent/Ascent'), 'Ascent');
  assert.equal(normalizeMapName('   '), null);

  const history = [
    match({ map: 'ascent', agent: 'Sova', result: 'win' }),
    match({ map: 'ASCENT', agent: 'Sova', result: 'victory' }),
    match({ map: '/Game/Maps/Ascent/Ascent', agent: 'Sova', result: 'defeat' }),
  ];

  const res = adviseAgentsForMap(history, 'aScEnT');
  assert.equal(res.map, 'aScEnT');
  assert.equal(res.totalMatches, 3);
  assert.equal(res.recommendations[0].agent, 'Sova');
  assert.equal(res.recommendations[0].wins, 2);
  assert.equal(res.recommendations[0].losses, 1);
  assert.equal(res.recommendations[0].winRate, 66.7);
});

test('ranks agents by win rate, then K/D, then ACS, then match count', () => {
  const history = [
    // Omen: 100% WR, 1.5 K/D, 210 ACS
    match({ agent: 'Omen', result: 'victory', kills: 15, deaths: 10, acs: 210 }),
    // Jett: 50% WR, 2.0 K/D, 260 ACS
    match({ agent: 'Jett', result: 'victory', kills: 20, deaths: 10, acs: 260 }),
    match({ agent: 'Jett', result: 'defeat', kills: 20, deaths: 10, acs: 260 }),
    // Sova: 50% WR, 2.0 K/D, 230 ACS (same WR & K/D as Jett, lower ACS)
    match({ agent: 'Sova', result: 'victory', kills: 20, deaths: 10, acs: 230 }),
    match({ agent: 'Sova', result: 'defeat', kills: 20, deaths: 10, acs: 230 }),
    // Killjoy: 50% WR, 1.2 K/D, 240 ACS (same WR as Jett/Sova, lower K/D)
    match({ agent: 'Killjoy', result: 'victory', kills: 12, deaths: 10, acs: 240 }),
    match({ agent: 'Killjoy', result: 'defeat', kills: 12, deaths: 10, acs: 240 }),
  ];

  const top3 = adviseAgentsForMap(history, 'Ascent');
  assert.deepEqual(
    top3.recommendations.map((r) => r.agent),
    ['Omen', 'Jett', 'Sova'],
  );

  const all = adviseAgentsForMap(history, 'Ascent', { limit: 10 });
  assert.deepEqual(
    all.recommendations.map((r) => r.agent),
    ['Omen', 'Jett', 'Sova', 'Killjoy'],
  );
});

test('respects minMatches, handles zero deaths and missing ACS, and exports COMPETITIVE_MAPS', () => {
  assert.ok(COMPETITIVE_MAPS.includes('Ascent'));
  assert.ok(COMPETITIVE_MAPS.includes('Corrode'));

  const history = [
    match({ agent: 'Clove', result: 'victory', kills: 10, deaths: 0, acs: undefined }),
    match({ agent: 'Viper', result: 'victory', kills: 16, deaths: 8, acs: 220 }),
    match({ agent: 'Viper', result: 'draw', kills: 14, deaths: 10, acs: 200 }),
  ];

  const filtered = adviseAgentsForMap(history, 'Ascent', { minMatches: 2 });
  assert.deepEqual(
    filtered.recommendations.map((r) => r.agent),
    ['Viper'],
  );
  assert.equal(filtered.recommendations[0].draws, 1);
  assert.equal(filtered.recommendations[0].acs, 210);

  const unfiltered = adviseAgentsForMap(history, 'Ascent');
  const clove = unfiltered.recommendations.find((r) => r.agent === 'Clove');
  assert.ok(clove);
  assert.equal(clove.kd, 10);
  assert.equal(clove.acs, null);
});
