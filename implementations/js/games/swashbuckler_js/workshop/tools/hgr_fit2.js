'use strict';
const fs = require('fs');
const path = require('path');
const zlib = require('zlib');
const IMG = process.argv[2];
const OUTDIR = process.argv[3] || 'gallery_dsk';
const po = fs.readFileSync(IMG);
const TRACKS = 35, SLEN = 256, W = 280, H = 192;
const ROMAN = ' .:-=+*#%@';
function hiresIndex(y) { return (y & 7) * 0x400 + ((y >> 3) & 7) * 0x80 + (y >> 6) * 0x28; }
const ORDERS = {
  straight: [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15],
  dos:      [0,7,14,6,13,5,12,4,11,3,10,2,9,1,8,15],
  po:       [0,8,1,9,2,10,3,11,4,12,5,13,6,14,7,15],
  dos_rev:  [0,15,8,1,9,2,10,3,11,4,12,5,13,6,14,7],
  dos_inv:  [0,13,11,9,7,5,3,1,14,12,10,8,6,4,2,15],
};
function assemble(t, order) {
  const page = Buffer.alloc(8192);
  for (let i = 0; i < 32; i++) {
    const tr = t + (i >> 4);
    const src = tr * 4096 + order[i & 15] * 256;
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
function stat(bmp) {
  let e = 0, on = 0;
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    const v = bmp[y * W + x]; on += v;
    if (x > 0 && bmp[y * W + x - 1] !== v) e++;
    if (y > 0 && bmp[(y - 1) * W + x] !== v) e++;
  }
  return { e, on, pct: on / (W * H) };
}
function ascii(bmp) {
  const out = [];
  for (let y = 0; y < H; y += 4) {
    let l = '';
    for (let x = 0; x < W; x += 4) {
      let s = 0, n = 0;
      for (let yy = y; yy < y + 4; yy++) for (let xx = x; xx < x + 4; xx++) { s += bmp[yy * W + xx]; n++; }
      l += ROMAN[Math.min(9, ((s / n) * 10) | 0)];
    }
    out.push(l.replace(/ +$/, ''));
  }
  return out.join('\n');
}
// 每窗口选最优: 结构分 = 内容占比适中 + 低边密 → 平滑度
const rows = [];
const results = [];
for (let t = 0; t < 34; t++) {
  let best = null;
  for (const name of Object.keys(ORDERS)) {
    const s = stat(bmpOf(assemble(t, ORDERS[name])));
    if (s.pct < 0.03 || s.pct > 0.95) continue;
    // 用每像素边数作为平滑度; 内容太少跳过
    const q = s.on - s.e;
    if (!best || q > best.q) { best = { name, ...s, q, bmp: bmpOf(assemble(t, ORDERS[name])) }; }
  }
  if (best) {
    results.push({ t, ...best });
    // PNG
    const sw = W * 2, sh = H * 2;
    const raw = Buffer.alloc((sw * 3 + 1) * sh);
    for (let yy = 0; yy < sh; yy++) { const sy = yy / 2 | 0; raw[yy * (sw * 3 + 1)] = 0; for (let xx = 0; xx < sw; xx++) { const sx = xx / 2 | 0; const v = best.bmp[sy * W + sx] ? 255 : 0; const o = yy * (sw * 3 + 1) + 1 + xx * 3; raw[o] = v; raw[o + 1] = v; raw[o + 2] = v; } }
    const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(sw, 0); ihdr.writeUInt32BE(sh, 4); ihdr[8] = 8; ihdr[9] = 2;
    const crct = (() => { const t2 = new Uint32Array(256); for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; t2[n] = c >>> 0; } return t2; })();
    const crc32 = (b) => { let c = 0xffffffff; for (let i = 0; i < b.length; i++) c = crct[(c ^ b[i]) & 0xff] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
    const chk = (ty, d) => { const tb = Buffer.from(ty, 'ascii'); const len = Buffer.alloc(4); len.writeUInt32BE(d.length); const cr = Buffer.alloc(4); cr.writeUInt32BE(crc32(Buffer.concat([tb, d]))); return Buffer.concat([len, tb, d, cr]); };
    fs.mkdirSync(OUTDIR, { recursive: true });
    const name2 = `t${String(t).padStart(2, '0')}_${t + 1}_${best.name}.png`;
    fs.writeFileSync(path.join(OUTDIR, name2), Buffer.concat([Buffer.from([0x89,0x50,0x4e,0x47,0x0d,0x0a,0x1a,0x0a]), chk('IHDR', ihdr), chk('IDAT', zlib.deflateSync(raw, {level:9})), chk('IEND', Buffer.alloc(0))]));
    rows.push(`<tr><td>t${t}-${t+1} [${best.name}] pct=${(best.pct*100).toFixed(1)}% e=${best.e}</td><td><img src="${name2}" width="560"></td></tr>`);
  }
}
fs.writeFileSync(path.join(OUTDIR, 'index.html'), `<!doctype html><meta charset=utf-8><title>swash dsk</title><table>${rows.join('')}</table>`);
results.sort((a, b) => (a.e / (a.on + 1)) - (b.e / (b.on + 1)));
console.log('=== 55%平滑度最好候选 (边/像素 升序) ===');
for (const r of results.slice(0, 6)) console.log(`  t${r.t}-${r.t+1} [${r.name}] edges=${r.e} on=${r.on} pct=${(r.pct*100).toFixed(1)}%`);
console.log('\n=== 最优 3 页 ASCII ===');
for (const r of results.slice(0, 3)) { console.log(`\n----- t${r.t}-${r.t+1} [${r.name}] -----`); console.log(ascii(r.bmp)); }
