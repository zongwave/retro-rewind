// hgr_decode.js — Swashbuckler .po → HGR 画廊
// 把 35×16×256 的 PO 镜像按磁道配对组装成 8KB HGR 页，渲染为 PNG。
// 用法: node hgr_decode.js <swashbuckler.po> <outdir> [--color]
'use strict';
const fs = require('fs');
const path = require('path');
const zlib = require('zlib');

const PO_PATH = process.argv[2];
const OUT_DIR = process.argv[3] || path.join(__dirname, '..', 'gallery');
const WANT_COLOR = process.argv.includes('--color');

const TRACKS = 35, SECTORS = 16, SLEN = 256;
const PAGE_BYTES = 8192;
const W = 280, H = 192;

function hiresIndex(y) {
  return (y & 7) * 0x400 + ((y >> 3) & 7) * 0x80 + (y >> 6) * 0x28;
}

// ---------- PNG writer (grayscale / RGB) ----------
const CRC_TABLE = (() => {
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    t[n] = c >>> 0;
  }
  return t;
})();
function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) c = CRC_TABLE[(c ^ buf[i]) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}
function chunk(type, data) {
  const t = Buffer.from(type, 'ascii');
  const len = Buffer.alloc(4); len.writeUInt32BE(data.length);
  const crc = Buffer.alloc(4); crc.writeUInt32BE(crc32(Buffer.concat([t, data])));
  return Buffer.concat([len, t, data, crc]);
}
function writePng(file, rgb, w, h, scale) {
  // rgb: Buffer of w*h*3
  const sw = w * scale, sh = h * scale;
  const raw = Buffer.alloc((sw * 3 + 1) * sh);
  for (let yy = 0; yy < sh; yy++) {
    const sy = (yy / scale) | 0;
    const rowStart = yy * (sw * 3 + 1);
    raw[rowStart] = 0; // filter None
    for (let xx = 0; xx < sw; xx++) {
      const sx = (xx / scale) | 0;
      const o = rowStart + 1 + xx * 3;
      const so = (sy * w + sx) * 3;
      raw[o] = rgb[so]; raw[o + 1] = rgb[so + 1]; raw[o + 2] = rgb[so + 2];
    }
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(sw, 0); ihdr.writeUInt32BE(sh, 4);
  ihdr[8] = 8; ihdr[9] = 2; // 8-bit RGB
  const png = Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', ihdr),
    chunk('IDAT', zlib.deflateSync(raw, { level: 9 })),
    chunk('IEND', Buffer.alloc(0)),
  ]);
  fs.writeFileSync(file, png);
}

// ---------- HGR rendering ----------
const BLACK = [0, 0, 0], WHITE = [255, 255, 255];
const VIOLET = [255, 68, 253], GREEN = [20, 245, 60], BLUE = [20, 207, 253], ORANGE = [255, 106, 60];
function dim(c) { return [c[0] * 3 / 4 | 0, c[1] * 3 / 4 | 0, c[2] * 3 / 4 | 0]; }

// mono: 7-bit black/white
function renderMono(page, w, h) {
  const rgb = Buffer.alloc(w * h * 3);
  for (let y = 0; y < h; y++) {
    const base = hiresIndex(y);
    for (let c = 0; c < 40; c++) {
      const b = page[base + c];
      for (let k = 0; k < 7; k++) {
        const x = c * 7 + k;
        const on = (b >> (6 - k)) & 1;
        const o = (y * w + x) * 3;
        if (on) { rgb[o] = 255; rgb[o + 1] = 255; rgb[o + 2] = 255; }
      }
    }
  }
  return rgb;
}

// color: Apple II artifact-color (port of apple2-machine video.rs)
function renderColor(page, w, h) {
  const rgb = Buffer.alloc(w * h * 3);
  const row = new Array(w);
  for (let y = 0; y < h; y++) {
    row.fill(BLACK);
    const base = hiresIndex(y);
    for (let col = 0; col < 40; col++) {
      const b0 = col > 0 ? page[base + col - 1] : 0;
      const b2 = col < 39 ? page[base + col + 1] : 0;
      let val = page[base + col];
      const hbs = (val & 0x80) !== 0;
      val &= 0x7f;
      val |= (b2 & 0x03) << 7;
      let v0 = b0 & 0x20, v1 = b0 & 0x40, v2 = val & 0x01;
      let odd = (col & 1) === 0;
      const odd_col = hbs ? ORANGE : GREEN;
      const even_col = hbs ? BLUE : VIOLET;
      for (let idx = 0; idx < 9; idx++) {
        val >>= 1;
        let c;
        if (v1 !== 0) {
          if (v0 !== 0 || v2 !== 0) c = WHITE;
          else if (odd) c = odd_col; else c = even_col;
        } else if (odd && v2 !== 0 && v0 !== 0) {
          c = dim(even_col);
        } else if (!odd && v0 !== 0 && v2 !== 0) {
          c = dim(odd_col);
        } else {
          c = BLACK;
        }
        const dx = col * 14 - 2 + idx * 2;
        if (dx >= 0 && dx < w * 2 && (dx & 1) === 0) row[(dx >> 1)] = c;
        v0 = v1; v1 = v2; v2 = val & 1; odd = !odd;
      }
    }
    const o = y * w * 3;
    for (let x = 0; x < w; x++) { rgb[o + x * 3] = row[x][0]; rgb[o + x * 3 + 1] = row[x][1]; rgb[o + x * 3 + 2] = row[x][2]; }
  }
  return rgb;
}

function assemble(po, t, order) {
  // sectors of tracks t, t+1 in file order 'straight' or 'dos', into page 0..8191
  const page = Buffer.alloc(PAGE_BYTES);
  for (let i = 0; i < 32; i++) {
    const track = t + Math.floor(i / 16);
    const local = i % 16;
    const fileSector = order === 'dos' ? DOS_LOGICAL_TO_FILE[local] : local;
    const src = track * TRACKS_BYTES + fileSector * SLEN;
    po.copy(page, i * SLEN, src, src + SLEN);
  }
  return page;
}
const TRACKS_BYTES = SECTORS * SLEN;
// DOS 3.3 logical sector → physical (file) order within a track.
// phys place p holds logical sector l: l = [0,7,14,6,13,5,12,4,11,3,10,2,9,1,8,15][p]
const DOX = [0, 7, 14, 6, 13, 5, 12, 4, 11, 3, 10, 2, 9, 1, 8, 15];
const DOS_LOGICAL_TO_FILE = DOX;

function main() {
  if (!fs.existsSync(PO_PATH)) { console.error('PO not found: ' + PO_PATH); process.exit(1); }
  const po = fs.readFileSync(PO_PATH);
  fs.mkdirSync(OUT_DIR, { recursive: true });
  const entries = [];
  const orders = ['straight', 'dos'];
  for (const order of orders) {
    for (let t = 0; t + 1 < TRACKS; t++) {
      const page = assemble(po, t, order);
      const name = `p_${order}_t${String(t).padStart(2, '0')}_${String(t + 1).padStart(2, '0')}`;
      const rgb = WANT_COLOR ? renderColor(page, W, H) : renderMono(page, W, H);
      writePng(path.join(OUT_DIR, name + '.png'), rgb, W, H, 2);
      entries.push(name);
    }
  }
  const html = `<!doctype html><meta charset=utf-8><title>swash gallery</title><body>
<h1>Swashbuckler HGR gallery</h1><table>
${entries.map(n => `<tr><td>${n}</td><td><img width="280" height="192" src="${n}.png"></td></tr>`).join('\n')}
</table></body>`;
  fs.writeFileSync(path.join(OUT_DIR, 'index.html'), html);
  console.log('wrote ' + entries.length * 2 + ' PNGs to ' + OUT_DIR + ' (' + (WANT_COLOR ? 'color' : 'mono') + ')');
}
main();
