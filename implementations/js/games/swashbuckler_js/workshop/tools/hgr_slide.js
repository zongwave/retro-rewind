'use strict';
// P2: 扇区级滑动窗口找 HGR 全页。straight(文件顺序) + hires_index 映射, 平滑度评分。
// 用法: node hgr_slide.js <dsk路径> <输出目录> [参照窗口号=112]
const fs = require('fs');
const path = require('path');
const zlib = require('zlib');
const IMG = process.argv[2];
const OUT = process.argv[3] || 'gallery_dsk_slide';
const REF = process.argv[4] !== undefined ? Number(process.argv[4]) : 112; // t07_8 起点扇区号
const po = fs.readFileSync(IMG);
const W = 280, H = 192;
function hiresIndex(y) { return (y & 7) * 0x400 + ((y >> 3) & 7) * 0x80 + (y >> 6) * 0x28; }
const crct = (() => { const t2 = new Uint32Array(256); for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; t2[n] = c >>> 0; } return t2; })();
function crc32(b) { let c = 0xffffffff; for (let i = 0; i < b.length; i++) c = crct[(c ^ b[i]) & 0xff] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; }
function chk(ty, d) { const tb = Buffer.from(ty, 'ascii'); const len = Buffer.alloc(4); len.writeUInt32BE(d.length); const cr = Buffer.alloc(4); cr.writeUInt32BE(crc32(Buffer.concat([tb, d]))); return Buffer.concat([len, tb, d, cr]); }
function writePng(file, bmp, scale) {
  const sw = W * scale, sh = H * scale;
  const raw = Buffer.alloc((sw * 3 + 1) * sh);
  for (let yy = 0; yy < sh; yy++) { const sy = (yy / scale) | 0; raw[yy * (sw * 3 + 1)] = 0; for (let xx = 0; xx < sw; xx++) { const sx = (xx / scale) | 0; const v = bmp[sy * W + sx] ? 255 : 0; const o = yy * (sw * 3 + 1) + 1 + xx * 3; raw[o] = v; raw[o + 1] = v; raw[o + 2] = v; } }
  const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(sw, 0); ihdr.writeUInt32BE(sw, 4); ihdr[8] = 8; ihdr[9] = 2; ihdr.writeUInt32BE(sh, 4); ihdr.writeUInt32BE(sw, 0);
  fs.writeFileSync(file, Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), chk('IHDR', ihdr), chk('IDAT', zlib.deflateSync(raw, { level: 9 })), chk('IEND', Buffer.alloc(0))]));
}
const results = [];
const maxStart = po.length - 8192;
for (let s = 0; s <= maxStart; s += 256) {
  const base = s;
  const bmp = new Uint8Array(W * H);
  for (let y = 0; y < H; y++) {
    const off = base + hiresIndex(y);
    for (let c = 0; c < 40; c++) {
      const b = po[off + c];
      for (let k = 0; k < 7; k++) if ((b >> (6 - k)) & 1) bmp[y * W + c * 7 + k] = 1;
    }
  }
  let e = 0, on = 0;
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    const v = bmp[y * W + x]; on += v;
    if (x > 0 && bmp[y * W + x - 1] !== v) e++;
    if (y > 0 && bmp[(y - 1) * W + x] !== v) e++;
  }
  const pct = on / (W * H);
  if (pct < 0.03 || pct > 0.95) continue;         // 全空/全黑无信息
  const q = on - e;                                // 平滑度: 内容多且边少 → 高
  results.push({ sec: s / 256, pct, e, q, bmp });
}
results.sort((a, b) => b.q - a.q);
fs.mkdirSync(OUT, { recursive: true });
const rows = [];
const seen = new Map(results.map((r, i) => [r.sec, i]));
let refRow = null;
const top = results.slice(0, 16);
if (REF >= 0 && seen.has(REF) && !top.some(r => r.sec === REF)) top.push(results[seen.get(REF)]);
for (const r of top) {
  const name = `s${String(r.sec).padStart(3, '0')}_q${Math.round(r.q)}.png`;
  writePng(path.join(OUT, name), r.bmp, 2);
  const row = `<tr><td>扇区起点=${r.sec} (T${(r.sec/16)|0}/S${r.sec%16}) q=${Math.round(r.q)} pct=${(r.pct*100).toFixed(1)}% e=${r.e}${r.sec===REF?' <b>←参照 t07_8</b>':''}</td><td><img width="560" src="${name}"></td></tr>`;
  if (r.sec === REF) refRow = { rank: seen.get(REF) + 1, row }; else rows.push(row);
}
if (refRow) rows.push(refRow.row);
fs.writeFileSync(path.join(OUT, 'index.html'), `<!doctype html><meta charset=utf-8><title>swash slide</title><h1>HGR 滑动窗口候选 (q=内容-边, 越高越平滑)</h1><table>${rows.join('')}</table>`);
console.log('windows scored:', results.length);
for (let i = 0; i < Math.min(16, results.length); i++) { const r = results[i]; console.log(`  #${i + 1} 扇区=${r.sec} (T${(r.sec/16)|0}/S${r.sec%16}) q=${Math.round(r.q)} pct=${(r.pct*100).toFixed(1)}% e=${r.e}`); }
console.log('参照扇区 ' + REF + ' (t07_8) 排名: ' + (seen.has(REF) ? seen.get(REF) + 1 : '被 pct 过滤剔除'));