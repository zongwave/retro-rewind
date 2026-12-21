"use strict";
/* zelda-skin P-Z4：CHR bank 取证量具（只读，零仓库写入）。三合一：
 *   ①MMC3 $8000/$8001 写事件（精确 a&0xe001 解码；IRQ 寄存器不混入——P-Z4 探针 v1 的缺陷已修）
 *   ②RAM 镜像 $0498/$0499/$049A/$049B 写侧追踪（bank 常量的真生产者＝线主问的"站点"）
 *   ③逐帧：帧末 chr[]/ctrl＋可见 OAM 枚（y<0xF0 口径＝idiom/sprites.js:9 隐藏写 $F0；含 X）
 *     ＋逐枚盖章归属（billy_attr C-ATTR：P_DELTA($EA7B) 入口 $04A7>>2＝条目号、$1A＝实体槽号）
 * 输出 JSON（供 share_audit.js／装配对账），不写其它文件。
 * 引擎快照：默认走仓库相对 workshop/../gen（现行检出）；--root=<dir> 可指向 origin/main 快照
 *   （dir 须为仓库根布局；本批 P-Z4 读数钉 origin/main——理由见 notes-pZ4.md §1）。
 * 用法：node chr_bank_probe.js --tape=<path> --hi=15193 [--out=x.json] [--root=/tmp/pz4/main]
 * 级别＝〔实测〕；坑：OAM 条目号每帧镜排轮转（idiom/sprites.js:47）⇒ 盖章只在装载帧当场有效，
 *   跨帧延续必错（P-Z4 自家踩过后写进 share_audit 的口径）。*/
const fs = require("fs"), path = require("path"), crypto = require("crypto");
const arg = (k, d) => { const a = process.argv.find(s => s.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d; };
const ROOT = arg("root", "") ? path.resolve(arg("root")) : null;
const G = ROOT ? path.join(ROOT, "implementations/js/games/doubledragon_js")
               : path.join(__dirname, "..", "..");           // _research/zelda-skin → doubledragon_js
const RD = path.join(G, "workshop");
const ROMIMG = require(path.join(RD, "tools/rom_image.js"));
const { Machine } = require(path.join(RD, "boards/dd2/machine.js"));
const { Ppu } = require(path.join(RD, "boards/dd2/video.js"));
const tapePath = path.resolve(arg("tape", path.join(RD, "tapes/tape_play_l4.json")));
const doc = JSON.parse(fs.readFileSync(tapePath, "utf8"));
const tframes = doc.frames || [], t2 = doc.frames2 || null;
const pokes = new Map((doc.pokes || []).map(p => [p.frame, p.writes]));
const resets = new Set(doc.resets || []);
const HI = +arg("hi", "15193");
const P_DELTA = 0x1ea7b;
const ROM = ROMIMG.readRom([]);
const ROMMD5 = crypto.createHash("md5").update(ROM).digest("hex");
let frame = 0, ctx = null, cur = null;
const bankW = [], ramW = [], maps = [];   // 全局：MMC3 写／RAM 镜像写（含 f<窗口起点也收：全带取证）
function newF() { return { chr: null, spT: 0, e: [], st: null }; }
function boot() {
  const m = new Machine(ROM);
  m.enableCompiled(path.join(G, "gen/dd2.prg.gen.js"), {
    codeConst: path.join(G, "gen/dd2.codeconst.gen.js"),
    ranges: path.join(G, "gen/dd2.code.ranges.json"),
    erase: true, idiom: require(path.join(G, "idiom", "index.js")) });
  const mm = m.mmc3;
  const w = mm.write.bind(mm);
  mm.write = (a, v) => { if (a >= 0x8000) { const dec = a & 0xe001;
      if (dec === 0x8000 || dec === 0x8001) { const pc = m.cpu.pc;
        const ph = pc >= 0x8000 ? mm.prg[(pc - 0x8000) >> 13] * 8192 + ((pc - 0x8000) & 0x1FFF) : -1;
        cur.w.push([pc, dec, v, dec === 0x8001 ? mm.cmd : -1, ph]); } }
    return w(a, v); };
  const bw = m.bus.write.bind(m.bus);
  m.bus.write = (a, v) => { if (a >= 0x0498 && a <= 0x049b) { const pc = m.cpu.pc;
      const ph = pc >= 0x8000 ? mm.prg[(pc - 0x8000) >> 13] * 8192 + ((pc - 0x8000) & 0x1FFF) : -1;
      ramW.push([frame, a, v, pc, ph]); }
    return bw(a, v); };
  const la = mm.latchAccess.bind(mm);
  mm.latchAccess = (a) => { if (cur && a < 0x2000) { const k = ((a >> 10) & 7) + "|" + (ctx || "cpu");
      const sl = (a >> 10) & 7; let o = cur.cons[k]; if (!o) { o = [0, new Set()]; cur.cons[k] = o; } o[0]++; o[1].add(a >> 4); }
    return la(a); };
  const stamps = new Map(); m.stamps = stamps;
  const hook = (ph, fn) => { const o = m.cpu.compiled[ph]; if (!o) throw new Error("无编译入口 " + ph.toString(16)); m.cpu.compiled[ph] = (c) => fn(c, o); };
  hook(P_DELTA, (c, orig) => { const idx = m.bus.mem[0x04a7] >> 2, slot = m.bus.mem[0x1a]; const r = orig(c); stamps.set(idx, slot); return r; });
  return m;
}
for (const [nm, tag] of [["_fetchSprite", "spr"], ["_bgFetch", "bg"]]) {   // CHR 读分类上下文（同步包装）
  const orig = Ppu.prototype[nm];
  Ppu.prototype[nm] = function (...a) { const p = ctx; ctx = tag; try { return orig.apply(this, a); } finally { ctx = p; } };
}
let m = boot(), stamps = m.stamps;
const FR = {};
for (let f = 0; f <= HI; f++) {
  frame = f;
  if (resets.has(f)) { m = boot(); stamps = m.stamps; }
  cur = newF(); cur.w = []; cur.cons = {}; stamps.clear();
  m.setButtons(1, tframes[f] | 0); if (t2) m.setButtons(2, t2[f] | 0);
  m.frame();
  if (pokes.has(f)) for (const [a, v] of pokes.get(f)) m.bus.mem[a] = v;   // poke＝治具直写，不记为游戏写
  const p = m.ppu;
  const rec = { chr: [...mm0(m)], spT: p.spTable, bgT: p.bgTable, sz: p.spriteSize, st: [...stamps], e: [], w: cur.w, cons: {} };
  for (let i = 0; i < 64; i++) { const y = m.bus.mem[0x200 + i * 4]; if (y >= 0xf0) continue;
    rec.e.push([i, y, m.bus.mem[0x200 + i * 4 + 1], m.bus.mem[0x200 + i * 4 + 2], m.bus.mem[0x200 + i * 4 + 3]]); }
  for (const k in cur.cons) rec.cons[k] = [cur.cons[k][0], [...cur.cons[k][1]]];
  FR[f] = rec;
  if (f % 2000 === 0) process.stderr.write("f" + f + " ");
}
function mm0(x) { return x.mmc3.chr; }
const OUTJSON = arg("out", "") ? path.resolve(arg("out")) : null;
const payload = { meta: { tape: path.basename(tapePath), hi: HI, romMd5: ROMMD5,
    engine: "enableCompiled(gen/dd2.prg.gen.js)", root: ROOT || "<repo-relative>" },
  bankW: (() => { const agg = new Map();        // 全带 MMC3 $8000/$8001 写事件按 (phys,dec,val,cmd) 聚合
      for (const f of Object.keys(FR)) { for (const [pc, dec, v, cmd, ph] of FR[f].w) {
        const k = dec.toString(16) + "|" + (ph < 0 ? "cpu" : ph.toString(16)) + "|" + v.toString(16) + "|" + cmd;
        let o = agg.get(k); if (!o) { o = { n: 0, f0: +f, f1: +f }; agg.set(k, o); }
        o.n++; o.f1 = +f; } }
      return [...agg].map(([k, o]) => ({ k, n: o.n, f: [o.f0, o.f1] })); })(),
  ramW: (() => { const agg = new Map();
      for (const [f, a, v, pc, ph] of ramW) { const k = a.toString(16) + "|" + ph.toString(16) + "|" + pc.toString(16);
        let o = agg.get(k); if (!o) { o = { n: 0, vals: new Map(), f0: f, f1: f }; agg.set(k, o); }
        o.n++; o.vals.set(v, (o.vals.get(v) || 0) + 1); o.f1 = f; }
      return [...agg].map(([k, o]) => ({ k, n: o.n, f: [o.f0, o.f1], vals: [...o.vals] })); })(),
  frames: FR };
if (OUTJSON) fs.writeFileSync(OUTJSON, JSON.stringify(payload)); else console.log("frames=" + Object.keys(FR).length + " ramW sites=" + payload.ramW.length);
console.log("PROBE DONE frames=" + Object.keys(FR).length + " romMd5=" + ROMMD5);
