// P48 对拍（cmp6 参数化变体：TAPE/GOLD 可覆）+ k≥5 双开事件专项押注：$0A8F 入口捕获语义（pageSnap）——字段+双页+tick 域三合一对拍。
// 口径：真机 blit 捕获在 $0A8F 第一条指令（$0B43 钳位之前）；JS 在 r0A8F 入口拍
// w.pageSnap={i,p1,p2,fld}，onFrame 里 renderHires 驱动双页 parity。
// 字段映射修正（P47f harness bug）：GB 标签 → w.z 的 $ 键名。
"use strict";
const fs = require("fs");
const game = require("../../../js/game.js");
const GOLD = process.env.GOLD || "/tmp/p48_k5";
const FRAMES = +(process.env.FRAMES || 5000);
const tape = JSON.parse(fs.readFileSync(process.env.TAPE || "/tmp/p48_tape.json", "utf8"));
const GT = JSON.parse(fs.readFileSync(GOLD + ".ticks.json", "utf8"));
const GB = JSON.parse(fs.readFileSync(GOLD + ".json", "utf8"));
const F = ["E8", "ED", "R08", "RDE", "L08", "LDE", "n4", "DA", "K5", "D5", "E9"];
const MAP = { E8: "$E8", ED: "$ED", R08: "$08D0", RDE: "$08DE", L08: "$08D1", LDE: "$09D1",
  n4: "$4E", DA: "$09DA", K5: "$09C5", D5: "$09D5", E9: "$00E9" };
const w = game.makeWorld(42); w.input.key = "N"; game.tick(w);
w.anyPress = true; game.tick(w); w.cycles = 0; w.wait = 0; w.snapPages = 1;
const JS_T = [], B = [];
w.onFrame = ww => { const sn = ww.pageSnap; game.renderHires(ww); B.push(sn); };
let p = 0;
for (let f = 0; f < FRAMES && (p < tape.length || JS_T.length < GT.length); f++) {   // 带尾续空拍直至追平 gd 迭代数（原机 TAIL 空闲段）
  const poll = w.state === "playing" && w.wait === 0;
  game.step(w, poll ? (p < tape.length ? tape[p++] : "") : "");
  if (poll) { const rec = {}; for (const k of F) rec[k] = w.z[MAP[k]]; JS_T.push(rec); }
}
console.log("[harness] frames<=" + FRAMES + " tape=" + tape.length + " js-ticks=" + JS_T.length + " gd-ticks=" + GT.length + " blits=" + B.length + "/" + GB.length);
// ---- ① 字段域（blit 现场）：GB[i] vs B[i].fld ----
let fBad = 0, fFirst = -1, fBytes = 0;
for (let i = 0; i < B.length && i < GB.length; i++) {
  const bad = [];
  for (const k of F) if ((GB[i][k] ^ 0xff) === (B[i].fld[MAP[k]] ^ 0xff)) continue; else if (GB[i][k] === B[i].fld[MAP[k]]) continue; else bad.push(k + ":js=" + B[i].fld[MAP[k]] + ",gd=" + GB[i][k]);
  if (bad.length) { fBad++; fBytes += bad.length; if (fFirst < 0) fFirst = i; }
}
console.log("[字段域] 坏帧=" + fBad + "/" + Math.min(B.length, GB.length) + " 差值项=" + fBytes + (fFirst >= 0 ? " 首个=blit#" + fFirst : " 首个=无"));
if (fFirst >= 0) {
  for (let i = fFirst; i < Math.min(fFirst + 5, B.length, GB.length); i++) {
    const bad = F.filter(k => GB[i][k] !== B[i].fld[MAP[k]]);
    if (bad.length) console.log("  blit#" + i + " " + bad.map(k => k + ":js=" + B[i].fld[MAP[k]] + ",gd=" + GB[i][k]).join(" "));
  }
}
// 排除已知开局出生差 #0（R08 32/30、L08 0/1，历轮已知）
let fBadX = 0;
for (let i = 1; i < B.length && i < GB.length; i++)
  if (F.some(k => GB[i][k] !== B[i].fld[MAP[k]])) fBadX++;
console.log("[字段域] 排除#0 后坏帧=" + fBadX);
// ---- ② 页面域：B[i].p1↔b1_f{i}，B[i].p2↔b2_f{i} ----
let b1Bad = 0, b2Bad = 0, b1Bytes = 0, b2Bytes = 0, n = 0, firstBad = -1;
for (let i = 0; i < B.length; i++) {
  if (!B[i].p1 || !B[i].p2) continue;   // 头两次 blit 双页未首绘（原机此刻是 attract 残留），跳过
  n++;
  let g1, g2; try { g1 = fs.readFileSync(GOLD + ".b1_f" + i + ".bin"); g2 = fs.readFileSync(GOLD + ".b2_f" + i + ".bin"); } catch (e) { break; }
  let d1 = 0, d2 = 0;
  for (let j = 0; j < 8192; j++) { if (B[i].p1[j] !== g1[j]) d1++; if (B[i].p2[j] !== g2[j]) d2++; }
  if (d1) { b1Bad++; b1Bytes += d1; }
  if (d2) { b2Bad++; b2Bytes += d2; }
  if ((d1 || d2) && firstBad < 0) firstBad = i;
}
console.log("[页面域] 覆盖=" + n + " b1坏帧=" + b1Bad + "(字节" + b1Bytes + ") b2坏帧=" + b2Bad + "(字节" + b2Bytes + ")" + (firstBad >= 0 ? " 首个=blit#" + firstBad : ""));
// ---- ③ tick 域：gd[i] ↔ js[i-1-L] 搜 L ----
let bestL = -1, bestM = -1;
for (let L = 0; L <= 3; L++) {
  let m = 0;
  for (let i = 1 + L; i < GT.length && i - 1 - L < JS_T.length; i++) {
    if (F.some(k => JS_T[i - 1 - L][k] !== GT[i][k])) break;
    m++;
  }
  if (m > bestM) { bestM = m; bestL = L; }
}
console.log("[tick域] gd[i]↔js[i-1-" + bestL + "] 前缀全等=" + bestM + "/" + (Math.min(GT.length - 1 - bestL, JS_T.length - bestL) || bestM));

// ---- ④ P48 专项：k≥5 双开三态判据（L08 事件后应翻 1；255=无尾jsr；恒5=无级联）----
{
  let flip = -1, saw255 = -1, k5plus = -1;
  for (let i = 1; i < GB.length; i++) {
    if (GB[i].R08 === 255 || GB[i].L08 === 255) { if (saw255 < 0) saw255 = i; }
    if (GB[i].K5 >= 5 && k5plus < 0) k5plus = i;
    if (flip < 0 && k5plus >= 0 && GB[i].L08 === 1 && GB[i-1].L08 !== 1 && GB[i-1].L08 < 128) flip = i;
  }
  console.log("[P48专项] 首个K5>=5 blit=" + k5plus + " 首个L08翻1 blit=" + flip + " 255现场出现=" + (saw255 < 0 ? "无(判据成立)" : "blit#" + saw255 + "(P26宇宙!)"));
  const g = GB.filter(x => x.K5 >= 5);
  const after = [];
  for (let i = k5plus >= 0 ? k5plus : 0; i < GB.length; i++) after.push(GB[i].L08);
  console.log("[P48专项] K5>=5 后 L08 取值集合=" + JSON.stringify([...new Set(after)].sort((a,b)=>a-b)));
}
