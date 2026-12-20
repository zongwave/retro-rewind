"use strict";
/* zelda-skin P-Z3：把 seq 读数件里某个相位窗的**枚位组合表**压成「格阵图」——
 * 每格 8x8 像素，格内容＝该格坐的是哪枚 tile（附 H/pal）。画皮肤时照这张格子画，
 * 保证「枚位组合表不改」（线主约束 #1：禁止画整幅立绘再切 tile）。
 * 只读：本目录 dumps/；零仓库写入。级别＝〔实测〕。
 * 用法：
 *   node skin_layout.js --seq=dumps/v1_seq_stand_14717-15109.txt [--cell=8] [--max=6]
 * 说明：坐标原点＝该帧可见枚包络左上（与 skin_sheet.js 同尺）；格行/列＝(y-Y0)/8、(x-X0)/8
 *      （实测枚 Y 偏移不恒为 8 的倍数⇒这里用**四舍五入**归格，非 8 倍数的帧在 footer 计数登记，不隐藏）。*/
const fs = require("fs");
const S = require("./skin_sheet.js");
const arg = (k, d) => { const a = process.argv.find(s => s.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d; };
const C = +arg("cell", "8");
const files = (arg("seq", "") || "").split(",").filter(x => x);
if (!files.length) { console.log("# 需要 --seq=<seq读数件>[,...]"); process.exit(1); }
const frames = [];
for (const f of files) for (const fr of S.seqFrames(f)) frames.push(fr);
const offs = new Map();       // 该窗内每帧 bbox 高/宽是否 8 对齐
const cells = new Map();      // "r,c" -> Map(tile -> {n,H,nH,pal})
let ragged = 0, tot = 0;
const maxPerFrame = +arg("max", "999");
for (const fr of frames.slice(0, maxPerFrame)) {
  const Y0 = Math.min(...fr.ents.map(e => e.y)), X0 = Math.min(...fr.ents.map(e => e.x));
  const H = Math.max(...fr.ents.map(e => e.y)) + 8 - Y0, W = Math.max(...fr.ents.map(e => e.x)) + 8 - X0;
  let bad = 0;
  for (const e of fr.ents) {
    const dy = e.y - Y0, dx = e.x - X0;
    if (dy % C || dx % C) bad++;
    const key = `${Math.round(dy / C)},${Math.round(dx / C)}`;
    if (!cells.has(key)) cells.set(key, new Map());
    const m = cells.get(key);
    const k = e.tile.toString(16).padStart(2, "0");
    if (!m.has(k)) m.set(k, { n: 0, H: 0, nH: 0, pal: new Set() });
    const o = m.get(k); o.n++; o.pal.add(e.pal); if (e.H) o.H++; else o.nH++;
  }
  if (bad) ragged++; tot++;
  const bk = `${W}x${H}`; offs.set(bk, (offs.get(bk) || 0) + 1);
}
const keys = [...cells.keys()].map(k => k.split(",").map(Number));
const R = Math.max(...keys.map(k => k[0])) + 1, Cw = Math.max(...keys.map(k => k[1])) + 1;
console.log(`# 格阵（行=bbox 内 8px 行，列=8px 列）  装载帧=${frames.length}（画了 ${Math.min(frames.length, maxPerFrame)}）  bbox 直方=${[...offs].map(([k, v]) => k + ":" + v).join(" ")}`);
console.log(`# 枚偏移不是 8 的倍数的帧=${ragged}/${tot}（这些帧按四舍五入归格，登记不隐藏）`);
const nameOf = (m) => { const e = [...m].sort((a, b) => b[1].n - a[1].n); return e.map(([t, o]) => t + (o.H && !o.nH ? "h" : "")).join("+"); };
for (let r = 0; r < R; r++) {
  const line = [];
  for (let c = 0; c < Cw; c++) { const m = cells.get(`${r},${c}`); line.push((m ? nameOf(m) : "··").padEnd(5, " ")); }
  console.log(`r${String(r).padStart(2)} ` + line.join("|"));
}
console.log("# 图例：`4f`=该格只出现过 tile $4f；后缀 h＝观测到且只观测到 attr bit5(H) 翻转；`a+b`＝同格出现过两枚（少见⇒帧间格位漂移）");
/* 逐枚：tile → 它在本窗里坐过的所有格（画素材时的"这枚是什么部件"依据） */
const byTile = new Map();
for (const [key, m] of cells) for (const t of m.keys()) { if (!byTile.has(t)) byTile.set(t, []); byTile.get(t).push(key); }
console.log("# 逐枚落格（tile → 格位集合）：");
for (const [t, ks] of [...byTile].sort((a, b) => parseInt(a[0], 16) - parseInt(b[0], 16)))
  console.log(`#   $${t}  ${ks.sort((x, y) => (+x.split(",")[0]) - (+y.split(",")[0]) || (+x.split(",")[1]) - (+y.split(",")[1])).join(" ")}`);
