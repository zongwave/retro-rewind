'use strict';
const fs = require('fs');
const po = fs.readFileSync(process.argv[2]);
function count(needle) {
  let c = 0;
  for (let i = 0; i + needle.length <= po.length; i++) {
    if (po[i] === needle[0] && po[i + 1] === needle[1] && (needle.length < 3 || po[i + 2] === needle[2])) { c++; i += needle.length - 1; }
  }
  return c;
}
console.log('全盘特征字节出现次数:');
console.log('  d5 aa (同步头)   :', count([0xd5, 0xaa]));
console.log('  d5 aa 96 (地址场) :', count([0xd5, 0xaa, 0x96]));
console.log('  d5 aa ad (数据场) :', count([0xd5, 0xaa, 0xad]));
console.log('  de aa eb (尾标)  :', count([0xde, 0xaa, 0xeb]));
console.log('  d5 aa f5 (抓取头) :', count([0xd5, 0xaa, 0xf5]));
// per-track d5 aa density
console.log('\n各轨道 d5aa 次数 (0-34):');
const per = [];
const map = new Map();
for (let t = 0; t < 35; t++) {
  let c = 0;
  for (let i = t * 4096; i + 1 < (t + 1) * 4096; i++) if (po[i] === 0xd5 && po[i + 1] === 0xaa) c++;
  per.push(c);
}
console.log(per.join(' '));
