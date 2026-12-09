"use strict";
/* P5b22 $4A,X（家族选择位）写手静态普查。问的问题：**ROM 里有哪些指令能写 $4a..$50**，
 * 各写哪一位、落在哪个已证例程里。为什么先做静态：动态只看得见**带内执行过**的写手，
 * 而本批要回答的正是「置位写手是否已全部归属」——没有静态超集就无法区分
 * 「这个站不存在」与「这个站本带没跑」（同 P5b13 对 $0316 的纪律）。
 * 口径：① 全 PRG 逐字节扫「操作数蕴含基址=$4a/$4b/.../$50 的存储与 RMW 指令」，
 * 这是**超集**（数据区里的巧合字节也算，故同时报「落在已证 spans 内/外」两栏）；
 * ② 已证 spans 内的命中再按**指令边界线性反汇编**复核一遍——只有落在某条指令起点上的
 * 才算真写手指令，巧合字节会被指令流排除（P5b21 §3 用 6 字节前缀指纹踩过的同类坑）。
 * ③ 盲区单列：经零页变址间接 (zp,X)/(zp),Y 的写，静态无法判定落点。
 * 零规则落地：不命名 R-MOVE-2、不连 Game::tick()、Rust 侧零改动。*/
const path = require("path");
const SS = require("./selector_static.js");
const ST = require("./paramlife_static.js");
const P = SS.P;
const hex4 = (n) => n.toString(16).padStart(4, "0");
const LO = 0x4a, HI = 0x50;            // $4a..$50 = 7 个槽
/* 写内存指令的 opcode→{mn,md,idx}（本核无 stz/trb/tsb；RMW 移位/轮转齐全）*/
const OP = {
  0x85: ["STA", "z", ""], 0x95: ["STA", "X", "X"], 0x96: ["STA", "Y", "Y"],
  0x8d: ["STA", "a", ""], 0x9d: ["STA", "A", "X"], 0x99: ["STA", "B", "Y"],
  0x86: ["STX", "z", ""], 0x96: ["STX", "Y", "Y"],   // 注意：0x96 同时是 STA zp,Y / STX zp,Y 之下表见下
  0x8e: ["STX", "a", ""], 0x9e: ["STX", "B", "Y"],
  0x84: ["STY", "z", ""], 0x94: ["STY", "X", "X"], 0x8c: ["STY", "a", ""],
  0xe6: ["INC", "z", ""], 0xf6: ["INC", "X", "X"], 0xee: ["INC", "a", ""], 0xfe: ["INC", "A", "X"],
  0xc6: ["DEC", "z", ""], 0xd6: ["DEC", "X", "X"], 0xce: ["DEC", "a", ""], 0xde: ["DEC", "B", "Y"],
  0x06: ["ASL", "z", ""], 0x16: ["ASL", "X", "X"], 0x0e: ["ASL", "a", ""], 0x1e: ["ASL", "A", "X"],
  0x46: ["LSR", "z", ""], 0x56: ["LSR", "X", "X"], 0x4e: ["LSR", "a", ""], 0x5e: ["LSR", "A", "X"],
  0x26: ["ROL", "z", ""], 0x36: ["ROL", "X", "X"], 0x2e: ["ROL", "a", ""], 0x3e: ["ROL", "A", "X"],
  0x66: ["ROR", "z", ""], 0x76: ["ROR", "X", "X"], 0x6e: ["ROR", "a", ""], 0x7e: ["ROR", "A", "X"],
};
/* 核内 opcode 表才是权威：用 SS.dec 的 mn 覆盖上面手抄的助记符（防手抄错 opcode）。*/
const decAt = (ph) => { try { return SS.dec(ph); } catch (e) { return null; } };
const rows = [];
for (let i = 0; i + 3 < P.length; i++) {
  const op = P[i]; const c = OP[op]; if (!c) continue;
  const d = decAt(i); if (!d || d.len !== c[2 + 1] && false) { /* 长度只做参考 */ }
  if (!d || d.mn !== c[0].toLowerCase()) continue;      // opcode 与核内助记符对不上 ⇒ 手抄表错，跳过
  const md = d.md, len = d.len;
  let base = null, eaLo = null;
  if (md === "z" || md === "X" || md === "Y") base = d.zp;
  else if (md === "a" || md === "A" || md === "B") base = d.abs;
  if (base === null) continue;
  /* 落点区间：零页变址 base..base+7，绝对 base..base+6（X/Y 取 0..6/7 视作同一张数组）*/
  if (!(base >= LO - 7 && base <= HI)) continue;
  const inArr = base >= LO && base <= HI;
  const r = SS.routineAt(i);
  rows.push({ ph: i, mn: d.mn.toUpperCase(), md, base, inArr,
    txt: d.text, own: r ? r.name : null, len });
}
/* 指令边界复核：从每条已证 span 的起点线性反汇编，收集「真正的指令起点集合」*/
const isInsnStart = new Uint8Array(P.length);
for (const r of SS.routines) for (const [lo, hi] of r.spans) {
  let p = lo; while (p < hi && p < P.length) { const d = decAt(p);
    if (!d || !(d.len > 0)) { p++; continue; } isInsnStart[p] = 1; p += d.len; } }
/* 间接寻址盲区：写 (zp),Y / (zp,X) 的指令，落点由运行时零页指针决定 */
const indW = [];
for (const r of SS.routines) for (const [lo, hi] of r.spans) { let p = lo;
  while (p < hi && p < P.length) { const d = decAt(p); if (!d || !(d.len > 0)) { p++; continue; }
    if (/^(sta|stx|sty)$/.test(d.mn) && (d.md === "I" || d.md === "J"))
      indW.push({ ph: p, txt: d.text, own: r.name });
    p += d.len; } }
const ins = rows.filter((x) => x.inArr), byt = rows.filter((x) => !x.inArr);
const lines=(t)=>console.log("\n== "+t);
const print = (t, arr) => {
  console.log("\n== " + t + " = " + arr.length + " 条");
  const g = new Map();
  for (const x of arr) { const k = x.own || "(未归属例程)";
    if (!g.has(k)) g.set(k, []); g.get(k).push(x); }
  for (const [k, v] of [...g.entries()].sort((a, b) => a[1].length - b[1].length || a[0].localeCompare(b[0]))) {
    const bound = v.filter((x) => isInsnStart[x.ph]).length;
    console.log("  " + k + "  站=" + v.length + " 指令边界复核通过=" + bound);
    for (const x of v) console.log("      ph$" + hex4(x.ph) + "  " + x.txt +
      (isInsnStart[x.ph] ? "" : "   [不在指令边界＝疑似数据巧合]") +
      (x.base !== 0x4a ? "   [基址$" + x.base.toString(16) + "≠4a]" : "")); }
};
/* 边界复核的第二半：一条**不在指令起点**的命中，必须能证明它「落在某条对齐指令的内部」
 * （即存在 p<ph<p+len 且 p 是指令起点）。否则它既不是写手也不能被排除——单列成未判定。*/
const encloses = new Int32Array(P.length).fill(-1);
for (const r of SS.routines) for (const [lo, hi] of r.spans) { let p = lo;
  while (p < hi && p < P.length) { const d = decAt(p); if (!d || !(d.len > 0)) { p++; continue; }
    for (let q = p; q < Math.min(p + d.len, P.length); q++) encloses[q] = p;
    p += d.len; } }
/* 三分法（**不要**把「静态图外」当成「未排除的写手」）：
 *   cand          已证 spans 内 + 落在指令起点 ⇒ 真写手候选
 *   operandCoinc  已证 spans 内 + 落在某条对齐指令**内部** ⇒ 操作数字节巧合，可排除
 *   outsideMap    根本不在已证 spans 覆盖范围（数据/图形/未证代码）⇒ 静态无权判断，
 *                 由动态层负责：带内每条 $4a..$50 写入都反解到写指令起点＋重放闭合。*/
const operandCoinc = [], outsideMap = [], undetermined = [];
for (const x of rows) { if (isInsnStart[x.ph]) continue;
  const p = encloses[x.ph];
  if (p >= 0 && p < x.ph) operandCoinc.push({ ...x, inside: p });
  else if (p < 0) outsideMap.push(x); else undetermined.push(x); }
module.exports = { rows, ins, byt, indW, isInsnStart, encloses, operandCoinc, undetermined, outsideMap, LO, HI,
  cand: ins.filter((r) => isInsnStart[r.ph]) };
if (require.main !== module) return;
console.log("PRG 长度=" + P.length + "  已证例程=" + SS.routines.length + "  目标区间 $" +
  LO.toString(16) + "-$" + HI.toString(16) + "（X 变址，X=0..6）");
print("基址恰为 $4a..$50 的写手指令（超集，含数据巧合）", ins);
print("基址在区间外但变址可落入区间（如 sta $44,X）", byt);
lines("[X1] 非指令边界命中的归因");
console.log("  操作数巧合（确证落在某条对齐指令内部，可排除）=" + operandCoinc.length +
  "  已证 spans 内但既非起点也非操作数=" + undetermined.length +
  (undetermined.length ? "：" + undetermined.map((x) => "ph$" + hex4(x.ph)).join(" ") : "") +
  "\n  静态图外（不在任何已证 spans 内＝数据/未证代码，静态不作数，交动态层）=" + outsideMap.length);
const g3 = new Map();
for (const x of operandCoinc) { const k = x.own || "(未归属)";
  if (!g3.has(k)) g3.set(k, []); g3.get(k).push(x); }
for (const [k, v] of [...g3.entries()].sort((a, b) => b[1].length - a[1].length).slice(0, 12))
  console.log("    " + k + " ×" + v.length + " 例：" + v.slice(0, 3)
    .map((x) => "ph$" + hex4(x.ph) + " 落在 ph$" + hex4(x.inside) + " 内").join(" / "));
console.log("\n== 间接写盲区（已证 spans 内的 (zp),Y / (zp,X) 存储，共 " + indW.length +
  " 条；这些站的落点静态不可判，动态层须单独记账）");
const g2 = new Map();
for (const x of indW) g2.set(x.own, (g2.get(x.own) || 0) + 1);
for (const [k, v] of [...g2.entries()].sort((a, b) => b[1] - a[1])) console.log("  " + k + " ×" + v);
