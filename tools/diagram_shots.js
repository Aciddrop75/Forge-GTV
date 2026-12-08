// The Forge GTV - Copyright (C) 2026 [TFG]Aciddrop
// SPDX-License-Identifier: GPL-3.0-or-later
// This program comes with ABSOLUTELY NO WARRANTY; see the LICENSE file.
//
// Draws the guide diagrams that mention the version number (so they can be redrawn on every release) as HTML and
// renders them with Chromium: docs/img/dia-release-download.png, dia-github-release.png, dia-github-roadmap.png, dia-github-history.png.
// The version is read from Cargo.toml. Needs the playwright package (PLAYWRIGHT_DIR points at it) and the Inter font.
//
//   node tools/diagram_shots.js

const fs = require('fs');
const path = require('path');
const { chromium } = require(process.env.PLAYWRIGHT_DIR || 'playwright');

const root = path.join(__dirname, '..');
const version = (fs.readFileSync(path.join(root, 'Cargo.toml'), 'utf8').match(/^version\s*=\s*"([^"]+)"/m) || [])[1];
if (!version) throw new Error('no version in Cargo.toml');

const css = `
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body { background: #0f1115; color: #e8eaf0; font-family: 'Inter', sans-serif; padding: 28px 28px 30px; }
  h1 { font-size: 26px; font-weight: 650; letter-spacing: -0.3px; }
  .sub { color: #9aa3b5; font-size: 15px; margin: 8px 0 24px; }
  code, .mono { font-family: 'DejaVu Sans Mono', monospace; }
  .card { background: #1a1d27; border: 1px solid #2a2e3d; border-radius: 16px; padding: 20px 22px; }
  .card h2 { font-size: 20px; font-weight: 650; margin-bottom: 7px; }
  .card p { color: #9aa3b5; font-size: 15px; line-height: 1.4; }
  .pill { display: inline-block; font-size: 14px; font-weight: 600; padding: 5px 14px; border-radius: 99px; border: 1px solid; white-space: nowrap; }
  .blue { background: #1b2350; border-color: #3b4aa8; color: #93a4ff; }
  .green { background: #10301f; border-color: #1f6a3e; color: #4ade80; }
  .yellow { background: #3a2a0a; border-color: #8a6410; color: #fbbf24; }
  .red { background: #3a1316; border-color: #8a2a30; color: #f87171; }
  .grey { background: #22252f; border-color: #363b4b; color: #9aa3b5; }
  .num { width: 30px; height: 30px; border-radius: 50%; background: #5865f2; color: #fff; font-weight: 700; font-size: 15px; display: inline-flex; align-items: center; justify-content: center; }
  .chev { color: #4b5568; font-size: 30px; align-self: center; }
`;

// ---- which file do I download? --------------------------------------------------------------------------------
const assets = [
  { n: 1, name: `forge-gtv-setup-${version}-linux-x86_64`, what: 'The installer for Linux (64-bit)', tag: 'Linux: download', cls: 'green' },
  { n: 2, name: 'SHA256SUMS-linux-x86_64.txt', what: 'Its checksum — lets you prove the download is intact', tag: 'Linux: download too', cls: 'green' },
  { n: 1, name: `forge-gtv-setup-${version}-windows-x86_64.exe`, what: 'The installer for Windows (64-bit) — untested on real Windows', tag: 'Windows: download', cls: 'blue' },
  { n: 2, name: 'SHA256SUMS-windows-x86_64.txt', what: 'Its checksum', tag: 'Windows: download too', cls: 'blue' },
  { n: 0, name: 'LICENSE  ·  THIRD-PARTY-NOTICES.md', what: 'Licence texts — good to read, not needed to install', tag: 'optional', cls: 'grey' },
  { n: 0, name: 'Source code (zip)  ·  Source code (tar.gz)', what: 'Added by GitHub itself — only for building the bot yourself', tag: 'skip', cls: 'grey' },
];
const rows = assets.map(a => `
  <div class="row">
    <div class="badge">${a.n ? `<span class="num">${a.n}</span>` : ''}</div>
    <div class="file"><div class="mono fname">${a.name}</div><div class="what">${a.what}</div></div>
    <span class="pill ${a.cls}">${a.tag}</span>
  </div>`).join('');
const downloadHtml = `<style>${css}
  .panel { background: #1a1d27; border: 1px solid #2a2e3d; border-radius: 16px; overflow: hidden; width: 1090px; }
  .head { padding: 16px 22px; border-bottom: 1px solid #2a2e3d; font-weight: 650; font-size: 17px; display: flex; justify-content: space-between; align-items: center; }
  .head span.mono { color: #9aa3b5; font-weight: 400; font-size: 14px; }
  .row { display: flex; align-items: center; gap: 16px; padding: 14px 22px; border-bottom: 1px solid #242837; }
  .row:last-child { border-bottom: 0; }
  .badge { width: 30px; flex: none; }
  .file { flex: 1; min-width: 0; }
  .fname { font-size: 15.5px; color: #e8eaf0; }
  .what { color: #9aa3b5; font-size: 14px; margin-top: 3px; }
  .note { color: #7d8699; font-size: 13.5px; margin-top: 14px; width: 1090px; line-height: 1.45; }
</style>
<h1>Which files to download from the Releases page</h1>
<div class="sub">Open the newest release (top of the list), scroll to <b>Assets</b>, and take the two files for your system.</div>
<div class="panel">
  <div class="head">Assets <span class="mono">Releases &rarr; v${version}</span></div>
  ${rows}
</div>
<div class="note">Schematic, not a screenshot: GitHub's page looks different, but these are the real file names. 1 = the installer you run, 2 = the checksum you check it against.
Put both files in the same folder (for example <span class="mono">Downloads</span>).</div>`;

// ---- what pushing a tag does ----------------------------------------------------------------------------------
const releaseHtml = `<style>${css}
  .flow { display: flex; gap: 16px; align-items: stretch; }
  .col { display: flex; flex-direction: column; gap: 14px; justify-content: center; }
  .card { width: 372px; } .card.wide { width: 300px; }
  .card p.mono { font-size: 13.5px; color: #c9ced9; margin: 6px 0 12px; line-height: 1.45; }
</style>
<h1>What pushing a tag does</h1>
<div class="sub">The “release” workflow (<span class="mono">.github/workflows/release.yml</span>) does everything after your push. About 10–20 minutes.</div>
<div class="flow">
  <div class="col"><div class="card wide"><h2>Your computer</h2><p class="mono">git tag v${version}<br>git push origin v${version}</p><span class="pill blue">tag must start with v</span></div></div>
  <div class="chev">›</div>
  <div class="col">
    <div class="card"><h2>GitHub machine · Ubuntu 22.04</h2><p>runs all tests, then builds</p><p class="mono">forge-gtv-setup-${version}-linux-x86_64</p><span class="pill yellow">needs glibc 2.35 or newer</span></div>
    <div class="card"><h2>GitHub machine · Windows</h2><p>runs all tests, then builds</p><p class="mono">forge-gtv-setup-${version}-windows-x86_64.exe</p><span class="pill red">never run on real Windows</span></div>
  </div>
  <div class="chev">›</div>
  <div class="col"><div class="card wide"><h2>Releases → v${version}</h2><p>both installers · two SHA256SUMS files · LICENSE · THIRD-PARTY-NOTICES.md</p><p style="margin:10px 0 14px">Edit the release: paste the CHANGELOG section, say “Windows untested”.</p><span class="pill green">anyone can download</span></div></div>
</div>`;

// ---- publishing in 8 steps -------------------------------------------------------------------------------------
const steps = [
  ['Account', 'sign in, switch on two-factor, hide your e-mail', 'browser', 'blue'],
  ['Install git', 'and tell it your name + the noreply address', 'terminal', 'green'],
  ['Choose history', 'fresh start (recommended) or keep the old one', 'decide', 'yellow'],
  ['Clean copy + checks', 'unzip, git init, look for secrets', 'terminal', 'green'],
  ['Empty repository', 'New repository — leave README, licence, .gitignore OFF', 'browser', 'blue'],
  ['Commit + push', 'add the address, then git push', 'terminal', 'green'],
  ['Settings', 'description, topics, private security reports', 'browser', 'blue'],
  ['First release', `git tag v${version}, push it, installers appear`, 'terminal + browser', 'blue'],
];
const cells = steps.map((s, i) => `
  <div class="step card"><span class="num">${i + 1}</span><h2>${s[0]}</h2><p>${s[1]}</p><div class="tagrow"><span class="pill ${s[3]}">${s[2]}</span></div></div>`).join('');
const roadmapHtml = `<style>${css}
  .grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 22px; width: 1000px; }
  .step { min-height: 190px; position: relative; display: flex; flex-direction: column; gap: 8px; }
  .step h2 { margin: 6px 0 0; } .step p { flex: 1; }
</style>
<h1>Publishing on GitHub in 8 steps</h1>
<div class="sub">About 30 minutes, most of it waiting for the first build. Nothing here touches your Discord token.</div>
<div class="grid">${cells}</div>`;


// ---- which history on GitHub -----------------------------------------------------------------------------------
const row = (k, v) => `<div class="r"><div class="k">${k}</div><div class="v">${v}</div></div>`;
const historyHtml = `<style>${css}
  .two { display: grid; grid-template-columns: 1fr 1fr; gap: 28px; width: 1030px; }
  .opt { padding: 24px 26px; } .opt.rec { border-color: #1f6a3e; }
  .opt .top { display: flex; justify-content: space-between; align-items: center; margin-bottom: 14px; }
  .opt h2 { font-size: 24px; margin: 0; }
  .r { display: grid; grid-template-columns: 110px 1fr; gap: 14px; padding: 7px 0; font-size: 17px; line-height: 1.35; }
  .k { color: #9aa3b5; } .v b { color: #fff; }
</style>
<h1>Which history do you want on GitHub?</h1>
<div class="sub">One question, and it is easiest to answer before the first push.</div>
<div class="two">
  <div class="card opt rec"><div class="top"><h2>A · Fresh start</h2><span class="pill green">RECOMMENDED</span></div>
    ${row('What goes in', 'only the source files (no program files, no old history)')}
    ${row('Size', 'a few MB')}
    ${row('Commits', 'one, written by <b>you</b>')}
    ${row('How', 'unzip the <span class="mono">github-ready</span> zip, <span class="mono">git init</span>')}
    ${row('Risk', 'none — the old history simply stays on your computer')}</div>
  <div class="card opt"><div class="top"><h2>B · Keep the old history</h2><span class="pill yellow">OPTIONAL</span></div>
    ${row('What goes in', 'the whole working history, including old installers')}
    ${row('Size', 'much larger until cleaned')}
    ${row('Commits', 'many, all authored “Claude” (can be rewritten)')}
    ${row('How', '<span class="mono">git clone --no-local</span>, then <span class="mono">git filter-repo</span>')}
    ${row('Risk', 'rewriting history; not tried for this guide')}</div>
</div>`;

(async () => {
  const browser = await chromium.launch({ channel: 'chrome', args: ['--no-sandbox'] }).catch(() => chromium.launch({ args: ['--no-sandbox'] }));
  const outDir = path.join(root, 'docs', 'img');
  for (const [file, html, width] of [
    ['dia-release-download.png', downloadHtml, 1150],
    ['dia-github-release.png', releaseHtml, 1180],
    ['dia-github-roadmap.png', roadmapHtml, 1060],
    ['dia-github-history.png', historyHtml, 1090],
  ]) {
    const page = await browser.newPage({ viewport: { width, height: 400 }, deviceScaleFactor: 2 });
    await page.setContent(`<!doctype html><meta charset="utf-8">${html}`);
    await page.evaluate(() => document.fonts.ready);
    const h = await page.evaluate(() => document.body.scrollHeight);
    await page.setViewportSize({ width, height: h });
    await page.screenshot({ path: path.join(outDir, file), fullPage: true });
    console.log('wrote', file, `(v${version})`);
    await page.close();
  }
  await browser.close();
})();
