"use strict";
/* zelda-skin P-Z2 / 开放问题 O-4：tape_2p 里 P2（槽 1）是否＝"同图块集 + 调色板槽移位"。
 * 输入＝billy_attr.js --mode=tl --slots=0,1 的日志（行末 e[枚清单] 字段带每枚 tile:pal+H/V/P）。
 * 只读现算，零仓库写入。四条判据各给数：
 *  A 图块集关系（不同 tile 的集合运算）
 *  B 同帧同 tile 的调色板槽差 Δ=(pal_B-pal_A) mod 4 直方：恒一个值 ⇒ 移位假设成立
 *  C 同帧同槽内一个 tile 出现两种调色板槽的次数（>0 ⇒ "每 tile 一个调色板槽"本身不成立）
 *  D 同帧同 tile 的水平翻转 H 集合是否相同（H 属朝向，不该由 P 号决定）
 * 例：node billy_attr.js --mode=tl --tape=../../workshop/tapes/tape_2p.json --lo=2000 --hi=10900 --slots=0,1 --out=/tmp/tl.txt --quiet
 *     node o4_2p.js --in=/tmp/tl.txt --a=0 --b=1
 */
const fs = require("fs");
const arg = (k, d) => { const a = process.argv.find(s => s.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d; };
const A = +arg("a", "0"), B = +arg("b", "1");
const rows = [];
for (const line of fs.readFileSync(arg("in"), "utf8").split("\n")) {
  const m = line.match(/^\s*(\d+)\s+(\d+)\s+(\d+)\s+(\d+)x(\d+)\s+Y\s*(-?\d+)\s+X\s*(-?\d+)\s+px=\s*(-?\d+)\s+py=\s*(-?\d+)\s+\$43=([0-9a-f]+)\s+\$6C=([0-9a-f]+)\s+scr=(\d+)\s+bits=([0-9a-f]+)\s+[组章]=(\d+)(!?)\s+hi=(\d+)\s+\[([\d,]*)\]\s+t\[([0-9a-f,]*)\]\s+a\[([\d,]*)\](?:\s+e\[([^\]]*)\])?/);
  if (!m) continue;
  if (!m[20]) continue;
  const ent = m[20].trim().split(/\s+/).filter(x => x).map(x => {
    const [tp, fl = ""] = x.split(":"); return { tile: parseInt(tp, 16), pal: +fl[0], H: fl.includes("H"), V: fl.includes("V"), pr: fl.includes("P") };
  });
  rows.push({ f: +m[1], s: +m[2], ent, n: +m[3] });
}
const byF = new Map();
for (const r of rows) { if (!byF.has(r.f)) byF.set(r.f, {}); byF.get(r.f)[r.s] = r; }
const setOf = s => new Set(rows.filter(r => r.s === s).flatMap(r => r.ent.map(e => e.tile)));
const hx = t => "$" + t.toString(16);
const SA = setOf(A), SB = setOf(B);
console.log(`# 输入=${arg("in")} 解析行=${rows.length} 槽对=(${A},${B})`);
console.log(`# A 图块集：槽${A} 不同 tile=${SA.size} 槽${B} 不同 tile=${SB.size} 交集=${new Set([...SA].filter(t => SB.has(t))).size} 槽${B}⊆槽${A}=${[...SB].every(t => SA.has(t))}`);
console.log(`#   只在槽${A}: ${[...SA].filter(t => !SB.has(t)).sort((x, y) => x - y).map(hx).join(" ") || "无"}`);
console.log(`#   只在槽${B}: ${[...SB].filter(t => !SA.has(t)).sort((x, y) => x - y).map(hx).join(" ") || "无"}`);
let frames = 0, tilePairs = 0, dupPal = 0, sameSet = 0, hDiff = 0;
const delta = new Map(), palA = new Map(), palB = new Map();
for (const [f, o] of byF) {
  const ra = o[A], rb = o[B]; if (!ra || !rb) continue;
  frames++;
  const ka = ra.ent.map(e => e.tile).sort((x, y) => x - y).join(","), kb = rb.ent.map(e => e.tile).sort((x, y) => x - y).join(",");
  if (ka === kb) sameSet++;
  const map = r => { const m = new Map(); for (const e of r.ent) { if (!m.has(e.tile)) m.set(e.tile, { pals: new Set(), Hs: new Set(), Vs: new Set() }); const z = m.get(e.tile); z.pals.add(e.pal); z.Hs.add(e.H ? 1 : 0); z.Vs.add(e.V ? 1 : 0); } return m; };
  const ma = map(ra), mb = map(rb);
  for (const m of [ma, mb]) for (const [, z] of m) if (z.pals.size > 1) dupPal++;
  for (const [t, za] of ma) {
    const zb = mb.get(t); if (!zb) continue;
    for (const pa of za.pals) for (const pb of zb.pals) {
      tilePairs++;
      const d = (pb - pa + 4) & 3;
      delta.set(d, (delta.get(d) || 0) + 1);
      palA.set(pa, (palA.get(pa) || 0) + 1); palB.set(pb, (palB.get(pb) || 0) + 1);
    }
    const ha = [...za.Hs].sort().join(""), hb = [...zb.Hs].sort().join("");
    if (ha !== hb) hDiff++;
  }
}
const pct = (a, b) => b ? (100 * a / b).toFixed(1) + "%" : "-";
console.log(`# 两槽同时有枚的装载帧=${frames} ；同帧枚 tile 多重集完全相同=${sameSet}（${pct(sameSet, frames)}）`);
console.log(`# B 同帧同 tile 调色板槽配对=${tilePairs}  Δ=(pal${B}-pal${A}) mod 4 直方=` + [...delta.entries()].sort((a, b) => b[1] - a[1]).map(([k, v]) => `Δ${k}=${v}(${pct(v, tilePairs)})`.padEnd(14)).join(" "));
console.log(`#   槽${A} 侧 pal 直方=` + [...palA.entries()].sort().map(([k, v]) => `pal${k}=${v}`).join(" ") + ` ；槽${B} 侧=` + [...palB.entries()].sort().map(([k, v]) => `pal${k}=${v}`).join(" "));
console.log(`# C 同帧同槽内一 tile 两调色板槽的（帧,tile,槽）数=${dupPal} ⇒ ${dupPal ? "\"每 tile 恒定一调色板槽\"不成立" : "\"每 tile 恒定一调色板槽\"在本窗未遇反例"}`);
console.log(`# D 同帧同 tile 的 H 翻转集合不同的（帧,tile）数=${hDiff}（朝向差异，与 P 号无关）`);
/* E 逐槽"全部枚"的调色板直方（不做同帧配对）：B 判据的配对样本只覆盖共有 tile，这里给分母 */
const tot = new Map([[A, new Map()], [B, new Map()]]);
for (const r of rows) { const t = tot.get(r.s); if (!t) continue; for (const e of r.ent) t.set(e.pal, (t.get(e.pal) || 0) + 1); }
const fmt = t => [...t.entries()].sort().map(([k, v]) => `pal${k}=${v}`).join(" ") + ` 合计=${[...t.values()].reduce((a, b) => a + b, 0)}`;
console.log(`# E 逐槽全部枚调色板直方（含未配对枚）：槽${A} ${fmt(tot.get(A))} ；槽${B} ${fmt(tot.get(B))}`);
