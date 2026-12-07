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
});
