#!/usr/bin/env node
// xcheck.js — 通用 golden trace 差分
// 用法: node xcheck.js <golden.trace.json> <ours.trace.json> '[字段,列表]' [--max 15]
// 逐帧比较给定字段；输出 mismatch 帧 + 首个分歧点。字段缺失/未定义视为相等。
const fs = require('fs');
const args = process.argv.slice(2);
const golden = JSON.parse(fs.readFileSync(args[0], 'utf8'));
const ours = JSON.parse(fs.readFileSync(args[1], 'utf8'));
const FIELDS = (args[2] || '').replace(/^\[|\]$/g, '').split(',').map(s => s.trim()).filter(Boolean);
const maxShow = parseInt(process.argv[process.argv.indexOf('--max') + 1] || '15', 10);
let bad = 0, firstBad = -1;
const N = Math.min(golden.length, ours.length);
for (let i = 0; i < N; i++) {
  const df = FIELDS.filter(k => golden[i][k] !== ours[i][k]);
  if (df.length) {
    bad++;
    if (firstBad < 0) firstBad = i;
    if (bad <= maxShow) {
      const e = df.map(k => `${k}:g=${golden[i][k]} o=${ours[i][k]}`).join(' | ');
      console.log(`f${i} DIFF ${e}`);
    }
  }
}
console.log(`mismatch ${bad} / ${N}  firstAt=f${firstBad}  (fields: ${FIELDS.join(',')})`);
process.exit(bad ? 1 : 0);
