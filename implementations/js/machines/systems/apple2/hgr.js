"use strict";
/* Apple II Hi-Res artifact-color renderer (hardware-level, game-agnostic).
 *
 * Extracted byte-for-byte in behavior from the sabotage-web renderer
 * (games/sabotage_js/workshop/web/main.js render()), which was verified
 * against apple2js on real Sabotage frames.  Input: 8192 bytes of HGR
 * page memory (linear hiresIndex order); output: 280x192 RGB bytes.
 *
 * hiresBase(y) = (y & 7) * 0x400 + ((y >> 3) & 7) * 0x80 + (y >> 6) * 0x28
 * Pixel bits are bit6..bit0 with bit0 = LEFTMOST pixel; bit7 is the color
 * phase flag.  The per-pixel artifact rules below model the NTSC color-
 * fringe behavior (single lit flagged pixel -> blue/orange or green/violet
 * by column parity; two adjacent lit pixels -> white/dim blends).
 */
const COL = {
  black: [0, 0, 0],
  white: [255, 255, 255],
  violet: [255, 68, 253],
  green: [20, 245, 60],
  blue: [20, 207, 253],
  orange: [255, 106, 60],
};
const W = 280, H = 192;

function hiresBase(y) {
  return (y & 7) * 0x400 + ((y >> 3) & 7) * 0x80 + (y >> 6) * 0x28;
}

function dim(c) {
  return [Math.floor(c[0] * 0.75), Math.floor(c[1] * 0.75), Math.floor(c[2] * 0.75)];
}

/** page: Uint8Array/Buffer >= 8192 bytes. Returns Uint8Array(W*H*3) RGB. */
function renderHires(page) {
  const rgb = new Uint8Array(W * H * 3);
  const row = new Array(W);
  for (let y = 0; y < H; y++) {
    const base = hiresBase(y);
    for (let x = 0; x < W; x++) row[x] = COL.black;
    for (let col = 0; col < 40; col++) {
      const b0 = col > 0 ? page[base + col - 1] : 0;
      const b2 = col < 39 ? page[base + col + 1] : 0;
      let val = page[base + col];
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
      rgb[o] = c[0]; rgb[o + 1] = c[1]; rgb[o + 2] = c[2];
    }
  }
  return rgb;
}

/** Grayscale mono render (bit0 = leftmost). */
function renderHiresMono(page) {
  const out = new Uint8Array(W * H);
  for (let y = 0; y < H; y++) {
    const base = hiresBase(y);
    for (let col = 0; col < 40; col++) {
      const b = page[base + col] & 0x7f;
      for (let k = 0; k < 7; k++) if ((b >> k) & 1) out[y * W + col * 7 + k] = 1;
    }
  }
  return out;
}

module.exports = { COL, W, H, hiresBase, renderHires, renderHiresMono };
