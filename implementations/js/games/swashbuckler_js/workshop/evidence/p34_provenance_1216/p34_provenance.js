#!/usr/bin/env node
/* P34 盘系溯源对拍（2026-12-16）
 * 只读：对 /tmp/a2fetch 下从 mirrors.apple2.org.za 拉取的 7 份 Swashbuckler 变体做
 *   ① sha256 钉值断言（== 本仓库 IMAGES.md 已登记母盘/变体哈希）
 *   ② 盘系亲缘 diff 表（逐字节 / 逐轨分布）
 *   ③ T00/S00 引导前缀 + T17/S00 VTOC 头断言
 * 用法：
 *   node p34_provenance.js [dir]     # dir 默认 /tmp/a2fetch
 * exit 0 = 全部断言命中（PASS）；缺文件或断言失配 = exit 1。
 * 版权卫生：磁盘镜像不入库；本脚本只对调外部文件哈希，证据=哈希与 diff 统计。
 */
'use strict';
const crypto = require('crypto');
const fs = require('fs');
const path = require('path');
const DIR = process.argv[2] || '/tmp/a2fetch';

const SHA = {
  master: '8f75b435a9861b0f5234368f0bf387f2eee2394236b40f2ed7480548a03c3795', // = IMAGES.md 母盘 8F75B435…
  plus:   '90912822485b594f53300b4e24ccc4f9a7b3fa5a9a44ea6d627cc796e00fbc75',
  clean:  'c5e145fdf036f8a055be7cd17dcb732e904c410f857be06d3145a645df95f7a4',
  crack:  '852198e466ab6e8afbcc75c3e0a54362e3b0bf26a00d152926fa14f303719c55', // = /tmp/swashld/Swashbuckler_crack.dsk
  po:     'd4757ec76086b09a1e06a994f4f05f638b1ff3cf973ddca5767d0b11f3977867', // = IMAGES.md [m instructions Sledge Hammer].do
  source: '82dd146c67beafb62eb4685bec136e733afb9d03a37201f2174b1611daa1df15',
  nib:    'b3f3750b46400c274d645dea1e5058d41fdb65b696f2bc4587bae7642839a56e',
};
const FILES = {
  master: 'swashbuckler.dsk',
  plus:   'swashbuckler+.dsk',
  clean:  'Swashbuckler (clean rip).dsk',
  crack:  path.join('4am', 'Swashbuckler (4am crack)', 'Swashbuckler (4am crack).dsk'),
  po:     'swashbuckler.po',
  source: 'SWASHBUCKLER SOURCE PANASONIC.DSK',
  nib:    'Swashbuckler.nib',
};
// T00/S00 引导前缀（全日 .dsk 同名）
const BOOT24 = '01a527c909d018a52b4a4a4a4a09c0853fa95c853e18adfe';

let fails = 0;
const ok = (c, m) => { console.log((c ? '  OK  ' : 'FAIL  ') + m); if (!c) fails++; };

// --- 载入 ---
const data = {};
let missing = [];
for (const k of Object.keys(FILES)) {
  const p = path.join(DIR, FILES[k]);
  try { data[k] = fs.readFileSync(p); } catch (e) { missing.push(FILES[k]); }
}
if (missing.length) {
  console.error('缺少文件（先重拉，见 README 源 URL）:');
  missing.forEach(m => console.error('  ' + m));
  process.exit(1);
}
const sh = b => crypto.createHash('sha256').update(b).digest('hex');

console.log(`p34 盘系溯源对拍  dir=${DIR}`);
console.log('--- ① sha256 钉值断言（与仓库登记母盘/变体逐位一致）---');
for (const k of Object.keys(FILES)) {
  ok(sh(data[k]) === SHA[k], `${k.padEnd(7)} sha256==${SHA[k].slice(0,12)}… (${data[k].length}B)`);
}

console.log('--- ② 引导/VTOC 头 ---');
for (const k of ['master','plus','clean','crack','po','source']) {
  const b = data[k];
  const boot = b.slice(0, 24).toString('hex');
  ok(boot === BOOT24, `${k.padEnd(7)} T00/S00 前缀 == 自定义引导 ${BOOT24.slice(0,12)}…（非标准 DOS boot，吻合原分析"无 DOS 3.3 卷标志"）`);
  const v = b[(17*16+0)*256];
  const expect = (k === 'source') ? 0xc4 : 0x04;
  ok(v === expect, `${k.padEnd(7)} T17/S00 首字节=0x${expect.toString(16)}（${k === 'source'
        ? 'source 版系统区已重排，非标准 VTOC 头'
        : '同源盘系 VTOC 签名（catT=0x11 catS=0x0f vol=0x03）'}）`);
}

console.log('--- ③ 盘系亲缘 diff（全 143360B）---');
const diffs = [['master','plus'],['master','clean'],['master','crack'],['clean','crack'],['master','po']];
const EXP = { 'master,plus':109733, 'master,clean':472, 'master,crack':518, 'clean,crack':169, 'master,po':79181 };
for (const [a,b] of diffs) {
  const A=data[a], B=data[b];
  const n = [...A].reduce((acc, x, i) => acc + (x !== B[i] ? 1 : 0), 0);
  ok(n === EXP[`${a},${b}`], `${a}↔${b}: ${n}B 差分（钉值 ${EXP[`${a},${b}`]}）`);
}
// master↔clean 逐轨分布：仅 系统轨
{
  const A=data['master'], B=data['clean'];
  const byTr = [];
  for (let t=0;t<35;t++){ let s=t*16*256,e=s+4096,n=0; for(let i=s;i<e;i++) if(A[i]!==B[i]) n++; if(n) byTr.push(`T${String(t).padStart(2,'0')}=${n}`); }
  ok(byTr.join(',') === 'T00=255,T01=16,T02=10,T03=1,T17=108,T18=82',
     `master↔clean 差分逐轨分布 = ${byTr.join(',')}（仅 引导/目录/加载轨，数据轨 T04-16/T19-T35 逐字节同）`);
}

console.log(fails === 0
  ? '\nPASS  P34 盘系溯源对拍：母盘==Asimov swashbuckler.dsk + 破解盘==4am Passport crack + .po==[m instructions Sledge Hammer]，源/+/clean/nib 钉值全命中'
  : `\nFAIL  有 ${fails} 项失配`);
process.exit(fails === 0 ? 0 : 1);
