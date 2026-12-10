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

// 2) P12：真表=盘面静态数据、全机无 RNG ⇒ 世界与 seed 无关（不同 seed 必须同局面）
const c = botGame(42, 1500);
assert.strictEqual(c.hash, a.hash, 'seed must not affect the world (P12 real tables, no RNG)');
assert.strictEqual(c.score, c.kills);

// 3) 被动局（P12 修订）：真表 + 实机 fin 长跑铁证（60M cycles 挂机不被刺、score=0 命=3）
//    ⇒ idle 不掉命；旧"被动必死"断言是 P6 替身表时代的臆造，随真表一并修正
{
  const w = Swash.makeWorld(3);
  for (let f = 0; f < 4000; f++) Swash.step(w, '');
  assert.strictEqual(w.state, 'playing', 'P12: idle must NOT die out (matches real-machine fin long-run)');
  assert.strictEqual(w.z.$09C2, 3, 'idle lives unchanged');
  assert.strictEqual(Swash.score(w), 0, 'idle player scores nothing');
}
// 4) 贴脸被刺×3 → over → 任意键重开（$16B0 → $1803 → $0ADF；配方同 flowsim 7/8）
{
  const w = Swash.makeWorld(3);
  for (let f = 0; f < 200; f++) Swash.step(w, '');
  assert.strictEqual(w.state, 'playing');
  for (let i = 0; i < 3 && w.state !== 'over'; i++) {
    for (let t = 0; t < 80 && w.state !== 'over'; t++) {
      w.z.$00E9 |= 0x80;                              // 右人形在场
      w.z.$08DE = Swash.APOSE.R_WIND;                 // pose=$11 → $1268 → $1281
      w.z.$08D0 = (w.z.$ED + 3) & 0xFF;               // $08D7=3 < 4 → $1340 被刺
      Swash.step(w, '');
    }
  }
  assert.strictEqual(w.state, 'over', '3 次贴脸被刺必须打空命数');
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