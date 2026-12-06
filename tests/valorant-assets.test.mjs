import { describe, it } from 'node:test';
import assert from 'node:assert/strict';
import {
  buildAssetIndex,
  agentArt,
  rankArt,
  roleArt,
  loadAssetIndex,
} from '../src/services/valorant-assets.mjs';

const M = 'https://media.valorant-api.com';
const agents = {
  data: [
    {
      displayName: 'KAY/O',
      isPlayableCharacter: true,
      displayIcon: M + '/agents/k/displayicon.png',
      displayIconSmall: M + '/agents/k/small.png',
      fullPortrait: M + '/agents/k/full.png',
      backgroundGradientColors: ['ff4655ff', 'nothex!!'],
      role: { displayName: 'Initiator', displayIcon: M + '/roles/i.png' },
    },
    { displayName: 'Sova', isPlayableCharacter: false, displayIcon: M + '/x.png' },
    { displayName: 'Evil', displayIcon: 'https://evil.example/x.png' },
  ],
};
const tiers = {
  data: [
    { tiers: [{ tierName: 'OLD 1' }] },
    {
      tiers: [
        { tierName: 'Unranked', largeIcon: M + '/u.png' },
        { tierName: 'GOLD 2', largeIcon: M + '/g2.png', color: 'eccf56ff' },
        { tierName: 'RADIANT', largeIcon: M + '/r.png' },
      ],
    },
  ],
};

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
    assert.deepEqual(rankArt(index, { tier: 'Gold', division: 2 }), {
      name: 'GOLD 2',
      icon: M + '/g2.png',
      color: '#eccf56',
    });
    assert.equal(
      rankArt(index, { tier: 'Radiant', division: 1, radiant: true }).icon,
      M + '/r.png',
    );
    assert.equal(rankArt(index, { tier: 'Unranked', division: 1 }), null);
    assert.equal(rankArt(null, { tier: 'Gold', division: 2 }), null);
  });
  it('returns null offline with no cache instead of throwing', async () => {
    assert.equal(
      await loadAssetIndex(async () => {
        throw new Error('offline');
      }, Date.now()),
      null,
    );
  });
});

it('indexes map banners, minimap, and callouts while ignoring maps without art or off-CDN urls', async () => {
  const { buildAssetIndex, mapArt } = await import('../src/services/valorant-assets.mjs');
  const idx = buildAssetIndex(
    { data: [] },
    { data: [] },
    {
      data: [
        {
          displayName: 'Ascent',
          listViewIcon: 'https://media.valorant-api.com/maps/x/listviewicon.png',
          displayIcon: 'https://media.valorant-api.com/maps/x/displayicon.png',
          splash: 'https://evil.example/s.png',
          callouts: [{ regionName: 'A Main', superRegionName: 'A', location: { x: 100, y: 200 } }],
        },
        {
          displayName: 'Sunset',
          listViewIcon: 'https://media.valorant-api.com/maps/sunset/listviewicon.png',
          displayIcon: 'https://evil.example/minimap.png',
          callouts: null,
        },
        { displayName: 'The Range' },
      ],
    },
  );
  assert.equal(
    mapArt(idx, 'ascent').banner,
    'https://media.valorant-api.com/maps/x/listviewicon.png',
  );
  assert.equal(
    mapArt(idx, 'ascent').minimap,
    'https://media.valorant-api.com/maps/x/displayicon.png',
  );
  assert.deepEqual(mapArt(idx, 'ascent').callouts, [
    { regionName: 'A Main', superRegionName: 'A', location: { x: 100, y: 200 } },
  ]);
  assert.equal(mapArt(idx, 'Ascent').splash, null);
  assert.equal(mapArt(idx, 'sunset').minimap, '');
  assert.deepEqual(mapArt(idx, 'sunset').callouts, []);
  assert.equal(mapArt(idx, 'The Range'), null);
  assert.equal(mapArt(null, 'Ascent'), null);
});

it('resolves all competitive tiers and divisions including Diamond 1..3 and Radiant', () => {
  const tierNames = [
    'Iron',
    'Bronze',
    'Silver',
    'Gold',
    'Platinum',
    'Diamond',
    'Ascendant',
    'Immortal',
  ];
  const tierRows = [];
  for (const name of tierNames) {
    for (const div of [1, 2, 3]) {
      tierRows.push({
        tierName: `${name.toUpperCase()} ${div}`,
        largeIcon: `${M}/tiers/${name.toLowerCase()}${div}.png`,
        color: 'c58cf0ff',
      });
    }
  }
  tierRows.push({ tierName: 'RADIANT', largeIcon: `${M}/tiers/radiant.png`, color: 'ffe89aff' });
  const idx = buildAssetIndex({ data: [] }, { data: [{ tiers: tierRows }] });
  for (const name of tierNames) {
    for (const div of [1, 2, 3]) {
      const art = rankArt(idx, { tier: name, division: div });
      assert.equal(art?.name, `${name.toUpperCase()} ${div}`);
      assert.equal(art?.icon, `${M}/tiers/${name.toLowerCase()}${div}.png`);
    }
  }
  assert.equal(
    rankArt(idx, { tier: 'Radiant', division: 1, radiant: true })?.icon,
    `${M}/tiers/radiant.png`,
  );
});
