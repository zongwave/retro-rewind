const path = require('path'); const SW = path.resolve(__dirname, '..', '..', '..'); // evidence/ → swashbuckler_js/
const Swash = require(SW + '/js/game.js');
const ASSETS = require(SW + '/gen/assets.gen.js');
const W = Swash.W, H = Swash.H;
const NMAX = 80000;
const w = Swash.makeWorld(7); w.assets = ASSETS;
const script = Swash.botRun(7, NMAX);
const DEAD_R = {0x16:1, 0x17:1}, DEAD_L = {0x1D:1, 0x1E:1};
const cands = [];
for (let f = 0; f < NMAX; f++) {
  Swash.step(w, script[f]);
  const z = w.z;
  if (w.state !== 'playing') continue;
  if ((z.$00E9 & 0xC0) !== 0x80) continue;   // right alive
  if ((z.$09CD & 0xC0) !== 0x80) continue;   // left alive
  if (z.$08D0 < z.$ED || z.$08D1 > z.$ED) continue;  // two-wing
  const dR = z.$08D7, dL = z.$08D8;
  if (dR > 16 || dL > 16) continue;
  if (dR < 3 || dL < 3) continue;
  if (z.$E8 === 0x0F) continue;              // not struck
  const fx = w.fx;
  if (fx.hit || fx.player || fx.struck || fx.deathR || fx.deathL) continue;
  if (DEAD_R[z.$08DE & 0x1F] || DEAD_L[z.$09D1 & 0x1F]) continue;
  const sym = Math.abs(dR - dL);
  const offCenter = Math.abs(z.$ED - 20);
  const score = sym * 2 + offCenter + Math.max(0, dR - 11) + Math.max(0, dL - 11) + (z.$08DE===0x11?0:1) + (z.$09D1===0x19?0:1);
  cands.push({ f, ed: z.$ED, rr: z.$08D0, ll: z.$08D1, dR, dL, sym, offCenter,
               rp: z.$08DE, lp: z.$09D1, pp: z.$E8, score,
               ce: z.$09CE, cf: z.$09CF });
}
console.log('total candidates:', cands.length);
cands.sort((a,b)=>a.score-b.score);
console.log('top 40 by score:');
for (const c of cands.slice(0,40)) {
  console.log(`f=${c.f} ed=${c.ed} rr=${c.rr} ll=${c.ll} dR=${c.dR} dL=${c.dL} sym=${c.sym} rp=0x${c.rp.toString(16)} lp=0x${c.lp.toString(16)} pp=0x${c.pp.toString(16)} lo=${!!(c.ce&0x80)}/${!!(c.cf&0x80)} score=${c.score}`);
}
// also best-symmetric subset
console.log('--- best symmetric (sym==0) ---');
cands.filter(c=>c.sym===0).slice(0,15).forEach(c=>console.log(`f=${c.f} ed=${c.ed} rr=${c.rr} ll=${c.ll} dR=${c.dR} dL=${c.dL} rp=0x${c.rp.toString(16)} lp=0x${c.lp.toString(16)} pp=0x${c.pp.toString(16)}`));
