// hgr_fit.js — 用平滑度(边界计数)在多种扇区交错假设中挑选最优 HGR 页组装
// 输出: 每种组装的 T05-34 平均边界分；对最优假设打印最佳 3 页 ASCII 预览
'use strict';
const fs = require('fs');
const PO_PATH = process.argv[2];
const po = fs.readFileSync(PO_PATH);
const TRACKS = 35, SLEN = 256, W = 280, H = 192;
const ROMAN = ' .:-=+*#%@';
function hiresIndex(y) { return (y & 7) * 0x400 + ((y >> 3) & 7) * 0x80 + (y >> 6) * 0x28; }
// 候选: order[p] = 该文件槽位 p 装载的是第几个逻辑扇区(0..15)
const ORDERS = {
  straight: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
  dos:      [0, 7, 14, 6, 13, 5, 12, 4, 11, 3, 10, 2, 9, 1, 8, 15],
  dos_rev:  [0, 15, 8, 1, 9, 2, 10, 3, 11, 4, 12, 5, 13, 6, 14, 7],
  po:       [0, 8, 1, 9, 2, 10, 3, 11, 4, 12, 5, 13, 6, 14, 7, 15],
  po_alt:   [0, 2, 4, 6, 8, 10, 12, 14, 1, 3, 5, 7, 9, 11, 13, 15],
  dos_inv:  [0, 13, 11, 9, 7, 5, 3, 1, 14, 12, 10, 8, 6, 4, 2, 15],
};
function assemble(t, order) {
  const page = Buffer.alloc(8192);
  for (let i = 0; i < 32; i++) {
    const track = t + (i >> 4);
    const fs = order[i & 15];
    const src = track * 4096 + fs * 256;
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
function edges(bmp) {
  let e = 0, on = 0;
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      const v = bmp[y * W + x]; on += v;
      if (x > 0 && bmp[y * W + x - 1] !== v) e++;
      if (y > 0 && bmp[(y - 1) * W + x] !== v) e++;
    }
  }
  return { e, on, pct: on / (W * H) };
}
function scoreFor(orderName) {
  const order = ORDERS[orderName];
  let sum = 0, cnt = 0;
  for (let t = 5; t < 34; t += 1) {
    const page = assemble(t, order);
    const bmp = bitmap(page);
    const { e, on } = edges(bmp);
    const pct = on / (W * H);
    if (pct > 0.02 && pct < 0.98) { sum += e; cnt++; }
  }
  return cnt ? { name: orderName, avg: (sum / cnt).toFixed(1), cnt } : null;
}
function ascii(bmp) {
  const out = [];
  for (let y = 0; y < H; y += 4) {
    let line = '';
    for (let x = 0; x < W; x += 4) {
      let s = 0, n = 0;
      for (let yy = y; yy < Math.min(y + 4, H); yy++)
        for (let xx = x; xx < Math.min(x + 4, W); xx++) { s += bmp[yy * W + xx]; n++; }
      line += ROMAN[Math.min(9, ((s / n) * 10) | 0)];
    }
    out.push(line);
  }
  return out.join('\n');
}
const scores = Object.keys(ORDERS).map(scoreFor).filter(Boolean).sort((a, b) => a.avg - b.avg);
console.log('候选扇区交错排序（平均边界数越低=越平滑=越像画面）:');
for (const s of scores) console.log(`  ${s.name.padEnd(10)} avgEdges=${s.avg}  pages=${s.cnt}`);
const best = scores[0];
if (best) {
  console.log(`\n=== 最优假设 [${best.name}] 最平滑 3 页预览 ===`);
  const pages = [];
  for (let t = 5; t < 34; t++) {
    const page = assemble(t, ORDERS[best.name]);
    const bmp = bitmap(page);
    const { e, on } = edges(bmp);
    pages.push({ t, e, pct: on / (W * H), bmp });
  }
  pages.filter(p => p.pct > 0.02 && p.pct < 0.98).sort((a, b) => a.e - b.e).slice(0, 3).forEach(p => {
    console.log(`\n--- tracks ${p.t}-${p.t + 1}  edges=${p.e}  pct=${(p.pct * 100).toFixed(1)}% ---`);
    console.log(ascii(p.bmp));
  });
}
