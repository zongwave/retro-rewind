// _flowsim.js — 浏览器路径流程验收:index.html 的 keydown 语义(anyPress 边沿 + input.key 透传)
// 驱动 boot→instr→title→playing 全链,以及 P6 推断机制(起手/格挡/突刺/OGRE 多刺/restart)。
// 与 _smoke.js 分工:smoke 管对局哈希确定性,本文件管状态机与新机制因果。
'use strict';
const Swash = require('../js/game.js');
const assert = require('assert');
const buf = new Uint8ClampedArray(Swash.W * Swash.H * 4);

function mk() { const w = Swash.makeWorld(11); w.spawnTimer = 99999; return w; } // 关随机刷怪,手工构造
function pressKey(w, k) { w.anyPress = true; w.input.key = k; }            // 模拟 index.html keydown
function tickN(w, n) { for (let i = 0; i < n; i++) Swash.tick(w); }
function stab(w, k) { w.pendingKey = k; Swash.tick(w); }
function drawPx(w) { Swash.render(w, buf); let n = 0; for (let i = 0; i < buf.length; i += 4) if (buf[i] > 60) n++; return n; }
function putEnemy(w, name, x, extra) {
  const t = Swash.ENEMY_TYPES.find(t => t.name === name);
  w.enemies.push(Object.assign({ type: t, x, y: Swash.BAND_Y[t.band], face: x > w.player.x ? -1 : 1, speed: 0, hp: t.hp || 1, windup: 0, stun: 0 }, extra || {}));
}

// 1) boot 流程:N 跳 / I 进说明 / 鼠标 anyPress 视作 N
{
  const w = mk(); assert.strictEqual(w.state, 'boot');
  pressKey(w, 'N'); Swash.tick(w); assert.strictEqual(w.state, 'title', 'N skips to title');
  const w2 = mk(); pressKey(w2, 'I'); Swash.tick(w2); assert.strictEqual(w2.state, 'instr');
  w2.input = Object.assign({}, w2.input, { key: '' }); w2.anyPress = false;
  pressKey(w2, 'Q'); Swash.tick(w2); assert.strictEqual(w2.state, 'title', 'any key leaves instr');
  const w3 = mk(); w3.anyPress = true; Swash.tick(w3); assert.strictEqual(w3.state, 'title', 'click=N skip');
  const w4 = mk();
  assert.strictEqual(drawPx(w4), 0);      // boot 首帧=空白(打字机起点,原机行为)
  tickN(w4, 60);
  assert.ok(drawPx(w4) > 100,             // 60 帧后已打出可见文本
    'boot typewriter reveals text');
}
// 2) title→playing(anyPress)
{
  const w = mk(); w.state = 'title'; w.anyPress = true; Swash.tick(w);
  assert.strictEqual(w.state, 'playing');
}
// 3) 起手→突刺:玩家不作为 = game over(struck)
{
  const w = mk(); w.state = 'playing';
  putEnemy(w, 'PIRATE', w.player.x + 20, { face: -1 });
  tickN(w, 1);
  assert.ok(w.enemies[0].windup > 0, 'attacker enters windup');
  tickN(w, 40);
  assert.strictEqual(w.state, 'over');
  assert.ok(w.hitLog.some(h => h.struck), 'strike lands as struck event');
}
// 4) 格挡:起手中被水平刺命中 = 硬直+震退,不扣分不得分;硬直期补刺击杀
{
  const w = mk(); w.state = 'playing';
  putEnemy(w, 'PIRATE', w.player.x + 20, { face: -1 });
  tickN(w, 2);
  const e = w.enemies[0]; assert.ok(e.windup > 0);
  const px = e.x;
  w.player.face = 1; stab(w, 'L');
  assert.ok(e.stun > 0 && e.windup === 0 && e.hp === 1, 'parry stuns without kill');
  assert.ok(Math.abs(e.x - px) >= 12 && e.x > px, 'parry knockback away from player');
  assert.strictEqual(w.score, 0, 'parry itself scores nothing');
  e.x = w.player.x + 18;
  tickN(w, 22);                        // 等玩家刺冷却(20f);硬直中的敌人不还手
  assert.strictEqual(w.state, 'playing', 'stunned foe cannot strike');
  stab(w, 'L'); // 追击补刺(硬直中无抵抗力)
  assert.ok(e.hp <= 0 || !w.enemies.includes(e), 'stunned foe dies to follow-up');
  assert.ok(w.score >= 100);
}
// 5) OGRE:wave>=3 才出场;hp=3 需三刺;§A 推断口径
{
  assert.ok(Swash.ENEMY_TYPES.some(t => t.name === 'OGRE'));
  const w = mk(); w.state = 'playing'; w.player.face = 1;
  const e0 = { hp: 3, stun: 500 }; // 先硬直钉住,单测 hp 堆叠(起手/格挡交互另有专测)
  putEnemy(w, 'OGRE', w.player.x + 16, e0);
  const e = w.enemies[0];
  stab(w, 'L'); assert.strictEqual(e.hp, 2, 'ogre takes 1st stab');
  tickN(w, 22); // 玩家刺冷却
  stab(w, 'L'); assert.strictEqual(e.hp, 1, 'ogre takes 2nd stab');
  tickN(w, 22);
  stab(w, 'L'); assert.ok(e.hp <= 0, 'ogre dies on 3rd stab');
  assert.ok(w.score >= 500, 'ogre worth 500');
  // wave 过滤:构造 spawn 在 wave1 不会选到 OGRE(池内无它)
  const pool = Swash.ENEMY_TYPES.filter(t => !t.minWave || 1 >= t.minWave);
  assert.ok(!pool.some(t => t.name === 'OGRE'));
}
// 6) over→restart:I 边沿重开,P6 后 input 带 key 字段
{
  const w = mk(); w.state = 'over'; w.score = 300;
  stab(w, 'I');
  assert.strictEqual(w.state, 'playing');
  assert.strictEqual(w.score, 0);
  assert.strictEqual(w.input.key, '', 'restart resets text key');
}
console.log('FLOWSIM PASS  boot/instr/title/parry/strike/ogre/restart all green');
