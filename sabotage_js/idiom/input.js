"use strict";
const { makeShell, makeImpl, doRts, makeDomain } = require("./shell.js");


/* $4207-$4211: 32×256 nested busy-wait (LDY #$20 / LDX #$00 / DEX-BNE /
 * DEY-BNE / RTS).  Hand-written semantic version: same bus accesses and
 * cycle count as the original instruction stream. */
function delay41kImpl(c) {
  c.fetchConst(0xA0);                       // ldy #$20
  { const v = c.fetchConst(0x20); c.y = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xA2);                       // ldx #$00
  { const v = c.fetchConst(0x00); c.x = v; c.nz(v); }
  c.edge();
  for (;;) {
    for (;;) {                              // @Loop: dex / bne @Loop
      c.fetchConst(0xCA);
      { c.readConst(c.pc, 0xD0); c.x = (c.x - 1) & 0xFF; c.nz(c.x); }
      c.edge();
      c.fetchConst(0xD0);
      c.fetchConst(0xFD);
      const taken = c.z === 0;
      if (taken) {
        if (c.onTakenBranch) c.onTakenBranch();
        c.readConst(c.pc, 0x88);
        const t = (c.pc + 0xFFFD) & 0xFFFF;
        if ((t & 0xFF00) !== (c.pc & 0xFF00)) c.read((c.pc & 0xFF00) | (t & 0xFF));
        c.pc = t;
      }
      c.edge();
      if (!taken) break;
    }
    c.fetchConst(0x88);                     // dey
    { c.readConst(c.pc, 0xD0); c.y = (c.y - 1) & 0xFF; c.nz(c.y); }
    c.edge();
    c.fetchConst(0xD0);                     // bne @Loop
    c.fetchConst(0xFA);
    const taken = c.z === 0;
    if (taken) {
      if (c.onTakenBranch) c.onTakenBranch();
      c.readConst(c.pc, 0x60);
      const t = (c.pc + 0xFFFA) & 0xFFFF;
      if ((t & 0xFF00) !== (c.pc & 0xFF00)) c.read((c.pc & 0xFF00) | (t & 0xFF));
      c.pc = t;
    }
    c.edge();
    if (!taken) break;
  }
  doRts(c, 0x60);
}

const routines = [
  { name: "delay_41k", entry: 0x4207, spans: [[0x4207, 0x4212]], impl: delay41kImpl,
    doc: "Busy-wait loop used by paddle/button timing (hand-written JS)." },
  { name: "read_paddle", entry: 0x4212, spans: [[0x4212, 0x423f]],
    doc: "Read selected paddle, normalize to gun angle 4..$34." },
  { name: "check_button", entry: 0x423f, spans: [[0x423f, 0x4261]],
    doc: "Debounce fire button and call FireShell on a new press." },
  { name: "do_updates", entry: 0x427a, spans: [[0x427a, 0x42bb]],
    doc: "Per-frame update fan-out plus copy-protection hole check." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("input", routines, functions, gen);
