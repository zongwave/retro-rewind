"use strict";
// _autoplay.js — P37 自动游戏功能（菜单空闲 → bot 自动游玩）引擎层验收：
//   ① AUTO_MENU_IDLE_MS 同源常量口径（index.html 消费同一值，防双处漂移）；
//   ② 菜单态判定 isMenuState（只认等待输入的四态，playing 绝不抢）；
//   ③ botAct 逐菜单推进链路 boot→title→playing / instr→title / over→restart；
//   ④ 全链路自动游玩长跑：零人工输入，仅靠 botAct 每帧决策，持续游玩 + 零掉命 + score==kills。
// 口径：playing 决策 == botKey/press（与 _bot.js 完全同一路径）；本测试只叠加“菜单自动推进”。
const Swash = require("../js/game.js");
const assert = require("assert");

// 1) 同源常量（“若干秒”的数值口径钉在这，浏览器 UI 从引擎读同一值）
assert.ok(Number.isInteger(Swash.AUTO_MENU_IDLE_MS) && Swash.AUTO_MENU_IDLE_MS >= 1000,
  "AUTO_MENU_IDLE_MS 应为正整数毫秒：got " + Swash.AUTO_MENU_IDLE_MS);
assert.strictEqual(Swash.AUTO_MENU_IDLE_MS, 5000, "默认 5 秒");

// 2) 菜单态判定：只有非对局等待态算“菜单”
for (const st of ["boot", "instr", "title", "over"]) {
  const w = Swash.makeWorld(1); w.state = st;
  assert.strictEqual(Swash.isMenuState(w), true, st + " 是菜单态");
}
{
  const w = Swash.makeWorld(1); w.state = "playing";
  assert.strictEqual(Swash.isMenuState(w), false, "对局中不是菜单态（不抢控制）");
  w.state = "??";
  assert.strictEqual(Swash.isMenuState(w), false, "未知态不算菜单");
  assert.deepStrictEqual([...Swash.MENU_STATES].sort(), ["boot", "instr", "over", "title"],
    "MENU_STATES 全集枚举");
}

// 3) botAct 菜单推进链路：boot --发 N--> title --anyPress--> playing
{
  const w = Swash.makeWorld(1);
  assert.strictEqual(w.state, "boot");
  assert.strictEqual(Swash.botAct(w), "boot:N");
  assert.strictEqual(w.input.key, "N", "boot 决策落 input.key='N'");
  Swash.tick(w);
  assert.strictEqual(w.state, "title", "boot 发 N 后进 title");
  assert.strictEqual(Swash.botAct(w), "title:anyPress");
  Swash.tick(w);
  assert.strictEqual(w.state, "playing", "title 任意键后开局");
}
// 4) instr → title（instr 页“TYPE A KEY WHEN YOU ARE READY”）
{
  const w = Swash.makeWorld(1); w.state = "instr";
  assert.strictEqual(Swash.botAct(w), "instr:anyPress");
  Swash.tick(w);
  assert.strictEqual(w.state, "title", "instr 任意键回 title");
}
// 5) over → restart 新一局（局末死等 PRESS ANY KEY）
{
  const w = Swash.makeWorld(1); w.state = "over";
  Swash.botAct(w); Swash.tick(w);
  assert.strictEqual(w.state, "playing", "over 任意键重开");
  assert.strictEqual(w.z.$09C2, 3, "重开后命数复位 3");
}
// 6) playing 决策路径：每次返回合法键摘要且压入队列（同 _bot 路径不加塞物价）
{
  const w = Swash.makeWorld(1); w.state = "playing";
  for (let f = 0; f < 300; f++) {
    const r = Swash.botAct(w);
    assert.ok(/^playing:[A-Z]$/.test(r), "playing 决策摘要形态 (got " + r + ")");
    Swash.tick(w);
  }
  assert.strictEqual(w.state, "playing", "bot 300 帧仍在玩");
}
// 7) 全链路自动游玩长跑：boot 起手、零人工输入，仅靠 botAct 打满 12000 帧
//    （含命数不退让断言：bot 视角与 _bot.js 同路径 ⇒ 必零掉命；score==kills 一杀一分）
{
  const w = Swash.makeWorld(7);
  let peakLives = 3, minLives = 99, lossAt = -1;
  for (let f = 0; f < 12000; f++) {
    Swash.botAct(w);
    Swash.tick(w);
    if (w.z.$09C2 > peakLives) peakLives = w.z.$09C2;
    if (w.z.$09C2 < peakLives) {
      if (lossAt < 0) lossAt = f + 1;
      peakLives = w.z.$09C2;
    }
    if (w.z.$09C2 < minLives) minLives = w.z.$09C2;
  }
  assert.ok(minLives >= 0, "命数永不为负");
  assert.strictEqual(lossAt, -1, "bot 自动游玩不得掉命（skip _bot 已证明的路径，此处复核），lost@" + lossAt);
  assert.strictEqual(Swash.score(w), w.hitLog.filter(h => h.kill).length, "ML 口径一杀一分（score==kills）");
  assert.strictEqual(w.state, "playing", "自动游玩 12000 帧仍在玩");
}
console.log("PASS  autoplay: 菜单空闲自动 bot 链路（AUTO_MENU_IDLE_MS=" + Swash.AUTO_MENU_IDLE_MS + "ms, 8 项断言全过）");
