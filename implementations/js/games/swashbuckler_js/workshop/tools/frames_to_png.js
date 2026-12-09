"use strict";
/* P8: 把 apple2js 抓下来的 8KB hires 裸页（$2000 线性序）渲染成 PNG / 拼图。
 * 复用 machines/systems/apple2/hgr.js 的 NTSC 伪彩渲染器（与 sabotage 同一口径）。
 * 用法：
 *   node frames_to_png.js <目录> [前缀=cap_] [输出=sheet.png] [列数=4]
 * 排除 *_mem.bin / *page2.bin / *trace*。 */
const fs = require("fs");
const zlib = require("zlib");
const path = require("path");
const H = require("../../../../machines/systems/apple2/hgr.js");

function crc32(b) {
  const t = [];
  for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; t[n] = c >>> 0; }
  let r = 0xffffffff;
  for (const x of b) r = t[(r ^ x) & 255] ^ (r >>> 8);
  return (r ^ 0xffffffff) >>> 0;
}
function chunk(type, data) {
  const len = Buffer.alloc(4); len.writeUInt32BE(data.length);
  const td = Buffer.concat([Buffer.from(type, "ascii"), data]);
  const c = Buffer.alloc(4); c.writeUInt32BE(crc32(td));
  return Buffer.concat([len, td, c]);
}
function writePng(file, rgb, w, h) {
  const raw = Buffer.alloc(h * (w * 3 + 1));
  for (let y = 0; y < h; y++) {
    raw[y * (w * 3 + 1)] = 0;
    for (let x = 0; x < w; x++) {
      const o = (y * w + x) * 3, p = y * (w * 3 + 1) + 1 + x * 3;
      raw[p] = rgb[o]; raw[p + 1] = rgb[o + 1]; raw[p + 2] = rgb[o + 2];
    }
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(w, 0); ihdr.writeUInt32BE(h, 4); ihdr[8] = 8; ihdr[9] = 2;
  const png = Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    chunk("IHDR", ihdr), chunk("IDAT", zlib.deflateSync(raw)), chunk("IEND", Buffer.alloc(0))]);
  fs.writeFileSync(file, png);
}

const dir = process.argv[2];
const prefix = process.argv[3] || "cap_";
const out = process.argv[4] || "sheet.png";
const cols = Number(process.argv[5] || 4);
const files = fs.readdirSync(dir).filter(f => f.startsWith(prefix) && f.endsWith(".bin") && !/_mem|page2|trace/.test(f)).sort();
if (!files.length) { console.log("no frames matched"); process.exit(1); }
const rows = Math.ceil(files.length / cols);
const big = new Uint8Array(H.W * cols * H.H * rows * 3);
files.forEach((f, i) => {
  const rgb = H.renderHires(fs.readFileSync(path.join(dir, f)));
  const cx = (i % cols) * H.W, cy = Math.floor(i / cols) * H.H;
  for (let y = 0; y < H.H; y++) for (let x = 0; x < H.W; x++) {
    const s = (y * H.W + x) * 3, d = ((cy + y) * H.W * cols + (cx + x)) * 3;
    big[d] = rgb[s]; big[d + 1] = rgb[s + 1]; big[d + 2] = rgb[s + 2];
  }
  console.log("  " + f);
});
writePng(path.join(dir, out), big, H.W * cols, H.H * rows);
console.log("wrote " + out + " (" + files.length + " frames, " + cols + "x" + rows + ")");
