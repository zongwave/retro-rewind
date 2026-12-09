'use strict';
const { makeWorld, tick, W } = require('..\\..\\js\\game.js');
const w = makeWorld(7);
const script = [];
for (let f = 0; f < 400; f++) {
  if (f === 10) script[f] = 'T';
  else if (f % 40 < 12) script[f] = 'D';
  else if (f % 40 < 24) script[f] = 'A';
  else if (f % 30 === 3) script[f] = 'L';
  else if (f % 30 === 13) script[f] = 'M';
  else if (f % 30 === 23) script[f] = 'I';
  else script[f] = '';
}
let lastSpawn = 0;
for (let f = 0; f < script.length; f++) {
  const keys = script[f] || '';
  w.input = { left:false, right:false, turn:false, stabI:false, stabJ:false, stabL:false, stabM:false };
  for (const k of keys) { if (k==='A') w.input.left=true; else if (k==='D') w.input.right=true; else if (k==='S') w.input.turn=true; else if (k==='I') w.input.stabI=true; else if (k==='J') w.input.stabJ=true; else if (k==='L') w.input.stabL=true; else if (k==='M') w.input.stabM=true; else if (k==='T') w.state = w.state==='title'?'playing':w.state; }
  tick(w);
  if (w.state === 'over') { console.log('OVER at frame', f, 'score', w.score); break; }
  if (f % 30 === 0) {
    console.log(`f=${f} px=${w.player.x.toFixed(1)} face=${w.player.face} enemies=${w.enemies.length} spawnT=${w.spawnTimer}`);
    for (const e of w.enemies) console.log(`    ${e.type.name} x=${e.x.toFixed(1)} y=${e.y.toFixed(1)} band=${e.type.band} face=${e.face} hp=${e.hp}`);
  }
  if (w.hitLog.length > lastSpawn) { for (; lastSpawn < w.hitLog.length; lastSpawn++) console.log('   HITLOG', JSON.stringify(w.hitLog[lastSpawn])); }
}
