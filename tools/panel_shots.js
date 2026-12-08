// The Forge GTV - Copyright (C) 2026 [TFG]Aciddrop
// SPDX-License-Identifier: GPL-3.0-or-later
// This program comes with ABSOLUTELY NO WARRANTY; see the LICENSE file.
//
// Takes the admin-panel pictures used by the install guides from a REAL running bot, so they always show the current
// version. Nothing here is drawn by hand except the red numbered circles, which point at things the guide mentions.
//
//   1. Install a throw-away copy:   forge-gtv install --yes --service none --dir /tmp/gtv-shots/inst --admin-port 18787 --no-open --no-video-deps
//      (set FORGE_GTV_PASSWORD first), then start it:  /tmp/gtv-shots/inst/forge-gtv run &
//   2. Make the example game folders (see EXAMPLE_* below), then run:
//        PANEL_PASSWORD=... PLAYWRIGHT_DIR=/path/to/node_modules/playwright CHROME=/usr/bin/google-chrome node tools/panel_shots.js
//
// The example address 203.0.113.10 is reserved for documentation: it never reaches a real computer.

const { chromium } = require(process.env.PLAYWRIGHT_DIR || 'playwright');

const BASE = process.env.PANEL || 'http://127.0.0.1:18787';
const PW = process.env.PANEL_PASSWORD || '';
const OUT = process.env.OUT || 'docs/img';
const EXAMPLE_LOG_DIR = '/home/tester/gameserver/q3ut4'; // holds games.log
const EXAMPLE_CLIENT = '/home/tester/UrbanTerror43/Quake3-UrT.x86_64';
const EXAMPLE_BASE = '/home/tester/UrbanTerror43';

// ---- the red numbered circles ----------------------------------------------------------------------------------------
async function mark(page, items) {
  const pts = [];
  for (const it of items) {
    const b = await it.loc.first().boundingBox();
    if (!b) throw new Error('cannot find the element for marker ' + it.n);
    const sy = await page.evaluate(() => window.scrollY), sx = await page.evaluate(() => window.scrollX);
    const side = it.side || 'right';
    const x = side === 'left' ? b.x + sx - 34 : side === 'in' ? b.x + sx + b.width - 36 : side === 'corner' ? b.x + sx + b.width - 16 : b.x + sx + b.width + 8;
    const y = side === 'corner' ? b.y + sy - 18 : b.y + sy + b.height / 2 - 14;
    pts.push({ n: it.n, x, y });
  }
  await page.evaluate(ps => {
    for (const p of ps) {
      const d = document.createElement('div');
      d.className = 'gtv-mark';
      d.textContent = p.n;
      d.style.cssText = `position:absolute;left:${p.x}px;top:${p.y}px;width:26px;height:26px;border-radius:50%;background:#ef4444;color:#fff;` +
        'font:700 14px/22px Inter,system-ui,sans-serif;text-align:center;border:2px solid #fff;box-shadow:0 2px 6px rgba(0,0,0,.5);z-index:99999;pointer-events:none';
      document.body.appendChild(d);
    }
  }, pts);
}
const unmark = page => page.evaluate(() => document.querySelectorAll('.gtv-mark').forEach(e => e.remove()));

// a picture of the area from the top of `from` to the bottom of `to`
async function shotRange(page, name, from, to) {
  await page.evaluate(() => document.querySelector('#toast') && document.querySelector('#toast').replaceChildren());
  await page.waitForTimeout(300);
  const a = await from.first().boundingBox(), z = await to.first().boundingBox();
  const sy = await page.evaluate(() => window.scrollY);
  const x = 0, y = a.y + sy - 12;
  await page.screenshot({ path: `${OUT}/${name}.png`, fullPage: true, clip: { x, y, width: 1100, height: z.y + sy + z.height + 14 - y } });
  console.log('wrote', `${OUT}/${name}.png`);
}

async function shot(page, name, opts = {}) {
  await page.evaluate(() => document.querySelector('#toast') && document.querySelector('#toast').replaceChildren());
  await page.waitForTimeout(opts.wait || 400);
  const file = `${OUT}/${name}.png`;
  if (opts.card) {
    const b = await opts.card.first().boundingBox();
    const sy = await page.evaluate(() => window.scrollY);
    await page.screenshot({ path: file, fullPage: true, clip: { x: Math.max(0, b.x - 10), y: b.y + sy - 10, width: Math.min(1100, b.width + 20), height: b.height + 20 } });
  } else {
    await page.screenshot({ path: file });
  }
  console.log('wrote', file);
}

const tab = (page, name) => page.locator('nav button', { hasText: new RegExp('^' + name + '$') }).click();
const cardOf = (page, heading) => page.locator('.card', { has: page.locator('h2', { hasText: heading }) });

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROME || undefined, args: ['--no-sandbox'] });
  const ctx = await browser.newContext({ viewport: { width: 1100, height: 700 }, deviceScaleFactor: 1 });
  const page = await ctx.newPage();
  await page.goto(BASE + '/');

  // ---- sign in
  await page.waitForSelector('input[type=password]');
  await mark(page, [{ loc: page.locator('input[type=password]'), n: 1, side: 'in' }, { loc: page.getByRole('button', { name: 'Sign in' }), n: 2 }]);
  await shot(page, 'panel-login');
  await unmark(page);
  await page.fill('input[type=password]', PW);
  await page.getByRole('button', { name: 'Sign in' }).click();
  await page.waitForSelector('nav');
  await shot(page, 'panel-dashboard');

  // ---- Setup tab
  await page.setViewportSize({ width: 1100, height: 820 });
  await tab(page, 'Setup');
  await page.waitForTimeout(300);
  const setup = cardOf(page, '1 · Discord bot');
  await mark(page, [
    { loc: setup.locator('input').first(), n: 1, side: 'in' },
    { loc: setup.getByRole('button', { name: 'Check token' }), n: 2, side: 'corner' },
    { loc: setup.getByRole('button', { name: 'Save & connect' }), n: 3, side: 'corner' },
    { loc: page.getByRole('button', { name: 'Add a server' }), n: 4 },
  ]);
  await shot(page, 'panel-setup');
  await unmark(page);

  // ---- add a server
  await page.setViewportSize({ width: 1100, height: 700 });
  await page.getByRole('button', { name: 'Add a server' }).click();
  await page.waitForSelector('text=Add a game server');
  const form = cardOf(page, 'Add a game server');
  await form.locator('input').nth(0).fill('main');
  await form.locator('input[placeholder^="IP or hostname"]').fill('203.0.113.10');
  await form.locator('select').first().selectOption({ index: 1 });
  await page.waitForTimeout(300);
  await mark(page, [
    { loc: form.locator('input').nth(0), n: 1, side: 'in' },
    { loc: form.locator('input[placeholder^="IP or hostname"]'), n: 2, side: 'in' },
    { loc: form.locator('select').first(), n: 3 },
    { loc: form.getByRole('button', { name: 'Browse…' }).first(), n: 4 },
  ]);
  await shot(page, 'panel-add-server');
  await unmark(page);

  // ---- the file picker
  await form.getByRole('button', { name: 'Browse…' }).first().click();
  await page.waitForSelector('text=Choose this file');
  const pathIn = page.locator('.pick input').last();
  await pathIn.fill(EXAMPLE_LOG_DIR);
  await page.getByRole('button', { name: 'Go', exact: true }).last().click();
  await page.waitForTimeout(500);
  await page.getByText('games.log', { exact: true }).first().click();
  await page.waitForTimeout(300);
  await mark(page, [
    { loc: pathIn, n: 1, side: 'in' },
    { loc: page.getByText('games.log', { exact: true }).first(), n: 2 },
    { loc: page.getByRole('button', { name: 'Choose this file' }), n: 3, side: 'corner' },
  ]);
  await shot(page, 'panel-browse');
  await unmark(page);
  await page.getByRole('button', { name: 'Choose this file' }).click();
  await page.waitForTimeout(300);
  await form.getByRole('button', { name: 'Save', exact: true }).click();
  await page.waitForTimeout(1000);

  // ---- turn on the spectator video for that server
  await page.setViewportSize({ width: 1100, height: 700 });
  await page.getByRole('button', { name: 'Edit' }).first().click();
  await page.getByText('Enable spectator video for this server').click();
  const lab = t => page.locator('.f', { has: page.locator('label', { hasText: t }) });
  await lab('UrT client program').locator('input').first().fill(EXAMPLE_CLIENT);
  await lab('UrT folder').locator('input').first().fill(EXAMPLE_BASE);
  await page.setViewportSize({ width: 1100, height: 1500 });
  await page.waitForTimeout(300);
  await mark(page, [
    { loc: lab('UrT client program').locator('input').first(), n: 1, side: 'in' },
    { loc: lab('UrT folder').locator('input').first(), n: 2, side: 'in' },
    { loc: lab('Video processing').locator('select').first(), n: 3, side: 'in' },
    { loc: lab('Spectate keys').locator('input').first(), n: 4, side: 'in' },
  ]).catch(e => console.log('video-form marks skipped:', e.message));
  await shotRange(page, 'panel-video-form', page.locator('h3', { hasText: /Spectator video/i }), lab('Spectate keys'));
  await unmark(page);
  await page.getByRole('button', { name: 'Save', exact: true }).click();
  await page.waitForTimeout(1000);

  // ---- Settings: the web player and the other cards
  await page.setViewportSize({ width: 1100, height: 900 });
  await tab(page, 'Settings');
  await page.waitForTimeout(300);
  const player = cardOf(page, 'Video web player');
  const runBox = player.locator('label', { hasText: /Run the video web player/ }).locator('input[type=checkbox]');
  if (!(await runBox.isChecked())) await runBox.check();
  await player.locator('input[placeholder^="http"]').first().fill('http://203.0.113.10:8080');
  await mark(page, [
    { loc: runBox, n: 1, side: 'left' },
    { loc: player.locator('input[placeholder^="http"]').first(), n: 2, side: 'in' },
    { loc: player.getByRole('button', { name: 'Save', exact: true }).first(), n: 3, side: 'corner' },
  ]).catch(e => console.log('player marks skipped:', e.message));
  await shotRange(page, 'panel-settings-player', player.locator('h2', { hasText: 'Video web player' }), player.getByRole('button', { name: 'Save', exact: true }).first());
  await unmark(page);
  await player.getByRole('button', { name: 'Save', exact: true }).first().click();
  await page.waitForTimeout(800);
  await shot(page, 'panel-about', { card: cardOf(page, 'About The Forge GTV') });
  await shot(page, 'panel-access', { card: cardOf(page, 'Who can open this panel') });

  // ---- the video check (a real result from this machine)
  await page.setViewportSize({ width: 1100, height: 980 });
  await tab(page, 'Video');
  await page.getByRole('button', { name: 'Run video check' }).first().click();
  await page.waitForSelector('.check', { timeout: 60000 });
  await page.waitForTimeout(1500);
  await shot(page, 'panel-video-check');

  // ---- branding / posts
  await tab(page, 'Branding');
  await page.waitForTimeout(400);
  await shot(page, 'panel-branding', { card: cardOf(page, 'Clan branding') });
  await shot(page, 'panel-posts', { card: cardOf(page, 'Posts in the channel') });

  await browser.close();
})().catch(e => { console.error(e); process.exit(1); });
