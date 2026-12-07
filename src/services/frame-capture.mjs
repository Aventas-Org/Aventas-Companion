// Bounded, local-only analysis of explicit PresentMon CSV metrics (milliseconds).
export const MAX_CAPTURE_BYTES = 8 * 1024 * 1024;
const MAX_ROWS = 200000,
  MAX_STREAMS = 64,
  MAX_COLUMNS = 128;
function* csvRows(text) {
  let row = [],
    field = '',
    quoted = false,
    closed = false;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (quoted) {
      if (c === '"') {
        if (text[i + 1] === '"') {
          field += '"';
          i++;
        } else {
          quoted = false;
          closed = true;
        }
      } else field += c;
    } else if (c === ',' || c === '\n' || c === '\r') {
      row.push(field);
      field = '';
      closed = false;
      if (row.length > MAX_COLUMNS) throw Error('Too many CSV columns.');
      if (c !== ',') {
        if (c === '\r' && text[i + 1] === '\n') i++;
        if (row.some((x) => x !== '')) yield row;
        row = [];
      }
    } else if (c === '"' && !field && !closed) quoted = true;
    else {
      if (closed || c === '"') throw Error('Malformed CSV field.');
      field += c;
    }
    if (field.length > 4096) throw Error('CSV field exceeds size limit.');
  }
  if (quoted) throw Error('Unclosed CSV quote.');
  if (field || row.length || closed) {
    row.push(field);
    if (row.length > MAX_COLUMNS) throw Error('Too many CSV columns.');
    yield row;
  }
}
export function parseCapture(text) {
  if (typeof text !== 'string' || new TextEncoder().encode(text).length > MAX_CAPTURE_BYTES)
    throw Error('Capture exceeds 8 MiB.');
  const rows = csvRows(text.replace(/^\uFEFF/, ''));
  const header = rows.next().value?.map((x) => x.trim().toLowerCase());
  if (!header || new Set(header).size !== header.length)
    throw Error('Missing or duplicate CSV headers.');
  const metric = ['msbetweenpresents', 'frametime', 'msbetweenappstart'].find((x) =>
    header.includes(x),
  );
  const app = header.indexOf('application'),
    pid = header.indexOf('processid'),
    chain = header.indexOf('swapchainaddress');
  if (!metric || [app, pid, chain].some((i) => i < 0))
    throw Error(
      'Expected PresentMon CSV with Application, ProcessID, SwapChainAddress and a supported frame-time column.',
    );
  const metricIndex = header.indexOf(metric),
    streams = new Map();
  let count = 0;
  for (const row of rows) {
    if (++count > MAX_ROWS) throw Error('Capture exceeds 200,000 rows.');
    if (row.length !== header.length) throw Error('CSV row has unexpected column count.');
    const application = row[app].trim(),
      processId = row[pid].trim(),
      swapChain = row[chain].trim();
    if (!application || !processId || !swapChain) continue;
    const key = JSON.stringify([application, processId, swapChain]);
    if (!streams.has(key)) {
      if (streams.size >= MAX_STREAMS)
        throw Error('Capture has too many streams. Export only the target application.');
      streams.set(key, { key, application, processId, swapChain, samples: [], invalid: 0 });
    }
    const stream = streams.get(key),
      raw = row[metricIndex].trim(),
      value = Number(raw);
    if (
      !/^(?:\d+(?:\.\d*)?|\.\d+)(?:e[+-]?\d+)?$/i.test(raw) ||
      !Number.isFinite(value) ||
      value <= 0 ||
      value > 60000
    ) {
      stream.invalid++;
      continue;
    }
    stream.samples.push(value);
  }
  const result = [...streams.values()]
    .filter((x) => x.samples.length)
    .sort((a, b) => b.samples.length - a.samples.length);
  if (!result.length) throw Error('No valid positive frame intervals found.');
  return { metric, streams: result };
}
export function analyzeFrames(samples, budget = 1000 / 60) {
  if (
    !Array.isArray(samples) ||
    !samples.length ||
    samples.length > MAX_ROWS ||
    samples.some((x) => !Number.isFinite(x) || x <= 0 || x > 60000) ||
    !Number.isFinite(budget) ||
    budget <= 0
  )
    throw Error('Invalid frame samples or budget.');
  const sorted = [...samples].sort((a, b) => a - b),
    n = sorted.length,
    sum = samples.reduce((a, b) => a + b, 0);
  const percentile = (p) => sorted[Math.ceil(n * p) - 1];
  const low = (p) => {
    const size = Math.ceil(n * p);
    return 1000 / (sorted.slice(-size).reduce((a, b) => a + b, 0) / size);
  };
  const p50 = percentile(0.5),
    threshold = Math.max(50, 3 * p50);
  return {
    count: n,
    durationMs: sum,
    averageFps: (1000 * n) / sum,
    p50,
    p95: percentile(0.95),
    p99: percentile(0.99),
    low1: n >= 100 ? low(0.01) : null,
    low01: n >= 1000 ? low(0.001) : null,
    budgetMisses: samples.filter((x) => x > budget).length,
    spikes: samples.filter((x) => x >= threshold).length,
    threshold,
  };
}
// Bounded graph preserves min/max spikes rather than sampling every nth frame.
export function frameEnvelope(samples, bins = 240) {
  if (!samples.length) return [];
  if (!Number.isInteger(bins) || bins < 1 || bins > 1000) throw Error('Invalid chart resolution.');
  const size = Math.ceil(samples.length / bins),
    out = [];
  for (let i = 0; i < samples.length; i += size) {
    let min = Infinity,
      max = 0;
    for (let j = i; j < Math.min(i + size, samples.length); j++) {
      min = Math.min(min, samples[j]);
      max = Math.max(max, samples[j]);
    }
    out.push({ min, max });
  }
  return out;
}
