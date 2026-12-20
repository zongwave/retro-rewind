"use strict";
/* zelda-skin 调研辅助（只读）：DD2 精灵取证 dump。
 * 零写入仓库状态：只读 workshop/boards + game/gen + tapes，产物写 --outdir（默认 /tmp/zelda-skin-out）。
 * 用法:
 *   node dump_dd2_sprite.js --stats                         # CHR 16×8K 页静态体检（md5/重复/空块/独 Tile）
 *   node dump_dd2_sprite.js --tape=../workshop/tapes/tape_play_l4.json --frames=16038 [--outdir=DIR]
 *       # 重放到指定帧：OAM 逐件表（tile/attr/X + CHR 文件偏移）＋按 X 聚簇＋槽归属＋每簇 PNG
 *   node dump_dd2_sprite.js --tape=.. --bossfind=40000       # 扫 $042A!=0（boss 倒计时），出命中区间＋中点帧 dump
 *   node dump_dd2_sprite.js --tape=.. --anim=1 --lo=3000 --hi=6000  # 槽1 簇签名变化序列（观测动画帧）
 * 口径引用（文件+偏移见 README）：OAM 影子 $0200（idiom/ppu.js oam_dma_trigger_fe62）、
 *   槽占用 $3C,x bit7、屏号 $80,x、像元 $77,x、Y $89,x、动画路由索引 $43,x（tools/shot_knockdown.js 头注）、
 *   boss 倒计时 $042A（evidence/advance_findings.md §1.1）。 */
const fs = require("fs"), path = require("path"), zlib = require("zlib"), crypto = require("crypto");
const RD = path.join(__dirname, "..", "..", "workshop");
const arg = (k, d) => { const a = process.argv.find(s => s.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d; };
const has = k => process.argv.some(a => a === "--" + k || a.startsWith("--" + k + "="));
const OUTDIR = arg("outdir", "/tmp/zelda-skin-out");
const ROMIMG = require(path.join(RD, "tools/rom_image.js"));

function chrFileLayout() {
  const img = ROMIMG.readRom([]);
  const off = 16 + ((img[6] & 4) ? 16 : 0), prgLen = img[4] * 16384;
  const chrOff = off + prgLen, chrLen = img.length - chrOff;
  return { img, chrOff, chrPages: chrLen / 8192, chr1k: chrLen / 1024 };
}

/* ---------- ① --stats：CHR 页体检 ---------- */
if (has("stats")) {
  const { img, chrOff, chrPages } = chrFileLayout();
  const md5 = crypto.createHash("md5").update(img).digest("hex");
  console.log("# ROM 重建 md5=" + md5 + " CHR@0x" + chrOff.toString(16) + " 页×" + chrPages + "×8192B");
  const seen = new Map();
  for (let p = 0; p < chrPages; p++) {
    const page = img.subarray(chrOff + p * 8192, chrOff + (p + 1) * 8192);
    const h = crypto.createHash("md5").update(page).digest("hex").slice(0, 8);
    let blank = 0; const uniq = new Set();
    for (let t = 0; t < 512; t++) {
      const tile = Buffer.from(page.subarray(t * 16, t * 16 + 16));
      if (tile.every(v => v === 0 || v === 0xFF)) blank++;
      uniq.add(tile.toString("hex"));
    }
    const dup = seen.get(h); if (dup) dup.push(p); else seen.set(h, [p]);
    console.log(`page ${String(p).padStart(2)} fileoff=0x${(chrOff + p * 8192).toString(16)} md5=${h} 全空tile=${blank}/512 去重tile=${uniq.size}` + (dup ? "" : ""));
  }
  for (const [h, ps] of seen) if (ps.length > 1) console.log("# 重复页 md5=" + h + " -> " + ps.join(","));
  process.exit(0);
}

/* ---------- PNG 写出（同 shot_knockdown 口径，RGB 字面） ---------- */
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
                        chunk("IDAT", zlib.deflateSync(raw, { level: 9 })), chunk("IEND", Buffer.alloc(0))]);
}

/* ---------- 机器 ---------- */
const { Machine } = require(path.join(RD, "boards/dd2/machine.js"));
let m, ram, ROM, CHROFF, CHR1K;
function boot() {
  ROM = ROMIMG.readRom([]);
  const off = 16 + ((ROM[6] & 4) ? 16 : 0), prgLen = ROM[4] * 16384;
  CHROFF = off + prgLen; CHR1K = (ROM.length - CHROFF) / 1024;
  m = new Machine(ROM);
  m.enableCompiled(require(path.join(RD, "game/gen/dd2.prg.gen.js")), {
    codeConst: path.join(RD, "game/gen/dd2.codeconst.gen.js"),
    ranges: path.join(RD, "game/gen/dd2.code.ranges.json"),
    erase: true, idiom: require(path.join(RD, "..", "idiom", "index.js"))
  });
  ram = m.bus.mem;
}
const occ = s => (ram[0x3c + s] & 0x80) !== 0;
const scr = s => ram[0x80 + s], pxX = s => ram[0x77 + s], posY = s => ram[0x89 + s], anim = s => ram[0x43 + s];
const NS = 7;

/* OAM 可见件 → {y,tile,attr,x,o[]}；隐藏件=$F0（idiom/sprites.js hide_all_sprites 口径） */
function visibleObjects() {
  const out = [];
  const sp16 = m.ppu.spriteSize === 1, base = m.ppu.spTable ? 0x1000 : 0x0000;
  const chr = m.mmc3.chr;
  for (let i = 0; i < 64; i++) {
    const y = m.ppu.spriteMem[i * 4], tile = m.ppu.spriteMem[i * 4 + 1],
          attr = m.ppu.spriteMem[i * 4 + 2], x = m.ppu.spriteMem[i * 4 + 3];
    if (y >= 0xF0) continue;
    const A = base + (sp16 ? (tile & 0xFE) : tile) * 16;
    const k0 = (A >> 10) & 7, k1 = ((A + 15) >> 10) & 7;
    const f0 = CHROFF + chr[k0] * 1024 + (A & 0x3FF);
    const f1 = CHROFF + chr[k1] * 1024 + ((A + 15) & 0x3FF);
    out.push({ i, y, tile, attr, x,
      chrSlot: "1K#" + k0 + "(slot" + k0 + ")",
      romOff: "0x" + f0.toString(16) + (f1 !== f0 + 15 ? "…跨1K" : ""),
      pal: attr & 3, flipH: !!(attr & 0x40), flipV: !!(attr & 0x80), pr: !!(attr & 0x20) });
  }
  return out;
}
/* 按 X 邻近聚簇（gap>20 断簇；考虑 256 回绕不做，跨屏人物本就分簇） */
function clusterX(objs) {
  if (!objs.length) return [];
  const sorted = objs.slice().sort((a, b) => a.x - b.x);
  const cl = [[sorted[0]]];
  for (let i = 1; i < sorted.length; i++) {
    const prev = cl[cl.length - 1], o = sorted[i];
    const maxX = prev.reduce((v, e) => Math.max(v, e.x), 0);
    if (o.x - maxX > 20) cl.push([o]); else prev.push(o);
  }
  return cl.map(c => ({ objs: c, cx: c.reduce((v, e) => v + e.x, 0) / c.length }));
}
function slotOf(cxs) {
  for (let s = 0; s < NS; s++) {
    if (!occ(s) || scr(s) > 3) continue;
    if (Math.abs(cxs - (scr(s) * 256 + pxX(s))) <= 28 || Math.abs(cxs - pxX(s)) <= 28) return s;
  }
  return -1;
}
/* 簇渲染（4×）：chr1k+调色板；透明→背景 $0F 色 */
function renderCluster(c, tag, f) {
  let minX = 255, maxX = 0, minY = 255, maxY = 0;
  for (const o of c.objs) { minX = Math.min(minX, o.x); maxX = Math.max(maxX, o.x + 7); minY = Math.min(minY, o.y - 1); maxY = Math.max(maxY, o.y - 1 + (m.ppu.spriteSize ? 16 : 8)); }
  const S = 4, W = (maxX - minX + 1) * S, H = (maxY - minY + 1) * S;
  if (W <= 0 || H <= 0 || W > 4096 || H > 4096) return null;
  const rgb = Buffer.alloc(W * H * 3);
  const bg = m.ppu.palColors[0], put = (x, y, col) => {
    if (x < 0 || y < 0 || x >= W || y >= H) return;
    const o = (y * W + x) * 3; rgb[o] = col & 255; rgb[o + 1] = (col >> 8) & 255; rgb[o + 2] = (col >> 16) & 255;
  };
  for (let y = 0; y < H / S; y++) for (let x = 0; x < W / S; x++) { const c0 = bg & 0xffffff; const r = y * S, q = x * S; for (let dy = 0; dy < S; dy++) for (let dx = 0; dx < S; dx++) put(q + dx, r + dy, c0); }
  const chr = m.mmc3.chr, sp16 = m.ppu.spriteSize === 1, base = m.ppu.spTable ? 0x1000 : 0;
  const chrByte = a => ROM[CHROFF + chr[(a >> 10) & 7] * 1024 + (a & 0x3FF)];
  for (const o of c.objs.slice().sort((a, b) => (b.attr & 0x20) - (a.attr & 0x20))) {
    const t = sp16 ? (o.tile & 0xFE) : o.tile, h = sp16 ? 16 : 8, A = base + t * 16;
    const palBase = 0x10 + (o.pal & 3) * 4;
    for (let r = 0; r < h; r++) {
      const row = o.flipV ? h - 1 - r : r;
      const loB = chrByte(A + row), hiB = chrByte(A + row + 8); // 16B 连续；跨 1K 槽也按地址取
      for (let b = 0; b < 8; b++) {
        const bit = o.flipH ? b : 7 - b;
        const ci = ((loB >> bit) & 1) | (((hiB >> bit) & 1) << 1);
        if (!ci) continue;
        const col = m.ppu.palColors[palBase + ci] & 0xffffff;
        const px = (o.x - minX) + b, py = (o.y - 1 - minY) + r;
        for (let dy = 0; dy < S; dy++) for (let dx = 0; dx < S; dx++) put(px * S + dx, py * S + dy, col);
      }
    }
  }
  fs.mkdirSync(OUTDIR, { recursive: true });
  const file = path.join(OUTDIR, `f${f}_${tag}.png`);
  fs.writeFileSync(file, png(W, H, rgb));
  return file;
}

function dumpFrame(f) {
  const objs = visibleObjects();
  console.log(`\n=== frame ${f}  spriteSize=${m.ppu.spriteSize ? "8x16" : "8x8"} spTable=$${(m.ppu.spTable ? 0x1000 : 0).toString(16)} mmc3.chr(1K)=[${m.mmc3.chr}]`);
  console.log("  槽态: " + [0, 1, 2, 3, 4, 5, 6].map(s => occ(s) ? `${s}[scr${scr(s)} x${pxX(s)} y${posY(s)} $43=0x${anim(s).toString(16)}]` : `${s}·`).join(" "));
  console.log("  调色板 $3F10-1F: " + Array.from({ length: 16 }, (_, i) => (m.ppu.vramMem[0x3f10 + i] & 0x3f).toString(16).padStart(2, "0")).join(" "));
  console.log("  可见OAM件 " + objs.length + ":");
  for (const o of objs) console.log(`    #${String(o.i).padStart(2)} Y=${o.y} tile=0x${o.tile.toString(16).padStart(2, "0")} attr=0x${o.attr.toString(16).padStart(2, "0")}(pal${o.pal}${o.flipH ? " H" : ""}${o.flipV ? " V" : ""}${o.pr ? " pr" : ""}) X=${o.x} CHR1K=${o.chrSlot} romOff=${o.romOff}`);
  const cls = clusterX(objs);
  for (const c of cls) {
    const s = slotOf(c.cx);
    const pals = [...new Set(c.objs.map(o => o.pal))].join(",");
    const tiles = [...new Set(c.objs.map(o => "0x" + o.tile.toString(16)))].join(" ");
    const offs = [...new Set(c.objs.map(o => o.romOff.split("…")[0]))].join(" ");
    console.log(`  簇 cx≈${c.cx.toFixed(0)} 件=${c.objs.length} 槽=${s >= 0 ? s : "未归属"} 调色板槽[${pals}] tiles=${tiles}`);
    console.log(`     CHR文件偏移: ${offs}`);
    const file = renderCluster(c, "slot" + s, f);
    if (file) console.log("     PNG -> " + file);
  }
}

/* ---------- 主流程 ---------- */
boot();
const tapePath = path.resolve(__dirname, arg("tape", path.join(RD, "tapes/tape_play_l4.json")));
const doc = JSON.parse(fs.readFileSync(tapePath, "utf8"));
const tframes = doc.frames || [], pokes = new Map((doc.pokes || []).map(p => [p.frame, p.writes]));
const resets = new Set(doc.resets || []);
const want = new Set((arg("frames", "").split(",").filter(Boolean) || []).map(Number));
const BOSSFIND = has("bossfind") ? parseInt(arg("bossfind", "40000"), 10) : 0;
const ANIM = has("anim") ? parseInt(arg("anim", "1"), 10) : -1;
const LO = parseInt(arg("lo", "0"), 10), HI = parseInt(arg("hi", "20000"), 10);
const NF = Math.min(want.size ? Math.max(...want) : (BOSSFIND || HI + 1), tframes.length);
let lastSig = new Map(), bossRuns = [], bossCur = null, prevOcc = new Map();
for (let f = 0; f <= NF; f++) {
  if (resets.has(f)) boot();
  m.setButtons(1, tframes[f] | 0); m.frame();
  if (pokes.has(f)) for (const [a, v] of pokes.get(f)) ram[a] = v;
  if (want.has(f)) dumpFrame(f);
  if (BOSSFIND) {
    const bz = ram[0x042a] !== 0;
    if (bz && !bossCur) bossCur = { a: f };
    if (!bz && bossCur) { bossCur.b = f - 1; bossRuns.push(bossCur); bossCur = null; }
    if (f % 5000 === 0 && f) console.error("  bossfind 重放 " + f + "/" + NF);
  }
  if (ANIM >= 0 && f >= LO && f <= HI && occ(ANIM) && scr(ANIM) <= 3) {
    const objs = visibleObjects().filter(o => Math.abs(o.x - pxX(ANIM)) <= 24 || Math.abs(o.x - ((scr(ANIM) * 256 + pxX(ANIM)) % 256)) <= 24);
    // 签名＝(tile,attr) 有序多重集：OAM 页每帧换位旋转（mirror_sort_oam_y）⇒ 不许按 OAM 顺序取
    const sig = objs.map(o => o.tile * 256 + o.attr).sort((a, b) => a - b).join(",") + "|" + (anim(ANIM)).toString(16);
    if (lastSig.get(ANIM) !== sig) {
      console.log(`f${f} 槽${ANIM} $43=0x${anim(ANIM).toString(16)} 件=${objs.length} 签名变化: ${sig}`);
      lastSig.set(ANIM, sig);
    }
  }
}
if (bossCur) { bossCur.b = NF; bossRuns.push(bossCur); }
if (BOSSFIND) {
  console.log("# $042A(boss倒计时)!=0 区间: " + bossRuns.map(r => `[${r.a}..${r.b}]`).join(" "));
  for (const r of bossRuns.slice(0, 3)) dumpFrame((r.a + r.b) >> 1);
}
