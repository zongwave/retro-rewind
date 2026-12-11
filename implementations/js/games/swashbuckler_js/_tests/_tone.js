// _tone.js - Swashbuckler audio hook: tone(n) must fire w.onTone(n) (5xBELL + 2xBELL on strike)
// game.js stays deterministic (burn untouched); the hook is a browser-only side channel.
'use strict';
const Swash = require('../js/game.js');
const assert = require('assert');

// force the $1340 strike path and collect the BELL bursts it emits
const hits = [];
const w = Swash.makeWorld(3);
w.onTone = function (n) { hits.push(n); };
for (let f = 0; f < 400 && hits.length < 2; f++) {
  w.z.$00E9 |= 0x80;                               // right humanoid on field
  w.z.$08DE = Swash.APOSE.R_WIND;                  // pose $11 -> $1268 -> $1281
  w.z.$08D0 = (w.z.$ED + 3) & 0xFF;                // close enough -> $1340 struck
  Swash.step(w, '');
}
assert.ok(hits.length >= 2, 'strike must emit at least two BELL bursts (got ' + JSON.stringify(hits) + ')');
hits.forEach(function (n, i) {
  if (i % 2 === 0) assert.strictEqual(n, 5, 'burst[0] of a strike pair must be 5');
  else assert.strictEqual(n, 2, 'burst[1] of a strike pair must be 2');
});
console.log('PASS  onTone bursts =', JSON.stringify(hits));