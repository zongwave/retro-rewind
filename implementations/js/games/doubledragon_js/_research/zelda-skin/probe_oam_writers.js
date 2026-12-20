"use strict";
/* zelda-skin P-Z2：谁在写 OAM 影子 $0200-$02FF？（只读取证，零仓库写入）
 * 目的：billy_attr.js 的归属口径建立在「每枚必经 $EA4D stage_sprite_records
 *   + $EA7B object_delta_from_record」上；本探针用**总线写侧**独立验证——
 *   包住 bus.write，把窗口内所有落在 $0200-$02FF 的写按「写者 PC（phys）＋值」计数，
 *   与钩子计数并排打印。若出现钩子外的写者 ⇒ 归属口径有洞，必须登记。
 * 用法：node probe_oam_writers.js --tape=../../workshop/tapes/tape_play_l4.json --lo=7100 --hi=7120
 */
const fs = require("fs"), path = require("path");
const RD = path.join(__dirname, "..", "..", "workshop");
const arg = (k, d) => { const a = process.argv.find(s => s.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d; };
const ROMIMG = require(path.join(RD, "tools/rom_image.js"));
const { Machine } = require(path.join(RD, "boards/dd2/machine.js"));
const tapePath = path.resolve(__dirname, arg("tape", path.join(RD, "tapes/tape_play1.json")));
const doc = JSON.parse(fs.readFileSync(tapePath, "utf8"));
const tframes = doc.frames || [], t2 = doc.frames2 || null;
const pokes = new Map((doc.pokes || []).map(p => [p.frame, p.writes]));
const resets = new Set(doc.resets || []);
const LO = +arg("lo", "7100"), HI = +arg("hi", "7120");
const ROM = ROMIMG.readRom([]);
const m = new Machine(ROM);
m.enableCompiled(require(path.join(RD, "game/gen/dd2.prg.gen.js")), {
  codeConst: path.join(RD, "game/gen/dd2.codeconst.gen.js"),
  ranges: path.join(RD, "game/gen/dd2.code.ranges.json"),
  erase: true, idiom: require(path.join(RD, "..", "idiom", "index.js"))
});
const ram = m.bus.mem, cpu = m.cpu;
const cnt = new Map(); let stage = 0, delta = 0, hide = 0, sort = 0, watching = false;
const hook = (ph, fn) => { const orig = cpu.compiled[ph]; cpu.compiled[ph] = (c) => (watching ? fn(c, orig) : orig(c)); };
hook(0x1ea4d, (c, o) => { stage++; o(c); });
hook(0x1ea7b, (c, o) => { delta++; o(c); });
hook(0x1d83e, (c, o) => { hide++; o(c); });
hook(0x1d0b7, (c, o) => { sort++; o(c); });
const ow = m.bus.write.bind(m.bus);
m.bus.write = (a, v) => {
  if (watching && a >= 0x200 && a < 0x300) {
    const k = cpu.pc;
    const o = cnt.get(k) || { n: 0, addrs: new Set(), vals: new Set() };
    o.n++; o.addrs.add(a); o.vals.add(v); cnt.set(k, o);
  }
  return ow(a, v);
};
for (let f = 0; f <= HI; f++) {
  if (resets.has(f)) { /* 本探针窗口不跨复位 */ }
  watching = f >= LO;
  if (watching) { cnt.clear(); stage = delta = hide = sort = 0; }
  m.setButtons(1, tframes[f] | 0); if (t2) m.setButtons(2, t2[f] | 0);
  m.frame();
  if (pokes.has(f)) for (const [a, v] of pokes.get(f)) ram[a] = v;
  if (!watching) continue;
  const tot = [...cnt.values()].reduce((a, b) => a + b.n, 0);
  console.log(`f${f} 影子写=${tot} $EA4D=${stage} $EA7B=${delta} hide=${hide} sort=${sort} | ` +
    [...cnt.entries()].sort((a, b) => b[1].n - a[1].n).slice(0, 6).map(([pc, o]) => `ph$${pc.toString(16)}:n=${o.n}@{${[...o.addrs].slice(0, 3).map(x => "$" + x.toString(16)).join(",")}…}`).join(" "));
}
