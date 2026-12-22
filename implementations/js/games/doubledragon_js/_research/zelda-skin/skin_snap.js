"use strict";
/* zelda-skin P-Z3：**轮廓锁定＋只增不退**落地器（画素材时的"骨架"步骤，可复算）。
 * 为什么需要：枚位组合表不许改（线主约束 #1）⇒ 姿势轮廓由"哪些枚在哪些格子＋每张枚的着墨形状"共同决定。
 *   手绘时把某枚的墨画到别的列（例：$60 原版墨在列 4-7，我画到列 0-3）＝四肢整体错位，
 *   而这种错位在"格墨存在性"层面看不出来（格子照样有墨）⇒ 必须有机器骨架步骤。
 * 规则：
 *   R1 每张枚的着墨形状必须 ⊇ 原版同一枚（**不退**）＝接缝不断、半枚不出现、姿势骨架不塌；
 *       缺的格子就地补，颜色取"最近的皮内墨色"，取不到用 1（暗部/轮廓）。
 *   R2 原版没有墨的格子＝默认**删掉**我多画的（防多边形外溢），除非该枚在 ADD 白名单里
 *       （白名单＝有意的轮廓加法：帽尖/耳朵/盾缘，逐枚列在下面并写明为什么加）。
 *   R3 配色（1/2/3 的分布）与内部细节由我们画，不受原版约束。
 * 用法：node skin_snap.js          → 只报每张枚改了多少格
 *       node skin_snap.js --apply  → 就地写回 skin_tiles.js（改完请重跑 skin_check.js --mode=gate 与 --mode=teeth）
 * 级别＝〔实测〕。*/
const fs = require("fs"), path = require("path");
const S = require("./skin_sheet.js");
const DICT = (() => { const a = process.argv.find(x => x.startsWith("--dict=")); return a ? a.slice(7) : "./skin_tiles.js"; })();
const MOD = require(DICT);
const { TILES } = MOD;
const APPLY = process.argv.includes("--apply");
/* ADD 白名单：允许的**轮廓加法**（tile -> 说明）。
 * ★勘正：旧注释写"加完必须仍单连通（skin_check.js G7）"＝引用了从未实现的门，已删；
 *   加法是否好看＝人眼范畴，机器只承重"不退"（G2 墨形）与"改动⊆字典偏移"（V3-W6）。*/
const ADD_BUILTIN = {
  "00": "帽尖垂向脑后（原版这里没有墨＝加 1 列；帽尖是林克第一识别特征）",
  "25": "帽尖（待机 B 帧同部位）",
  "33": "帽尖最外端（待机 B 帧的头左上格）",
  "10": "耳朵露出帽檐外（原版这里已有耳位墨⇒只补相邻 1 格）",
  "34": "耳朵（B 帧）",
  "22": "盾缘外凸 1 列（持盾臂）",
  "42": "盾缘外凸 1 列（持盾臂 B 形）",
};
const ADD = (MOD && MOD.ADD) ? MOD.ADD : ADD_BUILTIN;   // dictionary-provided whitelist wins (r1 = zero-add)
function snap(t, art) {
  const o = S.tileRows(t);
  const m = art.map(r => r.split(""));
  const log = { add: 0, del: 0, delKept: 0 };
  const canAdd = !!ADD[t.toString(16).padStart(2, "0")];
  for (let y = 0; y < 8; y++) for (let x = 0; x < 8; x++) {
    const mine = m[y][x] !== ".", theirs = !!o[y][x];
    if (theirs && !mine) {                      // 补：就近取色
      let v = 0;
      for (const [dy, dx] of [[0, -1], [0, 1], [-1, 0], [1, 0], [-1, -1], [-1, 1], [1, -1], [1, 1], [-2, 0], [2, 0], [0, -2], [0, 2]]) {
        const yy = y + dy, xx = x + dx; if (yy < 0 || yy > 7 || xx < 0 || xx > 7) continue;
        if (m[yy][xx] !== ".") { v = +m[yy][xx]; break; }
      }
      m[y][x] = String(v || 1); log.add++;
    } else if (!theirs && mine) {
      if (canAdd) log.delKept++;
      else { m[y][x] = "."; log.del++; }
    }
  }
  return { art: m.map(r => r.join("")), log };
}
let touched = 0;
for (const k of Object.keys(TILES).sort((a, b) => parseInt(a, 16) - parseInt(b, 16))) {
  const t = parseInt(k, 16);
  const { art, log } = snap(t, TILES[k].art);
  if (!log.add && !log.del) continue;
  touched++;
  console.log(`\$${k} 补 ${log.add} 格 / 删外溢 ${log.del} 格` + (log.delKept ? ` / 白名单保留加法 ${log.delKept} 格（${ADD[k]}）` : ""));
  TILES[k].art = art;
}
if (APPLY) {
  const p = DICT.startsWith("./") ? path.join(__dirname, DICT.slice(2)) : path.resolve(DICT);
  let src = fs.readFileSync(p, "utf8");
  for (const k of Object.keys(TILES)) {
    const re = new RegExp(`(put\\("${k}",[^,]+,\\s*"[^"]*",\\s*\\[)([\\s\\S]*?\\])`, "m");
    if (!re.test(src)) { console.log(`!! 写回失败：找不到 \$${k} 的 put 块`); continue; }
    const body = TILES[k].art.map(r => `  "${r}"`).join(",\n");
    src = src.replace(re, (mm, a) => a + "\n" + body + "]");
  }
  fs.writeFileSync(p, src);
}
console.log(`# 动过的枚=${touched}/${Object.keys(TILES).length}${APPLY ? `（已写回 ${DICT}）` : "（未写回；--apply 生效）"}`);
