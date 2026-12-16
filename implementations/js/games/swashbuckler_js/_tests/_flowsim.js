// _flowsim.js — P9 玩法流程验收：逐条钉住 ML 铁证的因果关系（口径见 docs/P8_DYNAMIC.md §7）
// 与 _smoke.js 分工：smoke 管整局哈希确定性/计分口径，本文件管状态机与单点规则因果。
'use strict';
const Swash = require('../js/game.js');
const assert = require('assert');
const Z = Swash.POSE, A = Swash.APOSE;
const buf = new Uint8ClampedArray(Swash.W * Swash.H * 4);

function drawPx(w) {                                  // 渲染后统计亮点数（判"有没有画东西"）
  Swash.render(w, buf);
  let n = 0;
  for (let i = 0; i < buf.length; i += 4) if (buf[i] + buf[i + 1] > 120) n++;
  return n;
}
function live(seed) {                                  // boot → title → playing（走真实 $1800/$0ADF/$180D）
  const w = Swash.makeWorld(seed === undefined ? 11 : seed);
  w.input.key = 'N'; Swash.tick(w);
  w.anyPress = true; Swash.tick(w);
  w.cycles = 0; w.wait = 0;
  return w;
}
function freeze(w) {                                   // 关掉两个人形的节拍倒计时，方便单帧构造
  w.z.$09DA = 0; w.z.$09DB = 0; w.wait = 0; w.cycles = 0;
  return w;
}
function press(w, ch) { if (ch) w.keyQueue.push(Swash.KEYMAP[ch]); Swash.tick(w); }
function face(w, right) { w.z.$E3 = (w.z.$E3 & ~0x40) | (right ? 0x40 : 0); }
function distR(w, d) { w.z.$08D0 = (w.z.$ED + d) & 0xFF; }   // $08D7 = $08D0 - $ED
function distL(w, d) { w.z.$08D1 = (w.z.$ED - d) & 0xFF; }   // $08D8 = $ED - $08D1

// 1) boot 打字机流程：N 跳标题 / I 进说明 / 说明页任意键回标题
{
  const w = Swash.makeWorld(9);
  assert.strictEqual(w.state, 'boot');
  assert.strictEqual(drawPx(w), 0, 'boot 首帧 = 空白（打字机起点）');
  Swash.step(w, ''); Swash.step(w, '');
  assert.ok(drawPx(w) > 0, '打字机逐帧揭示文本');
  const t = Swash.makeWorld(9); t.input.key = 'N'; Swash.tick(t);
  assert.strictEqual(t.state, 'title', 'N → 标题页');
  const i = Swash.makeWorld(9); i.input.key = 'I'; Swash.tick(i);
  assert.strictEqual(i.state, 'instr', 'I → 说明页');
  i.anyPress = true; Swash.tick(i);
  assert.strictEqual(i.state, 'title', '说明页任意键 → 标题页');
  const c = Swash.makeWorld(9); c.anyPress = true; Swash.tick(c);   // 鼠标点击视作 N
  assert.strictEqual(c.state, 'title', '点击 = N');
}
// 2) 标题页任意键 → 新开局（$1800 → $0ADF：命 3 / 分 0 / 玩家回中间 / 右人形在场）
{
  const w = live();
  assert.strictEqual(w.state, 'playing');
  assert.strictEqual(w.z.$09C2, 3, '新开局 3 条命');
  assert.strictEqual(Swash.score(w), 0);
  assert.strictEqual(w.z.$ED, 0x10, '回合初始玩家位 $10');
  assert.strictEqual(w.z.$08D0, 0x20, '回合初始右人形位 $20');
  assert.strictEqual(w.z.$00E9, 0x80, '右人形在场');
  assert.strictEqual(w.z.$09CD, 0x00, '左人形初始不在场');
  assert.strictEqual(w.z.$09C3, 0xFF, 'L 键门禁打开');
  assert.strictEqual(w.z.$E3 & 0x40, 0x40, '开局面向右（$0B2C=$40）');
}
// 3) A/D 一步一格（原机无长按连发）、S 转身翻 $E3 bit6
{
  const w = live(); freeze(w);
  press(w, 'D'); assert.strictEqual(w.z.$ED, 0x11, 'D 右移一格');
  press(w, '');  assert.strictEqual(w.z.$ED, 0x11, '无键不连发（原机每键一步）');
  press(w, 'A'); assert.strictEqual(w.z.$ED, 0x10, 'A 左移一格');
  const f0 = w.z.$E3 & 0x40; press(w, 'S');
  assert.notStrictEqual(w.z.$E3 & 0x40, f0, 'S 翻面向位');
  assert.strictEqual(w.z.$E8, f0 ? Z.IDLE_L : Z.IDLE_R, 'S 落到该面待机姿态');
}
// 4) $09C3 门禁：L 平刺被封 → 退化成 J 背手（$0D16 → $0D22）
{
  const w = live(); freeze(w); face(w, true); w.z.$09C3 = 0;
  press(w, 'L');
  assert.strictEqual(w.z.$E8, Z.BACK_R, '面向右时 L 退化为 $0C');
  const w2 = live(); freeze(w2); face(w2, false); w2.z.$09C3 = 0;
  press(w2, 'L');
  assert.strictEqual(w2.z.$E8, Z.BACK_L, '面向左时 L 退化为 $03');
}
// 5) 击杀右人形（$10FF → $111B）：射程 9 内一刺必杀、$09C5++、随后 $1854 奇偶只派一个人形
{
  const w = live(); freeze(w); face(w, true); w.z.$08DE = 0x12; distR(w, 8);
  press(w, 'L');
  assert.strictEqual(Swash.score(w), 1, '一杀一分（$11F1）');
  assert.strictEqual(w.z.$09C5, 1, '右人形击杀计数 ++');
  assert.strictEqual(w.z.$09CD, 0x80, 'score=1 为奇 → $1854 只派左人形');
  assert.strictEqual(w.z.$00E9, 0x00, '同时右人形清场');
  // P26 修正：$0B43 左人形下限钳位（$BBE-$BC2 of golden $0B40 dump）——左人形从左侧边界以 $08D1=0
  // 进场，物理帧即被钳到 1（golden idle ZP f0 L08=0 → f1 L08=1 同款）。旧的 0 是缺钳位实现下的臆造。
  assert.strictEqual(w.z.$08D1, 1, '左人形从左侧边界进场并被 $0B43 钳到 1');
  assert.ok(w.hitLog.some(h => h.kill === 1));
}
// 6) 射程边界：$08D7=9 命中（$10FF `> 9` 才拒）、=10 落空、$11 起手时同距离变成对拼 $1186
{
  const hit = live(); freeze(hit); face(hit, true); hit.z.$08DE = 0x12; distR(hit, 9);
  press(hit, 'L');
  assert.strictEqual(Swash.score(hit), 1, '$08D7=9 仍在射程内');
  const miss = live(); freeze(miss); face(miss, true); miss.z.$08DE = 0x12; distR(miss, 10);
  press(miss, 'L');
  assert.strictEqual(Swash.score(miss), 0, '$08D7=10 空刺不加分');
  assert.strictEqual(miss.z.$00E9 & 0xC0, 0x80, '空刺后右人形仍在场');
  const parry = live(); freeze(parry); face(parry, true); parry.z.$08DE = A.R_WIND; distR(parry, 8);
  press(parry, 'L');
  assert.strictEqual(Swash.score(parry), 0, '对拼（$1186）不加分');
  assert.strictEqual(parry.z.$09C2, 3, '对拼不掉命');
  assert.strictEqual(parry.z.$09CB, 1, '$09CB=1 → $1198 立刻返回（首碰不进快循环）');
}
// 6b) P11 实断：$1186/$13BB 深路径 —— 玩家保持刺姿 + 敌人持续起手 ⇒ 连续对拼（$09CB≥2）
//     深路径 = 击退 + $143B 快循环（不画帧、至 $4E 回绕）+ $0C1B 本帧收尾；左路循环里会被刺 = 真实代价
{
  const w = live(); freeze(w); face(w, true); w.z.$08DE = A.R_WIND; distR(w, 8);
  press(w, 'L');
  assert.strictEqual(w.z.$09CB, 1, '首碰走 $1198 浅路径立刻返回');
  freeze(w); w.z.$08DE = A.R_WIND; distR(w, 8); w.z.$09C5 = 9;
  press(w, '');
  assert.strictEqual(w.z.$09CB, 2, '第二碰过 $1198/$119E 进深路径');
  assert.ok(w.wait >= 1, '$143B 快循环 256 轮只记几百 cycles/轮 ⇒ 折算成 wait 空转帧（不画帧）');
  assert.strictEqual(Swash.score(w), 0, '对拼不加分');
  const v = live(); freeze(v); face(v, false); v.z.$09CD = 0x80; v.z.$09D1 = 0x18; distL(v, 9);
  press(v, 'L');
  assert.strictEqual(v.z.$09CB, 1, '左路空刺 $13BB 首碰浅返回（$13C7 击退仍生效）');
  assert.strictEqual(v.z.$08D1, (v.z.$ED - 10) & 0xFF, '$13C7 DEC $08D1：浅路径也击退左人形一步');
  freeze(v); v.z.$09C5 = 9;
  press(v, '');
  assert.strictEqual(v.z.$09CB, 2, '左路深路径进 $13E1 快循环');
  assert.ok(v.wait >= 1, '$13E6 JSR $143B 折算同上');
  assert.strictEqual(v.z.$09C2, 2, 'P11 实断：循环期间左人形出招命中 ⇒ 空刺顿帧有真实代价（旧注释「无效果」作废）');
}
// 6c) P11b 实断：$1854 双开 → $1A78 出生间距分档（INC $08D0/DEC $08D1 成对数，逐字节）
//     档位 5-7→6 对 / 8-$0B→5 / $0C-$0F→4 / $10-$13→3 / ≥$14→2；<5 保持默认边位
{
  const w = live(); freeze(w); face(w, false);
  w.z.$00E9 = 0x00; w.z.$09CD = 0x80; w.z.$09D1 = 0x18;   // 只左人形在场
  w.z.$09C5 = 7; w.z.$09C0 = 0x16;                         // 击杀数走 5-7 档；分数避开里程碑
  w.z.$08D0 = 0x20; distL(w, 5);
  press(w, 'L');                                           // 射程 8 内击杀左人形 → $114F → $1854 双开
  assert.strictEqual(w.z.$00E9 & 0x80, 0x80, '双开：右人形旗 $00E9 置位（$1898）');
  assert.strictEqual(w.z.$09CD & 0x80, 0x80, '双开：左人形旗 $09CD 置位');
  // P26 修正：L 起刺帧 $0A8F → $0B43 先做上限钳位 $08D0 $20→$1E，级联才从 $1E 起 +6 ⇒ $24
  // （旧 0x26 是缺上限钳位时期产物；$0B43 反汇编 B9F-BA8 实证）
  assert.strictEqual(w.z.$08D0, 0x24, '$09C5=7 → 6 对外推：钳位后 $1E 起 +6 = $24（$1A92 级联）');
  assert.strictEqual(w.z.$08D1, (0x0B - 6) & 0xFF, '$08D1 同退 6 步（8 位回绕口径）');
  const v = live(); freeze(v); face(v, false);
  v.z.$00E9 = 0x00; v.z.$09CD = 0x80; v.z.$09D1 = 0x18;
  v.z.$09C5 = 0x15; v.z.$09C0 = 0x25;                      // ≥$14 档
  v.z.$08D0 = 0x20; distL(v, 5);
  press(v, 'L');
  // P26 同上：起刺帧先钳 $20→$1E，2 对级联 +2 ⇒ $20
  assert.strictEqual(v.z.$08D0, 0x20, '$09C5=0x15 → 钳位后 2 对外推 = $1E+2 = $20');
}
// 7) 被刺（$1281 d<4 → $1340）：命 -1、L 键门禁关（$135C=$80）、$180D 重开本回合而非结束
{
  const w = live(); freeze(w); w.z.$08DE = A.R_WIND; distR(w, 3);
  press(w, '');
  assert.strictEqual(w.z.$09C2, 2, '被刺掉一条命');
  assert.strictEqual(w.z.$09C3, 0x80, '$135C 关 L 键门禁');
  assert.strictEqual(w.state, 'playing', '被刺只重开本回合');
  assert.strictEqual(w.z.$ED, 0x10, '$180D 玩家回中间');
  assert.strictEqual(w.z.$08D0, 0x20, '$180D 右人形回 $20');
  assert.strictEqual(Swash.score(w), 0, '$180D 不清分数');
  assert.ok(w.hitLog.some(h => h.round === 1));
}
// 8) 命数归零（$136B → $09DE=0 → $1848）：本局结束 → over
{
  const w = live(); freeze(w); w.z.$09C2 = 1; w.z.$08DE = A.R_WIND; distR(w, 3);
  press(w, '');
  assert.strictEqual(w.state, 'over', '命尽 → game over');
  assert.strictEqual(w.z.$09DE, 0);
}
// 9) $114F 送命：分数 $09C0 从 $16 加到 $17 → 命 +1
{
  const w = live(); freeze(w); face(w, true); w.z.$09C0 = 0x16; w.z.$08DE = 0x12; distR(w, 8);
  press(w, 'L');
  assert.strictEqual(Swash.score(w), 0x17);
  assert.strictEqual(w.z.$09C2, 4, '$115A 分数踩到 $17 → 送一条命');
}
// 10) $1B76 里程碑：分数踩到 $21 → 改速度参数 + 立刻重开本回合（不清分/命）
{
  const w = live(); freeze(w); face(w, true); w.z.$09C0 = 0x20; w.z.$08DE = 0x12; distR(w, 8);
  press(w, 'L');
  assert.strictEqual(Swash.score(w), 0x21, '里程碑保留并落在 $21');
  assert.strictEqual(w.speed, 0x1F, '$1B8F 第二档速度参数 $1F');
  assert.strictEqual(w.z.$ED, 0x10, '$1BD4 → $180D 重开本回合');
  assert.strictEqual(w.z.$08D0, 0x20);
  assert.strictEqual(w.z.$09C2, 3, '里程碑不掉命');
  assert.strictEqual(w.z.$00E9 & 0x40, 0x00, '里程碑走 $1BD4 早退，不走击杀收尾');
}
// 11) 右低位生物：M'（$0B）射程 6 内击杀并加分（$165D）
{
  const w = live(); freeze(w); face(w, true); w.z.$09CE = 0x80; w.z.$08D2 = w.z.$ED + 6;
  press(w, 'M');
  assert.strictEqual(Swash.score(w), 1, '$166F 击杀加分');
  assert.strictEqual(w.z.$09CE, 0, '击杀后撤出场');
  assert.strictEqual(w.z.$08D2, 0x23, '$1676 复位出场位');
}
// 12) 左低位生物：M（$05）面向左移除它，但不加分（$1680）
{
  const w = live(); freeze(w); face(w, false); w.z.$09CF = 0x80; w.z.$08D3 = w.z.$ED - 5;  // ????? $0A8F ?? ? ?????????????
  press(w, 'M');
  assert.strictEqual(Swash.score(w), 0, '$1680 分支不计分');
  assert.strictEqual(w.z.$09CF, 0, '左低位生物被移除');
  assert.strictEqual(w.z.$09C2, 3);
}
// 13) $154A：左低位生物贴脸打掉 L 键并计数，累计满 4 次才吃刺
{
  const w = live(); freeze(w); w.z.$00E9 = 0; w.z.$09CF = 0x80; w.z.$08D3 = w.z.$ED - 4; w.z.$09DF = 3;
  press(w, '');
  assert.strictEqual(w.z.$09C2, 2, '第 4 次贴脸 → $1574 → $1340 被刺');
  assert.strictEqual(w.z.$09DF, 0, '$1351 清贴脸计数');
  assert.strictEqual(w.z.$09C3, 0x80, '被刺后 L 键门禁重新打开前为 $80');
}
// 14) 击杀后的 $11C7 停顿折算成空转帧：空转帧里既不读键也不推进 $4E（原机阻塞在 $0303）
{
  const w = live(); freeze(w); face(w, true); w.z.$08DE = 0x12; distR(w, 8);
  press(w, 'L');
  assert.ok(w.wait >= 1, '击杀停顿应折算出空转帧（wait=' + w.wait + '）');
  const e4 = w.z.$4E;
  w.keyQueue.push(Swash.KEYMAP.D);
  Swash.tick(w);
  assert.strictEqual(w.keyQueue.length, 1, '空转帧不读键');
  assert.strictEqual(w.z.$4E, e4, '空转帧不推进脚本索引');
}
// 15) 渲染：对局画面有精灵、HUD 有分数文本（不同分数渲染哈希不同）
{
  const w = live();
  const h0 = (() => { Swash.render(w, buf); return Swash.hash16(buf); })();
  w.z.$09C0 = 0x09;
  const h1 = (() => { Swash.render(w, buf); return Swash.hash16(buf); })();
  assert.notStrictEqual(h0, h1, 'HUD 分数进入渲染');
  assert.ok(drawPx(w) > 200, '对局画面有内容');
}
// 16) P15 质量项：攻击姿态衰减——出招后松键，不再留下"挂机地雷"（原机攻击姿态永不过期）
{
  const w = live(); freeze(w); face(w, true); w.z.$08DE = 0x12; distR(w, 14);
  press(w, 'L');
  assert.strictEqual(w.z.$E8, Z.THRUST_R, '出招即刺姿');
  for (let i = 0; i < 9; i++) { freeze(w); distR(w, 14); Swash.tick(w); }   // 9 帧无键
  assert.strictEqual(w.z.$E8, Z.IDLE_R, 'POSE_HOLD 帧无键 → 自动回落待机');
  w.z.$08DE = 0x12; distR(w, 9);
  freeze(w); Swash.tick(w);
  assert.strictEqual(Swash.score(w), 0, '衰减后敌人走进射程不再被空砍（旧行为=必杀）');
  assert.strictEqual(w.z.$00E9 & 0xC0, 0x80, '衰减不误杀：右人形仍在场');
  const w2 = live(); freeze(w2); face(w2, true); w2.z.$08DE = 0x12; distR(w2, 14);
  press(w2, 'L');
  for (let i = 0; i < 3; i++) { freeze(w2); distR(w2, 12); Swash.tick(w2); }
  distR(w2, 9); freeze(w2); w2.keyQueue.push(Swash.KEYMAP.L); Swash.tick(w2);
  assert.strictEqual(Swash.score(w2), 1, '衰减窗口内正常出招仍即时必杀（手感不变）');
}
// 17) P40 长枪兵(≥20胜皮肤) + 蝎子(≥30胜左低位)：入场/交替/击杀计数/HGR 皮肤
{
  // 17a 入场：$19D5→$1A36 左低位，高分换蝎子、低分仍犬；
  //     spawn 先设 A 帧，同一 tick 的 $14C2 立即翻到 B 帧并推进一格（both 实测）。
  const hi = live(); freeze(hi);
  hi.z.$09C5 = 5; hi.z.$09C0 = 0x1E;                 // score 30 → 蝎子分支
  press(hi, '');
  assert.strictEqual(hi.z.$09CF, 0x80, '蝎子入左低位场');
  assert.strictEqual(hi.z.$09D3, A.SCORP_B, 'spawn 设 SCORP_A 后同 tick $14C2 翻到 B');
  assert.strictEqual(hi.z.$08D3, 1, '蝎子位置推进一格');
  const lo = live(); freeze(lo);
  lo.z.$09C5 = 5; lo.z.$09C0 = 0x05;                 // score 5 < 30 → 犬分支
  press(lo, '');
  assert.strictEqual(lo.z.$09D3, A.LLOW_B, '低分 spawn 仍翻到犬 B 帧');
  assert.strictEqual(lo.z.$08D3, 1, '犬位置推进一格');
}
// 17b $14C2 孤立交替：$00E9=0 清右人形、$4E=0xFF 防脚本副作用、$08D3 离 $ED 8 格避开 $154A。
//   A→B 自增推进；B→A 早退（位置不动）。蝎子/犬两条路径同构。
{
  const w = live(); freeze(w);
  w.z.$00E9 = 0; w.z.$09CF = 0x80; w.z.$09C0 = 0x1E; w.z.$4E = 0xFF;
  w.z.$08D3 = w.z.$ED - 8; w.z.$08DA = 8; w.z.$09D3 = A.SCORP_A;
  press(w, '');
  assert.strictEqual(w.z.$09D3, A.SCORP_B, '蝎子 A 帧 → B 帧');
  assert.strictEqual(w.z.$08D3, w.z.$ED - 7, '蝎子推进一格');
  press(w, '');
  assert.strictEqual(w.z.$09D3, A.SCORP_A, '蝎子 B 帧 → A 帧');
  assert.strictEqual(w.z.$08D3, w.z.$ED - 7, 'B→A 早退，推进不变');
  const d = live(); freeze(d);
  d.z.$00E9 = 0; d.z.$09CF = 0x80; d.z.$09C0 = 0x05; d.z.$4E = 0xFF;
  d.z.$08D3 = d.z.$ED - 8; d.z.$08DA = 8; d.z.$09D3 = A.LLOW_A;
  press(d, '');
  assert.strictEqual(d.z.$09D3, A.LLOW_B, '犬 A 帧 → B 帧');
  assert.strictEqual(d.z.$08D3, d.z.$ED - 7, '犬推进一格');
  press(d, '');
  assert.strictEqual(d.z.$09D3, A.LLOW_A, '犬 B 帧 → A 帧');
  assert.strictEqual(d.z.$08D3, d.z.$ED - 7, '犬 B→A 早退，推进不变');
}
// 17c $1680 击杀计数：按 $09D3 分蝎/犬（§1680 不加分），击杀后撤场
{
  const s = live(); freeze(s);
  face(s, false); s.z.$09CF = 0x80; s.z.$09C0 = 0x1E;
  s.z.$09D3 = A.SCORP_A; s.z.$08D3 = s.z.$ED - 3; s.z.$08DA = 3;
  press(s, 'M');
  assert.strictEqual(s.lowKills.scorp, 1, '蝎子计 scorp');
  assert.strictEqual(s.lowKills.dog, 0, '蝎子不计 dog');
  assert.strictEqual(Swash.score(s), 0x1E, '左低位击杀不加分');
  assert.strictEqual(s.z.$09CF, 0, '击杀后撤场');
  const d = live(); freeze(d);
  face(d, false); d.z.$09CF = 0x80; d.z.$09C0 = 0x05;
  d.z.$09D3 = A.LLOW_A; d.z.$08D3 = d.z.$ED - 3; d.z.$08DA = 3;
  press(d, 'M');
  assert.strictEqual(d.lowKills.dog, 1, '犬计 dog');
  assert.strictEqual(d.lowKills.scorp, 0, '犬不计 scorp');
  assert.strictEqual(Swash.score(d), 0x05, '犬击杀也不加分');
}
// 17d 渲染层长枪兵皮肤（纯渲染替换，sim 仍 $08DE=$11）：score≥20 守卫姿态画 pose 22。
//   HGR page1 仅右人形 bbox 内 159 差异字节，bbox 外 0（实测 pose22 rows 80..123 × byte cols 32..39）。
{
  const hi = (() => {
    const w = live(); freeze(w);
    w.z.$08DE = 0x11; w.z.$08D0 = 0x20; w.z.$00E9 = 0x80; w.z.$09C0 = 0x14;  // score 20 ≥ SPEAR_AT
    return Swash.renderHires(w);
  })();
  const lo = (() => {
    const w = live(); freeze(w);
    w.z.$08DE = 0x11; w.z.$08D0 = 0x20; w.z.$00E9 = 0x80; w.z.$09C0 = 0;     // score 0 < SPEAR_AT
    return Swash.renderHires(w);
  })();
  let diff = 0, out = 0;
  for (let y = 0; y < 192; y++) for (let c = 0; c < 40; c++) {
    const off = (y & 7) * 0x400 + ((y >> 3) & 7) * 0x80 + (y >> 6) * 0x28 + c;
    if (hi[off] !== lo[off]) {
      diff++;
      if (y < 80 || y > 123 || c < 32 || c > 39) out++;
    }
  }
  assert.strictEqual(diff, 159, '长枪皮肤替换的 HGR 差异字节数');
  assert.strictEqual(out, 0, '差异全部落在 pose22 包围盒（rows80..123 × cols32..39）内');
}

console.log('FLOWSIM PASS  boot/title/A-D-S/L 门禁/击杀/射程/对拼深浅/出生分档/被刺/送命/里程碑/低位生物/空转帧/HUD/P15 姿态衰减/P40 长枪兵+蝎子 全绿');
