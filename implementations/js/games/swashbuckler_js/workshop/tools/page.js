'use strict';
const fs = require('fs');
const po = fs.readFileSync(process.argv[2]);
const W = 280, H = 192;
const ROMAN = ' .:-=+*#%@';
function hiresIndex(y) { return (y & 7) * 0x400 + ((y >> 3) & 7) * 0x80 + (y >> 6) * 0x28; }
const ORDERS = {
  straight: [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15],
  dos:      [0,7,14,6,13,5,12,4,11,3,10,2,9,1,8,15],
  po:       [0,8,1,9,2,10,3,11,4,12,5,13,6,14,7,15],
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
function ascii(bmp) {
  const lines = [];
  for (let y = 0; y < H; y += 4) {
    let l = '';
    for (let x = 0; x < W; x += 4) {
      let s = 0, n = 0;
      for (let yy = y; yy < y + 4; yy++) for (let xx = x; xx < x + 4; xx++) { s += bmp[yy * W + xx]; n++; }
      l += ROMAN[Math.min(9, ((s / n) * 10) | 0)];
    }
    l = l.replace(/ +$/,'');
    lines.push(l);
  }
  return lines.join('\n');
}
function edges(bmp) { let e = 0; for (let y = 0; y < H; y++) for (let x = 1; x < W; x++) if (bmp[y*W+x] !== bmp[y*W+x-1]) e++; return e; }
const t = Number(process.argv[3] || 33);
for (const name of Object.keys(ORDERS)) {
  const page = assemble(t, ORDERS[name]);
  const bmp = bmpOf(page);
  console.log(`\n########## tracks ${t}-${t+1} order=${name}  hEdges=${edges(bmp)} ##########`);
  console.log(ascii(bmp));
}
