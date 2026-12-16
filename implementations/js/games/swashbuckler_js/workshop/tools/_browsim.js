// _browsim.js — 浏览器路径集成自检：把 index.html 的内联脚本原样跑在假 DOM 上
// 覆盖三件事：① game.js 能挂到 window.Swash；② index.html 的 keydown/主循环用的 API 名字与语义
// 与新引擎（keyQueue / anyPress / input.key / score()）仍然对得上；③ P37 自动游戏功能——
// 菜单态（boot/instr/title/over）空闲满 AUTO_MENU_IDLE_MS 后自动启动 bot，并能真得分、按键可夺回。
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

// —— 假 DOM ——
function fakeEl(name) {
  return {
    name, handlers: {}, textContent: '',
    addEventListener(t, f) { (this.handlers[t] = this.handlers[t] || []).push(f); },
    focus() {},
    getContext() { return { putImageData() {}, drawImage() {}, clearRect() {}, imageSmoothingEnabled: false }; },
  };
}
global.ImageData = class { constructor(w, h) { this.width = w; this.height = h; this.data = new Uint8ClampedArray(w * h * 4); } };
const html = fs.readFileSync(ROOT + 'index.html', 'utf8');
const inline = [...html.matchAll(/<script>([\s\S]*?)<\/script>/g)].map(m => m[1]);
if (inline.length !== 1) { console.log('FAIL: index.html 内联脚本数量=' + inline.length); process.exit(1); }

// 每场景重建一套假 DOM 并重跑内联脚本（内联是单例 IIFE，含 world/lastInputAt 等闭包状态 ⇒ 需复位再 eval）
function bootScenario() {
  const winH = {};
  let rafQ = [];
  let tNow = 0;
  global.addEventListener = (t, f) => { (winH[t] = winH[t] || []).push(f); };
  const canvas = fakeEl('screen'), statusEl = fakeEl('status');
  global.document = {
    getElementById: id => (id === 'screen' ? canvas : statusEl),
    createElement: () => fakeEl('off'),
    hasFocus: () => true,
  };
  global.requestAnimationFrame = f => rafQ.push(f);
  global.performance = { now: () => tNow };
  eval(inline[0]);
  return {
    winH, canvas, statusEl,
    pump(frames) {                              // 推进 rAF 主循环
      for (let i = 0; i < frames; i++) {
        tNow += 1000 * Swash.CYC_PER_TICK / 1023000;   // 原机帧长 ≈73.3ms（index.html 同源）
        const q = rafQ; rafQ = [];
        for (const f of q) f(tNow);
      }
    },
    key(ch, code) {
      for (const f of (winH.keydown || [])) f({ key: ch, code: code || ('Key' + ch), preventDefault() {} });
    },
    status() { return statusEl.textContent || ''; },
  };
}

// —— 场景 A：手工流（原有覆盖，不应因 P37 回退）——
{
  const e = bootScenario();
  e.pump(2);
  if (!/state=boot/.test(e.status())) { console.log('FAIL: 首帧应停在 boot：' + e.status()); process.exit(1); }
  e.key('N'); e.pump(2);
  if (!/state=title/.test(e.status())) { console.log('FAIL: N 之后应到 title：' + e.status()); process.exit(1); }
  e.key('Z'); e.pump(2);                                  // 标题页任意键开局
  if (!/state=playing/.test(e.status())) { console.log('FAIL: 任意键后应开局：' + e.status()); process.exit(1); }
  if (!/LIVES 3/.test(e.status())) { console.log('FAIL: HUD 应显示 3 条命：' + e.status()); process.exit(1); }
  let killsSeen = 0;
  for (let f = 0; f < 3000; f++) {                    // 乱按一通：不许抛错，且要能得分
    if (f % 7 === 0) e.key('D'); else if (f % 11 === 0) e.key('L'); else if (f % 13 === 0) e.key('S');
    e.pump(1);
    const m = /SCORE (\d+)/.exec(e.status());
    if (!m) { console.log('FAIL: HUD 缺 SCORE：' + e.status()); process.exit(1); }
    killsSeen = Math.max(killsSeen, Number(m[1]));
  }
  // gesture rings: both rings must bind pointerdown/move/up; firing the full
  // pointer sequence without clientX (no layout in fake DOM) must not throw
  const H = e.statusEl.handlers;
  if (!H || (H.pointerdown || []).length < 2 || (H.pointermove || []).length < 2 || (H.pointerup || []).length < 2) {
    console.log('FAIL: ring handlers missing: ' + JSON.stringify(Object.keys(H || {}))); process.exit(1);
  }
  for (const h of H.pointerdown) h({ preventDefault() {}, pointerId: 1 });
  for (const h of H.pointermove) h({ pointerId: 1 });
  for (const h of H.pointerup) h({ pointerId: 1 });
  console.log('A  手工流 boot→title→playing + 乱按得分 + 手势环 全过，HUD=%s 最高分=%d', e.status(), killsSeen);
}

// —— 场景 B：P37 菜单空闲自动 AUTO（本功能 E2E）——
{
  const e = bootScenario();
  e.pump(2);
  if (!/state=boot/.test(e.status())) { console.log('FAIL[B]: 首帧应停在 boot：' + e.status()); process.exit(1); }
  // 不按任何键：菜单(boot)空闲直到超过 AUTO_MENU_IDLE_MS —— 必须自行进入实战
  const frameMs = 1000 * Swash.CYC_PER_TICK / 1023000;
  const need = Math.ceil(Swash.AUTO_MENU_IDLE_MS / frameMs) + 12;
  e.pump(need);
  if (!/state=playing/.test(e.status())) { console.log('FAIL[B]: 菜单空闲自动 AUTO 应自行进实战：' + e.status()); process.exit(1); }
  if (!/LIVES 3/.test(e.status())) { console.log('FAIL[B]: 自动开局应 LIVES 3：' + e.status()); process.exit(1); }
  let autoScore = 0;
  for (let f = 0; f < 1500; f++) {
    e.pump(1);
    const m = /SCORE (\d+)/.exec(e.status());
    if (m) autoScore = Math.max(autoScore, Number(m[1]));
  }
  if (autoScore < 1) { console.log('FAIL[B]: 自动游玩应真得分（bot 在打），got SCORE=' + autoScore + ' ' + e.status()); process.exit(1); }
  // 按键夺回：任意真实按键关闭 AUTO（对局继续、不抛错）
  const before = e.status();
  e.key('D'); e.pump(4);
  if (!/state=playing/.test(e.status())) { console.log('FAIL[B]: 按键夺回后应仍在对局：' + e.status()); process.exit(1); }
  console.log('B  菜单空闲自动 AUTO：停 ' + Math.round(Swash.AUTO_MENU_IDLE_MS / 1000) + 's 后 bot 自行开局并得分(SCORE=' + autoScore + ')，按键即夺回；夺回前=' + before.replace(/\s+$/, ''));
}

console.log('OK  index.html 内联脚本跑通 手工流 + 菜单空闲自动 AUTO（AUTO_MENU_IDLE_MS=%dms）', Swash.AUTO_MENU_IDLE_MS);
