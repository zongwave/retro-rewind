// P49 对拍：p48_cmp 骨架 + 等值 poke（JS 侧 ticks/js 记录推送后同刻注入，与 capture_kill4 --poke 对齐口径）
// + 级联档位覆盖（instrument r1A78 记 n）+ 三态判据（L08 无 255=尾 jsr 在）。
// 用法：TAPE=/tmp/p49_tape.json GOLD=/tmp/p49_poke POKE=1:0xc node p49_cmp.js
"use strict";
const fs = require("fs"), path = require("path"), os = require("os");
const ROOT = path.resolve(__dirname, "../../..");
const dir = fs.mkdtempSync(path.join(os.tmpdir(), "p49cmp."));
fs.mkdirSync(dir + "/js"); fs.mkdirSync(dir + "/gen");
for (const g of fs.readdirSync(ROOT + '/gen')) fs.copyFileSync(ROOT + '/gen/' + g, dir + '/gen/' + g);
let src = fs.readFileSync(ROOT + "/js/game.js", "utf8");
src = src.replace("  const z = w.z, k = z.$09C5;",
  "  const z = w.z, k = z.$09C5; (w.__ev = w.__ev || []); if (k >= 5) w.__ev.push({ K5: k, n: k < 8 ? 6 : k < 0x0c ? 5 : k < 0x10 ? 4 : k < 0x14 ? 3 : 2 });");
fs.writeFileSync(dir + "/js/game.js", src);
const game = require(dir + "/js/game.js");
const GOLD = process.env.GOLD || "/tmp/p49_poke";
const TAPE = process.env.TAPE || "/tmp/p49_tape.json";
const FRAMES = +(process.env.FRAMES || 6000);
const POKES = (process.env.POKE || "1:c").split(",").filter(Boolean).map(s => {
  const m = s.match(/^(\d+):([0-9a-fA-F]+)$/); return { n: +m[1], v: parseInt(m[2], 16), done: false };
});
const tape = JSON.parse(fs.readFileSync(TAPE, "utf8"));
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
for (let f = 0; f < FRAMES && (p < tape.length || JS_T.length < GT.length); f++) {
  const poll = w.state === "playing" && w.wait === 0;
  game.step(w, poll ? (p < tape.length ? tape[p++] : "") : "");
  if (poll) {
    const rec = {}; for (const k of F) rec[k] = w.z[MAP[k]]; JS_T.push(rec);
    for (const pk of POKES) if (!pk.done && JS_T.length === pk.n) { w.z.$09C5 = pk.v; pk.done = true; }
  }
}
console.log("[harness] tape=" + tape.length + " js-ticks=" + JS_T.length + " gd-ticks=" + GT.length + " blits=" + B.length + "/" + GB.length);
let fBad = 0, fFirst = -1, fBytes = 0;
for (let i = 0; i < B.length && i < GB.length; i++) {
  const bad = [];
  for (const k of F) if (GB[i][k] !== B[i].fld[MAP[k]]) bad.push(k + ":js=" + B[i].fld[MAP[k]] + ",gd=" + GB[i][k]);
  if (bad.length) { fBad++; fBytes += bad.length; if (fFirst < 0) fFirst = i; }
}
console.log("[字段域] 坏帧=" + fBad + "/" + Math.min(B.length, GB.length) + " 差值项=" + fBytes + (fFirst >= 0 ? " 首个=blit#" + fFirst : " 首个=无"));
if (fFirst >= 0) for (let i = fFirst; i < Math.min(fFirst + 5, B.length, GB.length); i++) {
  const bad = F.filter(k => GB[i][k] !== B[i].fld[MAP[k]]);
  if (bad.length) console.log("  blit#" + i + " " + bad.map(k => k + ":" + (MAP[k] in B[i].fld ? "js=" + B[i].fld[MAP[k]] + ",gd=" + GB[i][k] : "无fld键")).join(" "));
}
let b1Bad = 0, b2Bad = 0, b1Bytes = 0, b2Bytes = 0, n = 0, firstBad = -1;
for (let i = 0; i < B.length; i++) {
  if (!B[i].p1 || !B[i].p2) continue;
  n++;
  let g1, g2; try { g1 = fs.readFileSync(GOLD + ".b1_f" + i + ".bin"); g2 = fs.readFileSync(GOLD + ".b2_f" + i + ".bin"); } catch (e) { break; }
  let d1 = 0, d2 = 0;
  for (let j = 0; j < 8192; j++) { if (B[i].p1[j] !== g1[j]) d1++; if (B[i].p2[j] !== g2[j]) d2++; }
  if (d1) { b1Bad++; b1Bytes += d1; }
  if (d2) { b2Bad++; b2Bytes += d2; }
  if ((d1 || d2) && firstBad < 0) firstBad = i;
}
console.log("[页面域] 覆盖=" + n + " b1坏帧=" + b1Bad + "(字节" + b1Bytes + ") b2坏帧=" + b2Bad + "(字节" + b2Bytes + ")" + (firstBad >= 0 ? " 首个=blit#" + firstBad : ""));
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
{
  const ev = w.__ev || []; const byN = {};
  for (const e of ev) (byN[e.n] = byN[e.n] || []).push(e.K5);
  console.log("[档位覆盖] JS 事件 " + JSON.stringify(byN));
  let saw255 = -1;
  for (let i = 0; i < GB.length; i++) if (GB[i].R08 === 255 || GB[i].L08 === 255) { saw255 = i; break; }
  console.log("[三态判据] 255现场=" + (saw255 < 0 ? "无(尾jsr恒在)" : "blit#" + saw255 + "!!") +
    " GB 最大K5=" + Math.max(...GB.map(x => x.K5)) + " 末态=" + JSON.stringify(GB[GB.length - 1]));
}
