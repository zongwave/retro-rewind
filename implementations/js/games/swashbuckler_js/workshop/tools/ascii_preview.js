// ascii_preview.js — 终端 ASCII 预览 + 占用统计，用于无多模态环境下识别 HGR 帧
// 用法: node ascii_preview.js <swashbuckler.po> [track-pair-start] [track-pair-count]
'use strict';
const fs = require('fs');
const PO_PATH = process.argv[2];
const FROM = Number(process.argv[3] || 0);
const COUNT = Number(process.argv[4] || 35);
const TRACKS = 35, SECTORS = 16, SLEN = 256;
const W = 280, H = 192;
function hiresIndex(y) { return (y & 7) * 0x400 + ((y >> 3) & 7) * 0x80 + (y >> 6) * 0x28; }
const DOX = [0, 7, 14, 6, 13, 5, 12, 4, 11, 3, 10, 2, 9, 1, 8, 15];
const ROMAN = ' .:-=+*#%@';
function assemble(po, t, order) {
  const page = Buffer.alloc(8192);
  for (let i = 0; i < 32; i++) {
    const track = t + Math.floor(i / 16);
    const fileSector = order === 'dos' ? DOX[i % 16] : (i % 16);
    const src = track * 4096 + fileSector * 256;
    po.copy(page, i * 256, src, src + 256);
  }
  return page;
}
function bitmap(page) {
  const bmp = new Uint8Array(W * H);
  for (let y = 0; y < H; y++) {
    const base = hiresIndex(y);
    for (let c = 0; c < 40; c++) {
      const b = page[base + c];
      for (let k = 0; k < 7; k++) if ((b >> (6 - k)) & 1) bmp[y * W + c * 7 + k] = 1;
    }
  }
  return bmp;
}
function stats(bmp) {
  let on = 0;
  for (let i = 0; i < bmp.length; i++) on += bmp[i];
  // row occupancy: count rows with any pixel
  let rows = 0;
  for (let y = 0; y < H; y++) { let s = 0; for (let x = 0; x < W; x++) s += bmp[y * W + x]; if (s) rows++; }
  return { on, pct: (on / bmp.length * 100).toFixed(1), rows, full: rows === 192 };
}
function ascii(bmp, cw, ch) {
  // downsample: each char covers cw x ch pixels; sample center pixel per cell
  const out = [];
  for (let y = 0; y < 192; y += ch) {
    let line = '';
    for (let x = 0; x < 280; x += cw) {
      // majority vote over cell
      let s = 0, n = 0;
      for (let yy = y; yy < Math.min(y + ch, 192); yy += 1) {
        for (let xx = x; xx < Math.min(x + cw, 280); xx += 1) { s += bmp[yy * W + xx]; n++; }
      }
      const frac = s / n;
      line += ROMAN[Math.min(9, (frac * 10) | 0)];
    }
    out.push(line);
  }
  return out.join('\n');
}
function main() {
  const po = fs.readFileSync(PO_PATH);
  for (let t = FROM; t < Math.min(TRACKS - 1, FROM + COUNT); t++) {
    for (const order of ['straight', 'dos']) {
      const page = assemble(po, t, order);
      const bmp = bitmap(page);
      const st = stats(bmp);
      if (st.full) continue; // all-white rows = pure noise/empty-ish
      const pct = parseFloat(st.pct);
      if (pct < 2 || pct > 55) continue; // empty or near-solid
      console.log(`\n========== track ${t}-${t+1} [${order}] on=${st.on} pct=${st.pct}% rows=${st.rows} ==========`);
      console.log(ascii(bmp, 4, 4));
    }
  }
}
main();
