const fs = require('fs');
const src = fs.readFileSync('C:/Zong/Code/retro-rewind/implementations/js/games/swashbuckler_js/js/game.js', 'utf8');
// 模拟浏览器全局
global.window = global;
delete global.module;
global.localStorage = { getItem: () => null, setItem: () => {} };
global.Buffer = undefined;
eval(src);
const Swash = global.Swash;
if (!Swash) { console.log('FAIL: window.Swash missing'); process.exit(1); }
const w = Swash.makeWorld(1);
w.best = 0;
const buf = new Uint8ClampedArray(Swash.W * Swash.H * 4);
Swash.render(w, buf);
let on = 0, i = 0;
for (; i < buf.length; i += 4) if (buf[i] > 60) on++;
console.log('OK  window.Swash exported, title render on-pixels=%d/%d', on, w.H * w.W);
