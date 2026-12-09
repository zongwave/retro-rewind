/* verify_sprites.js — P10 对照验证：按 $0A15/$0A30 语义从内存镜像还原「此刻应绘制的精灵像素」，
 * 与同刻真实 hires 页比较。OR 叠加 ⇒ 真帧必须 ⊇ 精灵位（帧 = 背景 | 精灵，不许有精灵位漏画）。
 * 用法：node verify_sprites.js <mem.bin> <hires.bin> [label]   （hires.bin = 8192B 单页）
 */
'use strict';
const fs = require('fs');
const H = require('../../../../machines/systems/apple2/hgr.js');
const SPR = require('../../gen/sprites.gen.js');

// 还原一个 pose 的像素集合：key = (hiresBase(y)+col)*8 + bit
function posePixels(pose, pos) {
  const q = SPR.poses[pose & 0x1f];
  const keys = [];
  if (!q || !q.rows) return keys;
  const buf = Buffer.from(q.b64, 'base64');
  const x0 = pos - q.xoff;
  for (let r = 0; r < q.rows; r++) {
    const y = q.row0 + r;
    if (y < 0 || y >= 192) continue;
    const lin = H.hiresBase(y);
    for (let b = 0; b < q.wb; b++) {
      const bits = buf[r * q.wb + b];
      if (!bits) continue;
      const col = x0 + b;
      if (col < 0 || col > 39) continue;
      for (let i = 0; i < 7; i++) if ((bits >> i) & 1) keys.push((lin + col) * 8 + i);
    }
  }
  return keys;
}

const memPath = process.argv[2], frPath = process.argv[3], label = process.argv[4] || frPath;
if (!memPath || !frPath) { console.log('用法: node verify_sprites.js <mem.bin> <hires.bin> [label]'); process.exit(1); }
const mem = fs.readFileSync(memPath);
const frame = fs.readFileSync(frPath);
if (frame.length !== 8192) { console.log('帧需 8192B：' + frame.length); process.exit(1); }

const slots = [
  ['右人形 $00E9', 0x00e9, 0x08de, 0x08d0],
  ['左人形 $09CD', 0x09cd, 0x09d1, 0x08d1],
  ['右低位 $09CE', 0x09ce, 0x09d2, 0x08d2],
  ['左低位 $09CF', 0x09cf, 0x09d3, 0x08d3],
];
const active = [];
for (const [name, fA, pA, posA] of slots) {
  const flag = mem[fA], pose = mem[pA], pos = mem[posA];
  if (flag & 0x80) active.push({ name, flag, pose, pos });
}
active.push({ name: '玩家 $E8', flag: 0x80, pose: mem[0xe8], pos: mem[0xed] });

let sumOn = 0, sumHit = 0;
console.log('== ' + label + '  ($08C4=' + mem[0x08c4].toString(16) + ') ==');
for (const a of active) {
  const keys = posePixels(a.pose, a.pos);
  let hit = 0;
  for (const k of keys) if ((frame[k >> 3] >> (k & 7)) & 1) hit++;
  sumOn += keys.length; sumHit += hit;
  const pct = keys.length ? (100 * hit / keys.length).toFixed(1) : '-';
  console.log('  ' + name_pad(a.name) + ' pose=' + a.pose.toString(16).padStart(2, '0') +
    ' pos=' + String(a.pos).padStart(3) + ' flag=' + a.flag.toString(16) +
    ' 精灵位=' + String(keys.length).padStart(4) + ' 帧内含=' + String(hit).padStart(4) + ' ⇒ ' + pct + '%');
}
function name_pad(n) { const target = 14; let w = 0; for (const ch of n) w += ch.charCodeAt(0) > 255 ? 2 : 1; return n + ' '.repeat(Math.max(1, target - w)); }
const pctAll = sumOn ? (100 * sumHit / sumOn).toFixed(1) : '-';
console.log('  合计 精灵位=' + sumOn + ' 帧内含=' + sumHit + ' ⇒ 覆盖率 ' + pctAll + '%');
process.exit(sumOn > 0 && sumHit === sumOn ? 0 : 2);
