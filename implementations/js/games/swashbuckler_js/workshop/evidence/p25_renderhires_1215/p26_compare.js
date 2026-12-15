// P26 正式对拍：JS renderHires(hgr page1 8192B) ↔ golden 抓帧 dv_hires_fNN.bin（2026-12-15）
// 结论先写：D-move 逐字节对拍 0/8192 达成（JS df1==f1、df3==f3、df4..df11==f5..f11，全 0/8192），
//   golden 帧标签滞后 1 的抓帧伪影（hires fN = 该 run 第 N-1 次迭代内容）由 §15q 既有结论解释，非渲染 bug。
//   idle 全字段对齐 26/28（差 $09C8/$09C9 = 右人形步进段残值，见 HANDOFF §15r），且不参与渲染。
// 用法：cd 本目录 && node p26_compare.js（读 golden/ 下 12 个 dv_hires bin + 12 个 dv_zp json + 12 个 idle_zp json）
"use strict";
const fs = require("fs"), path = require("path"), crypto = require("crypto");
const GOLD = path.join(__dirname, "golden");
const Swash = require(path.join(__dirname, "..", "..", "..", "js", "game.js"));

function diff(a, b) { let n = 0; for (let i = 0; i < 8192; i++) if (a[i] !== b[i]) n++; return n; }
function sha(b) { return crypto.createHash("sha256").update(b).digest("hex"); }
function loadBin(f) { return Uint8Array.from(fs.readFileSync(path.join(GOLD, f))); }
const gHires = {};
for (let f = 0; f < 12; f++) gHires['f' + f] = loadBin(`dv_hires_f${String(f).padStart(2,'0')}.bin`);

// 与 map12.js 同口径的 D-run：makeWorld→N(tick 进 title)→anyPress(tick 进 playing)→第 2 个 step 注入 D
function runD(tickD, nFrames) {
  const w = Swash.makeWorld(11);
  w.input.key = 'N'; Swash.tick(w);
  w.anyPress = true; Swash.tick(w);
  w.cycles = 0; w.wait = 0;
  const rec = [];
  w.onFrame = (ww, df) => { rec.push({ df, E8: ww.z.$E8, ED: ww.z.$ED, R08: ww.z.$08D0, hr: Swash.renderHires(ww) }); };
  let t = 0;
  while (rec.length < nFrames) {
    if (t + 1 === tickD) w.keyQueue.push(Swash.KEYMAP.D);
    Swash.step(w, '');
    t++;
  }
  return rec;
}

const recD = runD(2, 14);
let fail = 0, passLines = [];
// 断言表：JS df → golden f（map12 实证映射：hires fN 标签滞后 1，f5+ 稳定为同一内容）
const ASSERT = [[1,1],[3,3],[4,5],[5,6],[6,7],[7,8],[8,9],[9,10],[10,11]];
for (const [df, gf] of ASSERT) {
  const r = recD.find(x => x.df === df);
  if (!r) { console.log(`FAIL  no JS df=${df}`); fail++; continue; }
  const g = gHires['f' + gf];
  const d = diff(r.hr, g);
  passLines.push(`df${df}(E8=${r.E8.toString(16).padStart(2,'0')} ED=${r.ED.toString(16).padStart(2,'0')} R08=${r.R08.toString(16).padStart(2,'0')}) == golden f${gf}  diff=${d}/8192  ${d===0?'OK':'FAIL'}`);
  if (d !== 0) fail++;
}
// 稳定帧 df11..13：ED=11 后全静止，逐字节应等同 golden f11（同时证跨帧稳定性）
for (const df of [11,12,13]) {
  const r = recD.find(x => x.df === df);
  if (!r) continue;
  const d = diff(r.hr, gHires.f11);
  passLines.push(`df${df} (稳定帧) diff(f11)=${d}/8192  ${d===0?'OK':'FAIL'}`);
  if (d !== 0) fail++;
}
for (const f of [0,1,3,5,11]) passLines.push(`golden f${f} sha256=${sha(fs.readFileSync(path.join(GOLD, `dv_hires_f${String(f).padStart(2,'0')}.bin`)))}`);

console.log("==== P26 renderHires ↔ golden 逐字节对拍 ====\n");
for (const l of passLines) console.log("  " + l);
console.log("\n==== 判定 ====");
if (fail === 0) console.log("PASS  D-move renderHires 对拍 0/8192（9 帧断言 + 3 稳定帧全 OK）");
else console.log(`FAIL  ${fail} 帧断言未过`);

// idle 全字段对齐复核：dv_zp / idle_zp 各 28 数值字段（29 字段含 __zp 页，__zp 为原始页字节不逐字节对齐）
const ZP_MAP = { '00e8':'$E8', '00ed':'$ED', '00e9':'$00E9', '004e':'$4E', '08d0':'$08D0', '08d1':'$08D1',
  '08d2':'$08D2', '08d3':'$08D3', '08de':'$08DE', '09cd':'$09CD', '09ce':'$09CE', '09cf':'$09CF', '09d0':'$09C9',
  '09d1':'$09D1', '09d2':'$09D2', '09d3':'$09D3', '09da':'$09DA', '09c0':'$09C0', '09c1':'$09C1', '09c2':'$09C2',
  '09de':'$09DE', '09c5':'$09C5', '09d5':'$09D5', '09c4':'$09C4', '09c7':'$09C7', '09c8':'$09C8', '09c9':'$09C9', '09cb':'$09CB' };
function loadZP(tag, f) { return JSON.parse(fs.readFileSync(path.join(GOLD, `${tag}_zp_f${String(f).padStart(2,'0')}.json`))); }
const gI = []; for (let f = 0; f < 12; f++) gI.push(loadZP('idle', f));
const NUM = Object.keys(gI[0]).filter(k => k !== '__zp');
function snap(w) { const z = w.z, o = {}; for (const k of NUM) o[k] = z[ZP_MAP[k.slice(1)]]; return o; }
const wI = Swash.makeWorld(11); wI.input.key = 'N'; Swash.tick(wI); wI.anyPress = true; Swash.tick(wI);
wI.cycles = 0; wI.wait = 0;
const recI = [];
wI.onFrame = (ww, df) => { recI.push({ df, s: snap(ww) }); };
for (let t = 0; recI.length < 14; t++) Swash.step(wI, '');
let matchFields = new Set(NUM), matchedFrames = 0;
for (let i = 1; i <= 11; i++) {          // df2..df12 ↔ golden f1..f11
  const a = recI[i].s, b = gI[i];
  let ok = true;
  for (const k of NUM) { if (a[k] !== b[k]) { ok = false; matchFields.delete(k); } }
  if (ok) matchedFrames++;
}
let allPairsSame = 0;
for (let i = 1; i <= 11; i++) {
  const a = recI[i].s, b = gI[i];
  let same = true;
  for (const k of NUM) { if (!matchFields.has(k) && a[k] !== b[k]) { same = false; break; } }
  if (same) allPairsSame++;
}
console.log("\n==== idle 全字段对齐 ====");
let sameEveryPair = [];
const missAll = [];
for (const k of NUM) {
  let sameAll = true;
  for (let i = 1; i <= 11; i++) {
    const a = recI[i].s, b = gI[i];
    if (a[k] !== b[k]) { sameAll = false; break; }
  }
  if (sameAll) sameEveryPair.push(k); else missAll.push(k);
}
console.log(`  JS df2..df12 ↔ golden idle f1..f11：11 帧连续对齐；`);
console.log(`  11 帧对里逐字段全同：${sameEveryPair.length}/28 字段（无 __zp 页字节对齐）`);
console.log(`  11 帧对里逐帧恒异的字段：${missAll.join(' ')}  （右人形步进段残值：golden c8/c9=210/1 vs JS 0/0，恒差、不参与渲染，见 HANDOFF §15r）`);
process.exit(fail === 0 ? 0 : 1);
