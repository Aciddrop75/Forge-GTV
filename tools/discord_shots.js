// The Forge GTV - Copyright (C) 2026 [TFG]Aciddrop
// SPDX-License-Identifier: GPL-3.0-or-later
// This program comes with ABSOLUTELY NO WARRANTY; see the LICENSE file.
//
// Draws the README pictures of what the bot posts in a Discord channel. The text of every post comes from the bot's own
// code: the ignored test `dump_readme_shots` plays a made-up match through the real log parser and writes the posts as
// JSON. This script only lays them out the way a dark-theme chat app shows embeds, so the pictures are PREVIEWS, not
// screenshots of a live server. The clan logo and bot picture are plain placeholders.
//
//   GTV_SHOTS_OUT=/tmp/shots.json cargo test dump_readme_shots -- --ignored
//   SHOTS=/tmp/shots.json PLAYWRIGHT_DIR=/path/to/node_modules/playwright node tools/discord_shots.js
//
// Writes docs/img/discord-live.png, discord-player-card.png and discord-summary.png. Needs the Inter, DejaVu Sans Mono
// and Noto Color Emoji fonts.

const fs = require('fs');
const path = require('path');
const { chromium } = require(process.env.PLAYWRIGHT_DIR || 'playwright');

const root = path.join(__dirname, '..');
const OUT = process.env.OUT || path.join(root, 'docs/img');
const shots = JSON.parse(fs.readFileSync(process.env.SHOTS || '/tmp/shots.json', 'utf8'));

const esc = s => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

// The bits of Discord markdown the bot uses: ```blocks```, `code`, **bold**, *italic* and backslash escapes.
function md(text) {
  return text.split(/(```[\s\S]*?```)/).map(part => {
    if (part.startsWith('```')) return `<pre>${esc(part.slice(3, -3).replace(/^\n/, ''))}</pre>`;
    const held = [];
    let s = part.replace(/\\([\\*_~`|>\[\]()<])/g, (_, c) => { held.push(esc(c)); return `\u0000${held.length - 1}\u0000`; });
    s = esc(s)
      .replace(/`([^`]+)`/g, '<code>$1</code>')
      .replace(/\*\*(.+?)\*\*/g, '<b>$1</b>')
      .replace(/\*(.+?)\*/g, '<i>$1</i>')
      .replace(/\n/g, '<br>');
    return s.replace(/\u0000(\d+)\u0000/g, (_, i) => held[+i]);
  }).join('');
}

const hex = n => '#' + n.toString(16).padStart(6, '0');

// placeholders for the pictures a real install takes from the Branding tab
const logo = `<div class="ph logo">TFG</div>`;
const icon = `<div class="ph icon">T</div>`;

function embed(e) {
  const fields = [];
  let row = [];
  for (const f of e.fields) {
    if (f.inline) { row.push(f); if (row.length === 3) { fields.push(row); row = []; } continue; }
    if (row.length) { fields.push(row); row = []; }
    fields.push([f]);
  }
  if (row.length) fields.push(row);
  const fieldHtml = fields.map(r => `<div class="frow" style="grid-template-columns: repeat(${r.length}, 1fr)">${r.map(f =>
    `<div class="field"><div class="fname">${md(f.name)}</div><div class="fval">${md(f.value)}</div></div>`).join('')}</div>`).join('');
  return `<div class="embed" style="border-left-color:${hex(e.color)}">
    <div class="ebody">
      ${e.author ? `<div class="author">${e.author_icon ? icon : ''}<span>${esc(e.author)}</span></div>` : ''}
      ${e.title ? `<div class="title">${md(e.title)}</div>` : ''}
      ${e.description ? `<div class="desc">${md(e.description)}</div>` : ''}
      ${fieldHtml}
      ${e.footer ? `<div class="footer">${esc(e.footer)}${e.timestamp ? ' • Today at 21:14' : ''}</div>` : ''}
    </div>
    ${e.thumbnail ? `<div class="thumb">${logo}</div>` : ''}
  </div>`;
}

const header = (time) => `<div class="head"><div class="avatar">GTV</div><div><span class="name">The Forge GTV</span><span class="app">APP</span><span class="time">Today at ${time}</span></div></div>`;

const css = `
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body { background: #313338; color: #dbdee1; font-family: 'Inter', 'Noto Color Emoji', sans-serif; font-size: 15px; line-height: 1.375; width: 820px; }
  .chan { height: 48px; border-bottom: 1px solid #1f2023; display: flex; align-items: center; padding: 0 16px; font-weight: 600; color: #f2f3f5; gap: 8px; }
  .chan .hash { color: #80848e; font-size: 22px; font-weight: 400; }
  .chan .topic { color: #949ba4; font-weight: 400; font-size: 14px; border-left: 1px solid #3f4147; padding-left: 12px; margin-left: 4px; }
  .msgs { padding: 16px 16px 20px 0; }
  .msg { padding: 2px 0 2px 72px; position: relative; }
  .msg + .msg { margin-top: 8px; }
  .head { display: flex; align-items: baseline; margin-left: -56px; gap: 16px; }
  .avatar { width: 40px; height: 40px; border-radius: 50%; background: #e67e22; color: #fff; font-weight: 800; font-size: 12px; display: flex; align-items: center; justify-content: center; align-self: flex-start; flex: none; }
  .name { color: #f2f3f5; font-weight: 600; }
  .app { background: #5865f2; color: #fff; font-size: 10px; font-weight: 600; border-radius: 3px; padding: 1px 4px; margin: 0 6px; vertical-align: 2px; }
  .time { color: #949ba4; font-size: 12px; }
  .head + * { margin-top: -18px; }
  .embed { display: flex; max-width: 520px; background: #2b2d31; border-left: 4px solid; border-radius: 4px; padding: 8px 16px 16px 12px; margin-top: 6px; gap: 16px; }
  .ebody { flex: 1; min-width: 0; }
  .author { display: flex; align-items: center; gap: 8px; font-size: 14px; font-weight: 600; color: #f2f3f5; margin-top: 8px; }
  .title { font-weight: 600; color: #f2f3f5; margin-top: 8px; }
  .desc { font-size: 14px; margin-top: 8px; }
  .frow { display: grid; gap: 8px; margin-top: 8px; }
  .fname { font-size: 14px; font-weight: 600; color: #f2f3f5; margin-bottom: 2px; }
  .fval { font-size: 14px; }
  pre { font-family: 'DejaVu Sans Mono', 'Noto Color Emoji', monospace; font-size: 12.5px; line-height: 1.35; background: #1e1f22; border: 1px solid #1a1b1e; border-radius: 4px; padding: 7px 8px; margin-top: 4px; white-space: pre; color: #dbdee1; }
  code { font-family: 'DejaVu Sans Mono', monospace; font-size: 85%; background: #1e1f22; border-radius: 3px; padding: 0 3px; }
  .footer { font-size: 12px; color: #b5bac1; margin-top: 8px; }
  .thumb { margin-top: 8px; flex: none; }
  .ph { display: flex; align-items: center; justify-content: center; color: #fff; font-weight: 800; background: linear-gradient(135deg, #f39c4a, #c0561a); }
  .logo { width: 80px; height: 80px; border-radius: 8px; font-size: 22px; letter-spacing: 1px; }
  .icon { width: 24px; height: 24px; border-radius: 50%; font-size: 11px; }
  .select { width: 400px; height: 40px; background: #1e1f22; border: 1px solid #1a1b1e; border-radius: 4px; margin-top: 8px; display: flex; align-items: center; justify-content: space-between; padding: 0 12px; color: #949ba4; font-size: 14px; }
  .select .chev { font-size: 11px; color: #dbdee1; }
  .btn { display: inline-flex; align-items: center; gap: 6px; height: 32px; padding: 0 16px; border-radius: 3px; background: #4e5058; color: #fff; font-size: 14px; font-weight: 500; margin-top: 8px; }
  .btn .ext { font-size: 12px; opacity: .8; }
  .note { color: #949ba4; font-size: 12px; margin-top: 4px; }
  .note a { color: #00a8fc; }
  .menu { width: 400px; background: #2b2d31; border: 1px solid #1e1f22; border-radius: 4px; margin-top: 2px; font-size: 14px; box-shadow: 0 8px 16px rgba(0,0,0,.24); }
  .menu div { padding: 8px 12px; }
  .menu .on { background: #404249; color: #f2f3f5; }
  .reply { color: #949ba4; font-size: 13px; margin-left: -56px; margin-bottom: 4px; padding-left: 56px; position: relative; }
  .reply::before { content: ''; position: absolute; left: 20px; top: 9px; width: 30px; height: 10px; border-left: 2px solid #4e5058; border-top: 2px solid #4e5058; border-top-left-radius: 6px; }
  .reply b { color: #dbdee1; font-weight: 500; }
`;

const page = body => `<!DOCTYPE html><html><head><meta charset="utf-8"><style>${css}</style></head><body>${body}</body></html>`;
const chan = `<div class="chan"><span class="hash">#</span>gtv-live<span class="topic">Live from the TFG servers</span></div>`;

const c = shots.components;
const live = page(`${chan}<div class="msgs">
  <div class="msg">${header('21:02')}${embed(shots.board)}
    <div class="select"><span>🎯 Player card…</span><span class="chev">▼</span></div>
    ${c.watch_url ? `<div class="btn">📺 Watch live video <span class="ext">↗</span></div>` : ''}
  </div>
  <div class="msg">${embed(shots.feed)}</div>
</div>`);

const card = page(`<div class="msgs">
  <div class="msg">${header('21:13')}
    <div class="select" style="color:#dbdee1"><span>🎯 Player card…</span><span class="chev">▲</span></div>
    <div class="menu">${c.players.slice(0, 5).map((p, i) => `<div class="${i === 0 ? 'on' : ''}">${esc(p)}</div>`).join('')}</div>
  </div>
  <div class="msg"><div class="reply"><b>@you</b> picked a player from the scoreboard</div>${header('21:14')}${embed(shots.card)}
    <div class="note">👁 Only you can see this • <a>Dismiss message</a></div>
  </div>
</div>`);

const summary = page(`${chan}<div class="msgs">
  <div class="msg">${header('21:31')}${embed(shots.summary)}</div>
</div>`);

(async () => {
  const browser = await chromium.launch(process.env.CHROME ? { executablePath: process.env.CHROME } : {});
  const ctx = await browser.newContext({ viewport: { width: 820, height: 400 }, deviceScaleFactor: 2 });
  const p = await ctx.newPage();
  for (const [name, html] of [['discord-live', live], ['discord-player-card', card], ['discord-summary', summary]]) {
    await p.setContent(html);
    await p.evaluate(() => document.fonts.ready);
    const h = await p.evaluate(() => document.body.scrollHeight);
    await p.setViewportSize({ width: 820, height: h });
    await p.screenshot({ path: path.join(OUT, name + '.png'), fullPage: true });
    console.log('wrote', name + '.png');
  }
  await browser.close();
})();
