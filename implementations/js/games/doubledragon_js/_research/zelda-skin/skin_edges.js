"use strict";
/* zelda-skin P-Z3：**枚边界轮廓不退**规则的落地器（可复算、可复查）。
 * 规则：字典里每张枚在**四条边**（上/下行、左/右列）上的着墨列/行必须 ⊇ 原版同一枚的着墨。
 *   ⇒ 枚与枚接缝处不会出现断口、缺口、半枚；同时**允许**皮肤在边界上加像素（帽尖、剑、盾）——
 *     加不违反 ⊇，退才算缺陷。内部像素与配色完全由我们画。
 * 为什么必须有这条：线主 V3 要"无空枚、无半枚（上下两枚错配）"；枚位组合表不改＋枚边界轮廓不退
 *   ＝任何一相合成图的轮廓在任何 8px 接缝处都不比原版少，这是可以用逐帧合成图机器验的形（skin_check.js G2/G3）。
 * 用法：node skin_edges.js            → 只报哪张枚哪条边退了多少格（不写文件）
 *       node skin_edges.js --apply    → 就地补皮（补的像素取"最近的原版侧皮内墨色"，取不到用 1＝暗部/轮廓）
 * 级别＝〔实测〕。*/
const fs = require("fs");
const S = require("./skin_sheet.js");
const { TILES } = require("./skin_tiles.js");
const APPLY = process.argv.includes("--apply");
const path_ = require("path").join(__dirname, "skin_tiles.js");
function edgeMiss(t, art) {
  const o = S.tileRows(t);                       // 原版 8×8（0..3）
  const m = art.map(r => r.split("").map(c => (c === "." ? 0 : +c)));
  const miss = [];
  const edge = (y, x, tag) => { if (o[y][x] && !m[y][x]) miss.push({ tag, y, x }); };
  for (let x = 0; x < 8; x++) { edge(0, x, "上"); edge(7, x, "下"); }
  for (let y = 0; y < 8; y++) { edge(y, 0, "左"); edge(y, 7, "右"); }
  return miss;
}
let bad = 0, filled = 0;
for (const k of Object.keys(TILES).sort((a, b) => parseInt(a, 16) - parseInt(b, 16))) {
  const t = parseInt(k, 16);
  const miss = edgeMiss(t, TILES[k].art);
  if (!miss.length) continue;
  bad++;
  console.log(`\$${k} 边界退墨 ${miss.length} 格：` + miss.map(x => `${x.tag}行/列 y${x.y}x${x.x}`).join(" "));
  if (!APPLY) continue;
  const m = TILES[k].art.map(r => r.split(""));
  for (const { y, x } of miss) {                 // 就近取皮内已有墨色（先左右后上下），取不到用 1
    let v = 0;
    for (const [dy, dx] of [[0, -1], [0, 1], [-1, 0], [1, 0], [-1, -1], [-1, 1], [1, -1], [1, 1]]) {
      const yy = y + dy, xx = x + dx; if (yy < 0 || yy > 7 || xx < 0 || xx > 7) continue;
      if (m[yy][xx] !== ".") { v = +m[yy][xx]; break; }
    }
    m[y][x] = String(v || 1); filled++;
  }
  TILES[k].art = m.map(r => r.join(""));
}
if (APPLY && filled) {                           // 就地写回：只替换各枚的 art 数组
  let src = fs.readFileSync(path_, "utf8");
  for (const k of Object.keys(TILES)) {
    const re = new RegExp(`(put\\("${k}",[^,]+,\\s*"[^"]*",\\s*\\[)([\\s\\S]*?\\])`, "m");
    if (!re.test(src)) { console.log(`!! 写回失败：字典里找不到 \$${k} 的 put 块`); continue; }
    const body = TILES[k].art.map(r => `  "${r}"`).join(",\n");
    src = src.replace(re, (mm, a) => a + "\n" + body + "]");
  }
  fs.writeFileSync(path_, src);
}
console.log(`#边界退墨的枚=${bad}${APPLY ? `（已补 ${filled} 格；重跑本脚本应报 0）` : ""}`);
