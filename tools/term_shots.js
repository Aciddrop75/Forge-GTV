// The Forge GTV - Copyright (C) 2026 [TFG]Aciddrop
// SPDX-License-Identifier: GPL-3.0-or-later
// This program comes with ABSOLUTELY NO WARRANTY; see the LICENSE file.
//
// Draws a terminal picture from text that was REALLY printed (capture it with tools/capture_cli.py), adding only the
// window frame, the yellow "what to type" badges and the red numbered circles the guide refers to.
//
//   node tools/term_shots.js spec.json
//
// spec.json: { "out": "docs/img/term-installer.png", "title": "tester@server: ~/Downloads", "width": 936,
//              "prompt": "tester@server:~/Downloads$ ", "command": "./forge-gtv-setup-3.9.5-linux-x86_64",
//              "text": "<the captured output>", "enter_after": ["Install directory", ...],   // prompts answered with Enter
//              "marks": [ { "find": "Choose [2]: 3", "hl": "3", "n": 2 }, ... ] }
//   "find" is a text on one line; "hl" (optional) is the part of it to highlight; "n" is the circle number placed after it.
//   "dim": ["text of a line to grey out"]

const fs = require('fs');
const { chromium } = require(process.env.PLAYWRIGHT_DIR || 'playwright');

const esc = s => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const circle = n => `<span class="mk">${n}</span>`;

function render(spec) {
  const lines = spec.text.replace(/^\n+/, '').replace(/\s+$/, '').split('\n').map(l => l.replace(/\s+$/, m => (m.length ? ' ' : '')));
  const out = [];
  if (spec.command) out.push(`<span class="pr">${esc(spec.prompt || '$ ')}</span><b>${esc(spec.command)}</b>${spec.command_mark ? ' ' + circle(spec.command_mark) : ''}`);
  for (let raw of lines) {
    let html = esc(raw);
    for (const m of spec.marks || []) {
      if (!raw.includes(m.find)) continue;
      const hl = esc(m.hl || m.find);
      html = html.replace(hl, `<span class="hl">${hl}</span>`) + ' ' + circle(m.n);
    }
    for (const p of spec.enter_after || []) {
      if (raw.startsWith(p) && /:\s*$/.test(raw)) {
        const mk = (spec.marks || []).find(m => raw.includes(m.find));
        html = esc(raw.replace(/\s+$/, '')) + ' <span class="hl">Enter</span>' + (mk ? ' ' + circle(mk.n) : '');
      }
    }
    if ((spec.dim || []).some(d => raw.includes(d))) html = `<span class="dim">${html}</span>`;
    if (/^(\S+@\S+:\S*\$)/.test(raw)) html = html.replace(/^(\S+@\S+:\S*\$)/, '<span class="pr">$1</span>');
    html = html.replace(/(: )(OK)$/, '$1<span class="ok">$2</span>');
    out.push(html);
  }
  const w = spec.width || 936;
  return `<!doctype html><meta charset="utf-8"><style>
  html,body{margin:0;background:#0e0f13}
  .wrap{padding:28px;width:${w}px}
  .win{background:#14161c;border:1px solid #2a2f3a;border-radius:12px;overflow:hidden}
  .bar{background:#252b39;color:#aab2c5;font:14px Inter,system-ui,sans-serif;padding:10px 14px;display:flex;align-items:center;gap:8px}
  .bar i{width:12px;height:12px;border-radius:50%;display:inline-block}
  pre{margin:0;padding:16px 16px 18px;color:#d7dae0;font:14px/1.45 "DejaVu Sans Mono",monospace;white-space:pre-wrap;word-break:break-word}
  .pr{color:#3ddc84;font-weight:700} b{color:#fff} .ok{color:#3ddc84} .dim{color:#6b7385}
  .hl{background:#5a4a12;color:#ffe08a;border-radius:3px;padding:0 4px;font-weight:700}
  .mk{display:inline-block;width:22px;height:22px;border-radius:50%;background:#ef4444;color:#fff;font:700 13px/18px Inter,system-ui,sans-serif;text-align:center;border:2px solid #fff;box-shadow:0 1px 4px rgba(0,0,0,.5);vertical-align:middle}
  </style><div class="wrap"><div class="win"><div class="bar"><i style="background:#ef4444"></i><i style="background:#f59e0b"></i><i style="background:#22c55e"></i><span style="margin-left:8px">${esc(spec.title || '')}</span></div>
  <pre>${out.join('\n')}</pre></div></div>`;
}

(async () => {
  const spec = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
  const browser = await chromium.launch({ executablePath: process.env.CHROME || undefined, args: ['--no-sandbox'] });
  const page = await browser.newPage({ viewport: { width: (spec.width || 936) + 56, height: 400 }, deviceScaleFactor: 2 });
  await page.setContent(render(spec));
  await page.waitForTimeout(300);
  const box = await page.locator('.wrap').boundingBox();
  await page.screenshot({ path: spec.out, fullPage: true, clip: { x: 0, y: 0, width: box.width, height: box.height } });
  console.log('wrote', spec.out);
  await browser.close();
})().catch(e => { console.error(e); process.exit(1); });
