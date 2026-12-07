import test from 'node:test';
import assert from 'node:assert/strict';
import { listModes, filterByMode, readPeak, checkIn } from '../src/services/daily.mjs';
const r = (mode, i) => ({ id: String(i), playedAt: 1.7e12 + i * 1e6, result: 'victory', mode });
const rows = [r('competitive', 1), r('Competitive', 2), r('unrated', 3), r(undefined, 4)];
test('lists modes by count', () => {
  assert.deepEqual(
    listModes(rows).map((m) => [m.id, m.games]),
    [
      ['competitive', 2],
      ['unrated', 1],
      ['unknown', 1],
    ],
  );
});
test('filters by mode', () => {
  assert.equal(filterByMode(rows, 'competitive').length, 2);
  assert.equal(filterByMode(rows, 'all').length, 4);
});
test('reads peak rank with act', () => {
  const p = readPeak({ peakRank: { tier: 'Diamond', division: 2, act: 'E9 A3' } });
  assert.equal(p.tier, 'Diamond');
  assert.equal(p.when, 'E9 A3');
  assert.equal(readPeak({}), null);
});
test('check-in streak counts consecutive days and keeps best', () => {
  const now = Date.UTC(2026, 11, 4, 12);
  const c = checkIn(
    ['2026-12-02', '2026-12-03', '2026-11-20', '2026-11-21', '2026-11-22', '2026-11-23', 'bad'],
    now,
  );
  assert.equal(c.streak, 3);
  assert.equal(c.best, 4);
  assert.equal(c.isNew, true);
  assert.equal(checkIn(c.days, now).isNew, false);
});
