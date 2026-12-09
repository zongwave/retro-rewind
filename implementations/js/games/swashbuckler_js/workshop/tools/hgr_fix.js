'use strict';
// P3: 槽级扇区归位。以 straight 窗口为种子, 对 32 个 256B 槽位做爬山置换搜索,
// 目标 = 渲染后整幅边密度 e 最小。用法: node hgr_fix.js <dsk> [起始扇区=112] [输出目录=gallery_fix] [池半径=96]
const fs = require('fs'), path = require('path'), zlib = require('zlib');
const IMG = process.argv[2];
const START = process.argv[3] !== undefined ? Number(process.argv[3]) : 112;
const OUT = process.argv[4] || 'gallery_fix';
const POOL = process.argv[5] !== undefined ? Number(process.argv[5]) : 96;
const po = fs.readFileSync(IMG);
const W = 280, H = 192;
function hiresIndex(y) { return (y & 7) * 0x400 + ((y >> 3) & 7) * 0x80 + (y >> 6) * 0x28; }
function sectorBytes(s) { return po.subarray(s * 256, s * 256 + 256); }
const LINE_OFF = []; for (let y = 0; y < H; y++) LINE_OFF.push(hiresIndex(y));
function render(page) {
  const bmp = new Uint8Array(W * H);
  for (let y = 0; y < H; y++) { const off = LINE_OFF[y]; for (let c = 0; c < 40; c++) { const b = page[off + c]; for (let k = 0; k < 7; k++) if ((b >> (6 - k)) & 1) bmp[y * W + c * 7 + k] = 1; } }
  return bmp;
}
function edgesOf(bmp) { let e = 0; for (let y = 0; y < H; y++) for (let x = 1; x < W; x++) if (bmp[y * W + x - 1] !== bmp[y * W + x]) e++; for (let x = 0; x < W; x++) for (let y = 1; y < H; y++) if (bmp[(y - 1) * W + x] !== bmp[y * W + x]) e++; return e; }
function assemble(assign) { const page = Buffer.alloc(8192); for (let i = 0; i < 32; i++) sectorBytes(assign[i]).copy(page, i * 256); return page; }
const crct = (() => { const t2 = new Uint32Array(256); for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; t2[n] = c >>> 0; } return t2; })();
function crc32(b) { let c = 0xffffffff; for (let i = 0; i < b.length; i++) c = crct[(c ^ b[i]) & 0xff] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; }
function chk(ty, d) { const tb = Buffer.from(ty, 'ascii'); const len = Buffer.alloc(4); len.writeUInt32BE(d.length); const cr = Buffer.alloc(4); cr.writeUInt32BE(crc32(Buffer.concat([tb, d]))); return Buffer.concat([len, tb, d, cr]); }
function writePng(file, bmp) { const sw = W * 2, sh = H * 2; const raw = Buffer.alloc((sw * 3 + 1) * sh); for (let yy = 0; yy < sh; yy++) { const sy = (yy / 2) | 0; raw[yy * (sw * 3 + 1)] = 0; for (let xx = 0; xx < sw; xx++) { const sx = (xx / 2) | 0; const v = bmp[sy * W + sx] ? 255 : 0; const o = yy * (sw * 3 + 1) + 1 + xx * 3; raw[o] = v; raw[o + 1] = v; raw[o + 2] = v; } } const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(sw, 0); ihdr.writeUInt32BE(sh, 4); ihdr[8] = 8; ihdr[9] = 2; fs.writeFileSync(file, Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), chk('IHDR', ihdr), chk('IDAT', zlib.deflateSync(raw, { level: 9 })), chk('IEND', Buffer.alloc(0))])); }
const maxSec = (po.length / 256 | 0) - 1;
let assign = []; for (let i = 0; i < 32; i++) assign.push(START + i);
let best = edgesOf(render(assemble(assign)));
console.log('seed start=' + START + ' edges=' + best);
const pool = []; for (let s = Math.max(0, START - POOL); s <= Math.min(maxSec, START + POOL); s++) pool.push(s);
for (let round = 0; round < 3; round++) {
  let improved = false;
  for (let slot = 0; slot < 32; slot++) {
    for (const cand of pool) {
      if (assign.includes(cand) || cand === assign[slot]) continue;
      const save = assign[slot]; assign[slot] = cand;
      const e = edgesOf(render(assemble(assign)));
      if (e < best) { best = e; improved = true; } else { assign[slot] = save; }
    }
  }
  console.log('round ' + round + ' edges=' + best + (improved ? '' : ' (收敛)'));
  if (!improved) break;
}
fs.mkdirSync(OUT, { recursive: true });
const name = path.join(OUT, `fix_s${String(START).padStart(3,'0')}_e${best}.png`);
writePng(name, render(assemble(assign)));
console.log('mapping(槽←扇区): ' + assign.join(','));
console.log('wrote ' + name);