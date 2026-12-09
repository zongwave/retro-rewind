// _smoke.js — Swashbuckler P9 冒烟：ML 口径玩法引擎的确定性 + 计分口径 + 渲染非空
// 口径来源：docs/P8_DYNAMIC.md §7（$11F1 每杀 +1 分、$1B76 里程碑重开本回合、$1340 被刺掉命）
'use strict';
const Swash = require('../js/game.js');
const assert = require('assert');

// 1) bot 驱动的完整对局：同 seed 必须逐字节重放相同
function botGame(seed, frames) {
  const script = Swash.botRun(seed, frames);          // 反射式 bot 先跑一遍生成按键脚本
  return Swash.scriptRun(seed, frames, script);       // 再喂回引擎复现
}
const a = botGame(7, 1500);
const b = botGame(7, 1500);
assert.deepStrictEqual(a, b, 'same seed must replay identically');
assert.ok(a.kills >= 1, 'bot must land at least one kill (kills=' + a.kills + ')');
assert.strictEqual(a.score, a.kills, 'ML 口径：一杀一分（score=' + a.score + ' kills=' + a.kills + '）');
assert.ok(a.hash && a.hash !== '00000000', 'render hash must be non-empty');
assert.strictEqual(a.state, 'playing', 'bot 应能活到结尾（state=' + a.state + '）');

// 2) 不同 seed → 不同脚本 → 不同画面哈希（$1D00/$1E80 替身确实参与演化）
const c = botGame(42, 1500);
assert.notStrictEqual(c.hash, a.hash, 'different seeds must diverge');
assert.strictEqual(c.score, c.kills);

// 3) 被动局（一键不按）：必须被刺 → 掉命 → game over → 停在 over 等待按键
{
  const w = Swash.makeWorld(3);
  for (let f = 0; f < 4000 && w.state !== 'over'; f++) Swash.step(w, '');
  assert.strictEqual(w.state, 'over', 'idle player must die out');
  assert.strictEqual(w.z.$09C2, 0, 'lives must hit zero');
  assert.strictEqual(Swash.score(w), 0, 'idle player scores nothing');
  const before = w.frame;
  Swash.step(w, '');                                  // over 页无键：原地等待
  assert.strictEqual(w.state, 'over');
  assert.ok(w.frame > before);
}
// 4) over → 任意键重开（$16B0 → $1803 → $0ADF）：命数回 3、分数清零
{
  const w = Swash.makeWorld(3);
  for (let f = 0; f < 4000 && w.state !== 'over'; f++) Swash.step(w, '');
  Swash.step(w, 'K');
  assert.strictEqual(w.state, 'playing', 'any key restarts');
  assert.strictEqual(w.z.$09C2, 3);
  assert.strictEqual(Swash.score(w), 0);
}
// 5) 渲染在全流程各状态都不抛错且对局画面有像素
{
  const buf = new Uint8ClampedArray(Swash.W * Swash.H * 4);
  for (const st of ['boot', 'instr', 'title', 'playing']) {
    const w = Swash.makeWorld(5);
    w.state = st;
    Swash.render(w, buf);
    assert.ok(buf.length === Swash.W * Swash.H * 4);
  }
  const script = Swash.botRun(7, 400);
  const w = Swash.makeWorld(7);
  for (let f = 0; f < 400; f++) Swash.step(w, script[f]);
  Swash.render(w, buf);
  let lit = 0;
  for (let i = 0; i < buf.length; i += 4) if (buf[i] + buf[i + 1] > 120) lit++;
  assert.ok(lit > 200, 'playing frame must draw something (lit=' + lit + ')');
}
console.log('PASS  score=%d kills=%d rounds=%d hash=%s', a.score, a.kills, a.rounds, a.hash);