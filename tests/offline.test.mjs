import { test } from 'node:test';
import assert from 'node:assert/strict';
import { offlineLabel, offlineSince } from '../src/platform/offline.ts';

test('reads the native offline marker', () => {
  assert.equal(offlineSince({ matches: [], offline: { savedAt: 1000 } }), 1000);
  assert.equal(offlineSince({ matches: [] }), null);
  assert.equal(offlineSince(null), null);
  assert.equal(offlineSince({ offline: { savedAt: 'x' } }), null);
});

test('labels how old the cached copy is', () => {
  const now = 10 * 24 * 3600_000;
  assert.equal(offlineLabel(now - 10_000, now), 'Offline · synced just now');
  assert.equal(offlineLabel(now - 5 * 60_000, now), 'Offline · synced 5 min ago');
  assert.equal(offlineLabel(now - 3 * 3600_000, now), 'Offline · synced 3 h ago');
  assert.equal(offlineLabel(now - 3 * 24 * 3600_000, now), 'Offline · synced 3 days ago');
});
