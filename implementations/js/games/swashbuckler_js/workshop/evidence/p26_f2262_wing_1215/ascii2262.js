const path = require('path'); const SW = path.resolve(__dirname, '..', '..', '..'); // evidence/ → swashbuckler_js/
const Swash = require(SW + '/js/game.js');
const ASSETS = require(SW + '/gen/assets.gen.js');
const W = Swash.W, H = Swash.H;
const FRAME = 2263; // scan 候选 f=2262 = 第 2263 步后状态（step-then-label 差 1，同 home_shot）
const w = Swash.makeWorld(7); w.assets = ASSETS;
const script = Swash.botRun(7, FRAME + 1);
for (let f = 0; f < FRAME; f++) Swash.step(w, script[f]);
const buf = new Uint8ClampedArray(W * H * 4);
Swash.render(w, buf);
// bright-green => 'E' (enemy/player alive), bright-other (amber/white) => 'X', dim green (corpse/deck) => '.', else ' '
const ch = [];
for (let y = 0; y < H; y += 3) {
  let line = '';
  for (let x = 0; x < W; x += 2) {
    let ge = 0, wh = 0, dm = 0;
    for (let yy = y; yy < Math.min(y + 3, H); yy++) for (let xx = x; xx < Math.min(x + 2, W); xx++) {
      const o = (yy * W + xx) * 4, r = buf[o], g = buf[o + 1], b = buf[o + 2];
      if (g > 170 && r < 210 && b < 210) ge++;
      else if (r > 200 && g > 200 && b > 200) wh++;
      else if (g > 60 && g < 170 && r < 200) dm++;
    }
    line += (ge >= 3 ? '#' : ge >= 1 ? '+' : wh >= 3 ? '*' : wh >= 1 ? 'o' : dm >= 4 ? '.' : ' ');
  }
  ch.push(line);
}
console.log(ch.map(l => l.replace(/\s+$/,'')).filter((l,i)=>!/^\s*$/.test(l)).join('\n'));
console.log('(每个字符 = 2x3 像素; #亮绿精灵  +少绿  *白/o琥珀  .暗绿尸体/甲板纹理)');
