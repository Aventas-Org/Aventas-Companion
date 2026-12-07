import test from 'node:test';
import assert from 'node:assert/strict';
import { buildSessionCoach, splitSessions } from '../src/services/session-coach.mjs';
const H = 3600e3,
  now = Date.UTC(2026, 11, 4, 20);
const m = (t, result, acs = 220, rr = result === 'victory' ? 20 : -18) => ({
  id: String(t),
  playedAt: t,
  result,
  acs,
  kills: 18,
  deaths: 15,
  assists: 5,
  adr: 140,
  headshotPercent: 22,
  rrChange: rr,
});
test('splits on 90 minute gaps', () => {
  assert.equal(splitSessions([{ playedAt: 0 }, { playedAt: H }, { playedAt: 4 * H }]).length, 2);
});
test('idle when no recent games', () => {
  const c = buildSessionCoach([m(now - 5 * H, 'victory')], now);
  assert.equal(c.live, false);
  assert.equal(c.verdict.tone, 'idle');
});
test('loss streak with falling form says stop', () => {
  const past = Array.from({ length: 15 }, (_, i) => m(now - 48 * H - i * H * 3, 'victory', 260));
  const cur = [0, 1, 2, 3, 4].map((i) =>
    m(now - (5 - i) * 30 * 60e3, i < 1 ? 'victory' : 'defeat', i < 1 ? 260 : 120),
  );
  const c = buildSessionCoach([...past, ...cur], now);
  assert.equal(c.live, true);
  assert.equal(c.losses, 4);
  assert.equal(c.verdict.tone, 'stop');
  assert.equal(c.netRR, 20 - 72);
  assert.ok(c.signals.length >= 2);
});
test('good session says keep going', () => {
  const cur = [0, 1, 2].map((i) => m(now - (3 - i) * 30 * 60e3, 'victory'));
  assert.equal(buildSessionCoach(cur, now).verdict.tone, 'go');
});
test('time blocks honor timezone', () => {
  const rows = [0, 1, 2].map((i) => m(Date.UTC(2026, 10, 1 + i, 2), 'victory'));
  const c = buildSessionCoach(rows, now, 19 * 60); // 02 UTC + 19h = 21 local
  assert.equal(c.blocks.find((b) => b.label === 'Evening').games, 3);
});
