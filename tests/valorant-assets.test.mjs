import { describe, it } from 'node:test';
import assert from 'node:assert/strict';
import { buildAssetIndex, agentArt, rankArt, roleArt, loadAssetIndex } from '../src/services/valorant-assets.mjs';

const M = 'https://media.valorant-api.com';
const agents = { data: [
  { displayName: 'KAY/O', isPlayableCharacter: true, displayIcon: M + '/agents/k/displayicon.png', displayIconSmall: M + '/agents/k/small.png', fullPortrait: M + '/agents/k/full.png', backgroundGradientColors: ['ff4655ff', 'nothex!!'], role: { displayName: 'Initiator', displayIcon: M + '/roles/i.png' } },
  { displayName: 'Sova', isPlayableCharacter: false, displayIcon: M + '/x.png' },
  { displayName: 'Evil', displayIcon: 'https://evil.example/x.png' },
] };
const tiers = { data: [
  { tiers: [{ tierName: 'OLD 1' }] },
  { tiers: [{ tierName: 'Unranked', largeIcon: M + '/u.png' }, { tierName: 'GOLD 2', largeIcon: M + '/g2.png', color: 'eccf56ff' }, { tierName: 'RADIANT', largeIcon: M + '/r.png' }] },
] };

describe('valorant assets', () => {
  const index = buildAssetIndex(agents, tiers);
  it('indexes playable agents by normalized name and keeps only CDN urls', () => {
    assert.equal(agentArt(index, 'kayo').portrait, M + '/agents/k/full.png');
    assert.deepEqual(agentArt(index, 'KAY/O').gradient, ['#ff4655ff']);
    assert.equal(agentArt(index, 'Sova'), null);
    assert.equal(agentArt(index, 'Evil').icon, null);
    assert.equal(roleArt(index, 'Initiator'), M + '/roles/i.png');
  });
  it('maps ranks from the latest episode, Radiant without division', () => {
    assert.deepEqual(rankArt(index, { tier: 'Gold', division: 2 }), { name: 'GOLD 2', icon: M + '/g2.png', color: '#eccf56' });
    assert.equal(rankArt(index, { tier: 'Radiant', division: 1, radiant: true }).icon, M + '/r.png');
    assert.equal(rankArt(index, { tier: 'Unranked', division: 1 }), null);
    assert.equal(rankArt(null, { tier: 'Gold', division: 2 }), null);
  });
  it('returns null offline with no cache instead of throwing', async () => {
    assert.equal(await loadAssetIndex(async () => { throw new Error('offline'); }, Date.now()), null);
  });
});

it('indexes map banners and ignores maps without art or off-CDN urls', async () => {
  const { buildAssetIndex, mapArt } = await import('../src/services/valorant-assets.mjs');
  const idx = buildAssetIndex({ data: [] }, { data: [] }, { data: [
    { displayName: 'Ascent', listViewIcon: 'https://media.valorant-api.com/maps/x/listviewicon.png', splash: 'https://evil.example/s.png' },
    { displayName: 'The Range' },
  ] });
  assert.equal(mapArt(idx, 'ascent').banner, 'https://media.valorant-api.com/maps/x/listviewicon.png');
  assert.equal(mapArt(idx, 'Ascent').splash, null);
  assert.equal(mapArt(idx, 'The Range'), null);
  assert.equal(mapArt(null, 'Ascent'), null);
});
