'use strict';
const fs = require('fs');
const po = fs.readFileSync(process.argv[2]);
function sector(t, s) { return po.subarray(t * 4096 + s * 256, t * 4096 + s * 256 + 256); }
function rowsPix(b) {
  // 每个字节按 bit6..0 → 7 像素；40 字节一行 → HGR 行
  const out = [];
  for (let i = 0; i < 256; i += 40) {
    let line = '';
    for (let j = 0; j < 40 && i + j < 256; j++) {
      const v = b[i + j];
      for (let k = 6; k >= 0; k--) line += (v >> k) & 1 ? '#' : '.';
    }
    out.push(line);
  }
  return out.join('\n');
}
for (const t of [34, 13, 19, 5]) {
  for (const s of [0, 1]) {
    console.log(`\n===== T${String(t).padStart(2,'0')}/S${s} 每行40字节 HGR 解释 =====`);
    console.log(rowsPix(sector(t, s)));
  }
}
