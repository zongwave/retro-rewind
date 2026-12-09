'use strict';
const fs = require('fs');
const po = fs.readFileSync(process.argv[2]);
function sector(t, s) { return po.subarray(t * 4096 + s * 256, t * 4096 + s * 256 + 256); }
function dump(t, s, label) {
  const b = sector(t, s);
  let zeros = 0, ff = 0, sevenf = 0, other = 0;
  const hist = new Array(256).fill(0);
  for (const v of b) { hist[v]++; if (v === 0) zeros++; else if (v === 0xff) ff++; else if (v === 0x7f) sevenf++; else other++; }
  console.log(`--- ${label} T${String(t).padStart(2, '0')}/S${String(s).padStart(2, '0')}: 00=${zeros} FF=${ff} 7F=${sevenf} other=${other}`);
  let line = '';
  for (let i = 0; i < 256; i++) { line += b[i].toString(16).padStart(2, '0') + ' '; if ((i + 1) % 32 === 0) { console.log(line); line = ''; } }
}
for (const [t, s] of [[5, 0], [5, 3], [6, 0], [6, 7], [13, 0], [19, 0], [19, 8], [34, 0], [3, 3]]) dump(t, s, '');
