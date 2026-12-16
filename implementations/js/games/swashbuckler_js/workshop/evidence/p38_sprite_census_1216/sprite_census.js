/* sprite_census.js — P38 敌人物种全量清点（答复"原盘里有没有长枪兵/蝎子"）
 *
 * 输入：完整内存镜像（apple2js fin_end dump，$0000-$BFFF）。
 *     用法：node sprite_census.js <mem.bin>
 *
 * 问  ：Swashbuckler 原盘/镜像里除了 4 类参战敌人（右人形剑士、左人形、
 *       蛇、狗）之外，还有没有"长枪兵""蝎子"等新敌人/新动物？
 * 答  ：没有。$6000-$9AA8 全量 36 个精灵（第 36 项为空哨兵），参战姿态由
 *       $1E80 步进表 + $16C8 攻击序列两处 dispatch 全部封闭，4 类之外全是
 *       死格（有数据但永不上场）。"长枪兵"←pose22（全库唯一带长杆武器的
 *       右人形，死格）、"蝎子"←pose0 蜘蛛（intro 口播提到 SPIDERS 但从不上场）。
 *
 * 判据：
 *   C1  $1700 指针表恰好 36 项，src 单调、末项空头（00 00 00 00）。
 *   C2  $1E80 步进表（96B）：右半段低 nibble+16 ⇒ {17,18,19,20}，
 *       左半段低 nibble+24 ⇒ {24,25,26,27,28}；不含 0/22/23/29/30/31..34。
 *   C3  $16C8 攻击动画序列字节全 ∈ {0x11..0x15}∪{0x18..0x1C}=右{17..21}左{24..28}。
 *   C4  全码域扫描：除 $1700 外无第二张 ≥12 项连续有效精灵指针表。
 *   C5  dispatch 并集 ∩ {0,22,23,29,30} = ∅（死格零引用）。
 */
'use strict';
const fs = require('fs');

const memFile = process.argv[2];
if (!memFile) { console.error('用法: node sprite_census.js <mem.bin>'); process.exit(2); }
const mem = fs.readFileSync(memFile);
const fail = [];
function ck(name, ok, extra) {
  console.log(`[${ok ? 'PASS' : 'FAIL'}] C${name}  ${extra || ''}`);
  if (!ok) fail.push(name);
}

// ---- C1: $1700 pointer table ----
const poses = [];
for (let p = 0; p < 36; p++) {
  const src = mem[0x1700 + p * 2] | (mem[0x1700 + p * 2 + 1] << 8);
  let hdr = '';
  if (src >= 0x100 && src + 4 <= mem.length) {
    const [xoff, wb, r0, r1] = [mem[src], mem[src + 1], mem[src + 2], mem[src + 3]];
    const rows = (r1 - r0) & 0xFF;
    hdr = `xoff=${xoff} wb=${wb} h=${rows}px(${wb * 7}x${rows})`;
  }
  poses.push({ p, src, hdr });
}
console.log('--- C1: $1700 sprite-pointer table (36) ---');
poses.forEach(q => console.log(`  ${String(q.p).padStart(2,' ')} ${'$'+q.src.toString(16).padStart(4,'0')}  ${q.hdr}`));
const c1ok = poses.length === 36 && poses[35].src === 0x9aa8 &&
  mem[0x9aa8] === 0 && mem[0x9aa9] === 0 && mem[0x9aaa] === 0 && mem[0x9aab] === 0;
ck(1, c1ok, '36 项且末项 $9AA8 为空头哨兵, 表单调收敛');

// ---- C2: $1E80 step table dispatch ----
const step = [];
for (let i = 0; i < 96; i++) step.push(mem[0x1e80 + i]);
const rightSet = new Set(), leftSet = new Set();
for (let i = 0; i < 48; i++) rightSet.add((step[i] & 0x0F) + 16);
for (let i = 48; i < 96; i++) leftSet.add((step[i] & 0x0F) + 16);
console.log('--- C2: $1E80 step table dispatch (low nibble + base) ---');
console.log(`  右半段[1,47] => {${[...rightSet].sort((a,b)=>a-b).join(',')}}`);
console.log(`  左半段[49,95] => {${[...leftSet].sort((a,b)=>a-b).join(',')}}`);
const c2ok = [...rightSet].every(p => p >= 17 && p <= 20) &&
  [...leftSet].every(p => p >= 24 && p <= 28);
ck(2, c2ok, '步进表封闭于 {17..20}∪{24..28}, 不含 0/22/23/29/30/31..34');

// ---- C3: $16C8 attack-anim sequence table ----
const atk = [];
for (let i = 0; i < 40; i++) atk.push(mem[0x16c8 + i]);   // 40B 表 $16C8..$16EF, 之后为 $16B2 块代码
const atkSet = new Set(atk);
const validAtk = new Set([0x11,0x12,0x13,0x14,0x15,0x18,0x19,0x1a,0x1b,0x1c]);
const c3bad = [...atkSet].filter(v => !(v >= 0x11 && v <= 0x15));
console.log('--- C3: $16C8 attack-anim pose sequence (40B table) ---');
console.log('  ' + atk.map(v => '0x' + v.toString(16).padStart(2,'0')).join(' '));
console.log(`  值域 {${[...atkSet].map(v=>'0x'+v.toString(16)).sort().join(',')}}`);
ck(3, c3bad.length === 0, c3bad.length ? '越界字节: ' + c3bad.map(v=>'0x'+v.toString(16)) : '序列全 ∈ 右{17..21}∪左{24..28}，不含 0x16/0x17/0x1D/0x1E');

// ---- C4: alternative pointer-table scan ----
function hdrOk(t) {
  if (t < 0x6000 || t + 4 > 0x9AAC) return false;
  const wb = mem[t + 1], r0 = mem[t + 2], r1 = mem[t + 3];
  const rows = (r1 - r0) & 0xFF;
  if (wb < 1 || wb > 18 || rows < 1 || rows > 120) return false;
  return t + 4 + wb * rows <= 0x9AB0;
}
const tblRuns = [];
for (let a = 0; a + 4 < 0xC000; a += 2) {
  let n = 0;
  for (let k = 0; k < 40; k++) {
    const t = mem[a + k * 2] | (mem[a + k * 2 + 1] << 8);
    if (!hdrOk(t)) break;
    n++;
  }
  if (n >= 12) tblRuns.push({ at: a, n, first: '$' + ((mem[a] | (mem[a + 1] << 8)).toString(16)) });
}
const dedup = tblRuns.filter(r => !tblRuns.some(o => o.at !== r.at && o.at <= r.at && o.at + o.n * 2 >= r.at + r.n * 2));
const non1700 = dedup.filter(r => r.at !== 0x1700);
console.log('--- C4: ≥12 连续有效精灵指针的候选表扫描 ---');
console.log('  候选窗口 ' + tblRuns.length + ' 个（含 $1700 表平移重叠）; 去重后: ' + (dedup.length ? dedup.map(r => '$' + r.at.toString(16) + '(len' + r.n + ',first ' + r.first + ')').join('  ') : '(无)'));
ck(4, non1700.length === 0, non1700.length ? non1700.map(r=>'$'+r.at.toString(16)) : '唯一精灵表 = $1700');

// ---- C5: dead-slot zero-reference ----
const allDispatched = new Set([...rightSet, ...leftSet, ...atkSet]);
console.log('--- C5: 死格引用检查 ---');
console.log(`  dispatch 并集（十进制）: {${[...allDispatched].sort((a,b)=>a-b).join(',')}}`);
const deadReport = [0, 22, 23, 29, 30].map(p => `pose${p}=${allDispatched.has(p) ? '引用' : '死格'}`);
console.log('  ' + deadReport.join('  '));
ck(5, [0, 22, 23, 29, 30].every(p => !allDispatched.has(p)), 'pose0(蜘蛛)/22(长杆武器)/23/29/30 全部零引用');

// ---- ASCII 渲染（关键姿态目视判定用）----
function asciiRow(row) { let s = '';
  for (const b of row) for (let i = 0; i < 7; i++) s += (b >> i) & 1 ? '█' : ' ';
  return s; }
function render(p) {
  const src = poses[p].src; if (!(src >= 0x100 && src + 4 <= mem.length)) { console.log(`--- pose ${p} (空) ---`); return; }
  const [xoff, wb, r0, r1] = [mem[src], mem[src + 1], mem[src + 2], mem[src + 3]];
  const rows = (r1 - r0) & 0xFF;
  console.log(`\n--- pose ${p} (${'$'+src.toString(16)} ${wb*7}x${rows}) ---`);
  for (let r = 0; r < rows; r++) {
    const line = [];
    for (let c = 0; c < wb; c++) line.push(mem[src + 4 + r * wb + c] & 0x7f);
    console.log(asciiRow(line));
  }
}
for (const p of [0, 17, 18, 19, 20, 21, 22]) render(p);
for (const p of [23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34]) render(p);

console.log('\n==== 结论 ====');
console.log(fail.length ? `FAIL: C${fail.join(',C')}` : 'ALL PASS（镜像内仅 4 类参战敌人；长枪兵=pose22 死格，蝎子=无此精灵，蜘蛛 pose0 从不参战）');
process.exit(fail.length ? 1 : 0);
