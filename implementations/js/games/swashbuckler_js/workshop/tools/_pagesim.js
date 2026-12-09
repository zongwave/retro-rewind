// 浏览器页面级模拟: 加载 game.js + index.html 内联脚本, 跑若干 rAF 帧
const fs = require('fs');
const path = require('path');
const ROOT = 'C:/Zong/Code/retro-rewind/implementations/js/games/swashbuckler_js';
let rafCb = null;
let currentKeys = {};
const listeners = {};
const events = [];
function emit(type, ev) { (listeners[type] || []).forEach(fn => { try { fn(ev); } catch (e) { events.push('ERR:' + e.message); } }); }
// DOM stubs
const canvas = {
  getContext: () => ({ putImageData: () => {} }),
  focus: () => {},
  width: 840, height: 576, addEventListener: (t, f) => { },
};
global.window = global;
global.addEventListener = global.addEventListener || function () {};  // P1 补桩: index.html 用 window.addEventListener
global.document = { getElementById: (id) => id === 'screen' ? canvas : null };
global.ImageData = class { constructor(w, h) { this.data = new Uint8ClampedArray(w * h * 4); } };
global.performance = { now: () => 0 };
global.requestAnimationFrame = (cb) => { rafCb = cb; return 1; };
global.localStorage = { getItem: () => null, setItem: () => {} };
delete global.module;
Buffer = undefined;

let html = fs.readFileSync(path.join(ROOT, 'index.html'), 'utf8');
const m = html.match(/<script>([\s\S]*?)<\/script>/);
const inline = m[1];
eval(fs.readFileSync(path.join(ROOT, 'js', 'game.js'), 'utf8'));
let err = null;
try {
  eval(inline);
} catch (e) { err = e; }
console.log('inline script load error:', err ? err.message : 'none');
// 模拟 rAF 几次
for (let i = 0; i < 3 && rafCb; i++) { const cb = rafCb; rafCb = null; cb(16.6 * (i + 1)); }
console.log('after 3 rAF ticks, errors:', events.length ? events.join('; ') : 'none');
