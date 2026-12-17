// P47 按键带生成：botRun(42) 的按键脚本裁掉 boot/title 两帧 ⇒ tape[0] = golden 实战 f1
// 同时输出 JS 侧预期事件表（击杀/被刺/回合帧号），供 golden 侧归因对照。
'use strict';
const Swash = require('../../../js/game.js');
const FRAMES = Number(process.argv[2] || 240);
const SEED = Number(process.argv[3] || 42);
const full = Swash.botRun(SEED, FRAMES + 2);
const tape = full.slice(2, 2 + FRAMES);
require('fs').writeFileSync('/tmp/p47_tape.json', JSON.stringify(tape));
// 预期事件：复刻 runD 起局 + 喂带，记录 hitLog 帧号
const w = Swash.makeWorld(SEED); w.input.key = 'N'; Swash.tick(w);
w.anyPress = true; Swash.tick(w); w.cycles = 0; w.wait = 0;
let df = 0;
w.onFrame = (ww) => { df++; };
for (let f = 0; f < FRAMES; f++) Swash.step(w, tape[f]);
const ev = w.hitLog.map(h => `${h.kind}@f${h.frame ?? h.f ?? '?'}:${JSON.stringify(h).slice(0, 80)}`);
console.log('tape 长度=' + tape.length + ' 按键帧数=' + tape.filter(x => x).length);
console.log('JS 预期事件 (kill/struck/round...)：\n' + (ev.join('\n') || '(空)'));
console.log('末态 score=' + Swash.score(w) + ' lives=' + w.z.$09C2 + ' K5=$09C5=' + w.z.$09C5 + ' D5=$09D5=' + w.z.$09D5);
