#!/usr/bin/env node
"use strict";
/* Render Sabotage HIRES frames from the compiled port (no ROM, no browser).
 *
 *   node tools/render_frames.js --frames 1163 --scale 2 --out docs/gameplay.png
 *   node tools/render_frames.js --frames 180,924,929,1163 --cols 2 --out docs/montage.png
 *
 * The frame index matches the browser runtime: apply tape[0..N-1], run N
 * iterations of the $40B4 main loop, then render.
 */
const fs = require("fs");
const path = require("path");
const zlib = require("zlib");
const { SabotageMachine } = require("../boards/sabotage/machine.js");
const PROG = require("../gen/sabotage.prg.gen.js");
const DATA = require("../gen/sabotage.data.gen.js");
const TAPE = require("../web/demo_tape.js").frames;

const MAIN = 0x40b4;
const KEYLOOP = 0x4044;
const W = 280;
const H = 192;
const COL = {
  black: [0, 0, 0],
  white: [255, 255, 255],
  violet: [255, 68, 253],
  green: [20, 245, 60],
  blue: [20, 207, 253],
  orange: [255, 106, 60],
};

/* Apple II HIRES page 1: A0-A6 = column, A7-A9 = line within an 8-line
 * group, A10-A12 = group (0-7), A13-A15 = 64-line block. */
function hiresBase(y) {
  return 0x2000 + (y & 7) * 0x400 + ((y >> 3) & 7) * 0x80 + (y >> 6) * 0x28;
}

function makeMachine() {
  const m = new SabotageMachine();
  m.loadData(DATA);
  m.enableCompiled(PROG);
  return m;
}

function runToBoundary(m) {
  for (let i = 0; i < 400000; i++) {
    const pc = m.cpu.pc;
    if (pc === MAIN || pc === KEYLOOP) return pc;
    m.step();
  }
  return m.cpu.pc;
}

function runFrame(m) {
  for (let i = 0; i < 400000; i++) {
    m.step();
    const pc = m.cpu.pc;
    if (pc === MAIN || pc === KEYLOOP) return pc;
  }
  return m.cpu.pc;
}

function dim(c) {
  return [Math.floor(c[0] * 0.75), Math.floor(c[1] * 0.75), Math.floor(c[2] * 0.75)];
}

function render(m) {
  const ram = m.ram;
  const d = Buffer.alloc(W * H * 3, 0);
  const row = new Array(W);
  for (let y = 0; y < H; y++) {
    const base = hiresBase(y);
    for (let x = 0; x < W; x++) row[x] = COL.black;
    for (let col = 0; col < 40; col++) {
      const b0 = col > 0 ? ram[base + col - 1] : 0;
      const b2 = col < 39 ? ram[base + col + 1] : 0;
      let val = ram[base + col];
      const hbs = val & 0x80;
      val &= 0x7f;
      val |= (b2 & 0x3) << 7;
      let v0 = b0 & 0x20;
      let v1 = b0 & 0x40;
      let v2 = val & 0x1;
      let odd = !(col & 1);
      const oddCol = hbs ? COL.orange : COL.green;
      const evenCol = hbs ? COL.blue : COL.violet;
      for (let idx = 0; idx < 9; idx++) {
        val >>= 1;
        let c;
        if (v1) {
          if (v0 || v2) c = COL.white;
          else c = odd ? oddCol : evenCol;
        } else {
          if (odd && v2 && v0) c = v0 ? dim(evenCol) : evenCol;
          else if (!odd && v0 && v2) c = v2 ? dim(oddCol) : oddCol;
          else c = COL.black;
        }
        const dx = col * 14 - 2 + idx * 2;
        if (dx >= 0 && dx < W * 2 && (dx & 1) === 0) row[dx >> 1] = c;
        v0 = v1;
        v1 = v2;
        v2 = val & 1;
        odd = !odd;
      }
    }
    for (let x = 0; x < W; x++) {
      const c = row[x];
      const o = (y * W + x) * 3;
      d[o] = c[0];
      d[o + 1] = c[1];
      d[o + 2] = c[2];
    }
  }
  return d;
}

function scaleRgb(rgb, w, h, scale) {
  if (scale === 1) return { rgb, w, h };
  const out = Buffer.alloc(w * scale * h * scale * 3);
  for (let y = 0; y < h * scale; y++) {
    const sy = Math.floor(y / scale);
    for (let x = 0; x < w * scale; x++) {
      const sx = Math.floor(x / scale);
      const s = (sy * w + sx) * 3;
      const d = (y * w * scale + x) * 3;
      out[d] = rgb[s];
      out[d + 1] = rgb[s + 1];
      out[d + 2] = rgb[s + 2];
    }
  }
  return { rgb: out, w: w * scale, h: h * scale };
}

function crc32(b) {
  let c = ~0;
  for (let i = 0; i < b.length; i++) {
    c ^= b[i];
    for (let k = 0; k < 8; k++) c = (c >>> 1) ^ (0xedb88320 & -(c & 1));
  }
  return ~c;
}

function chunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const t = Buffer.from(type);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(Buffer.concat([t, data])) >>> 0);
  return Buffer.concat([len, t, data, crc]);
}

function png(w, h, rgb) {
  const raw = Buffer.alloc((w * 3 + 1) * h);
  for (let y = 0; y < h; y++) {
    raw[y * (w * 3 + 1)] = 0;
    rgb.copy(raw, y * (w * 3 + 1) + 1, y * w * 3, (y + 1) * w * 3);
  }
  const ih = Buffer.alloc(13);
  ih.writeUInt32BE(w, 0);
  ih.writeUInt32BE(h, 4);
  ih[8] = 8;
  ih[9] = 2;
  return Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    chunk("IHDR", ih),
    chunk("IDAT", zlib.deflateSync(raw)),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

function arg(name, def) {
  const i = process.argv.indexOf("--" + name);
  return i >= 0 ? process.argv[i + 1] : def;
}

const frames = arg("frames", "1163").split(",").map(Number);
const cols = parseInt(arg("cols", "1"), 10);
const scale = parseInt(arg("scale", "1"), 10);
const out = arg("out", "frame.png");

const m = makeMachine();
runToBoundary(m);
if (m.cpu.pc === KEYLOOP) {
  m.keyDown(0x59);
  runFrame(m);
  m.keyUp();
}

const shots = new Map();
let last = 0;
for (const target of [...new Set(frames)].sort((a, b) => a - b)) {
  while (last < target) {
    const [pad, fire] = TAPE[last];
    m.setPaddle(0, pad);
    m.buttonDown(0, !!fire);
    runFrame(m);
    last++;
  }
  shots.set(target, render(m));
}

const rows = Math.ceil(frames.length / cols);
const cellW = W * scale;
const cellH = H * scale;
const sheetW = cellW * cols;
const sheetH = cellH * rows;
const sheet = Buffer.alloc(sheetW * sheetH * 3, 0);
frames.forEach((f, i) => {
  const img = scaleRgb(shots.get(f), W, H, scale).rgb;
  const ox = (i % cols) * cellW;
  const oy = Math.floor(i / cols) * cellH;
  for (let y = 0; y < cellH; y++) {
    img.copy(sheet, ((oy + y) * sheetW + ox) * 3, y * cellW * 3, (y + 1) * cellW * 3);
  }
});

fs.writeFileSync(out, png(sheetW, sheetH, sheet));
console.log("wrote " + out + " (" + sheetW + "x" + sheetH + ", frames " + frames.join(",") + ")");
