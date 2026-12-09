"use strict";
/* P5b22 分析层：$4A,X（家族选择位）写手归属＋bit 生命周期。离带分析，不跑机器。
 * [C0] 量具校验：未反解／缺壳／PK 记账／事件计数
 * [C1] 写手站归属表：站→例程、语义写入次数（RMW 两条算一次）、bit7 置/清/保持、位剖面
 * [C2] **主证：按写事件重放七槽值**（漏一个写手必然 mismatch ⇒ 「置位写手是否全归属」的
 *      可证伪判据）。影子状态从首个 T 快照起，按 seq 顺序施加每条 W/PK/IV，
 *      之后每个 T（tick 入口）与 F（帧末）快照逐槽比较。
 * [C3] bit7 生命周期与家族调用的集合恒等：SET/CLEAR 站、SET→首次家族调用的 tick 时延、
 *      「CLEAR 之后到下一次 SET 之间家族调用=0」「家族调用发生时 bit7 必为 1」两条反例计数
 * [C4] 位语义：每 bit 的置位站/清除站集合、出现过的值→站
 * [C5] 静态↔动态：动态站 ⊆ 静态候选？静态登记而带内 0 执行的站清单；间接写盲区是否命中
 * [L3] 干预对照：--base/--iv 逐行比对＋首个分叉＋家族调用增减
 * 零规则落地：不命名 R-MOVE-2、不连 Game::tick()。*/
const fs = require("fs");
const argv = process.argv.slice(2), arg = (n, d) => { const i = argv.indexOf(n); return i >= 0 ? argv[i + 1] : d; };
const LO = 0x4a, NSLOT = 7, BIT7 = 0x80;
const rd = (f) => fs.readFileSync(f, "utf8").trim().split("\n").filter(Boolean).map((l) => JSON.parse(l));
const lines = (t) => console.log("\n== " + t);
const pad = (s, n) => String(s) + " ".repeat(Math.max(0, n - String(s).length));

function analyze(file, tag) {
  const L = rd(file);
  const ev = { T: [], E: [], W: [], F: [], PK: [], IV: [] };
  for (const x of L) (ev[x.t] || (ev[x.t] = [])).push(x);
  console.log("### " + tag + "  " + file + "  行=" + L.length +
    "  " + Object.entries(ev).filter(([, v]) => v.length).map(([k, v]) => k + "=" + v.length).join(" "));
  /* [C0] */
  lines("[C0] 量具校验");
  const unres = ev.W.filter((w) => !w.ip);
  console.log("  W 未反解=" + unres.length + "  PK（磁带 poke 命中 $4a..$50）=" + ev.PK.length +
    "  IV=" + ev.IV.length + "  tick 入口=" + ev.T.length + "  帧末快照=" + ev.F.length);
  const famEv = ev.E.filter((e) => e.m === "cmd" || e.m === "neg");
  console.log("  家族调用事件 cmd=" + ev.E.filter((e) => e.m === "cmd").length +
    " neg=" + ev.E.filter((e) => e.m === "neg").length +
    " 成员事件种类=" + [...new Set(ev.E.map((e) => e.m))].sort().join(","));
  /* [C1] 站归属 */
  lines("[C1] 写手站归属（语义次数＝RMW 两条合并后）");
  const st = new Map();
  for (const w of ev.W) { const k = w.ip || "(未反解)" + w.pc;
    if (!st.has(k)) st.set(k, { ip: w.ip || null, txt: w.txt, own: w.own, n: 0, sem: 0,
      set7: 0, clr7: 0, keep7: 0, slots: new Set(), vals: new Map(), bits: new Array(8).fill(0),
      bitsClr: new Array(8).fill(0), frames: [], stk: new Map(), md: w.md });
    const s = st.get(k); s.n++;
    const isRmw = /^(asl|lsr|rol|ror|inc|dec)$/.test((w.txt || "").split(" ")[0]);
    const sem = (isRmw && w.vpre === w.v) ? 0 : 1;      // RMW 第一条＝回写原值，不计语义
    s.sem += sem;
    const b = (w.slot << 8) | sem; void b;
    const p7 = (w.vpre & BIT7) ? 1 : 0, q7 = (w.v & BIT7) ? 1 : 0;
    if (p7 === 0 && q7 === 1) s.set7 += sem; else if (p7 === 1 && q7 === 0) s.clr7 += sem; else s.keep7 += sem;
    s.slots.add(w.slot);
    s.vals.set(w.v, (s.vals.get(w.v) || 0) + sem);
    for (let i = 0; i < 8; i++) {
      if (!(w.vpre & (1 << i)) && (w.v & (1 << i))) s.bits[i] += sem;
      if ((w.vpre & (1 << i)) && !(w.v & (1 << i))) s.bitsClr[i] += sem; }
    if (sem) { s.frames.push(w.f);
      s.stk.set(w.stk || "-", (s.stk.get(w.stk || "-") || 0) + 1); } }
  const bySem = [...st.values()].sort((a, b) => b.sem - a.sem);
  console.log("  站数=" + st.size + "  W 事件=" + ev.W.length +
    " 语义写入=" + bySem.reduce((a, s) => a + s.sem, 0) +
    " 未反解站=" + bySem.filter((s) => !s.ip).length + " 未归属例程站=" + bySem.filter((s) => s.ip && !s.own).length);
  console.log("  " + pad("站", 12) + pad("指令", 22) + pad("所属例程", 30) + pad("语义次", 7) +
    pad("置7", 5) + pad("清7", 5) + pad("保持", 5) + "槽");
  for (const s of bySem) console.log("  " + pad(s.ip, 12) + pad(s.txt, 22) + pad(s.own || "-", 30) +
    pad(s.sem, 7) + pad(s.set7, 5) + pad(s.clr7, 5) + pad(s.keep7, 5) +
    [...s.slots].sort((a, b) => a - b).join(","));
  /* [C2] 重放 */
  lines("[C2] 按写事件重放七槽值（主证：漏写手必然 mismatch）");
  let sh = null, cmpT = 0, badT = 0, cmpF = 0, badF = 0; const badEx = [];
  let lastS = -1, orderBad = 0;
  for (const x of L) {
    if (x.s <= lastS) orderBad++; lastS = x.s;
    if (x.t === "W" || x.t === "PK" || x.t === "IV") {
      const v = x.t === "IV" ? x.to : x.v; const i = (x.addr - LO);
      if (sh && i >= 0 && i < NSLOT) sh[i] = v & 0xff; }
    else if (x.t === "T" || x.t === "F") {
      if (!sh) { sh = x.q4a.slice(); continue; }
      const isT = x.t === "T";
      if (isT) cmpT++; else cmpF++;
      for (let i = 0; i < NSLOT; i++) if (sh[i] !== x.q4a[i]) {
        if (isT) badT++; else badF++;
        if (badEx.length < 12) badEx.push(x.t + " f" + x.f + " slot" + i +
          " 预测$" + sh[i].toString(16) + " 观测$" + x.q4a[i].toString(16)); } } }
  console.log("  seq 乱序=" + orderBad + "  tick 快照比较=" + cmpT + " 失配槽次=" + badT +
    "  帧末比较=" + cmpF + " 失配槽次=" + badF);
  if (badEx.length) for (const e of badEx) console.log("    " + e);
  /* [C3] bit7 生命周期 */
  lines("[C3] bit7 生命周期与家族调用的集合恒等");
  const per = Array.from({ length: NSLOT }, () => ({ tl: [], fam: [] }));
  for (const w of ev.W) { const sem = !(/^(asl|lsr|rol|ror|inc|dec)$/.test((w.txt || "").split(" ")[0]) && w.vpre === w.v);
    if (!sem) continue;
    const p7 = (w.vpre & BIT7) ? 1 : 0, q7 = (w.v & BIT7) ? 1 : 0;
    if (p7 !== q7) per[w.slot].tl.push({ kind: q7 ? "SET" : "CLR", s: w.s, f: w.f, tk: w.tk,
      ip: w.ip, own: w.own, from: w.vpre, to: w.v, stk: w.stk }); }
  for (const e of ev.E) if (e.m === "cmd" || e.m === "neg") per[e.X].fam.push({ s: e.s, f: e.f, tk: e.tk, m: e.m });
  let noPrecedingSet = 0, famWithBit7_0 = 0, famAfterClr = 0; const ex = [];
  for (let i = 0; i < NSLOT; i++) {
    const p = per[i]; if (!p.tl.length && !p.fam.length) continue;
    let state = null; const lat = [];
    for (const t of p.tl.sort((a, b) => a.s - b.s)) {
      const prev = state; state = t.kind === "SET" ? 1 : 0;
      if (t.kind === "SET" && prev === 1) { /* 连续置位：不视为反例（幂等写入） */ }
    }
    let lastSet = null, lastClr = null;
    const tl = p.tl.slice().sort((a, b) => a.s - b.s);   // **拷贝**：下面按事件序消耗，不能破坏 p.tl
    const q = tl.slice();
    for (const fm of p.fam) {
      while (q.length && q[0].s < fm.s) { const t = q.shift(); if (t.kind === "SET") lastSet = t; else lastClr = t; }
      if (!lastSet) { noPrecedingSet++; if (ex.length < 8) ex.push("fam 无前置 SET: f" + fm.f + " slot" + i + " " + fm.m); }
      else if (lastClr && lastClr.s > lastSet.s) { famAfterClr++;
        if (ex.length < 8) ex.push("fam 发生在 CLR 之后: f" + fm.f + " slot" + i + " " + fm.m); }
      else { lat.push(fm.tk - lastSet.tk);
        if (i === 0 || i === 2) { /* 记录 */ } }
      /* 事件层校验：家族调用时刻 [E] 记的 v4a bit7 */ }
    for (const e of ev.E) if (e.m === "cmd" && e.X === i && !(e.v4a & BIT7)) famWithBit7_0++;
    const ss = p.tl.filter((t) => t.kind === "SET"), cl = p.tl.filter((t) => t.kind === "CLR");
    const cnt = (arr, k) => [...arr.reduce((mp, t) => mp.set(t[k], (mp.get(t[k]) || 0) + 1), new Map())]
      .sort((a, b) => b[1] - a[1]);
    console.log("  slot" + i + " SET=" + ss.length + " CLR=" + cl.length + " 家族调用=" + p.fam.length +
      "  SET站=" + JSON.stringify(cnt(ss, "ip")) + "  CLR站=" + JSON.stringify(cnt(cl, "ip")) +
      (lat.length ? "  SET→家族 tick 时延分位=" + JSON.stringify(lat.slice(0, 8)) : "")); }
  console.log("  反例：家族调用无前置 SET=" + noPrecedingSet +
    "  CLR 之后仍有家族调用=" + famAfterClr + "  cmd 入口现场 bit7=0=" + famWithBit7_0);
  for (const e of ex) console.log("    " + e);
  lines("[C3b] bit7=1 的 tick 多重集 ↔ 家族调用（本工具独立观测路径复核 P5b21 的 L1）");
  { const setTk = new Map(); // slot -> Set(tk)
    for (const t of ev.T) { const X = t.X; if (!setTk.has(X)) setTk.set(X, new Set());
      if (t.q4a[X] & BIT7) setTk.get(X).add(t.tk); }
    const famTk = new Map();
    for (const e of ev.E) if (e.m === "cmd") { if (!famTk.has(e.X)) famTk.set(e.X, new Set()); famTk.get(e.X).add(e.tk); }
    let tp = 0, fn = 0, fp = 0;
    for (const [X, st] of setTk) { const ft = famTk.get(X) || new Set();
      for (const tk of st) ft.has(tk) ? tp++ : fn++;
      for (const tk of ft) if (!st.has(tk)) fp++;
      console.log("  slot" + X + " bit7=1 的 tick=" + st.size + " 其中走 cmd=" + [...st].filter((t) => ft.has(t)).length +
        "  cmd 总数=" + ft.size); }
    console.log("  恒等检查 TP=" + tp + " FN=" + fn + "（bit7=1 但没走 cmd）FP=" + fp + "（走了 cmd 但 bit7=0）"); }

  lines("[C3c] SET→CLR 窗口（bit7 是电平不是脉冲：一次置位服务多少次家族调用）");
  for (let i = 0; i < NSLOT; i++) {
    const p = per[i]; if (!p.tl.length) continue;
    const evs = p.tl.slice().sort((a, b) => a.s - b.s);
    const rows = [];
    for (let j = 0; j < evs.length; j++) {
      if (evs[j].kind !== "SET") continue;
      let end = null; for (let k = j + 1; k < evs.length; k++) if (evs[k].kind === "CLR") { end = evs[k]; break; }
      const lo = evs[j].s, hi = end ? end.s : Number.MAX_SAFE_INTEGER;
      const fams = p.fam.filter((f) => f.s > lo && f.s < hi);
      const setN = evs.filter((e, k2) => e.kind === "SET" && k2 > j && k2 < (end ? j + 99 : 99) && e.s < hi).length;
      rows.push("SET@" + evs[j].ip + "(f" + evs[j].f + ",tk" + evs[j].tk + ") → " +
        (end ? "CLR@" + end.ip + "(f" + end.f + ") " : "CLR@带末 ") +
        "窗口 tick=" + ((end ? end.tk : evs[evs.length - 1].tk) - evs[j].tk) + " cmd=" + fams.length +
        " 首次时延=" + (fams.length ? fams[0].tk - evs[j].tk : "-")); }
    console.log("  slot" + i + "  窗口数=" + rows.length + "\n    " + rows.join("\n    ")); }

  /* [C6] 置位站的调用上下文（谁把 bit7 写成 1：写手指令 + 硬件栈 caller）*/
  lines("[C6] bit7 置位/清除事件的 caller 归属");
  const ctx = new Map();
  for (const w of ev.W) { const sem = !(/^(asl|lsr|rol|ror|inc|dec)$/.test((w.txt || "").split(" ")[0]) && w.vpre === w.v);
    if (!sem || (w.vpre & BIT7) === (w.v & BIT7)) continue;
    const k = (w.v & BIT7 ? "SET " : "CLR ") + w.ip + " " + w.own + " <- " +
      (w.c0 ? (w.c0.ph + "@" + (w.c0.own || "?")) : "无栈返回址") + " <- " +
      (w.c1 ? (w.c1.ph + "@" + (w.c1.own || "?")) : "-");
    if (!ctx.has(k)) ctx.set(k, { n: 0, slots: new Set(), frames: [], vals: new Set(), post: [] });
    const c = ctx.get(k); c.n++; c.slots.add(w.slot); c.frames.push(w.f); c.vals.add("$" + w.v.toString(16));
    if (!c.idx) { c.idx = new Set(); }
    if (w.post) c.idx.add((w.post.v43 & 0x7f) + "(raw $" + w.post.v43.toString(16) + ")");
    if (c.post.length < 3) c.post.push("f" + w.f + " post v43=$" + (w.post.v43.toString(16)) +
      " v3c=$" + w.post.v3c.toString(16) + " v369=$" + w.post.v369.toString(16) +
      " v316=" + w.post.v316); }
  for (const [k, c] of [...ctx.entries()].sort((a, b) => b[1].n - a[1].n))
    console.log("  " + k + "  ×" + c.n + "  槽=" + [...c.slots].join(",") + "  写值=" + [...c.vals].join(",") +
      "  写后选择子低7位=" + [...c.idx].join(",") +
      "\n      帧=" + c.frames.slice(0, 14).join(",") + "\n      " + c.post.join(" | "));
  /* [C4] 位语义 */
  lines("[C4] 位剖面（哪些站置/清哪一位）");
  for (let b = 7; b >= 0; b--) {
    const s = bySem.filter((x) => x.bits[b] || x.bitsClr[b]);
    if (!s.length) { console.log("  bit" + b + " 带内从未变化"); continue; }
    console.log("  bit" + b + " 置位站=" + s.filter((x) => x.bits[b]).map((x) => x.ip + "×" + x.bits[b]).join(",") +
      " | 清除站=" + s.filter((x) => x.bitsClr[b]).map((x) => x.ip + "×" + x.bitsClr[b]).join(",")); }
  const valC = new Map();
  for (const s of bySem) for (const [v, n] of s.vals) valC.set(v, (valC.get(v) || 0) + n);
  console.log("  写入值直方图 top16=" + JSON.stringify([...valC.entries()].sort((a, b) => b[1] - a[1])
    .slice(0, 16).map(([v, n]) => "$" + v.toString(16) + "×" + n)));
  const v7 = [...valC.keys()].filter((v) => v & BIT7), v0 = [...valC.keys()].filter((v) => !(v & BIT7));
  console.log("  写入值里 bit7=1 的有 " + v7.length + " 种（" + v7.sort((a,b)=>a-b).map(v=>"$"+v.toString(16)).join(",") + "）" +
    "，bit7=0 的 " + v0.length + " 种");
  /* 每个 bit7=1 的写入值：是哪个站写的 */
  const w1 = bySem.filter((s) => [...s.vals.keys()].some((v) => v & BIT7));
  console.log("  能写出 bit7=1 的站=" + w1.length + " 个");
  for (const s of w1) console.log("    " + s.ip + "  " + pad(s.txt, 20) + pad(s.own || "-", 28) +
    " 值=" + [...s.vals.entries()].filter(([v]) => v & BIT7).map(([v, n]) => "$" + v.toString(16) + "×" + n).join(",") +
    "  调用上下文=" + JSON.stringify([...s.stk.entries()].sort((a, b) => b[1] - a[1]).slice(0, 3)));
  /* [C5] 静态↔动态 */
  lines("[C5] 静态候选 ↔ 动态执行");
  const STt = require("./bit4a_static.js");
  const cand = new Set(STt.ins.filter((r) => STt.isInsnStart[r.ph]).map((r) => "ph$" + r.ph.toString(16)));
  const dyn = new Set(bySem.filter((s) => s.ip).map((s) => s.ip));
  const notCand = [...dyn].filter((d) => !cand.has(d));
  console.log("  静态（指令边界复核通过）=" + cand.size + "  动态执行站=" + dyn.size +
    "  动态但不在静态候选=" + notCand.length + (notCand.length ? " " + notCand.join(",") : ""));
  const idle = [...cand].filter((c) => !dyn.has(c));
  console.log("  静态登记但本带 0 执行=" + idle.length + "：" + idle.join(" "));
  return { bySem, ev, per };
}
const base = arg("--base", null), iv = arg("--iv", null);
let B = null;
if (base && iv) {
  /* IV 事件只记干预本身，不改变机器状态（clear=0 时写入值不变）；比较前剥掉，
   * 否则假手术会因为「多了一行 IV」被误报成全带差异（P5b21 §2 同类勘误）。*/
  const A = rd(base).filter((x) => x.t !== "IV"), C = rd(iv).filter((x) => x.t !== "IV");
  const norm = (x) => { const o = { ...x }; delete o.s; delete o.ic; delete o.iv; return JSON.stringify(o); };
  let first = -1, diff = 0; const dts = new Map();
  const n = Math.max(A.length, C.length);
  for (let i = 0; i < n; i++) { const a = A[i] ? norm(A[i]) : "<EOF>", c = C[i] ? norm(C[i]) : "<EOF>";
    if (a !== c) { diff++; if (first < 0) first = i;
      const t = (C[i] && C[i].t) || (A[i] && A[i].t) || "?"; dts.set(t, (dts.get(t) || 0) + 1); } }
  console.log("== [L3] 干预对照 base=" + base + " iv=" + iv);
  console.log("  行数 base=" + A.length + " iv=" + C.length + " 位置对齐差异行=" + diff +
    " 首个分叉行=" + first + (first >= 0 ? " (" + (C[first] ? JSON.stringify(C[first]).slice(0, 160) : "EOF") + ")" : ""));
  console.log("  差异按事件类型=" + JSON.stringify([...dts.entries()].sort((a, b) => b[1] - a[1])));
  /* [L3b] 按**帧**对齐的快照比较（位置对齐在分叉后必然整体错位，不能用来判断牵连）*/
  const snap = (R) => { const mp = new Map(); for (const x of R) if (x.t === "F") mp.set(x.f, x.q4a); return mp; };
  const SA = snap(A), SC = snap(C);
  let firstDiff = null; const diffSlots = new Map();
  for (const f of [...SA.keys()].sort((a, b) => a - b)) { if (!SC.has(f)) continue;
    const d = []; for (let i = 0; i < NSLOT; i++) if (SA.get(f)[i] !== SC.get(f)[i]) d.push(i);
    if (d.length) { if (firstDiff === null) firstDiff = f; diffSlots.set(f, d); } }
  const frames = [...diffSlots.keys()].sort((a, b) => a - b);
  const slotHit = new Map(); for (const f of frames) for (const i of diffSlots.get(f)) slotHit.set(i, (slotHit.get(i) || 0) + 1);
  console.log("  [L3b] 帧末快照按帧对齐：首个差异帧=" + firstDiff + " 差异帧数=" + frames.length +
    "（共比较 " + Math.min(SA.size, SC.size) + " 帧）  涉及槽=" + JSON.stringify([...slotHit.entries()]));
  console.log("  [L3b] 前 8 个差异帧的涉事槽=" + frames.slice(0, 8).map((f) => "f" + f + ":" + diffSlots.get(f).join("/")).join(" "));
  /* 干预帧现场：其它槽是否被牵连 */
  if (firstDiff !== null) { const a = SA.get(firstDiff), c = SC.get(firstDiff);
    console.log("  [L3b] 首个差异帧 f" + firstDiff + " 基线=" + a.map((v) => "$" + v.toString(16)).join(" ") +
      "  干预=" + c.map((v) => "$" + v.toString(16)).join(" ")); }
  const cnt = (R, t, m) => R.filter((x) => x.t === "E" && x.m === (m || t) ).length;
  for (const t of ["cmd", "neg", "switch", "flag", "gate", "partner", "objgate"])
    console.log("  " + t + ": base=" + cnt(A, "E", t) + " iv=" + cnt(C, "E", t));
  console.log("  W 事件: base=" + A.filter((x) => x.t === "W").length + " iv=" + C.filter((x) => x.t === "W").length);
  console.log("  W 中 bit7 置位语义次数: base=" + A.filter((x) => x.t === "W" && !(x.vpre & 0x80) && (x.v & 0x80)).length +
    " iv=" + C.filter((x) => x.t === "W" && !(x.vpre & 0x80) && (x.v & 0x80)).length);
  B = 1;
} else if (arg("--file", null) || argv[0] && !argv[0].startsWith("--")) {
  analyze(argv[0], "带"); }
else console.log("用法: node bit4a_life2.js <jsonl>   或   --base <jsonl> --iv <jsonl>");
