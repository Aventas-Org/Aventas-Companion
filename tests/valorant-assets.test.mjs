import { describe, it } from 'node:test';
import assert from 'node:assert/strict';
import {
  buildAssetIndex,
  indexAgents,
  indexWeapons,
  agentArt,
  rankArt,
  roleArt,
  weaponArt,
  loadAssetIndex,
} from '../src/services/valorant-assets.mjs';

const M = 'https://media.valorant-api.com';
const agents = {
  data: [
    {
      displayName: 'KAY/O',
      description: 'KAY/O is a machine of war built for a single purpose: neutralizing radiants.',
      isPlayableCharacter: true,
      displayIcon: M + '/agents/k/displayicon.png',
      displayIconSmall: M + '/agents/k/small.png',
      fullPortrait: M + '/agents/k/full.png',
      backgroundGradientColors: ['ff4655ff', 'nothex!!'],
      role: { displayName: 'Initiator', displayIcon: M + '/roles/i.png' },
      abilities: [
        {
          slot: 'Ability1',
          displayName: 'FLASH/drive',
          description: 'EQUIP a flash grenade.',
          displayIcon: M + '/abilities/k/q.png',
        },
        {
          slot: 'Ultimate',
          displayName: 'NULL/cmd',
          description: 'INSTANTLY overload with polarized radianite energy.',
          displayIcon: 'https://evil.example/ult.png',
        },
        { slot: 'Passive', displayName: '' },
      ],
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
  it('indexes playable agents by normalized name, extracts description/abilities, and keeps only CDN urls', () => {
    const kayo = agentArt(index, 'kayo');
    assert.equal(kayo.portrait, M + '/agents/k/full.png');
    assert.equal(
      kayo.description,
      'KAY/O is a machine of war built for a single purpose: neutralizing radiants.',
    );
    assert.deepEqual(kayo.abilities, [
      {
        slot: 'Ability1',
        displayName: 'FLASH/drive',
        description: 'EQUIP a flash grenade.',
        icon: M + '/abilities/k/q.png',
      },
      {
        slot: 'Ultimate',
        displayName: 'NULL/cmd',
        description: 'INSTANTLY overload with polarized radianite energy.',
        icon: null,
      },
    ]);
    assert.deepEqual(agentArt(index, 'KAY/O').gradient, ['#ff4655ff']);
    assert.equal(agentArt(index, 'Sova'), null);
    assert.equal(agentArt(index, 'Evil').icon, null);
    assert.equal(roleArt(index, 'Initiator'), M + '/roles/i.png');
    assert.equal(indexAgents(agents.data).kayo.abilities.length, 2);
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

it('indexes weapons with stats, damageRanges, category stripping, and CDN guard, and resolves weaponArt', () => {
  const weaponsPayload = {
    data: [
      {
        displayName: 'Vandal',
        category: 'EEquippableCategory::Rifle',
        displayIcon: M + '/weapons/vandal/displayicon.png',
        killStreamIcon: M + '/weapons/vandal/killstreamicon.png',
        shopData: { cost: 2900 },
        weaponStats: {
          fireRate: 9.75,
          magazineSize: 25,
          reloadTimeSeconds: 2.5,
          firstBulletAccuracy: 0.25,
          damageRanges: [
            {
              rangeStartMeters: 0,
              rangeEndMeters: 50,
              headDamage: 160,
              bodyDamage: 40,
              legDamage: 34,
            },
          ],
        },
      },
      {
        displayName: 'Melee',
        category: 'EEquippableCategory::Melee',
        displayIcon: 'https://evil.example/knife.png',
        killStreamIcon: M + '/weapons/melee/killstream.png',
        shopData: null,
        weaponStats: null,
      },
    ],
  };

  const map = indexWeapons(weaponsPayload.data);
  assert.deepEqual(map.vandal, {
    name: 'Vandal',
    icon: M + '/weapons/vandal/displayicon.png',
    killStreamIcon: M + '/weapons/vandal/killstreamicon.png',
    category: 'Rifle',
    cost: 2900,
    fireRate: 9.75,
    magazineSize: 25,
    reloadTimeSeconds: 2.5,
    firstBulletAccuracy: 0.25,
    damageRanges: [
      {
        rangeStartMeters: 0,
        rangeEndMeters: 50,
        headDamage: 160,
        bodyDamage: 40,
        legDamage: 34,
      },
    ],
  });
  assert.equal(map.melee.category, 'Melee');
  assert.equal(map.melee.cost, 0);
  assert.equal(map.melee.icon, null);
  assert.equal(map.melee.killStreamIcon, M + '/weapons/melee/killstream.png');
  assert.equal(map.melee.fireRate, null);
  assert.deepEqual(map.melee.damageRanges, []);

  const idx = buildAssetIndex(agents, tiers, { data: [] }, weaponsPayload);
  assert.equal(weaponArt(idx, 'VANDAL')?.cost, 2900);
  assert.equal(weaponArt(idx, 'vandal')?.category, 'Rifle');
  assert.equal(weaponArt(idx, 'Unknown'), null);
  assert.equal(weaponArt(null, 'Vandal'), null);
});

it('fetches /v1/weapons in loadAssetIndex alongside agents, tiers, and maps', async () => {
  const calls = [];
  const idx = await loadAssetIndex(async (path) => {
    calls.push(path);
    if (path === '/v1/agents') return agents;
    if (path === '/v1/competitivetiers') return tiers;
    if (path === '/v1/maps') return { data: [] };
    if (path === '/v1/weapons') {
      return {
        data: [
          {
            displayName: 'Phantom',
            category: 'EEquippableCategory::Rifle',
            displayIcon: M + '/weapons/phantom/displayicon.png',
            killStreamIcon: M + '/weapons/phantom/killstreamicon.png',
            shopData: { cost: 2900 },
          },
        ],
      };
    }
    return null;
  }, 1_000_000);

  assert.deepEqual(calls.sort(), ['/v1/agents', '/v1/competitivetiers', '/v1/maps', '/v1/weapons']);
  assert.equal(weaponArt(idx, 'Phantom')?.icon, M + '/weapons/phantom/displayicon.png');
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
