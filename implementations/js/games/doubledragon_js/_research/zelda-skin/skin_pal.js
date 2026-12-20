"use strict";
/* zelda-skin P-Z3：读**运行时**调色板——画皮肤前必须知道 pal0/pal1 的 3 个图色在屏幕上是什么颜色。
 * 只读：ROM/tape/idiom/machines；零仓库写入。级别＝〔实测〕。
 * 用法：node skin_pal.js --tape=../../workshop/tapes/tape_play_l4.json --at=8501 [--at=..,..]
 * 输出口径：精灵调色板＝PPU $3F11-$3F1F；pal0=[$3F11..$3F13]、pal1=[$3F15..$3F17]…（透明＝$3F10/…）。*/
const fs = require("fs"), path = require("path");
const RD = path.join(__dirname, "..", "..", "workshop");
const arg = (k, d) => { const a = process.argv.find(s => s.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d; };
const ROMIMG = require(path.join(RD, "tools/rom_image.js"));
const { Machine } = require(path.join(RD, "boards/dd2/machine.js"));
const tapePath = path.resolve(__dirname, arg("tape", path.join(RD, "tapes/tape_play_l4.json")));
const doc = JSON.parse(fs.readFileSync(tapePath, "utf8"));
const tframes = doc.frames || [], t2 = doc.frames2 || null;
const pokes = new Map((doc.pokes || []).map(p => [p.frame, p.writes]));
const resets = new Set(doc.resets || []);
const TARGETS = new Set(String(arg("at", "8501")).split(",").map(Number));
const HI = Math.max(...TARGETS);
const boot = () => {
  const ROM = ROMIMG.readRom([]);
  const m = new Machine(ROM);
  m.enableCompiled(require(path.join(RD, "game/gen/dd2.prg.gen.js")), {
    codeConst: path.join(RD, "game/gen/dd2.codeconst.gen.js"), ranges: path.join(RD, "game/gen/dd2.code.ranges.json"),
    erase: true, idiom: require(path.join(RD, "..", "idiom", "index.js")) });
  return { m, ram: m.bus.mem };
};
let S = boot();
const hex = (c) => "#" + c.toString(16).padStart(6, "0").toUpperCase();
for (let f = 0; f <= HI; f++) {
  if (resets.has(f)) S = boot();
  S.m.setButtons(1, tframes[f] | 0); if (t2) S.m.setButtons(2, t2[f] | 0);
  S.m.frame();
  if (pokes.has(f)) for (const [a, v] of pokes.get(f)) S.ram[a] = v;
  if (!TARGETS.has(f)) continue;
  const pal = [];
  for (let p = 0; p < 4; p++) pal.push([0x11 + p * 4, 0x12 + p * 4, 0x13 + p * 4].map(i => hex(S.m.ppu.palColors[i])));
  console.log(`f${f}  精灵调色板（$3F11..）：pal0=${pal[0].join(" ")}  pal1=${pal[1].join(" ")}  pal2=${pal[2].join(" ")}  pal3=${pal[3].join(" ")}`);
}
