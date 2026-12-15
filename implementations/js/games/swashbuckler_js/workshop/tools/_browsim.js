// _browsim.js — 浏览器路径集成自检：把 index.html 的内联脚本原样跑在假 DOM 上
// 覆盖两件事：① game.js 能挂到 window.Swash；② index.html 的 keydown/主循环用的 API 名字与语义
// 与新引擎（keyQueue / anyPress / input.key / score()）仍然对得上。
'use strict';
const fs = require('fs');
const path = require('path');
const ROOT = path.join(__dirname, '..', '..') + path.sep;   // workshop/tools -> <repo>/swashbuckler_js/
global.window = global;
delete global.module;
global.localStorage = { getItem: () => null, setItem: () => {} };
global.SWASH_SPRITES = require(ROOT + 'gen/sprites.gen.js');   // browser side this is a <script src>; here we hang it on global
eval(fs.readFileSync(ROOT + 'js/game.js', 'utf8'));
const Swash = global.Swash;
if (!Swash) { console.log('FAIL: window.Swash missing'); process.exit(1); }

// —— 假 DOM ————————————————————————————————————————————————
const winH = {};
global.addEventListener = (t, f) => { (winH[t] = winH[t] || []).push(f); };
function fakeEl(name) {
  return {
    name, handlers: {}, textContent: '',
    addEventListener(t, f) { (this.handlers[t] = this.handlers[t] || []).push(f); },
    focus() {},
    getContext() { return { putImageData() {}, drawImage() {}, clearRect() {}, imageSmoothingEnabled: false }; },
  };
}
const canvas = fakeEl('screen'), statusEl = fakeEl('status');
global.document = { getElementById: id => (id === 'screen' ? canvas : statusEl), createElement: () => fakeEl('off'), hasFocus: () => true };
global.ImageData = class { constructor(w, h) { this.width = w; this.height = h; this.data = new Uint8ClampedArray(w * h * 4); } };
let rafQ = [];
global.requestAnimationFrame = f => rafQ.push(f);
let tNow = 0;
global.performance = { now: () => tNow };

// —— 抽出 index.html 的内联脚本（带 src 的外链 script 不匹配这个正则）——
const html = fs.readFileSync(ROOT + 'index.html', 'utf8');
const inline = [...html.matchAll(/<script>([\s\S]*?)<\/script>/g)].map(m => m[1]);
if (inline.length !== 1) { console.log('FAIL: index.html 内联脚本数量=' + inline.length); process.exit(1); }
eval(inline[0]);

function pump(frames) {                              // 推进 rAF 主循环
  for (let i = 0; i < frames; i++) {
    tNow += 1000 * Swash.CYC_PER_TICK / 1023000;   // 原机帧长 ≈73.3ms（index.html 同源）
    const q = rafQ; rafQ = [];
    for (const f of q) f(tNow);
  }
}
function key(ch, code) {
  for (const f of (winH.keydown || [])) f({ key: ch, code: code || ('Key' + ch), preventDefault() {} });
}
function status() { return statusEl.textContent || ''; }

pump(2);
if (!/state=boot/.test(status())) { console.log('FAIL: 首帧应停在 boot：' + status()); process.exit(1); }
key('N'); pump(2);
if (!/state=title/.test(status())) { console.log('FAIL: N 之后应到 title：' + status()); process.exit(1); }
key('Z'); pump(2);                                  // 标题页任意键开局
if (!/state=playing/.test(status())) { console.log('FAIL: 任意键后应开局：' + status()); process.exit(1); }
if (!/LIVES 3/.test(status())) { console.log('FAIL: HUD 应显示 3 条命：' + status()); process.exit(1); }
let killsSeen = 0;
for (let f = 0; f < 3000; f++) {                    // 乱按一通：不许抛错，且要能得分
  if (f % 7 === 0) key('D'); else if (f % 11 === 0) key('L'); else if (f % 13 === 0) key('S');
  pump(1);
  const m = /SCORE (\d+)/.exec(status());
  if (!m) { console.log('FAIL: HUD 缺 SCORE：' + status()); process.exit(1); }
  killsSeen = Math.max(killsSeen, Number(m[1]));
}
// gesture rings: both rings must bind pointerdown/move/up; firing the full
// pointer sequence without clientX (no layout in fake DOM) must not throw
const H = statusEl.handlers;
if (!H || (H.pointerdown || []).length < 2 || (H.pointermove || []).length < 2 || (H.pointerup || []).length < 2) {
  console.log('FAIL: ring handlers missing: ' + JSON.stringify(Object.keys(H || {}))); process.exit(1);
}
for (const h of H.pointerdown) h({ preventDefault() {}, pointerId: 1 });
for (const h of H.pointermove) h({ pointerId: 1 });
for (const h of H.pointerup) h({ pointerId: 1 });
console.log('OK  index.html 内联脚本跑通 boot→title→playing，HUD=%s 最高分=%d', status(), killsSeen);