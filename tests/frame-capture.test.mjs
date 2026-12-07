import test from 'node:test';
import assert from 'node:assert/strict';
import {
  parseCapture,
  analyzeFrames,
  frameEnvelope,
  MAX_CAPTURE_BYTES,
} from '../src/services/frame-capture.mjs';
const h = 'Application,ProcessID,SwapChainAddress,MsBetweenPresents';
test('handles BOM, quoted commas, CRLF, and separate processes and swap chains', () => {
  const c = parseCapture(
    '\uFEFF' +
      h +
      '\r\n"game, test.exe",1,a,10\r\n"game, test.exe",1,a,20\r\nother.exe,2,b,5\r\n"game, test.exe",1,b,30\r\n',
  );
  assert.equal(c.streams.length, 3);
  assert.deepEqual(c.streams[0].samples, [10, 20]);
});
test('supports newer PresentMon column names and excludes invalid intervals', () => {
  const c = parseCapture(
    h.replace('MsBetweenPresents', 'MsBetweenAppStart') +
      '\nx,1,a,0\nx,1,a,NA\nx,1,a,0x20\nx,1,a,10',
  );
  assert.equal(c.metric, 'msbetweenappstart');
  assert.equal(c.streams[0].invalid, 3);
  assert.deepEqual(c.streams[0].samples, [10]);
});
test('rejects unsupported, malformed and oversized captures', () => {
  for (const s of [
    'fps\n90',
    h + '\nx,1,a,0',
    h + '\n"x,1,a,10',
    h + '\nx,1,a,10,extra',
    'x'.repeat(MAX_CAPTURE_BYTES + 1),
  ])
    assert.throws(() => parseCapture(s));
});
test('computes reciprocal mean and slow-tail lows with minimum sample count', () => {
  const s = analyzeFrames([...Array(990).fill(10), ...Array(10).fill(100)], 16.67);
  assert.equal(s.count, 1000);
  assert.ok(Math.abs(s.averageFps - 1000 / 10.9) < 1e-9);
  assert.equal(s.low1, 10);
  assert.equal(s.low01, 10);
  assert.equal(s.budgetMisses, 10);
  assert.equal(s.spikes, 10);
  assert.equal(analyzeFrames([10, 20]).low1, null);
});
test('envelope preserves narrow spikes without allocating an unbounded chart', () => {
  const s = Array(10000).fill(10);
  s[501] = 999;
  const chart = frameEnvelope(s);
  assert.ok(chart.length <= 240);
  assert.equal(Math.max(...chart.map((x) => x.max)), 999);
});
