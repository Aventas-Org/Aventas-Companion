// Screenshot every page of the built app (dist/) for design review.
// Usage: npm run build && node scripts/shots.mjs [outDir]
import { createServer } from 'node:http';
import { readFile, mkdir } from 'node:fs/promises';
import { extname, join, normalize } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const DIST = fileURLToPath(new URL('../dist/', import.meta.url));
const OUT = process.argv[2] ?? fileURLToPath(new URL('../.shots/', import.meta.url));
const TYPES = {
  '.html': 'text/html',
  '.js': 'text/javascript',
  '.css': 'text/css',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.woff2': 'font/woff2',
  '.json': 'application/json',
};
const PAGES = (
  process.env.PAGES ??
  'Overview,Live Tracker,The Grind,Arsenal & Codex,Player Directory,Round Analysis,Benchmark,Insights,Matches,Tournaments,Gaming Utilities,Riot ID Preview,Statistics,Settings'
).split(',');

const server = createServer(async (req, res) => {
  const path = normalize(decodeURIComponent(new URL(req.url, 'http://x').pathname)).replace(
    /^(\.\.[/\\])+/,
    '',
  );
  const file = join(DIST, path === '/' || path === '\\' ? 'index.html' : path);
  try {
    const body = await readFile(file);
    res
      .writeHead(200, { 'content-type': TYPES[extname(file)] ?? 'application/octet-stream' })
      .end(body);
  } catch {
    res.writeHead(404).end();
  }
});
await new Promise((r) => server.listen(0, '127.0.0.1', r));
const origin = `http://127.0.0.1:${server.address().port}`;
await mkdir(OUT, { recursive: true });
const browser = await chromium.launch();
const width = Number(process.env.W ?? 1440);
const height = Number(process.env.H ?? 900);
for (const name of PAGES) {
  const context = await browser.newContext({ viewport: { width, height } });
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  await page.route(
    (url) => !url.href.startsWith(origin) && !url.href.startsWith('data:'),
    (route) => (process.env.NET ? route.continue() : route.abort()),
  );
  await page.addInitScript(() => localStorage.setItem('aventas.onboarded', '1'));
  await page.goto(origin);
  await page.locator('.app-shell').waitFor();
  if (name !== 'Overview') {
    await page.keyboard.press('Control+k');
    await page.keyboard.type(name);
    await page.keyboard.press('Enter');
  }
  await page.waitForTimeout(900);
  const slug = name.toLowerCase().replace(/[^a-z0-9]+/g, '-');
  await page.screenshot({ path: join(OUT, `${slug}.png`) });
  if (process.env.FULL) {
    const main = page.locator('main');
    const h = await main.evaluate((el) => el.scrollHeight);
    await page.setViewportSize({ width, height: Math.min(h + 60, 4000) });
    await page.waitForTimeout(200);
    await page.screenshot({ path: join(OUT, `${slug}-full.png`) });
  }
  console.log(name, errors.length ? 'ERR ' + errors.join(' | ') : 'ok');
  await context.close();
}
await browser.close();
server.close();
