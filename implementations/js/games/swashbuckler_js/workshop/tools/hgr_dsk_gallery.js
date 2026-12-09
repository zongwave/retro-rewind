'use strict';
const fs = require('fs');
const path = require('path');
const zlib = require('zlib');
const po = fs.readFileSync(process.argv[2]);
const OUT = process.argv[3];
const W = 280, H = 192;
function hiresIndex(y) { return (y & 7) * 0x400 + ((y >> 3) & 7) * 0x80 + (y >> 6) * 0x28; }
const crct = (() => { const t2 = new Uint32Array(256); for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; t2[n] = c >>> 0; } return t2; })();
function crc32(b) { let c = 0xffffffff; for (let i = 0; i < b.length; i++) c = crct[(c ^ b[i]) & 0xff] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; }
function chk(ty, d) { const tb = Buffer.from(ty, 'ascii'); const len = Buffer.alloc(4); len.writeUInt32BE(d.length); const cr = Buffer.alloc(4); cr.writeUInt32BE(crc32(Buffer.concat([tb, d]))); return Buffer.concat([len, tb, d, cr]); }
function writePng(file, bmp, scale) {
  const sw = W * scale, sh = H * scale;
  const raw = Buffer.alloc((sw * 3 + 1) * sh);
  for (let yy = 0; yy < sh; yy++) { const sy = yy / scale | 0; raw[yy * (sw * 3 + 1)] = 0; for (let xx = 0; xx < sw; xx++) { const sx = xx / scale | 0; const v = bmp[sy * W + sx] ? 255 : 0; const o = yy * (sw * 3 + 1) + 1 + xx * 3; raw[o] = v; raw[o + 1] = v; raw[o + 2] = v; } }
  const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(sw, 0); ihdr.writeUInt32BE(sh, 4); ihdr[8] = 8; ihdr[9] = 2;
  fs.writeFileSync(file, Buffer.concat([Buffer.from([0x89,0x50,0x4e,0x47,0x0d,0x0a,0x1a,0x0a]), chk('IHDR', ihdr), chk('IDAT', zlib.deflateSync(raw, {level:9})), chk('IEND', Buffer.alloc(0))]));
}
fs.mkdirSync(OUT, { recursive: true });
const order = []; for (let i = 0; i < 16; i++) order[i] = i;
const rows = [];
for (let t = 0; t < 34; t++) {
  const page = Buffer.alloc(8192);
  for (let i = 0; i < 32; i++) { const tr = t + (i >> 4); const src = tr * 4096 + order[i & 15] * 256; po.copy(page, i * 256, src, src + 256); }
  const bmp = new Uint8Array(W * H);
  for (let y = 0; y < H; y++) { const base = hiresIndex(y); for (let c = 0; c < 40; c++) for (let k = 0; k < 7; k++) if ((page[base + c] >> (6 - k)) & 1) bmp[y * W + c * 7 + k] = 1; }
  let on = 0; for (let i = 0; i < bmp.length; i++) on += bmp[i];
  const name = `t${String(t).padStart(2, '0')}_${t + 1}.png`;
  writePng(path.join(OUT, name), bmp, 2);
  rows.push(`<tr><td>t${t}-${t+1} on=${(100*on/(W*H)).toFixed(1)}%</td><td><img width="560" src="${name}"></td></tr>`);
}
fs.writeFileSync(path.join(OUT, 'index.html'), `<!doctype html><meta charset=utf-8><title>swash dsk straight</title><h1>Swashbuckler (.dsk) straight-order pages</h1><table>${rows.join('')}</table>`);
console.log('wrote 34 pages to ' + OUT);
