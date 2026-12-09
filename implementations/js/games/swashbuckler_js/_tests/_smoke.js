// _smoke.js — Swashbuckler 原型冒烟: 确定性 bot 对局 + 渲染不抛错
'use strict';
const Swash = require('../js/game.js');
const assert = require('assert');

function run(frames, seed) {
  const w = Swash.makeWorld(seed);
  let prevKey = '';
  const keys = [];
  for (let f = 0; f < frames; f++) {
    apply(w, keys[f - 1] || '');
    Swash.tick(w);
    if (w.state === 'boot') { keys[f] = 'N'; prevKey = ''; continue; } // boot 页按 N 跳过(确定性)
    if (f === 10 && w.state === 'title') { w.state = 'playing'; keys[f] = 'T'; prevKey = ''; continue; }
    if (w.state !== 'playing') { keys[f] = ''; prevKey = ''; continue; }
    const k = Swash.botKey(w);
    keys[f] = k !== prevKey ? k : '';
    prevKey = k === 'L' || k === 'M' || k === 'I' || k === 'J' ? k : prevKey;
  }
  const buf = new Uint8ClampedArray(280 * 192 * 4);
  Swash.render(w, buf);
  let h = 0;
  for (let i = 0; i < buf.length; i++) h = (h * 33 + buf[i]) >>> 0;
  return { score: w.score, kills: w.hitLog.reduce((a, x) => a + (x.killed || 0), 0), hash: h.toString(16) };
}
function apply(w, keys) {
  w.input = { left: false, right: false, turn: false, stabI: false, stabJ: false, stabL: false, stabM: false, key: '' };
  for (const k of keys) {
    if (k === 'A') w.input.left = true; else if (k === 'D') w.input.right = true; else if (k === 'S') w.input.turn = true;
    else if (k === 'I') w.input.stabI = true; else if (k === 'J') w.input.stabJ = true;
    else if (k === 'L') w.input.stabL = true; else if (k === 'M') w.input.stabM = true;
    else if (k === 'N') w.input.key = 'N';
    else if (k === 'T') w.state = w.state === 'title' ? 'playing' : w.state;
  }
}

const r1 = run(1000, 7);
const r2 = run(1000, 7);
assert.strictEqual(r1.hash, r2.hash, 'deterministic replay must match');
assert.ok(r1.kills >= 1, 'bot must land at least one kill (got ' + r1.kills + ')');
assert.ok(r1.score >= 100, 'score must reflect kills (score=' + r1.score + ')');
assert.ok(r1.hash, 'render hash must be non-empty');
console.log('PASS  score=%d kills=%d hash=%s', r1.score, r1.kills, r1.hash);
