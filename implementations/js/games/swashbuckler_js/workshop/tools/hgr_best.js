'use strict';
const fs = require('fs');
const path = require('path');
const zlib = require('zlib');
const po = fs.readFileSync(process.argv[2]);
const OUT = path.resolve(process.argv[3] || 'C:/Zong/Code/retro-rewind/implementations/js/games/swashbuckler_js/workshop/gallery_best');
const W = 280, H = 192;
function hiresIndex(y) { return (y & 7) * 0x400 + ((y >> 3) & 7) * 0x80 + (y >> 6) * 0x28; }
const ORDERS = {
  straight: [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15],
  dos:      [0,7,14,6,13,5,12,4,11,3,10,2,9,1,8,15],
  po:       [0,8,1,9,2,10,3,11,4,12,5,13,6,14,7,15],
  dos_inv:  [0,13,11,9,7,5,3,1,14,12,10,8,6,4,2,15],
  dos_rev:  [0,15,8,1,9,2,10,3,11,4,12,5,13,6,14,7],
};
function assemble(t, order) {
  const page = Buffer.alloc(8192);
  for (let i = 0; i < 32; i++) {
    const track = t + (i >> 4);
    const src = track * 4096 + order[i & 15] * 256;
    po.copy(page, i * 256, src, src + 256);
  }
  return page;
}
function bmpOf(page) {
  const bmp = new Uint8Array(W * H);
  for (let y = 0; y < H; y++) {
    const base = hiresIndex(y);
    for (let c = 0; c < 40; c++) for (let k = 0; k < 7; k++) if ((page[base + c] >> (6 - k)) & 1) bmp[y * W + c * 7 + k] = 1;
  }
  return bmp;
}
// structure score = (black px) - edges; prefer moderate content with low edge (coherent)
function score(bmp) {
  let e = 0, on = 0;
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    const v = bmp[y * W + x]; on += v;
    if (x > 0 && bmp[y * W + x - 1] !== v) e++;
    if (y > 0 && bmp[(y - 1) * W + x] !== v) e++;
  }
  return { e, on, pct: on / (W * H) };
}
// PNG writer
const CRC_TABLE = (() => { const t = new Uint32Array(256); for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; t[n] = c >>> 0; } return t; })();
function crc32(buf) { let c = 0xffffffff; for (let i = 0; i < buf.length; i++) c = CRC_TABLE[(c ^ buf[i]) & 0xff] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; }
function chunk(t, d) { const tb = Buffer.from(t, 'ascii'); const len = Buffer.alloc(4); len.writeUInt32BE(d.length); const cr = Buffer.alloc(4); cr.writeUInt32BE(crc32(Buffer.concat([tb, d]))); return Buffer.concat([len, tb, d, cr]); }
function writePng(file, bmp, scale) {
  const sw = W * scale, sh = H * scale;
  const raw = Buffer.alloc((sw * 3 + 1) * sh);
  for (let yy = 0; yy < sh; yy++) { const sy = yy / scale | 0; raw[yy * (sw * 3 + 1)] = 0; for (let xx = 0; xx < sw; xx++) { const sx = xx / scale | 0; const o = yy * (sw * 3 + 1) + 1 + xx * 3; const so = sy * W + sx; const v = bmp[so] ? 255 : 0; raw[o] = v; raw[o + 1] = v; raw[o + 2] = v; } }
  const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(sw, 0); ihdr.writeUInt32BE(sh, 4); ihdr[8] = 8; ihdr[9] = 2;
  fs.writeFileSync(file, Buffer.concat([Buffer.from([0x89,0x50,0x4e,0x47,0x0d,0x0a,0x1a,0x0a]), chunk('IHDR', ihdr), chunk('IDAT', zlib.deflateSync(raw, { level: 9 })), chunk('IEND', Buffer.alloc(0))]));
}
fs.mkdirSync(OUT, { recursive: true });
const rows = [];
for (let t = 0; t < 34; t++) {
  let best = null;
  for (const name of Object.keys(ORDERS)) {
    const bmp = bmpOf(assemble(t, ORDERS[name]));
    const s = score(bmp);
    if (s.pct < 0.05 || s.pct > 0.9) continue;
    const quality = s.on - s.e; // higher = compact shapes
    if (!best || quality > best.quality) best = { name, ...s, quality, bmp };
  }
  if (best) {
    writePng(path.join(OUT, `t${String(t).padStart(2, '0')}_${t + 1}_${best.name}.png`), best.bmp, 2);
    rows.push(`<tr><td>t${t}-${t + 1} [${best.name}] pct=${(best.pct * 100).toFixed(1)}% q=${best.quality}</td><td><img src="t${String(t).padStart(2, '0')}_${t + 1}_${best.name}.png" width="420"></td></tr>`);
  }
}
fs.writeFileSync(path.join(OUT, 'index.html'), `<!doctype html><meta charset=utf-8><title>swash best</title><table>${rows.join('')}</table>`);
console.log('wrote ' + rows.length + ' candidate frames to ' + OUT);
