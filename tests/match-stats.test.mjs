import { describe, it } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';
import ts from 'typescript';

const __dirname = dirname(fileURLToPath(import.meta.url));
const rootDir = resolve(__dirname, '..');

async function loadTsModule(relPath) {
  const fullPath = resolve(rootDir, relPath);
  const source = readFileSync(fullPath, 'utf8');
  const { outputText } = ts.transpileModule(source, {
    compilerOptions: {
      module: ts.ModuleKind.ESNext,
      target: ts.ScriptTarget.ES2020,
      isolatedModules: true,
    },
  });
  const encoded = Buffer.from(outputText, 'utf8').toString('base64');
  return import(`data:text/javascript;base64,${encoded}`);
}

const mapLayouts = await loadTsModule('src/services/mapLayouts.ts');
const matchData = await loadTsModule('src/services/matchData.ts');
const matchStats = await loadTsModule('src/services/matchStats.ts');

describe('Corrode map layout', () => {
  it('registers Corrode alongside the existing 11 maps', () => {
    const maps = mapLayouts.getLayoutMaps();
    assert.equal(maps.length, 12);
    assert.ok(maps.includes('Corrode'));
  });

  it('returns Corrode layout case-insensitively with expected callouts and anchors', () => {
    const layout = mapLayouts.getMapLayout('corrode');
    assert.equal(layout.map, 'Corrode');

    const labels = layout.zones.map((z) => z.label);
    for (const expected of [
      'Def Spawn',
      'A Site',
      'A Main',
      'B Site',
      'B Main',
      'Mid',
      'Atk Spawn',
    ]) {
      assert.ok(labels.includes(expected), `Missing zone ${expected}`);
    }

    for (const z of layout.zones) {
      assert.ok(z.x >= 0 && z.x <= 1, `Invalid x for ${z.id}`);
      assert.ok(z.y >= 0 && z.y <= 1, `Invalid y for ${z.id}`);
      assert.ok(z.w > 0 && z.x + z.w <= 1, `Invalid w for ${z.id}`);
      assert.ok(z.h > 0 && z.y + z.h <= 1, `Invalid h for ${z.id}`);
    }

    assert.equal(mapLayouts.getSiteAnchor(layout, 'A')?.id, 'a-site');
    assert.equal(mapLayouts.getSiteAnchor(layout, 'B')?.id, 'b-site');
    assert.equal(mapLayouts.getSiteAnchor(layout, 'Mid')?.id, 'mid');
  });
});

describe('demo match dataset', () => {
  it('includes a Corrode match and enriched tracker fields', () => {
    const matches = matchData.getDemoMatches('all');
    assert.ok(matches.length >= 11);
    const corrode = matches.find((m) => m.map === 'Corrode');
    assert.ok(corrode, 'Expected at least one Corrode match');
    assert.equal(corrode.mode, 'Competitive');
    assert.equal(typeof corrode.rrChange, 'number');

    for (const m of matches) {
      assert.equal(
        (m.headshotPercent ?? 0) + (m.bodyshotPercent ?? 0) + (m.legshotPercent ?? 0),
        100,
        `Hit distribution should sum to 100 for ${m.id}`,
      );
      assert.ok(m.topWeapon, `Expected topWeapon for ${m.id}`);
      assert.ok(m.multikills, `Expected multikills for ${m.id}`);
      assert.ok(
        Array.isArray(m.roundEvents) && m.roundEvents.length > 0,
        `Expected roundEvents for ${m.id}`,
      );

      const [left, right] = m.score.split('-').map((s) => Number(s.trim()));
      const wins = m.roundEvents.filter((r) => r.outcome === 'win').length;
      const losses = m.roundEvents.filter((r) => r.outcome === 'loss').length;
      assert.equal(wins, left, `Round win count mismatch for ${m.id}`);
      assert.equal(losses, right, `Round loss count mismatch for ${m.id}`);
    }
  });
});

describe('matchStats helpers', () => {
  const sampleMatches = matchData.getDemoMatches('all');

  it('filters matches by result, agent, map, and mode', () => {
    const corrode = matchStats.filterMatches(sampleMatches, { map: 'corrode' });
    assert.equal(corrode.length, 1);
    assert.equal(corrode[0].map, 'Corrode');

    const compWins = matchStats.filterMatches(sampleMatches, {
      result: 'wins',
      mode: 'Competitive',
    });
    assert.ok(compWins.length > 0);
    assert.ok(compWins.every((m) => m.result === 'victory' && m.mode === 'Competitive'));

    const options = matchStats.getMatchFilterOptions(sampleMatches);
    assert.ok(options.maps.includes('Corrode'));
    assert.ok(options.agents.includes('Jett'));
    assert.deepEqual(options.modes, ['Competitive', 'Unrated']);
  });

  it('computes hit distribution safely for populated and empty arrays', () => {
    const dist = matchStats.computeHitDistribution(sampleMatches);
    assert.equal(dist.sampleCount, sampleMatches.length);
    assert.ok(
      dist.headshotPercent !== null && dist.headshotPercent > 15 && dist.headshotPercent < 40,
    );
    assert.ok(
      Math.abs(
        (dist.headshotPercent ?? 0) +
          (dist.bodyshotPercent ?? 0) +
          (dist.legshotPercent ?? 0) -
          100,
      ) < 0.01,
    );

    const empty = matchStats.computeHitDistribution([]);
    assert.equal(empty.headshotPercent, null);
    assert.equal(empty.bodyshotPercent, null);
    assert.equal(empty.legshotPercent, null);
    assert.equal(empty.sampleCount, 0);
  });

  it('computes per-agent, per-map, and weapon breakdowns', () => {
    const agents = matchStats.computeAgentBreakdown(sampleMatches);
    assert.ok(agents.length >= 6);
    assert.ok(agents[0].matches >= agents[1].matches);
    const jett = agents.find((a) => a.agent === 'Jett');
    assert.equal(jett?.matches, 2);
    assert.equal(jett?.wins, 2);
    assert.equal(jett?.winRate, 100);

    const maps = matchStats.computeMapBreakdown(sampleMatches);
    const corrodeMap = maps.find((m) => m.map === 'Corrode');
    assert.equal(corrodeMap?.matches, 1);
    assert.equal(corrodeMap?.netRr, 21);

    const weapons = matchStats.computeWeaponBreakdown(sampleMatches);
    assert.ok(weapons.length >= 3);
    assert.equal(weapons[0].weapon, 'Vandal');
    const totalShare = weapons.reduce((sum, w) => sum + w.sharePercent, 0);
    assert.ok(Math.abs(totalShare - 100) < 0.01);
  });

  it('builds metric trend series for acs, kd, and rr oldest-first', () => {
    const acsTrend = matchStats.buildMetricTrendSeries(sampleMatches, 'acs', 5);
    assert.equal(acsTrend.length, 5);
    assert.equal(acsTrend[acsTrend.length - 1].map, 'Corrode');

    const kdTrend = matchStats.buildMetricTrendSeries(sampleMatches, 'kd', 5);
    assert.equal(kdTrend.length, 5);
    assert.ok(kdTrend.every((p) => typeof p.value === 'number' && p.value > 0));

    const rrTrend = matchStats.buildMetricTrendSeries(sampleMatches, 'rr', 20);
    const compCount = sampleMatches.filter((m) => typeof m.rrChange === 'number').length;
    assert.equal(rrTrend.length, compCount);
    assert.equal(rrTrend[rrTrend.length - 1].value, 21);
  });

  it('keeps computeMatchStats and formatMetric null-safe', () => {
    const empty = matchStats.computeMatchStats([]);
    assert.equal(empty.winRate, null);
    assert.equal(empty.overallKd, null);
    assert.equal(empty.averageAcs, null);
    assert.equal(matchStats.formatMetric(null, 1, '%'), 'N/A');
    assert.equal(matchStats.formatMetric(25.46, 1, '%'), '25.5%');
  });

  it('computes duo/squad synergy safely with deduplication and zero-death guards', () => {
    const synergy = matchStats.computeDuoSynergy(sampleMatches);
    assert.ok(synergy.length >= 3);
    assert.ok(synergy[0].matches >= synergy[1].matches);

    const kestrel = synergy.find((s) => s.teammate === 'Kestrel#NA1');
    assert.ok(kestrel);
    assert.equal(kestrel.matches, 5);
    assert.equal(kestrel.wins, 4);
    assert.equal(kestrel.winRate, 80);
    assert.ok(Number.isFinite(kestrel.kd) && kestrel.kd > 0);

    const synthetic = matchStats.computeDuoSynergy([
      {
        id: 's1',
        result: 'victory',
        score: '13 - 0',
        map: 'Ascent',
        date: '2026-10-10T00:00:00Z',
        kills: 20,
        deaths: 0,
        assists: 2,
        partyMembers: ['Duo#1', 'Duo#1', '  '],
      },
      {
        id: 's2',
        result: 'defeat',
        score: '10 - 13',
        map: 'Bind',
        date: '2026-10-09T00:00:00Z',
        kills: Number.NaN,
        deaths: Number.NaN,
        assists: 0,
        partyMembers: ['Duo#1'],
      },
    ]);
    assert.equal(synthetic.length, 1);
    assert.equal(synthetic[0].matches, 2);
    assert.equal(synthetic[0].wins, 1);
    assert.equal(synthetic[0].winRate, 50);
    assert.equal(synthetic[0].kd, 20);
    assert.deepEqual(matchStats.computeDuoSynergy([]), []);
  });

  it('builds chronological act rank history with peak/end tiers and RR totals', () => {
    const history = matchStats.buildActRankHistory(sampleMatches);
    assert.equal(history.length, 2);
    assert.equal(history[0].act, 'V26 A4');
    assert.equal(history[0].peakTier, 'Ascendant 1');
    assert.equal(history[0].endTier, 'Ascendant 1');
    assert.equal(history[0].wins, 3);
    assert.equal(history[0].netRr, 19);

    assert.equal(history[1].act, 'V26 A5');
    assert.equal(history[1].peakTier, 'Ascendant 2');
    assert.equal(history[1].endTier, 'Ascendant 2');
    assert.equal(history[1].wins, 4);
    assert.equal(history[1].netRr, 30);

    const fallbackAct = matchStats.buildActRankHistory([
      {
        id: 'a1',
        result: 'victory',
        score: '13 - 10',
        map: 'Bind',
        date: '2026-08-15T12:00:00Z',
        kills: 15,
        deaths: 10,
        assists: 3,
        rrChange: Number.NaN,
        scoreboard: [
          {
            name: 'Self#1',
            team: 'ally',
            agent: 'Jett',
            rank: 'Diamond 2',
            acs: 220,
            kills: 15,
            deaths: 10,
            assists: 3,
            firstBloods: 2,
            plants: 1,
            defuses: 0,
            isSelf: true,
          },
        ],
      },
    ]);
    assert.equal(fallbackAct.length, 1);
    assert.equal(fallbackAct[0].act, 'Aug 2026');
    assert.equal(fallbackAct[0].peakTier, 'Diamond 2');
    assert.equal(fallbackAct[0].netRr, 0);
    assert.deepEqual(matchStats.buildActRankHistory([]), []);
  });

  it('includes 10-player scoreboards (5 ally + 5 enemy) on key demo matches', () => {
    const withBoards = sampleMatches.filter((m) => Array.isArray(m.scoreboard));
    assert.ok(withBoards.length >= 4);
    for (const m of withBoards) {
      assert.equal(m.scoreboard.length, 10, `Expected 10 scoreboard rows for ${m.id}`);
      const allies = m.scoreboard.filter((r) => r.team === 'ally');
      const enemies = m.scoreboard.filter((r) => r.team === 'enemy');
      assert.equal(allies.length, 5, `Expected 5 allies for ${m.id}`);
      assert.equal(enemies.length, 5, `Expected 5 enemies for ${m.id}`);
      assert.equal(allies.filter((r) => r.isSelf).length, 1, `Expected 1 isSelf row for ${m.id}`);
    }
  });
});
