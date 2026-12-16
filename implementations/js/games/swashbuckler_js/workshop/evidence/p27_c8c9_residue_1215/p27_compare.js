// P27 正式对拍（修正版）：idle 全字段 28/28（含 $09C8/$09C9 残值对齐）+ D-move renderHires 0/8192（2026-12-15）
// 【P33 更新（2026-12-16）】D-move 断言由 P26 时代 lag-1 口径（df[4..11]↔f[5..11]）改为 **1:1**
//   （df1..df11↔f1..f11）——P30 双缓冲页修复后 JS 已与 golden 逐帧 1:1 全量对齐；D-move 权威门 =
//   p30_dmove_transient_1216/p30_cmp_pages.js，本脚本第二重验证。idle 28/28 段（本 P 主贡献）不变。
// 本脚本承 p26_compare.js，修两处并扩展：
//   1) ZP_MAP 笔误修正：golden 字段 "$09d0" → JS "$09D0"（原 p26 误指 "$09C9"，因两者当时皆 0 而假阳性匹配，
//      属潜在缺陷；正确语义 = wave 生成例程 $0B10 写入的场旗，JS 已在 r0ADF 建模 = 0）。
//   2) idle 目标由 26/28 → 28/28：$09C8/$09C9 残值（golden 恒 210/1）已作为开局真值入 makeWorld（P27）。
//      —— $09C8 = 开局 walk-in 从 $1E80 步进表消费的最后一步字节（实机 $122E/$1231/$1234），$08DE = $09C8 & $1F 同源；
//         $09C9 = 段计时残值（$121B STA #8 / $121E DEC / $1221 BNE，walk-in 停驻未减完）。只写不读、不参与渲染。
// 用法：cd 本目录 && node p27_compare.js（读 ../p25_renderhires_1215/golden/ 下 12 dv_hires + 12 dv_zp + 12 idle_zp）
"use strict";
const fs = require("fs"), path = require("path"), crypto = require("crypto");
const GOLD = path.join(__dirname, "..", "p25_renderhires_1215", "golden");
const Swash = require(path.join(__dirname, "..", "..", "..", "js", "game.js"));

function diff(a, b) { let n = 0; for (let i = 0; i < 8192; i++) if (a[i] !== b[i]) n++; return n; }
function sha(b) { return crypto.createHash("sha256").update(b).digest("hex"); }
function loadBin(f) { return Uint8Array.from(fs.readFileSync(path.join(GOLD, f))); }
const gHires = {};
for (let f = 0; f < 12; f++) gHires['f' + f] = loadBin(`dv_hires_f${String(f).padStart(2,'0')}.bin`);

// 与 p26 同口径（P33 后同为 1:1）D-run：makeWorld→N→anyPress→第 2 个 step 注入 D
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
const ASSERT = [[1,1],[2,2],[3,3],[4,4],[5,5],[6,6],[7,7],[8,8],[9,9],[10,10],[11,11]];
for (const [df, gf] of ASSERT) {
  const r = recD.find(x => x.df === df);
  if (!r) { console.log(`FAIL  no JS df=${df}`); fail++; continue; }
  const g = gHires['f' + gf];
  const d = diff(r.hr, g);
  passLines.push(`df${df}(E8=${r.E8.toString(16).padStart(2,'0')} ED=${r.ED.toString(16).padStart(2,'0')} R08=${r.R08.toString(16).padStart(2,'0')}) == golden f${gf}  diff=${d}/8192  ${d===0?'OK':'FAIL'}`);
  if (d !== 0) fail++;
}
for (const df of [11,12,13]) {
  const r = recD.find(x => x.df === df);
  if (!r) continue;
  const d = diff(r.hr, gHires.f11);
  passLines.push(`df${df} (稳定帧) diff(f11)=${d}/8192  ${d===0?'OK':'FAIL'}`);
  if (d !== 0) fail++;
}
for (const f of [0,1,3,5,11]) passLines.push(`golden f${f} sha256=${sha(fs.readFileSync(path.join(GOLD, `dv_hires_f${String(f).padStart(2,'0')}.bin`)))}`);
console.log("==== P27 D-move renderHires ↔ golden 逐字节对拍 ====\n");
for (const l of passLines) console.log("  " + l);
console.log("\n==== 判定 ====");
if (fail === 0) console.log("PASS  D-move renderHires 对拍 0/8192（1:1 全量 11 帧断言 + 3 稳定帧全 OK）");
else console.log(`FAIL  ${fail} 帧断言未过`);

// idle 全字段 28/28：修正 ZP_MAP（golden "$09d0" → JS "$09D0"，原 p26 误指 "$09C9"）
const ZP_MAP = { '00e8':'$E8', '00ed':'$ED', '00e9':'$00E9', '004e':'$4E', '08d0':'$08D0', '08d1':'$08D1',
  '08d2':'$08D2', '08d3':'$08D3', '08de':'$08DE', '09cd':'$09CD', '09ce':'$09CE', '09cf':'$09CF', '09d0':'$09D0',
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
for (let i = 1; i <= 11; i++) {
  const a = recI[i].s, b = gI[i];
  let ok = true;
  for (const k of NUM) { if (a[k] !== b[k]) { ok = false; matchFields.delete(k); } }
  if (ok) matchedFrames++;
}
console.log("\n==== idle 全字段对齐（P27 修正版，28 字段）====");
const missAll = [];
for (const k of NUM) {
  let sameAll = true;
  for (let i = 1; i <= 11; i++) {
    const a = recI[i].s, b = gI[i];
    if (a[k] !== b[k]) { sameAll = false; break; }
  }
  if (!sameAll) missAll.push(k);
}
console.log(`  JS df2..df12 ↔ golden idle f1..f11：${NUM.length} 字段逐帧比对 → 全同=${matchFields.size}/${NUM.length}`);
if (missAll.length) console.log(`  恒异字段：${missAll.join(' ')}`);
else console.log("  恒异字段：无 —— $09C8/$09C9 残值对齐达成（golden 210/1，JS 0xD2/0x01）");
if (matchedFrames === 11 && matchFields.size === NUM.length) console.log("  idle 28/28 OK");
else { console.log("  idle 未满 28/28"); }
if (matchFields.size !== NUM.length) fail++;
console.log("\n==== 判定 ====");
if (fail === 0) console.log("PASS  P27 全绿：D-move 1:1 0/8192 + idle 28/28（$09C8/$09C9 残值对齐）");
else console.log(`FAIL  仍有 ${matchFields.size}/${NUM.length}。`);
process.exit(fail === 0 ? 0 : 1);
