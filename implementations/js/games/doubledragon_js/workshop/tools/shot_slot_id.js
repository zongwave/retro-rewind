"use strict";
/* 逐槽归属探针（配图取证用）：在一帧上对指定槽做定点挪动/清除，看画面差分落在哪块，
 * 从而把「画面上那具影像」直接绑到「槽号」上——补 SCREENSHOTS.md §4 记的那条未闭合（消隐探针不可判读）。
 * 与 shot_knockdown 同一台机器（零 ROM：编译层 erase + 地道层），同一 PPU 渲染器。
 * 口径：槽 0＝玩家；占用 $3C,x bit7；屏号 $80,x；X 像元 $77,x；24 位纵坐标 $9B:$92:$89；动画索引 $43,x。
 * 探针时机 --timing=pre|post：pre＝该帧 m.frame() **之前**直写 RAM（同帧的精灵构建会读到）；
 *   post＝m.frame() 之后（只影响下一帧——shot_knockdown 旧探针不可判读的原因就在这条）。
 * 用法:
 *   node tools/shot_slot_id.js --tape=tapes/tape_play_l12.json --frames=3400 --frame=3388 \
 *        --slots=0,2,3 --field=3c --timing=pre --outdir=/tmp/sid
 */
const fs = require("fs"), path = require("path"), zlib = require("zlib");
const WS = path.join(__dirname, "..");
const arg = (k, d) => { const a = process.argv.find(s => s.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d; };
const has = k => process.argv.some(a => a === "--" + k || a.startsWith("--" + k + "="));
const TAPE = arg("tape", "tapes/tape_play_l12.json");
const NFR = parseInt(arg("frames", "3400"), 10);
const TF = parseInt(arg("frame", "3388"), 10);
const TIMING = arg("timing", "pre");
const LAG = parseInt(arg("lag", "3"), 10);   // lag>=1：在第 TF-LAG 帧跑完后施探针，取 TF 帧——OAM 影子是滞后快照，同帧探针不生效
const FIELD = arg("field", "3c");
const SLOTS = arg("slots", "0,1,2,3,4,5,6").split(",").map(Number).filter(n => !Number.isNaN(n));
const OUTDIR = arg("outdir", "/tmp/sid");
const SCALE = parseInt(arg("scale", "2"), 10);
const NS = parseInt(arg("slots_count", "7"), 10);
const { Machine } = require(path.join(WS, "boards/dd2/machine.js"));
let m, ram;
function boot() {
  m = new Machine(require(path.join(WS, "tools/rom_image.js")).readRom([]));
  m.enableCompiled(require(path.join(WS, "game/gen/dd2.prg.gen.js")), {
    codeConst: path.join(WS, "game/gen/dd2.codeconst.gen.js"),
    ranges: path.join(WS, "game/gen/dd2.code.ranges.json"),
    erase: true, idiom: require(path.join(WS, "..", "idiom", "index.js"))
  });
  ram = m.bus.mem;
}
const doc = JSON.parse(fs.readFileSync(path.join(WS, TAPE), "utf8"));
const frames = doc.frames || [], pokes = new Map((doc.pokes || []).map(p => [p.frame, p.writes]));
const resets = new Set(doc.resets || []);
const occ = s => (ram[0x3c + s] & 0x80) !== 0;
const sx = s => ram[0x80 + s], px_ = s => ram[0x77 + s], sy = s => ram[0x89 + s], sh = s => ram[0x43 + s];
const y24 = s => ram[0x9b + s] * 65536 + ram[0x92 + s] * 256 + ram[0x89 + s];
/* 探针动作：返回一句人话描述 */
function probe(s) {
  if (FIELD === "3c") { const old = ram[0x3c + s]; ram[0x3c + s] = old & 0x7f; return "$3C," + s + " bit7 1->0"; }
  if (FIELD === "77") { const old = ram[0x77 + s]; ram[0x77 + s] = (old + 0x80) & 0xff; return "$77," + s + " 挪 128 像元"; }
  if (FIELD === "80") { const old = ram[0x80 + s]; ram[0x80 + s] = (old + 1) & 0xff; return "$80," + s + " +1"; }
  if (FIELD === "92") { const old = ram[0x92 + s]; ram[0x92 + s] = (old + 0x10) & 0xff; return "$92," + s + " +16"; }
  if (FIELD === "43") { const old = ram[0x43 + s]; ram[0x43 + s] = 0; return "$43," + s + " ->0"; }
  throw new Error("unknown --field " + FIELD);
}
/* 重放到 TF，按 timing 施加探针（null＝基线），返回 {snap, oam, slots} */
function run(target) {
  boot();
  for (let f = 0; f <= TF; f++) {
    if (resets.has(f)) boot();
    void 0;
    if (f === TF - LAG && target !== null && TIMING === "lag") probe(target);
    if (f === TF && target !== null && TIMING === "pre") probe(target);
    m.setButtons(1, frames[f] | 0); m.frame();
    if (f === TF && target !== null && TIMING === "post") probe(target);
    if (pokes.has(f)) for (const [a, v] of pokes.get(f)) ram[a] = v;

    if (f === TF) {
      const snap = m.ppu.snapshot().slice(0);
      const oam = Uint8Array.from(m.ppu.spriteMem);
      const slots = [];
      for (let s = 0; s < NS; s++) slots.push(occ(s) ? { s, scr: sx(s), x: px_(s), y: y24(s), h: sh(s) } : { s, off: 1 });
      return { snap, oam, slots, act: target === null ? "baseline" : probeName(target) };
    }
  }
  throw new Error("frames 不够");
}
function probeName(s) { return "slot" + s + ":" + FIELD; }
function diff(a, b) {
  let n = 0, x0 = 999, x1 = -1, y0 = 999, y1 = -1;
  for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) {
    n++; const x = i & 255, y = i >> 8;
    if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y;
  }
  return { n, box: n ? [x0, y0, x1, y1] : null };
}
function oamDiff(a, b) {
  const ch = [];
  for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) ch.push((i >> 2) + ":" + ["Y", "t", "a", "X"][i & 3] + " " + a[i] + "->" + b[i]);
  return ch;
}
function png(w, h, rgb) {
  const raw = Buffer.alloc((w * 3 + 1) * h);
  for (let y = 0; y < h; y++) { raw[y * (w * 3 + 1)] = 0; rgb.copy(raw, y * (w * 3 + 1) + 1, y * w * 3, (y + 1) * w * 3); }
  const ct = []; for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; ct[n] = c >>> 0; }
  const crc = b => { let c = 0xffffffff; for (const x of b) c = ct[(c ^ x) & 0xff] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
  const chunk = (t, d) => { const len = Buffer.alloc(4); len.writeUInt32BE(d.length);
    const td = Buffer.concat([Buffer.from(t, "ascii"), d]);
    const cc = Buffer.alloc(4); cc.writeUInt32BE(crc(td)); return Buffer.concat([len, td, cc]); };
  const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(w, 0); ihdr.writeUInt32BE(h, 4); ihdr[8] = 8; ihdr[9] = 2;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", ihdr),
                        chunk("IDAT", zlib.deflateSync(raw, level9())), chunk("IEND", Buffer.alloc(0))]);
}
function level9() { try { return { level: 9 }; } catch (e) { return {}; } }
function emit(f, src, tag) {
  const W = 256 * SCALE, H = 240 * SCALE, rgb = Buffer.alloc(W * H * 3);
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    const v = src[((y / SCALE) | 0) << 8 | ((x / SCALE) | 0)];
    const o = (y * W + x) * 3;
    rgb[o] = v & 255; rgb[o + 1] = (v >> 8) & 255; rgb[o + 2] = (v >> 16) & 255;
  }
  const OW = W + 2, OH = H + 2, pad = Buffer.alloc(OW * OH * 3);
  for (let y = 1; y < OH - 1; y++) for (let x = 1; x < OW - 1; x++)
    rgb.copy(pad, (y * OW + x) * 3, ((y - 1) * W + (x - 1)) * 3, ((y - 1) * W + (x - 1)) * 3 + 3);
  fs.mkdirSync(OUTDIR, { recursive: true });
  const out = path.join(OUTDIR, "f" + f + "_" + tag + ".png");
  fs.writeFileSync(out, png(OW, OH, pad));
  return out;
}
/* OAM 可见簇（Y<0xF0 视为在场）：项号 / Y / tile / X，四项一组打一条 */
function oamClusters(oam) {
  const out = [];
  for (let e = 0; e < 64; e++) {
    const Y = oam[e * 4], t = oam[e * 4 + 1], at = oam[e * 4 + 2], X = oam[e * 4 + 3];
    if (Y >= 0xf0) continue;
    out.push({ e, Y, t, at, X });
  }
  return out;
}
const base = run(null);
console.log("# 帧 " + TF + " 基线逐槽：" + base.slots.map(t => t.off ? t.s + ":-" : t.s + ":屏" + t.scr + " x=" + t.x + " y=" + t.y + " 0x" + t.h.toString(16)).join("  "));
console.log("# 时机=" + TIMING + " 探针=" + FIELD + "（" + (TIMING === "post" ? "post 只影响下一帧，本帧应零差分——这条是旧探针不可判读的对照组" : "pre 同帧生效") + "）");
console.log("slot\t探针\t差分px\t差分框( NES x0,y0,x1,y1 )\tOAM变化项数\t出图");
for (const s of SLOTS) {
  const r = run(s);
  const d = diff(base.snap, r.snap);
  const o = oamDiff(base.oam, r.oam);
  const file = emit(TF, r.snap, probeName(s).replace(/[:]/g, "-"));
  console.log([s, probeName(s), d.n, d.box ? d.box.join(",") : "-", o.length, path.basename(file)].join("\t"));
  if (o.length && o.length <= 24) console.log("    OAM: " + o.join("  "));
}
const cl = oamClusters(base.oam);
console.log("# 基线 OAM 可见项 " + cl.length + "：" + cl.map(c => c.e + "@(Y" + c.Y + ",X" + c.X + ",t" + c.t.toString(16) + ")").join(" "));
emit(TF, base.snap, "baseline");
