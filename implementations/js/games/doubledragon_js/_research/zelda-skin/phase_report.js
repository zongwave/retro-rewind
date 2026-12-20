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
  const me = line.match(/e\[([^\]]*)\]/);
  const ents = (me ? me[1] : "").split(/\s+/).filter(x => x).map(x => x.match(/^([0-9a-f]+):(\d)([HVP]*)$/)).filter(Boolean).map(x => ({ t: parseInt(x[1], 16), pal: +x[2], f: x[3] }));
  rows.push({ f: +m[1], n: +m[3], w: +m[4], h: +m[5], y0: +m[6], x0: +m[7], px: +m[8], py: +m[9],
    rt: m[10], st: m[11], scr: +m[12], bits: +m[13], g: +m[14], hi: +m[16], idx: m[17], tiles, pals: m[19], ents: ents.length ? ents : null });
}
if (!rows.length) { console.log("# 无行（--in/--slot 核对）"); process.exit(1); }
const V1 = process.argv.includes("--v1") || process.argv.includes("--v1=1");
const say = (...a) => { if (!V1) console.log(...a); };
const mode = a => { const c = new Map(); for (const v of a) c.set(v, (c.get(v) || 0) + 1); return [...c.entries()].sort((a, b) => b[1] - a[1])[0]; };
const basePy = mode(rows.map(r => r.py))[0];
const standW = mode(rows.filter(r => r.h > +arg("flatH", "24")).map(r => r.w))[0];
const hist = (k) => { const c = new Map(); for (const r of rows) c.set(r[k], (c.get(r[k]) || 0) + 1); return [...c.entries()].sort((a, b) => b[1] - a[1]); };
say(`# 行数=${rows.length} 帧跨度=${rows[0].f}..${rows[rows.length - 1].f} 槽=${arg("slot", "0")}`);
say(`# py 众数(站立基线)=${basePy}  站立宽众数=${standW}  枚数直方=` + hist("n").slice(0, 8).map(([k, v]) => `${k}:${v}`).join(" ") +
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
say(`# 相位段（观测级启发式；$43 只列值不做解释；间隔>${arg("gap", "6")} 装载帧视为断段）`);
say("# 相位   起装载帧-止装载帧  装载帧数  bbox高max  bbox宽max  $43 观测值集合");
for (const s of segs.filter(s => s.n >= +arg("minN", "2")))
  say(`${s.cls.padEnd(6)} ${String(s.f0).padStart(6)}-${String(s.f1).padEnd(6)} ${String(s.n).padStart(4)}   ${String(s.hi).padStart(3)}      ${String(s.wm).padStart(3)}     ${[...s.rt].join(",")}`);
say(`# 各类装载帧合计=` + [...new Set(rows.map(r => r.cls))].map(c => `${c}=${rows.filter(r => r.cls === c).length}`).join(" "));
say(`# $43 值直方(前 12)=` + hist("rt").slice(0, 12).map(([k, v]) => `${k}:${v}`).join(" "));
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
  say(`${label.padEnd(22)} 装载帧=${String(list.length).padStart(5)} 单帧枚数 min/均值/max=${Math.min(...perF)}/${(perF.reduce((a, b) => a + b, 0) / list.length).toFixed(2)}/${Math.max(...perF)}` +
    ` 不同 tile=${seen.size}（R0 常驻=${r0.length} R1 切换=${r1.length}） 调色板槽=${[...new Set(list.flatMap(r => (r.pals || "").split(",").filter(x => x !== "")))].sort().join("/")}`);
  if (r1.length) say(`${"".padEnd(22)} R1 清单: ${r1.map(t => "$" + t.toString(16)).join(" ")}`);
};
say("# 皮肤预算（tile 数＝该类装载帧内出现过的不同 8x8 图块；逐类单列＝不并集当预算）");
for (const c of need.concat(["(全部)"])) budget(c === "(全部)" ? rows : rows.filter(r => r.cls === c), c);
/* 并集预算＝皮肤预算真数（验收④）：常规五相并集，与非常规段分列，避免 SPEC 段把常规预算撑大 */
const FIVE = ["STAND", "WALK", "WIDE", "AIR", "FLAT"];
budget(rows.filter(r => FIVE.includes(r.cls)), "★五相并集(常规)");
budget(rows.filter(r => !FIVE.includes(r.cls)), "★非常规段(SPEC+SPEC2)");
/* 覆盖度：各相位最短/最长段，给选窗建议 */
say("# 相位覆盖（段长>=3 才算可用）: " + need.map(c => {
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
say("# 单窗最多相类覆盖: " + (best ? `${best.a}-${best.b}（${best.span} 装载帧，含 ${best.kinds}）` : "无单窗含全部 5 相 ⇒ 需多窗"));

/* ================== --v1：六相逐枚清单（P-Z3 阶段② V1） ==================
 * 六相＝站立/行走/攻击A/攻击B/受击/倒地；**段与枚全部由工具挑，不手算**：
 *   站立＝最长的 STAND 段；行走＝最长的 WALK 段；倒地＝最长的 FLAT 段；
 *   受击＝含 $43∈--hit(默认 9b,99) 的最长 WIDE 段（9b/99＝P-Z2 W2 里"被打→倒地"前那族，观测级标记）；
 *   攻击A/攻击B＝其余 WIDE 段按**段内众数 $43** 聚簇后最长的两簇（语义未归属⇒名字带 $43 值，不硬说拳/踢）。
 * 逐枚的**位置**（行/列偏移）tl 日志里没有 ⇒ 从 --seq= 指定的 seq 读数件（含逐枚 Y/X）里取；
 *   未被 seq 窗覆盖的枚标 `位=未测`，不猜。行＝(枚Y-bbox顶)/8（实测 Y 偏移恒为 8 的倍数），列＝(枚X-bbox左) 像素。
 * 预算门：六相并集 N<=--budget(87) 且 R1==0 ⇒ PASS；否则 FAIL 并停手报线主（不自扩预算）。
 * 例：node phase_report.js --in=/tmp/tl5_l4.txt --slot=0 --v1 --seq=dumps/l4_W1_..._seq.txt,...
 */
if (V1) {
  const hit = new Set((arg("hit", "9b,99")).split(","));
  const segRows = (s) => rows.filter(r => r.f >= s.f0 && r.f <= s.f1 && r.cls === s.cls);
  const longest = (cls, filt) => segs.filter(s => s.cls === cls && (!filt || filt(s))).sort((a, b) => (b.f1 - b.f0) - (a.f1 - a.f0))[0];
  const pick = [];
  pick.push(["站立", longest("STAND")]);
  pick.push(["行走", longest("WALK")]);
  pick.push(["倒地", longest("FLAT")]);
  const hitSeg = longest("WIDE", s => segRows(s).some(r => hit.has(r.rt)));
  pick.push(["受击", hitSeg]);
  const taken = new Set([hitSeg].filter(Boolean).map(s => s.f0));
  const cl = new Map();
  for (const s of segs.filter(s => s.cls === "WIDE" && !taken.has(s.f0))) {
    const g = segRows(s); const c = new Map(); for (const r of g) c.set(r.rt, (c.get(r.rt) || 0) + 1);
    const dom = [...c].sort((a, b) => b[1] - a[1])[0][0];
    if (!cl.has(dom) || (s.f1 - s.f0) > (cl.get(dom).f1 - cl.get(dom).f0)) cl.set(dom, s);
  }
  for (const dom of [...cl.keys()]) if (hit.has(dom)) cl.delete(dom);   // 受击族簇不给"攻击"名，避免与受击段同形
  const tops = [...cl].sort((a, b) => (b[1].f1 - b[1].f0) - (a[1].f1 - a[1].f0)).slice(0, 2);
  tops.forEach(([dom, s], i) => pick.push([`攻击${"AB"[i]}($43=${dom})`, s]));
  if (arg("extra", "1") === "1") { pick.push(["跳跃(附加)", longest("AIR")]); pick.push(["过关(附加)", longest("SPEC2")]); }
  /* seq 读数件 → 帧号 → 逐枚（位置只在**本相段内**统计，跨相混在一起没有意义） */
  const seqByFrame = new Map();
  for (const dp of (arg("seq", "") || "").split(",").filter(x => x)) {
    let ss; try { ss = require("./skin_sheet.js").seqFrames(dp); } catch (e) { console.log(`# 跳过 ${dp}：${e.message}`); continue; }
    for (const f of ss) if (!seqByFrame.has(f.f)) seqByFrame.set(f.f, f);
  }
  const phasePos = (s) => {
    const m = new Map(); let frames = 0;
    for (const [fno, f] of seqByFrame) {
      if (fno < s.f0 || fno > s.f1) continue; frames++;
      const Y0 = Math.min(...f.ents.map(e => e.y)), X0 = Math.min(...f.ents.map(e => e.x));
      for (const e of f.ents) { const k = e.tile.toString(16).padStart(2, "0"); if (!m.has(k)) m.set(k, new Set()); m.get(k).add(`dY${e.y - Y0} dX${e.x - X0}`); }
    }
    return { m, frames };
  };
  for (const [name, s] of pick) console.log(`# PICK\t${name}\t${s ? s.f0 : "-"}\t${s ? s.f1 : "-"}\t${s ? segRows(s).length : 0}`);
  const SIX = new Map();
  console.log(`# V1 六相清单（slot=${arg("slot", "0")}；带=${arg("band", "tape_play_l4.json")}；相位名＝观测级启发式标签，非行为规则）`);
  console.log(`# 位置观测源 seq 件=${(arg("seq", "") || "").split(",").filter(x => x).length}（未覆盖的枚标 位=未测）`);
  for (const [name, s] of pick) {
    if (!s) { console.log(`\n## ${name}：本带无该相段 ⇒ 未闭合`); continue; }
    const g = segRows(s), seen = new Map();
    for (const r of g) {
      const byTile = new Map(); for (const e of (r.ents || [])) if (!byTile.has(e.t)) byTile.set(e.t, e);   // 同帧同名枚取首见
      for (const t of r.tiles) {
        const k = t.toString(16).padStart(2, "0"); if (!seen.has(k)) seen.set(k, { n: 0, pal: new Set(), H: 0, nH: 0, half: t < 0x80 ? "R0" : "R1" });
        const o = seen.get(k); o.n++; const e = byTile.get(t); if (e) { o.pal.add(e.pal); if (/H/.test(e.f)) o.H++; else o.nH++; }
      }
    }
    const perF = g.map(r => r.tiles.length);
    const PP = phasePos(s);
    console.log(`\n## ${name}  段 f${s.f0}-${s.f1}  装载帧=${g.length}  单帧枚数 ${Math.min(...perF)}/${(perF.reduce((a, b) => a + b, 0) / g.length).toFixed(2)}/${Math.max(...perF)}  bbox ${Math.min(...g.map(r => r.w))}x${Math.min(...g.map(r => r.h))}..${Math.max(...g.map(r => r.w))}x${Math.max(...g.map(r => r.h))}`);
    console.log(`#   枚数=${seen.size}（R0 ${[...seen].filter(([, o]) => o.half === "R0").length}／R1 ${[...seen].filter(([, o]) => o.half === "R1").length}）`);
    console.log(`#   tile  半区  pal 与 翻转观测          出现帧  相对 bbox 左上的偏移（本相段内 seq 覆盖 ${PP.frames} 帧；枚Y 偏移不恒为 8 的倍数⇒直接给像素）`)
    for (const [k, o] of [...seen].sort((a, b) => parseInt(a[0], 16) - parseInt(b[0], 16))) {
      const pv = PP.m.get(k);
      const ps = pv ? [...pv].sort().slice(0, 6).join(" ") + (pv.size > 6 ? ` …共${pv.size}处` : "") : "位=未测（本相段无 seq 覆盖）";
      console.log(`#   $${k}   ${o.half}    pal${[...o.pal].sort().join("/")}  H:${o.H ? "有" : "无"}/无H:${o.nH ? "有" : "无"}  ${String(o.n).padStart(4)}   ${ps}`);
    }
    for (const [k, o] of seen) if (!SIX.has(k)) SIX.set(k, o.half);
  }
  const coreU = new Map(); for (const [name, s] of pick) { if (!s || /附加/.test(name)) continue; for (const r of segRows(s)) for (const t of r.tiles) coreU.set(t.toString(16).padStart(2, "0"), t < 0x80 ? "R0" : "R1"); }
  const extraU = new Map(); for (const [name, s] of pick) { if (!s || !/附加/.test(name)) continue; for (const r of segRows(s)) for (const t of r.tiles) extraU.set(t.toString(16).padStart(2, "0"), t < 0x80 ? "R0" : "R1"); }
  const sum = (u) => ({ n: u.size, r0: [...u].filter(([, h]) => h === "R0").length, r1: [...u].filter(([, h]) => h === "R1").length, list: [...u.keys()] });
  const A = sum(coreU), B = sum(extraU);
  const BUD = +arg("budget", "87");
  console.log(`\n# ★六相并集（预算门对象）＝${A.n} 枚（R0 ${A.r0}／R1 ${A.r1}）`);
  console.log(`#   清单：${A.list.sort((x, y) => parseInt(x, 16) - parseInt(y, 16)).join(" ")}`);
  console.log(`# ★附加两相（跳跃/过关）并集＝${B.n} 枚（R0 ${B.r0}／R1 ${B.r1}）${B.r1 ? `＝其中有 ${B.r1} 枚在切换半 R1：${[...extraU].filter(([, h]) => h === "R1").map(([k]) => "$" + k).join(" ")}` : ""}`);
  console.log(`# 预算门：六相并集 ${A.n} <= ${BUD} 且 R1==0 ⇒ ${A.n <= BUD && A.r1 === 0 ? "PASS" : "FAIL（停手报线主，不自扩预算）"}`);
  process.exit(0);
}
