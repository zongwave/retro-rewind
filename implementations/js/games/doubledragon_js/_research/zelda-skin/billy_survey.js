"use strict";
/* zelda-skin P-Z2：槽 0（Billy/1P）动作相位粗扫（只读，零仓库写入）。
 * 目的＝给"逐帧完整重建"选窗：标出场景模式/占用/路由索引/槽态/坐标/输入/OAM 枚数随帧变化。
 * 用法: node billy_survey.js --tape=../../workshop/tapes/tape_play1.json --lo=0 --hi=60000
 *          [--out=/tmp/x.jsonl] [--slot=0]
 * 口径引用：占用 $3C,x bit7；屏号 $80,x；像元 X $77,x；Y $89,x:$92,x；路由索引 $43,x；
 *   槽状态 $6C,x（workshop/tools/shot_knockdown.js 头注 + domain_trace.js 头注，本批只引用不重证）。
 * 场景模式 $0422（workshop/evidence/l9plus_findings.md §1：0..11＝可玩关，12＝弧终点哨兵）。
 * 隐藏枚口径：Y>=$F0（idiom/sprites.js hide_all_sprites $D83E）。*/
const fs = require("fs"), path = require("path");
const RD = path.join(__dirname, "..", "..", "workshop");
const arg = (k, d) => { const a = process.argv.find(s => s.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d; };
const ROMIMG = require(path.join(RD, "tools/rom_image.js"));
const { Machine } = require(path.join(RD, "boards/dd2/machine.js"));
let m, ram;
function boot() {
  const ROM = ROMIMG.readRom([]);
  m = new Machine(ROM);
  m.enableCompiled(require(path.join(RD, "game/gen/dd2.prg.gen.js")), {
    codeConst: path.join(RD, "game/gen/dd2.codeconst.gen.js"),
    ranges: path.join(RD, "game/gen/dd2.code.ranges.json"),
    erase: true, idiom: require(path.join(RD, "..", "idiom", "index.js"))
  });
  ram = m.bus.mem;
}
const occ = s => (ram[0x3c + s] & 0x80) !== 0;
const scr = s => ram[0x80 + s], pxX = s => ram[0x77 + s], posY = s => ram[0x89 + s],
      posY92 = s => ram[0x92 + s], rt = s => ram[0x43 + s], st = s => ram[0x6c + s];
function visible() {
  const o = [];
  for (let i = 0; i < 64; i++) {
    const y = m.ppu.spriteMem[i * 4], tile = m.ppu.spriteMem[i * 4 + 1],
          attr = m.ppu.spriteMem[i * 4 + 2], x = m.ppu.spriteMem[i * 4 + 3];
    if (y >= 0xF0) continue;
    o.push({ y, tile, attr, x });
  }
  return o;
}
boot();
const tapePath = path.resolve(__dirname, arg("tape", path.join(RD, "tapes/tape_play1.json")));
const doc = JSON.parse(fs.readFileSync(tapePath, "utf8"));
const tframes = doc.frames || [], pokes = new Map((doc.pokes || []).map(p => [p.frame, p.writes]));
const resets = new Set(doc.resets || []);
const LO = parseInt(arg("lo", "0"), 10), HI = parseInt(arg("hi", String(tframes.length - 1)), 10);
const NF = Math.min(HI, tframes.length - 1);
const SLOT = parseInt(arg("slot", "0"), 10);
const out = fs.createWriteStream(arg("out", "/tmp/billy_survey.jsonl"));
let prev = "";
for (let f = 0; f <= NF; f++) {
  if (resets.has(f)) boot();
  m.setButtons(1, tframes[f] | 0); m.frame();
  if (pokes.has(f)) for (const [a, v] of pokes.get(f)) ram[a] = v;
  if (f < LO) continue;
  const vis = visible();
  const aX = scr(SLOT) * 256 + pxX(SLOT), aY = posY(SLOT);
  let near = 0;
  for (const o of vis) { const dx = o.x - pxX(SLOT); if (Math.abs(dx) <= 24 && o.y - 1 >= aY - 48 && o.y - 1 <= aY + 16) near++; }
  const rec = { f, bits: tframes[f] | 0, mode: ram[0x0422], boss: ram[0x042a],
    on: occ(SLOT) ? 1 : 0, rt: rt(SLOT), st: st(SLOT), scr: scr(SLOT), x: pxX(SLOT),
    y: posY(SLOT), y92: posY92(SLOT), vis: vis.length, near,
    slots: [0, 1, 2, 3, 4, 5, 6].map(s => occ(s) ? rt(s).toString(16) : "-").join("/") };
  const key = [rec.mode, rec.on, rec.rt.toString(16), rec.st.toString(16), rec.y92, Math.abs(rec.scr - 4) < 4 ? 0 : 1].join("|");
  rec.chg = key !== prev ? 1 : 0; prev = key;
  out.write(JSON.stringify(rec) + "\n");
  if (f % 5000 === 0 && f) console.error("  survey " + f + "/" + NF);
}
out.end();
