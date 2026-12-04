#!/usr/bin/env node
"use strict";
/* Regression guard for the HIRES row-address formula.
 *
 * The game ships its own line-address tables at $4D5E (high byte) and
 * $4E1E (low byte). Every captured entry must equal the formula used by
 * the web renderer; a missing term here scrambles the picture into
 * interleaved 8-line bands.
 */
const DATA = require("../gen/sabotage.data.gen.js");

function hiresBase(y) {
  return 0x2000 + (y & 7) * 0x400 + ((y >> 3) & 7) * 0x80 + (y >> 6) * 0x28;
}

const ram = new Map(DATA.ram);
let checked = 0;
const bad = [];
for (let y = 0; y < 192; y++) {
  const hi = ram.get(0x4d5e + y);
  const lo = ram.get(0x4e1e + y);
  if (hi === undefined || lo === undefined) continue;
  checked++;
  const want = hiresBase(y);
  const got = (hi << 8) | lo;
  if (want !== got) bad.push({ y, want, got });
}

if (checked < 160) {
  console.error("hires map: only " + checked + "/192 table entries captured");
  process.exit(1);
}
if (bad.length) {
  for (const b of bad.slice(0, 8)) {
    console.error(
      "line " + b.y + ": table $" + b.got.toString(16) +
      " != formula $" + b.want.toString(16)
    );
  }
  process.exit(1);
}
console.log("hires map OK: " + checked + "/192 lines match the game's $4D5E/$4E1E tables");
