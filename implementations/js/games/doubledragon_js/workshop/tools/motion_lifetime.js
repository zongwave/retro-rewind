"use strict";
/* P5b8 R-MOVE-2 参数生命周期对拍工具（纯离带分析：两份既有证据互校，不跑机器）。
 * 输入：
 *   --writes <jsonl>   motion_probe.js --mode param --json 的 $0316,x 写入普查
 *                      （生产命令：node tools/motion_probe.js --mode param --frames 6000
 *                        --win 0-6000 --json /tmp/p0316.jsonl）
 *   --trace  <jsonl>   dd2-trace/v3 golden（帧末 dist=$0316,x 与内核 K 事件流）
 * 输出三节：
 *   A 探针↔golden 互校：每帧帧末 dist 必须等于该槽最后一次写入值（通道自证）；
 *   B 段生命周期：d 从被装载成非零到被清 0 的「段」——装载站/值/长度/段内是否恒值/清零站；
 *   C 派发节拍：段内哪些帧出现该槽的 K(d>0) 事件（全带帧数 vs 事件数 vs 间隔分布）。
 * 口径：本工具只观测「参数何时被谁写、写后是否恒值、内核在哪些帧跑」，不命名规则。 */
const fs = require("fs");
const argv = process.argv.slice(2);
const arg = (n, d) => { const i = argv.indexOf(n); return i >= 0 ? argv[i + 1] : d; };
const W = arg("--writes", "/tmp/p0316.jsonl");
const T = arg("--trace", "tapes/trace_play1_v3.jsonl");
const writes = fs.readFileSync(W, "utf8").trim().split("\n").filter(Boolean).map(JSON.parse);
const rows = fs.readFileSync(T, "utf8").trim().split("\n").map(JSON.parse);
const hex2 = (h, i) => parseInt(h.substr(i * 2, 2), 16);
const Kev = /^K(\d+):([0-9a-f]{2})([0-9a-f]{2})$/;

// ── A 通道互校 ──────────────────────────────────────────────────────────────
const last = new Array(7).fill(null);
let a = 0, aBad = [];
const writesByFrame = new Map();
for (const w of writes) {
  if (!writesByFrame.has(w.f)) writesByFrame.set(w.f, []);
  writesByFrame.get(w.f).push(w);
}
for (let f = 0; f < rows.length; f++) {
  for (const w of (writesByFrame.get(f) || [])) last[w.slot] = w.post;
  for (let s = 0; s < 7; s++) {
    if (last[s] === null) continue;             // 该槽尚未被写过（开机前）
    const want = hex2(rows[f].dist, s);
    if (want !== last[s]) { aBad.push(`f${f} s${s} golden=${want.toString(16)} probe=${last[s].toString(16)}`); a++; }
    else a++;
  }
}
console.log(`A 通道互校：比对 ${a} 个(帧,槽)帧末 dist，失配 ${aBad.length}`);
for (const x of aBad.slice(0, 6)) console.log("   ", x);

// ── B 段生命周期 ─────────────────────────────────────────────────────────────
const DECAY = "slot_decay_tail_81ca@";   // routineOf 注法=name@entryPhys
const siteOf = w => `${w.start === null ? "?" : "ph$" + w.start.toString(16)}:${w.routine}`;
const segs = [];
{
  const open = new Array(7).fill(null);
  for (const w of writes) {
    const s = w.slot, cur = open[s];
    if (w.post !== 0) {
      if (!cur) {
        open[s] = { slot: s, f: w.f, start: w, last: w, cur: w.post,
          decay: 0, other: 0, same: 0, vals: [w.post] };
      } else {
        if (w.post === cur.cur) cur.same++;            // 同值重写（各 handler 反复装载同一常数）
        else { if (String(w.routine).startsWith(DECAY)) cur.decay++; else cur.other++; cur.vals.push(w.post); }
        cur.last = w; cur.cur = w.post;
      }
    } else if (cur) {
      cur.clear = w; segs.push(cur); open[s] = null;
    }
  }
  for (let s = 0; s < 7; s++) if (open[s]) segs.push(open[s]);
}
for (const g of segs) g.to = g.clear ? g.clear.f : rows.length;   // 段覆盖 [f, to)
segs.sort((x, y) => x.slot - y.slot || x.f - y.f);

// ── C 派发节拍：K 事件按(帧,槽)索引 ──────────────────────────────────────────
const kAt = new Map();      // "f,s" -> {theta,dist}
for (let f = 0; f < rows.length; f++)
  for (const e of (rows[f].mev || "").split(";").filter(Boolean)) {
    const m = e.match(Kev); if (!m) continue;
    kAt.set(`${f},${+m[1]}`, { theta: parseInt(m[2], 16), dist: parseInt(m[3], 16) });
  }
console.log(`B 段生命周期：共 ${segs.length} 个非零 d 段（全带 ${rows.length} 帧、7 槽）`);
const hist = {};
let constOk = 0, decayOnly = 0, oddSeg = [], segK = 0, zeroK = [];
for (const g of segs) {
  const len = g.to - g.f;
  const ks = []; for (let f = g.f; f < g.to; f++) if (kAt.has(`${f},${g.slot}`)) ks.push(f);
  segK += ks.length;
  const gaps = ks.slice(1).map((f, i) => f - ks[i]);
  hist[`${len}帧/${ks.length}K`] = (hist[`${len}帧/${ks.length}K`] || 0) + 1;
  const uniq = [...new Set(g.vals)];
  if (g.decay === 0 && g.other === 0) constOk++;      // 值恒（可有同值重写）
  if (g.decay === 0) decayOnly++;                     // 未经衰减尾折半
  if (g.other || g.decay) oddSeg.push(`s${g.slot} f${g.f}→${g.to} 值链[${g.vals.join(",")}] `
    + `装载站=${siteOf(g.start)} 改写:衰减尾 ${g.decay}/其它站 ${g.other}/同值重写 ${g.same} `
    + `派发 ${ks.length}/${len}`);
  if (ks.length === 0) zeroK.push(`s${g.slot} f${g.f}→${g.to} d=${g.start.post}(${siteOf(g.start)}) 零派发`);
  g.kn = ks.length; g.len = len; g.gaps = gaps; g.kframes = ks;
}
console.log(`   段内 d 恒值(只可能被同值重写) ${constOk}/${segs.length}；全程未经衰减尾折半 ${decayOnly}/${segs.length}；`
  + `段内核派发合计 ${segK}`);
console.log("   段长/派发数分布:", Object.entries(hist).sort((a, b) => b[1] - a[1]).slice(0, 14)
  .map(([k, v]) => k + "×" + v).join(" "));
for (const x of oddSeg.slice(0, 10)) console.log("   段内改写:", x);
for (const x of zeroK.slice(0, 8)) console.log("   零派发段:", x);
const withK = segs.filter(g => g.kn > 0);
const gapsAll = withK.flatMap(g => g.gaps || []);
const gapHist = gapsAll.reduce((o, g) => { o[g] = (o[g] || 0) + 1; return o; }, {});
const par = {};
for (const g of withK) for (const f of g.kframes) par[f & 1] = (par[f & 1] || 0) + 1;
console.log("   有派发的段 " + withK.length + "/" + segs.length + "；逐帧派发(比=1)的段 "
  + withK.filter(g => g.kn === g.len).length
  + "；相邻派发间隔分布 " + JSON.stringify(gapHist)
  + "；派发帧奇偶分布 " + JSON.stringify(par) + "（帧号&1）");
console.log("   装载站分布:", Object.entries(segs.reduce((o, g) => {
  const k = siteOf(g.start) + "→" + g.start.post; o[k] = (o[k] || 0) + 1; return o; }, {}))
  .sort((x, y) => y[1] - x[1]).slice(0, 12).map(([k, v]) => k + "×" + v).join(" | "));
console.log("   清零站分布:", Object.entries(segs.filter(g => g.clear).reduce((o, g) => {
  const k = siteOf(g.clear); o[k] = (o[k] || 0) + 1; return o; }, {}))
  .sort((x, y) => y[1] - x[1]).map(([k, v]) => k + "×" + v).join(" | "));
