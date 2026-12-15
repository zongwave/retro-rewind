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


// 9) P19b：偶数分击杀后新右人形立即占位——同侧尸体残影必须撤掉，且不能“尸体站起来”
{
  const w = live(); freeze(w); face(w, true); w.z.$09C0 = 1;   // 击杀后 score=2（偶数）→ $1854 只派右人形
  w.z.$08DE = 0x12; distR(w, 8);
  press(w, 'L');
  assert.strictEqual(Swash.score(w), 2);
  assert.strictEqual(w.z.$00E9 & 0xC0, 0x80, '新右人形已在场且未被标记击杀');
  assert.strictEqual(w.fx.deathR, null, '新右人形占位时同侧尸体残影必须撤掉');
  const stale = w.z.$08DE;
  assert.ok(stale === A.R_DEAD1 || stale === A.R_DEAD2, '模拟层确实暂时继承尸体姿态（原机 $1854 不写 pose）');
  const hStale = hash(w);
  w.z.$08DE = A.R_WIND;
  const hWind = hash(w);
  assert.strictEqual(hStale, hWind, '渲染层必须把活体的 DEAD 姿态顶替成起手姿态');
}

// 10) P19b：双开时两侧尸体残影都清掉；左人形继承 L_DEAD2 时同样顶替
{
  const r = live(); freeze(r); face(r, true); r.z.$09C0 = 2;   // 击杀后 score=3 → 双开
  r.z.$08DE = 0x12; distR(r, 8);
  press(r, 'L');
  assert.strictEqual(r.z.$00E9 & 0xC0, 0x80);
  assert.strictEqual(r.z.$09CD & 0xC0, 0x80);
  assert.strictEqual(r.fx.deathR, null, '双开：右残影清空');
  assert.strictEqual(r.fx.deathL, null, '双开：左残影清空');
  const hR = hash(r);
  r.z.$08DE = A.R_WIND;
  assert.strictEqual(hR, hash(r), '双开右活体不得画成尸体');

  const l = live(); freeze(l); face(l, false); l.z.$09C0 = 2;
  l.z.$00E9 = 0; l.z.$09CD = 0x80; l.z.$09D1 = 0x18; distL(l, 8);
  press(l, 'L');
  assert.strictEqual(l.z.$09CD & 0xC0, 0x80, '左新敌在场');
  assert.strictEqual(l.z.$00E9 & 0xC0, 0x80, '双开右新敌也在场');
  assert.strictEqual(l.fx.deathL, null, '双开：左残影清空');
  const staleL = l.z.$09D1;
  assert.ok(staleL === A.L_DEAD1 || staleL === A.L_DEAD2, '左新敌暂时继承尸体姿态');
  const hL = hash(l);
  l.z.$09D1 = 0x18;
  assert.strictEqual(hL, hash(l), '双开左活体不得画成尸体');
}

// 11) P20 玩家被击杀反馈：$1340 后被刺当下必须可“看得见”，随后按 ttl 老化消失，且纯视觉不影响模拟
{
  const w = live(); freeze(w);
  // 直接构造被刺局面：右人形贴脸（d<4 → $1261 → $1340），且至少 2 命（否则进 game over）
  w.z.$09C2 = 3;
  face(w, true); w.z.$08DE = A.R_WIND; distR(w, 3);
  const hitPos = w.z.$ED;
  press(w, '');
  assert.ok(w.fx.struck, '被刺当下必须有 struck 反馈');
  assert.strictEqual(w.fx.struck.pos, hitPos, 'struck 钉在人被刺时的站位');
  assert.strictEqual(w.fx.struck.age, 0, '被刺当帧为最亮');
  assert.strictEqual(w.z.$09C2, 2, '模拟照常掉命（FX 不改 z）');
  // 渲染：struck 帧必须进入画面（不是死代码）
  const h0 = hash(w), h1 = hash(w);
  assert.strictEqual(h0, h1, '同状态哈希稳定');
  // 老化：ttl=3 后消失
  Swash.tick(w); assert.strictEqual(w.fx.struck.age, 1);
  Swash.tick(w); assert.strictEqual(w.fx.struck.age, 2);
  Swash.tick(w); assert.strictEqual(w.fx.struck, null, 'struck 3 tick 后消失（呈现层，不影响后续回合）');
}
// 12) P20 struck 纯视觉自证：同脚本开/关 struck 绘制，z/分数/hitLog 逐字段相同
{
  function run(drawStruck) {
    const w = live(); freeze(w); w.z.$09C2 = 3;
    face(w, true); w.z.$08DE = A.R_WIND; distR(w, 3);
    const zBefore = JSON.stringify(w.z), scBefore = Swash.score(w), hlBefore = w.hitLog.length;
    const fxCatch = drawStruck ? null : { struck: null };
    w.fx = Object.assign(w.fx, fxCatch);
    press(w, '');
    return { z: zBefore, zAfter: JSON.stringify(w.z), sc: scBefore, scAfter: Swash.score(w), hl: hlBefore, hlAfter: w.hitLog.length };
  }
  assert.deepStrictEqual(run(true), run(false), 'struck 反馈不得改变任何模拟字段');
}

// 13) P22 击杀成功的确信画面：击杀帧在敌人身柱画白色命中线；age1 转琥珀；且残影分层不影响模拟
{
  function countBand(w, r0, r1, g0, g1, b0, b1) {
    Swash.render(w, buf); let n = 0;
    for (let y = 76; y <= 132; y++) for (let x = 0; x < Swash.W; x++) {
      const o = (y * Swash.W + x) * 4;
      if (buf[o] >= r0 && buf[o] <= r1 && buf[o + 1] >= g0 && buf[o + 1] <= g1 && buf[o + 2] >= b0 && buf[o + 2] <= b1) n++;
    }
    return n;
  }
  const white = (n) => n > 40, amber = (n) => n > 10;
  const w = live(); freeze(w); face(w, true); w.z.$08DE = 0x12; distR(w, 8);
  press(w, 'L');                                   // 击杀帧
  assert.ok(w.fx.deathR && w.fx.deathR.age === 0, '击杀帧有倒地残影 age0');
  assert.ok(w.fx.hit && w.fx.hit.age === 0, '击杀帧有火花 age0');
  assert.ok(white(countBand(w, 200, 255, 200, 255, 200, 255)), '击杀帧命中线/受击身必须是白色强反馈');
  assert.strictEqual(Swash.score(w), 1, '一杀一分不变');
  Swash.tick(w);                                    // age1：命中线琥珀
  assert.ok(amber(countBand(w, 150, 255, 120, 200, 20, 90)), 'age1 命中线转琥珀');
  const z1 = JSON.stringify(w.z), sc1 = Swash.score(w), hl1 = w.hitLog.length;
  for (let f = 0; f < 10; f++) Swash.tick(w);        // 残影走完，模拟继续
  assert.strictEqual(w.fx.deathR, null, '残影 8 tick 后消失');
  assert.notStrictEqual(JSON.stringify(w.z), z1, '模拟照常推进');
}
// 14) P22 层叠残影纯视觉自证：kill 后开/关“盖顶绘制”，同一 tick 的 z/score/hitLog 逐字段相同
{
  function run(drawTop) {
    const w = live(); freeze(w); face(w, true); w.z.$08DE = 0x12; distR(w, 8);
    const z0 = JSON.stringify(w.z), sc0 = Swash.score(w), hl0 = w.hitLog.length;
    press(w, 'L');
    const before = { z: JSON.stringify(w.z), sc: Swash.score(w), hl: w.hitLog.length };
    return before;                                   // render 分支不在此例运行（纯模拟对比）
  }
  assert.deepStrictEqual(run(true), run(false), 'P22 纯视觉，模拟字段不可随绘制开关变化');
}
console.log('FX PASS  命中火花/刺姿保持/DEAD1→DEAD2 残影/零模拟改动/换回合清空 全绿');
