// _fx.js — P19 命中呈现回归：视觉层必须“看得见”，且绝不能改模拟状态
// 口径：docs/P8_DYNAMIC.md §7.23；只断言 render/fx，不改 z/计分/hitLog/确定性。
'use strict';
const Swash = require('../js/game.js');
const assert = require('assert');
const Z = Swash.POSE, A = Swash.APOSE;
const buf = new Uint8ClampedArray(Swash.W * Swash.H * 4);

function live(seed) {
  const w = Swash.makeWorld(seed === undefined ? 11 : seed);
  w.input.key = 'N'; Swash.tick(w);
  w.anyPress = true; Swash.tick(w);
  w.cycles = 0; w.wait = 0;
  return w;
}
function freeze(w) { w.z.$09DA = 0; w.z.$09DB = 0; w.wait = 0; w.cycles = 0; return w; }
function press(w, ch) { if (ch) w.keyQueue.push(Swash.KEYMAP[ch]); Swash.tick(w); }
function face(w, right) { w.z.$E3 = (w.z.$E3 & ~0x40) | (right ? 0x40 : 0); }
function distR(w, d) { w.z.$08D0 = (w.z.$ED + d) & 0xFF; }
function distL(w, d) { w.z.$08D1 = (w.z.$ED - d) & 0xFF; }
function hash(w) { Swash.render(w, buf); return Swash.hash16(buf); }

// 1) 右人形击杀当 tick：命中火花 + 刺姿保持 + 右倒地残影同时出现
{
  const w = live(); freeze(w); face(w, true); w.z.$08DE = 0x12; distR(w, 8);
  const pos = w.z.$08D0;
  press(w, 'L');
  assert.ok(w.fx.hit, '命中帧必须有火花');
  assert.ok(w.fx.deathR, '人形击杀必须有右倒地残影');
  assert.strictEqual(w.fx.deathR.pos, pos, '残影钉在受击位置');
  assert.ok(w.fx.player, '命中帧必须保留玩家刺姿');
  assert.strictEqual(w.fx.player.pose, Z.THRUST_R, '保留的是本次刺姿');
  assert.strictEqual(w.fx.hit.age, 0, '当 tick 为最亮帧');
  assert.strictEqual(w.z.$08DE, A.R_DEAD2, '模拟仍按原机走到 DEAD2（FX 不改 z）');
  assert.strictEqual(Swash.score(w), 1, '一杀一分不变');
}

// 2) 倒地残影分段：age 0/1 = DEAD1（白→绿），age 2 起 = DEAD2（暗绿）
{
  const w = live(); freeze(w); face(w, true); w.z.$08DE = 0x12; distR(w, 8);
  press(w, 'L');
  w.wait = 5; w.fx.hit = null; w.fx.player = null;      // 只留倒地残影，隔离变量
  w.fx.deathR.age = 0; const h0 = hash(w);
  w.fx.deathR.age = 1; const h1 = hash(w);
  w.fx.deathR.age = 2; const h2 = hash(w);
  assert.notStrictEqual(h0, h1, 'DEAD1 白闪帧与绿帧必须不同');
  assert.notStrictEqual(h1, h2, 'DEAD1 → DEAD2 必须换姿势');
  assert.strictEqual(w.fx.deathR.age, 2);
}

// 3) 残影按 tick 老化：hit 3 tick、刺姿 2 tick、倒地 8 tick
{
  const w = live(); freeze(w); face(w, true); w.z.$08DE = 0x12; distR(w, 8);
  press(w, 'L');
  w.wait = 20;
  assert.strictEqual(w.fx.hit.age, 0);
  Swash.tick(w); assert.strictEqual(w.fx.hit.age, 1);
  Swash.tick(w); assert.strictEqual(w.fx.hit.age, 2);
  Swash.tick(w); assert.strictEqual(w.fx.hit, null, '火花 3 tick 后消失');
  assert.strictEqual(w.fx.player, null, '刺姿 2 tick 后消失');
  for (let i = 0; i < 8; i++) Swash.tick(w);
  assert.strictEqual(w.fx.deathR, null, '倒地残影 8 tick 后消失');
}

// 4) FX 零模拟改动：同一脚本，开/关 fx 的 z、分数、hitLog、wait 逐字段相同
{
  function run(withFx) {
    const w = live(); freeze(w); face(w, true); w.z.$08DE = 0x12; distR(w, 8);
    if (!withFx) w.fx = null;
    press(w, 'L');
    return { z: JSON.parse(JSON.stringify(w.z)), score: Swash.score(w), hitLog: JSON.stringify(w.hitLog),
      wait: w.wait, speed: w.speed, state: w.state, drawFrames: w.drawFrames };
  }
  assert.deepStrictEqual(run(true), run(false), '视觉层不得触碰任何模拟字段');
}

// 5) 低位生物只给命中火花，不生成人形倒地残影
{
  const r = live(); freeze(r); face(r, true); r.z.$09CE = 0x80; r.z.$08D2 = r.z.$ED + 6;
  press(r, 'M');
  assert.ok(r.fx.hit, '右低位命中要有火花');
  assert.strictEqual(r.fx.deathR, null);
  assert.strictEqual(r.fx.deathL, null);
  assert.strictEqual(r.fx.player, null, '低位命中不保留刺姿');
  const l = live(); freeze(l); face(l, false); l.z.$09CF = 0x80; l.z.$08D3 = l.z.$ED - 5;
  press(l, 'M');
  assert.ok(l.fx.hit, '左低位命中要有火花');
  assert.strictEqual(l.fx.deathR, null);
  assert.strictEqual(l.fx.deathL, null);
}

// 6) 新按键立即取消刺姿保持（不再“剑还举着”）
{
  const w = live(); freeze(w); face(w, true); w.z.$08DE = 0x12; distR(w, 8);
  press(w, 'L');
  assert.ok(w.fx.player);
  w.wait = 0; freeze(w);
  press(w, 'K');
  assert.strictEqual(w.fx.player, null, '有键 → 立即回到真实姿态');
}

// 7) 换回合（$180D）清空所有视觉残影
{
  const w = live(); freeze(w); face(w, true); w.z.$08DE = 0x12; distR(w, 8);
  press(w, 'L');
  assert.ok(w.fx.deathR);
  w.wait = 0; freeze(w); w.z.$00E9 = 0x80; w.z.$09CD = 0;
  w.z.$08DE = A.R_WIND; distR(w, 3);
  press(w, '');
  assert.strictEqual(w.z.$09C2, 2, '被刺掉命');
  assert.strictEqual(w.fx.hit, null, '$180D 清火花');
  assert.strictEqual(w.fx.deathR, null, '$180D 清右残影');
  assert.strictEqual(w.fx.deathL, null);
  assert.strictEqual(w.fx.player, null);
}

// 8) 命中帧确实进入画面（火花层不是死代码）
{
  const w = live(); freeze(w); face(w, true); w.z.$08DE = 0x12; distR(w, 8);
  press(w, 'L');
  const hHit = hash(w);
  w.fx.hit = null;
  const hNo = hash(w);
  assert.notStrictEqual(hHit, hNo, '命中火花必须改变渲染结果');
}

console.log('FX PASS  命中火花/刺姿保持/DEAD1→DEAD2 残影/零模拟改动/换回合清空 全绿');
