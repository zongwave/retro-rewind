/* extract_sprites.js — P10：从原机内存镜像里按 $0A55/$0A30 的真实口径抽出 36 个精灵
 *
 * 证据口径（见 docs/P8_DYNAMIC.md §3.4/§7.6，本批重新核对并勘正）：
 *   $0A55: STA $EB / ASL / TAY / LDA $1700,Y → STA $0A72/$0A73（自修改：描述块地址 = 精灵指针本身）
 *                      → ADC #$04 → STA $0A33/$0A34（自修改：像素源 = 指针+4）
 *          LDY #$3 : LDA (自修改 $0A71) ,Y : STA $FA,Y : DEY : BPL   ; 4 字节头 → $FA-$FD
 *          SEC / LDA $F9 / SBC $FA / STA $F9                          ; 列坐标 = 位置 - 头部 xoff
 *   $0A0D/$0A15 行循环：dest 行地址 = ($0800,Y)+pageHi, ($0900,Y) —— $0800/$0900 实测就是
 *          Apple II hires 行地址表（192 行版，与 machines hgr.js 的 hiresBase 逐项相同）
 *   $0A30 列循环：LDA src / ORA dest,X / STA dest,X / INC src / INX / DEC $08C3
 *   ⇒ 精灵块 = [xoff, 每行字节数, 首行(pixel row), 终止行(不含)] + 行优先连续位图，OR 叠加
 * 用法：node extract_sprites.js <mem.bin> [outPng] [--ascii pose,...]
 */
'use strict';
const fs = require('fs');
const zlib = require('zlib');
const H = require('../../../../machines/systems/apple2/hgr.js');

function crc32(b) {
  const t = [];
  for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; t[n] = c >>> 0; }
  let r = 0xffffffff;
  for (const x of b) r = t[(r ^ x) & 255] ^ (r >>> 8);
  return (r ^ 0xffffffff) >>> 0;
}
function chunk(type, data) {
  const len = Buffer.alloc(4); len.writeUInt32BE(data.length);
  const td = Buffer.concat([Buffer.from(type, 'ascii'), data]);
  const c = Buffer.alloc(4); c.writeUInt32BE(crc32(td));
  return Buffer.concat([len, td, c]);
}
function writePng(file, rgb, w, h) {
  const raw = Buffer.alloc(h * (w * 3 + 1));
  for (let y = 0; y < h; y++) {
    raw[y * (w * 3 + 1)] = 0;
    for (let x = 0; x < w * 3; x++) raw[y * (w * 3 + 1) + 1 + x] = rgb[y * w * 3 + x];
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(w, 0); ihdr.writeUInt32BE(h, 4); ihdr[8] = 8; ihdr[9] = 2;
  fs.writeFileSync(file, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    chunk('IHDR', ihdr), chunk('IDAT', zlib.deflateSync(raw)), chunk('IEND', Buffer.alloc(0))]));
}

// —— 自证：$0800/$0900 双表 == machines/systems/apple2/hgr.js 的 hiresBase(y)（192 行逐行） ——
function verifyLineTable(mem) {
  let bad = 0, firstBad = -1;
  for (let y = 0; y < 192; y++) {
    const game = ((mem[0x800 + y] + 0x20) << 8) | mem[0x900 + y];
    const spec = 0x2000 + H.hiresBase(y);
    if (game !== spec) { bad++; if (firstBad < 0) firstBad = y; }
  }
  return { bad, firstBad };
}

function sprites(mem) {
  const out = [];
  for (let p = 0; p < 36; p++) {
    const src = mem[0x1700 + p * 2] | (mem[0x1700 + p * 2 + 1] << 8);
    if (src < 0x100 || src + 4 > mem.length) continue;
    const [xoff, wb, row0, row1] = [mem[src], mem[src + 1], mem[src + 2], mem[src + 3]];
    const rows = (row1 - row0) & 0xFF;
    const bytes = wb * rows;
    const data = [];
    for (let r = 0; r < rows; r++) {
      const line = [];
      // P47（2026-12-17 golden 双页对拍实证）：hires bit7（偶行白位/奇行色位）是真字节，
      // 旧 &0x7f 掩码致 pose1/2/3/5/6/7、24-30 共 109 字节与原盘不符——去除，原样保留。
      for (let c = 0; c < wb; c++) line.push(mem[(src + 4 + r * wb + c) & 0xffff]);
      data.push(line);
    }
    out.push({ pose: p, src, xoff, wb, row0, row1, rows, bytes, data, top: row0, col: 0 });
  }
  return out;
}
function ascii(sp) {
  const ch = [' ', '█'];
  const lines = [];
  for (const row of sp.data) {
    let s = '';
    for (const b of row) for (let i = 0; i < 7; i++) s += ch[(b >> i) & 1];   // bit0 = 最左
    lines.push(s);
  }
  return lines;
}

const memPath = process.argv[2];
if (!memPath) { console.log('用法: node extract_sprites.js <mem.bin> [out.png] [--ascii 1,17]'); process.exit(1); }
const mem = fs.readFileSync(memPath);
const outPng = process.argv[3] && !process.argv[3].startsWith('--') ? process.argv[3] : null;
const lt = verifyLineTable(mem);
console.log('hires 行地址表自证: $0800/$0900 与 machines hgr.js hiresBase(y) 192 行比对 ⇒ 失配 ' + lt.bad + (lt.bad ? ' (首个 y=' + lt.firstBad + ')' : ' ✓'));
const sps = sprites(mem);
console.log('pose  src    xoff  B   rows  px(宽x高)  头4字节      w*h/delta  next-src');
for (const s of sps) {
  const next = sps.find(x => x.pose === s.pose + 1);
  const delta = next ? next.src - s.src : 0;
  console.log(String(s.pose).padStart(3) + '  $' + s.src.toString(16).padStart(4, '0') +
    '  ' + String(s.xoff).padStart(3) + '  ' + String(s.wb).padStart(2) + '  ' + String(s.rows).padStart(3) +
    '  ' + (s.wb * 7 + 'x' + s.rows).padEnd(9) + '  ' +
    [s.xoff, s.wb, s.row0, s.row1].map(x => x.toString(16).padStart(2, '0')).join(' ') +
    '  ' + (s.wb * s.rows) + '/' + delta + (delta && s.wb * s.rows + 4 > delta ? ' !' : '') + '  ' + (next ? '$' + next.src.toString(16) : '-'));
}
if (outPng) {
  const GAP = 4, COLS = 9;
  const maxH = Math.max(...sps.map(s => s.rows)), maxW = Math.max(...sps.map(s => s.wb * 7));
  const cw = maxW + GAP, chh = maxH + GAP;
  const cols = COLS, rws = Math.ceil(sps.length / COLS);
  const W = cw * cols, Hh = chh * rws;
  const rgb = new Uint8Array(W * Hh * 3);
  for (let i = 0; i < W * Hh; i++) { rgb[i * 3] = 20; rgb[i * 3 + 1] = 40; rgb[i * 3 + 2] = 20; }
  sps.forEach((s, i) => {
    const ox = (i % cols) * cw, oy = Math.floor(i / cols) * chh;
    for (let y = 0; y < s.rows; y++) for (let bx = 0; bx < s.wb; bx++) for (let b = 0; b < 7; b++) {
      if ((s.data[y][bx] >> b) & 1) {
        const x = ox + bx * 7 + b, o = ((oy + y) * W + x) * 3;
        rgb[o] = 120; rgb[o + 1] = 255; rgb[o + 2] = 120;
      }
    }
  });
  writePng(outPng, rgb, W, Hh);
  console.log('wrote ' + outPng + ' (' + W + 'x' + Hh + ', ' + sps.length + ' poses)');
}
const ai = process.argv.indexOf('--ascii');
if (ai > 0) {
  const want = process.argv[ai + 1].split(',').map(Number);
  for (const p of want) {
    const s = sps.find(x => x.pose === p);
    if (!s) continue;
    console.log('--- pose ' + p + ' (' + s.wb * 7 + 'x' + s.rows + ') ---');
    console.log(ascii(s).join('\n'));
  }
}

// ---- GEN_MARK P10: --gen exports derived sprite asset to gen/sprites.gen.js ----
const gi = process.argv.indexOf('--gen');
if (gi > 0) {
  const out = process.argv[gi + 1];
  if (!out) { console.log('--gen needs output path'); process.exit(1); }
  let total = 0;
  const rows = sps.map(sp => {
    let on = 0;
    const flat = Buffer.alloc(sp.wb * sp.rows);
    for (let r = 0; r < sp.rows; r++) for (let c = 0; c < sp.wb; c++) {
      const b = sp.data[r][c]; flat[r * sp.wb + c] = b;
      for (let i = 0; i < 7; i++) if ((b >> i) & 1) on++;
    }
    total += flat.length;
    return "    {p:" + sp.pose + ",src:\"$" + sp.src.toString(16).padStart(4, "0") + "\",xoff:" + sp.xoff +
      ",wb:" + sp.wb + ",row0:" + sp.row0 + ",rows:" + sp.rows + ",on:" + on +
      ",b64:\"" + flat.toString("base64") + "\"}";
  });
  // P47：字形条带 $1F00（步长 8：7 像素行 + 0x00 收尾行；$19AA 分数/$1A48 命数显示用，char-0x20=索引）
  const GLYPH_N = 27; // $20..'.'..'0'-'9'..':' 覆盖 $20-$3A
  const gbuf = Buffer.alloc(GLYPH_N * 8);
  for (let i = 0; i < GLYPH_N * 8; i++) gbuf[i] = mem[0x1F00 + i];
  const gline = "  /* P47 glyph table: ROM $1F00 stride 8 x " + GLYPH_N + " (chars $20-$3A), 8 bytes/entry (7 pixel rows + $00 term row). Drawn by $1953 as 8-row vertical STORE at row $A0, col=$F9++ (score $19AA c14 5-digit zero-padded; lives $1A48 c34). */\n  glyphs: \"" + gbuf.toString("base64") + "\"";
  const head = [
    "\"use strict\";",
    "/* Swashbuckler 36-pose sprite derived asset (P10).",
    " * Build-time extract: node workshop/tools/extract_sprites.js <mem.bin> --gen gen/sprites.gen.js",
    " * Format ($0A55 self-modifying descriptor / $0A15 row loop / $0A30 OR-blit):",
    " *   sprite = 4-byte header [xoff, bytes-per-row wb, first row row0, end row row1)",
    " *          + row-major hires bytes (bit0-6 = 7 pixels, bit0 = leftmost; bit7 kept as-is,",
    " *            P47: original color/white bits required for page byte equality), stored as base64.",
    " *   screen: byte-col = pos - xoff  =>  x = (pos - xoff) * 7;  y = row0 (192 rows).",
    " * pose = $1700 pointer-table index = player $E8 / actor pose byte (& 0x1F).",
    " * Derived pixel bits only; no disk sectors or raw memory bytes.",
    " */",
    "var SWASH_SPRITES = {",
    "  pxPerByte: 7,",
    "  poses: [",
  ].join("\n") + "\n";
  fs.writeFileSync(out, head + rows.join(",\n") + "\n  ],\n" + gline + "\n};\nif (typeof module !== \"undefined\" && module.exports) module.exports = SWASH_SPRITES;\n");
  console.log('wrote ' + out + ' (' + sps.length + ' poses, ' + total + ' bitmap bytes)');
}
