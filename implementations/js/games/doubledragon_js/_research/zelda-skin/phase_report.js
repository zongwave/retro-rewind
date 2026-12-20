"use strict";
/* zelda-skin P-Z2：把 billy_attr.js --mode=tl 的输出压成「相位段表」，用于选窗（验收①）。
 * 只读现算，零仓库写入。级别＝〔实测〕（复算命令见 README §七 / dd2-sprites.md §7）。
 * 相位判据全部是**观测级启发式**（图形几何＋槽表读数），不是行为规则、不是状态机解码：
 *   FLAT 倒地/俯身  bbox 高 <= --flatH(24)
 *   AIR  离地       py <= 站立基线 - --airD(8)（基线＝本窗 py 众数，现算）
 *   WIDE 宽幅帧     bbox 宽 >= 站立宽众数 + --wideD(8)（拳/踢伸展与倒地横陈共用这一维，故与 FLAT 互斥优先）
 *   其余按 px 是否在装载帧间移动分 WALK / STAND
 * 另单列 $43 值段（观测级标记，含义未归属＝不写成状态机）。
 * 例：node billy_attr.js --mode=tl --tape=../../workshop/tapes/tape_play_l4.json --lo=7009 --hi=15299 --out=/tmp/tl.txt --quiet
 *     node phase_report.js --in=/tmp/tl.txt --slot=0
 */
const fs = require("fs");
const arg = (k, d) => { const a = process.argv.find(s => s.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d; };
const rows = [];
for (const line of fs.readFileSync(arg("in"), "utf8").split("\n")) {
  const m = line.match(/^\s*(\d+)\s+(\d+)\s+(\d+)\s+(\d+)x(\d+)\s+Y\s*(-?\d+)\s+X\s*(-?\d+)\s+px=\s*(-?\d+)\s+py=\s*(-?\d+)\s+\$43=([0-9a-f]+)\s+\$6C=([0-9a-f]+)\s+scr=(\d+)\s+bits=([0-9a-f]+)\s+[组章]=(\d+)(!?)\s+hi=(\d+)\s+\[([\d,]*)\]\s+t\[([0-9a-f,]*)\]\s+a\[([\d,]*)\]/);
  if (!m) continue;
  const slot = +m[2]; if (slot !== +arg("slot", "0")) continue;
  const tiles = (m[18] || "").split(",").filter(x => x !== "").map(x => parseInt(x, 16));
  rows.push({ f: +m[1], n: +m[3], w: +m[4], h: +m[5], y0: +m[6], x0: +m[7], px: +m[8], py: +m[9],
    rt: m[10], st: m[11], scr: +m[12], bits: +m[13], g: +m[14], hi: +m[16], idx: m[17], tiles, pals: m[19] });
}
if (!rows.length) { console.log("# 无行（--in/--slot 核对）"); process.exit(1); }
const mode = a => { const c = new Map(); for (const v of a) c.set(v, (c.get(v) || 0) + 1); return [...c.entries()].sort((a, b) => b[1] - a[1])[0]; };
const basePy = mode(rows.map(r => r.py))[0];
const standW = mode(rows.filter(r => r.h > +arg("flatH", "24")).map(r => r.w))[0];
const hist = (k) => { const c = new Map(); for (const r of rows) c.set(r[k], (c.get(r[k]) || 0) + 1); return [...c.entries()].sort((a, b) => b[1] - a[1]); };
console.log(`# 行数=${rows.length} 帧跨度=${rows[0].f}..${rows[rows.length - 1].f} 槽=${arg("slot", "0")}`);
console.log(`# py 众数(站立基线)=${basePy}  站立宽众数=${standW}  枚数直方=` + hist("n").slice(0, 8).map(([k, v]) => `${k}:${v}`).join(" ") +
  `  bbox 直方=` + hist("wh").slice(0, 0).map(([k, v]) => `${k}:${v}`).join(" ") + hist("h").slice(0, 6).map(k => "H" + k[0] + ":" + k[1]).join(" "));
const cls = (r, prev) => {
  if (r.hi > 0 && r.n >= +arg("specN", "14")) return "SPEC";   // 用了切换半(>=$80)图块的高枚数段：含义未归属，单列不并入常规预算
  if (r.hi > 0) return "SPEC2";                                  // 用了切换半图块的低枚数段（本带＝段尾过关序列）
  if (r.h <= +arg("flatH", "24")) return "FLAT";
  if (r.py <= basePy - +arg("airD", "8")) return "AIR";
  if (r.w >= standW + +arg("wideD", "8")) return "WIDE";
  if (!prev || Math.abs(r.px - prev.px) < +arg("walkD", "2")) return "STAND";
  return "WALK";
};
let prev = null;
for (const r of rows) { r.cls = cls(r, prev); prev = r; }
const segs = [];
for (const r of rows) {
  const last = segs[segs.length - 1];
  if (last && last.cls === r.cls && r.f - last.f1 <= +arg("gap", "6")) { last.f1 = r.f; last.n++; last.hi = Math.max(last.hi, r.h); last.wm = Math.max(last.wm, r.w); last.rt.add(r.rt); }
  else segs.push({ cls: r.cls, f0: r.f, f1: r.f, n: 1, hi: r.h, wm: r.w, rt: new Set([r.rt]) });
}
console.log(`# 相位段（观测级启发式；$43 只列值不做解释；间隔>${arg("gap", "6")} 装载帧视为断段）`);
console.log("# 相位   起装载帧-止装载帧  装载帧数  bbox高max  bbox宽max  $43 观测值集合");
for (const s of segs.filter(s => s.n >= +arg("minN", "2")))
  console.log(`${s.cls.padEnd(6)} ${String(s.f0).padStart(6)}-${String(s.f1).padEnd(6)} ${String(s.n).padStart(4)}   ${String(s.hi).padStart(3)}      ${String(s.wm).padStart(3)}     ${[...s.rt].join(",")}`);
console.log(`# 各类装载帧合计=` + [...new Set(rows.map(r => r.cls))].map(c => `${c}=${rows.filter(r => r.cls === c).length}`).join(" "));
console.log(`# $43 值直方(前 12)=` + hist("rt").slice(0, 12).map(([k, v]) => `${k}:${v}`).join(" "));
const need = ["STAND", "WALK", "WIDE", "AIR", "FLAT", "SPEC", "SPEC2"];
/* —— 皮肤预算（验收④）：按相位给出「不同 tile」与半区构成；逐类列，不并集当预算 —— */
const budget = (list, label) => {
  if (!list.length) return;
  const seen = new Map();
  for (const r of list) for (const tl of r.tiles) seen.set(tl, (seen.get(tl) || 0) + 1);
  const r0 = [...seen.keys()].filter(t => t < 0x80).sort((a, b) => a - b);
  const r1 = [...seen.keys()].filter(t => t >= 0x80).sort((a, b) => a - b);
  const sigs = new Set(); for (const r of list) for (const tl of r.tiles) sigs.add(tl);
  const perF = list.map(r => r.tiles.length);
  console.log(`${label.padEnd(22)} 装载帧=${String(list.length).padStart(5)} 单帧枚数 min/均值/max=${Math.min(...perF)}/${(perF.reduce((a, b) => a + b, 0) / list.length).toFixed(2)}/${Math.max(...perF)}` +
    ` 不同 tile=${seen.size}（R0 常驻=${r0.length} R1 切换=${r1.length}） 调色板槽=${[...new Set(list.flatMap(r => (r.pals || "").split(",").filter(x => x !== "")))].sort().join("/")}`);
  if (r1.length) console.log(`${"".padEnd(22)} R1 清单: ${r1.map(t => "$" + t.toString(16)).join(" ")}`);
};
console.log("# 皮肤预算（tile 数＝该类装载帧内出现过的不同 8x8 图块；逐类单列＝不并集当预算）");
for (const c of need.concat(["(全部)"])) budget(c === "(全部)" ? rows : rows.filter(r => r.cls === c), c);
/* 并集预算＝皮肤预算真数（验收④）：常规五相并集，与非常规段分列，避免 SPEC 段把常规预算撑大 */
const FIVE = ["STAND", "WALK", "WIDE", "AIR", "FLAT"];
budget(rows.filter(r => FIVE.includes(r.cls)), "★五相并集(常规)");
budget(rows.filter(r => !FIVE.includes(r.cls)), "★非常规段(SPEC+SPEC2)");
/* 覆盖度：各相位最短/最长段，给选窗建议 */
console.log("# 相位覆盖（段长>=3 才算可用）: " + need.map(c => {
  const g = segs.filter(s => s.cls === c && s.n >= 3);
  return `${c}=${g.length}段` + (g.length ? `(最长 ${g.sort((a, b) => b.n - a.n)[0].f0}-${g.sort((a, b) => b.n - a.n)[0].f1})` : "");
}).join(" "));
/* 最省窗：包含最多相类的最小帧跨度（暴力：以每段为起点向右扫） */
const pts = segs.filter(s => s.n >= 3);
let best = null;
for (let i = 0; i < pts.length; i++) {
  const seen = new Map();
  for (let j = i; j < pts.length; j++) { if (!seen.has(pts[j].cls)) seen.set(pts[j].cls, pts[j]); if (seen.size === need.size) { const span = pts[j].f1 - pts[i].f0; if (!best || span < best.span) best = { a: pts[i].f0, b: pts[j].f1, span, kinds: [...seen.keys()].join("+") }; break; } }
}
console.log("# 单窗最多相类覆盖: " + (best ? `${best.a}-${best.b}（${best.span} 装载帧，含 ${best.kinds}）` : "无单窗含全部 5 相 ⇒ 需多窗"));
