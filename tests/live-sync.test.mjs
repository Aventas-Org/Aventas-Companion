import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  mapLabel,
  matchJustEnded,
  matchToast,
  newestMatch,
  queueLabel,
} from '../src/services/live-sync.mjs';

test('a match ends only when leaving a live game', () => {
  assert.equal(matchJustEnded('ingame', 'menus'), true);
  assert.equal(matchJustEnded('ingame', 'offline'), true);
  assert.equal(matchJustEnded('pregame', 'menus'), false);
  assert.equal(matchJustEnded(null, 'menus'), false);
  assert.equal(matchJustEnded('ingame', 'ingame'), false);
});

test('finds the newest match', () => {
  const rows = [
    { id: 'a', playedAt: 100, result: 'victory', kills: 1, deaths: 1, assists: 1 },
    { id: 'b', playedAt: 300, result: 'defeat', kills: 2, deaths: 3, assists: 4 },
    { id: 'c', playedAt: 200, result: 'victory', kills: 1, deaths: 1, assists: 1 },
  ];
  assert.equal(newestMatch(rows)?.id, 'b');
  assert.equal(newestMatch([]), null);
  assert.equal(newestMatch(null), null);
});

test('labels maps and queues', () => {
  assert.equal(mapLabel('/Game/Maps/Ascent/Ascent'), 'Ascent');
  assert.equal(mapLabel(null), null);
  assert.equal(mapLabel('/Game/Maps/Bonsai/Bonsai'), 'Split');
  assert.equal(mapLabel('/Game/Maps/Poveglia/Range'), 'The Range');
  assert.equal(mapLabel('/Game/Maps/Rook/Rook'), 'Corrode');
  assert.equal(queueLabel('swiftplay'), 'Swiftplay');
  assert.equal(queueLabel('hurm'), 'Team Deathmatch');
  assert.equal(queueLabel('competitive'), 'Competitive');
  assert.equal(queueLabel('newmode'), 'Newmode');
});

test('builds the post-match notification', () => {
  const toast = matchToast({
    id: 'x',
    playedAt: 1,
    result: 'victory',
    kills: 21,
    deaths: 14,
    assists: 6,
    acs: 254.4,
    adr: null,
    headshotPercent: null,
    map: 'Ascent',
    agent: 'Jett',
    rrChange: 18,
    mode: 'competitive',
  });
  assert.equal(toast.title, 'Victory · Jett on Ascent');
  assert.equal(toast.body, '21/14/6 · 254 ACS · +18 RR. Open Aventas for the full review.');
});
