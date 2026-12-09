'use strict';
const fs = require('fs');
const po = fs.readFileSync(process.argv[2]);
const t = Number(process.argv[3] || 7);
const W = 280, H = 192;
const ROMAN = ' .:-=+*#%@'.split('');
function hiresIndex(y) { return (y & 7) * 0x400 + ((y >> 3) & 7) * 0x80 + (y >> 6) * 0x28; }
const order = [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15];
const page = Buffer.alloc(8192);
for (let i = 0; i < 32; i++) { const tr = t + (i >> 4); const src = tr * 4096 + order[i & 15] * 256; po.copy(page, i * 256, src, src + 256); }
// 2x2 downsample, whole 280x192 => 140 x 96 chars
for (let y = 0; y < H; y += 2) {
  let line = '';
  for (let x = 0; x < W; x += 2) {
    let s = 0;
    const base = hiresIndex(y);
    const c = x >> 3; const k = (x & 7);
    // 该 2x2 单元取对角两个像素
    const v1 = ((page[base + c] >> (6 - k)) & 1) * 255;
    // 简化: 直接按字节逐点采样主点
    const onv = ((page[base + c] >> (6 - k)) & 1);
    s += onv;
    line += onv ? '#' : '.';
  }
  console.log(line.replace(/\.+$/, ''));
}
