// UI smoke and accessibility checks against the built app in Chromium.
// Run `npm run build` first; `npm run test:ui` serves dist/ itself.
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { extname, join, normalize } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';
import { AxeBuilder } from '@axe-core/playwright';

const DIST = fileURLToPath(new URL('../dist/', import.meta.url));
const TYPES = {
  '.html': 'text/html',
  '.js': 'text/javascript',
  '.css': 'text/css',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.woff2': 'font/woff2',
  '.json': 'application/json',
};
const PAGES = [
  'Overview',
  'Live Tracker',
  'The Grind',
  'Player Directory',
  'Round Analysis',
  'Benchmark',
  'Insights',
  'Matches',
  'Tournaments',
  'Gaming Utilities',
  'Riot ID Preview',
  'Statistics',
  'Arsenal & Codex',
  'Settings',
];

let server, browser, origin;

before(async () => {
  server = createServer(async (req, res) => {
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
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  origin = `http://127.0.0.1:${server.address().port}`;
  browser = await chromium.launch();
});

after(async () => {
  await browser?.close();
  server?.close();
});

async function openApp({ onboarded = true, discord = false } = {}) {
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', (error) => errors.push(error.message));
  // Outside Tauri there is no backend; block network so pages show their offline states.
  await page.route(
    (url) => !url.href.startsWith(origin),
    (route) => route.abort(),
  );
  if (onboarded) await page.addInitScript(() => localStorage.setItem('aventas.onboarded', '1'));
  if (discord)
    await page.addInitScript(() => {
      const config = { enabled: true, applicationId: '1538783794142904410' };
      window.__presenceSaves = [];
      window.__TAURI_INTERNALS__ = {
        metadata: { currentWindow: { label: 'main' }, currentWebview: { label: 'main' } },
        transformCallback: () => 1,
        unregisterCallback: () => {},
        invoke: async (command, args) => {
          const snapshot = () => ({
            config: { ...config },
            status: config.enabled ? 'connected' : 'disabled',
            details: config.enabled ? 'Swiftplay · Split' : null,
            description: config.enabled ? 'In match · Jett · 3 – 2' : null,
          });
          if (command === 'discord_presence_status') return snapshot();
          if (command === 'set_discord_presence') {
            Object.assign(config, args.config);
            window.__presenceSaves.push({ ...config });
            return snapshot();
          }
          if (command === 'live_game_state')
            return { phase: 'offline', map: null, queue: null, allyScore: null, enemyScore: null };
          if (command === 'plugin:app|version') return '0.2.0';
          if (command.includes('listen')) return 1;
          throw new Error('Unavailable in smoke test');
        },
      };
    });
  await page.goto(origin);
  await page.locator('.app-shell').waitFor();
  return { page, errors };
}

async function seriousViolations(page) {
  const { violations } = await new AxeBuilder({ page }).analyze();
  return violations
    .filter((v) => v.impact === 'serious' || v.impact === 'critical')
    .map(
      (v) =>
        `${v.id}: ${v.nodes
          .slice(0, 3)
          .map((n) => n.target.join(' '))
          .join(', ')}`,
    );
}

test('first run shows setup and it can be completed', async () => {
  const { page, errors } = await openApp({ onboarded: false });
  const dialog = page.getByRole('dialog', { name: 'Set up Aventas Companion' });
  await dialog.waitFor();
  assert.deepEqual(await seriousViolations(page), []);
  await page.getByRole('button', { name: 'Continue' }).click();
  await page.getByRole('button', { name: 'Not now' }).click();
  await page.getByRole('button', { name: 'Finish' }).click();
  await page.getByRole('dialog').waitFor({ state: 'detached' });
  assert.equal(await page.evaluate(() => localStorage.getItem('aventas.onboarded')), '1');
  assert.deepEqual(errors, []);
  await page.context().close();
});

test('quick jump opens with Ctrl+K and navigates', async () => {
  const { page, errors } = await openApp();
  await page.keyboard.press('Control+k');
  await page.keyboard.type('Settings');
  await page.keyboard.press('Enter');
  await page.locator('main[aria-label="Settings"]').waitFor();
  assert.deepEqual(errors, []);
  await page.context().close();
});

for (const name of PAGES) {
  test(`${name} renders without errors or serious accessibility issues`, async () => {
    const { page, errors } = await openApp();
    await page.keyboard.press('Control+k');
    await page.keyboard.type(name);
    await page.keyboard.press('Enter');
    await page.locator(`main[aria-label$="${name}"]`).waitFor();
    await page.waitForTimeout(300);
    assert.equal(await page.getByText('Something went wrong').count(), 0, 'error boundary shown');
    assert.deepEqual(errors, []);
    assert.deepEqual(await seriousViolations(page), []);
    await page.context().close();
  });
}

test('Discord settings display live activity and apply privacy toggle', async () => {
  const { page, errors } = await openApp({ discord: true });
  await page.keyboard.press('Control+k');
  await page.keyboard.type('Settings');
  await page.keyboard.press('Enter');
  await page.getByRole('button', { name: 'General', exact: true }).click();
  await page.getByText('Connected to Discord', { exact: true }).waitFor();
  assert.equal(await page.getByText('Swiftplay · Split').count(), 1);
  const toggle = page.getByRole('checkbox', { name: 'Show my game on Discord' });
  assert.equal(await toggle.isChecked(), true);
  await toggle.uncheck();
  await page.getByText('Activity sharing is off', { exact: true }).waitFor();
  assert.equal(await page.evaluate(() => window.__presenceSaves.at(-1).enabled), false);
  assert.equal(await page.getByText('Swiftplay · Split').count(), 0);
  assert.deepEqual(await seriousViolations(page), []);
  assert.deepEqual(errors, []);
  await page.context().close();
});
