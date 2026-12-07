/** Summarize an ordered sequence of HTTPS probes. Failed requests are null. */
export function summarizeConnection(samples) {
  const valid = (value) => typeof value === 'number' && Number.isFinite(value) && value >= 0;
  const successful = samples.filter(valid).sort((a, b) => a - b);
  const variations = [];
  for (let i = 1; i < samples.length; i++) {
    if (valid(samples[i - 1]) && valid(samples[i]))
      variations.push(Math.abs(samples[i] - samples[i - 1]));
  }
  const n = successful.length;
  return {
    attempts: samples.length,
    successes: n,
    failures: samples.length - n,
    medianMs: n ? (successful[Math.floor((n - 1) / 2)] + successful[Math.floor(n / 2)]) / 2 : null,
    variationMs: variations.length
      ? variations.reduce((sum, x) => sum + x, 0) / variations.length
      : null,
    minMs: n ? successful[0] : null,
    maxMs: n ? successful[n - 1] : null,
  };
}
