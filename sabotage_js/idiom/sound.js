"use strict";
const { makeShell, makeImpl, doRts, zpWrite, absXRead, indYRead, indYWrite, makeDomain } = require("./shell.js");


/* $6C31-$6C5B: XOR the six-row gun-base bitmap.  Hand-written semantic
 * version: same bus accesses and cycle count as the original loop. */
function drawGunBaseImpl(c) {
  c.fetchConst(0xA2);                       // ldx #174
  { const v = c.fetchConst(0xAE); c.x = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xA0);                       // ldy #18
  { const v = c.fetchConst(0x12); c.y = v; c.nz(v); }
  c.edge();
  for (;;) {                                // @Loop
    c.fetchConst(0xBD);                     // lda hires_addr_hi,x
    { const v = absXRead(c, 0x4D5E); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta ]hires_ptr+1
    zpWrite(c, 0x75, c.a);
    c.edge();
    c.fetchConst(0xBD);                     // lda hires_addr_lo,x
    { const v = absXRead(c, 0x4E1E); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta ]hires_ptr
    zpWrite(c, 0x74, c.a);
    c.edge();
    c.fetchConst(0xA9);                     // lda #$AA
    { const v = c.fetchConst(0xAA); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x51);                     // eor (]hires_ptr),y
    { const v = indYRead(c, 0x74); c.a ^= v; c.nz(c.a); }
    c.edge();
    c.fetchConst(0x91);                     // sta (]hires_ptr),y
    indYWrite(c, 0x74, c.a);
    c.edge();
    c.fetchConst(0xC8);                     // iny
    { c.readConst(c.pc, 0xA9); c.y = (c.y + 1) & 0xFF; c.nz(c.y); }
    c.edge();
    c.fetchConst(0xA9);                     // lda #$D5
    { const v = c.fetchConst(0xD5); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x51);                     // eor (]hires_ptr),y
    { const v = indYRead(c, 0x74); c.a ^= v; c.nz(c.a); }
    c.edge();
    c.fetchConst(0x91);                     // sta (]hires_ptr),y
    indYWrite(c, 0x74, c.a);
    c.edge();
    c.fetchConst(0xC8);                     // iny
    { c.readConst(c.pc, 0xA9); c.y = (c.y + 1) & 0xFF; c.nz(c.y); }
    c.edge();
    c.fetchConst(0xA9);                     // lda #$80
    { const v = c.fetchConst(0x80); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x51);                     // eor (]hires_ptr),y
    { const v = indYRead(c, 0x74); c.a ^= v; c.nz(c.a); }
    c.edge();
    c.fetchConst(0x91);                     // sta (]hires_ptr),y
    indYWrite(c, 0x74, c.a);
    c.edge();
    c.fetchConst(0x88);                     // dey
    { c.readConst(c.pc, 0x88); c.y = (c.y - 1) & 0xFF; c.nz(c.y); }
    c.edge();
    c.fetchConst(0x88);                     // dey
    { c.readConst(c.pc, 0xCA); c.y = (c.y - 1) & 0xFF; c.nz(c.y); }
    c.edge();
    c.fetchConst(0xCA);                     // dex
    { c.readConst(c.pc, 0xE0); c.x = (c.x - 1) & 0xFF; c.nz(c.x); }
    c.edge();
    c.fetchConst(0xE0);                     // cpx #$A9
    { const v = c.fetchConst(0xA9); c.cmp(c.x, v); }
    c.edge();
    c.fetchConst(0xB0);                     // bcs @Loop
    c.fetchConst(0xDB);
    const taken = c.c === 1;
    if (taken) {
      if (c.onTakenBranch) c.onTakenBranch();
      c.readConst(c.pc, 0x60);
      const t = (c.pc + 0xFFDB) & 0xFFFF;
      if ((t & 0xFF00) !== (c.pc & 0xFF00)) c.read((c.pc & 0xFF00) | (t & 0xFF));
      c.pc = t;
    }
    c.edge();
    if (!taken) break;
  }
  doRts(c, 0x60);
}

const routines = [
  { name: "explode_gun", entry: 0x6c06, spans: [[0x6c06, 0x6c31]],
    doc: "Reset gun angle, erase base once, spawn explosion shrapnel." },
  { name: "draw_gun_base", entry: 0x6c31, spans: [[0x6c31, 0x6c5b]], impl: drawGunBaseImpl,
    doc: "XOR the static gun-base bitmap (hand-written JS)." },
  { name: "make_sounds", entry: 0x6c5c, spans: [[0x6c5c, 0x6cd5]],
    doc: "Advance sound event and toggle speaker with per-event delay." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("sound", routines, functions, gen);
