import test from 'node:test';
import assert from 'node:assert/strict';
import { summarizeConnection } from '../src/services/connectionDiagnostics.mjs';
test('computes median and adjacent variation without mutating input', () => {
  const values = [20, 50, 30, 40];
  const r = summarizeConnection(values);
  assert.equal(r.medianMs, 35);
  assert.equal(r.variationMs, 20);
  assert.equal(r.minMs, 20);
  assert.equal(r.maxMs, 50);
  assert.deepEqual(values, [20, 50, 30, 40]);
});
test('does not bridge failed samples or fabricate latency', () => {
  const r = summarizeConnection([20, null, 50]);
  assert.equal(r.variationMs, null);
  assert.equal(r.failures, 1);
  assert.equal(r.medianMs, 35);
  assert.equal(summarizeConnection([null, null]).medianMs, null);
  assert.equal(summarizeConnection([]).successes, 0);
});
test('invalid and negative timings are failures', () => {
  const r = summarizeConnection([0, -1, Infinity, NaN]);
  assert.equal(r.successes, 1);
  assert.equal(r.failures, 3);
  assert.equal(r.medianMs, 0);
});
