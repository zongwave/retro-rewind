"use strict";
const { makeShell, makeImpl, doRts, branch, absRead, absXRead, indYRead, indYWrite, zpWrite, makeDomain } = require("./shell.js");

/* STA abs,Y always performs the 6502 dummy read before the store. */
function absYWrite(c, base, v) {
  const elo = c.fetchConst(base & 0xFF), ehi = c.fetchConst(base >> 8);
  const eb = (ehi << 8) | elo, ea = (eb + c.y) & 0xFFFF;
  c.read((eb & 0xFF00) | (ea & 0xFF));
  c.write(ea, v);
}

/* $5A6B-$5B26: copy the 12-byte walking-trooper frame selected by
 * parwalk_x_lo, then XOR six 2-byte rows into the HIRES playfield.  The
 * original is an unrolled 6-row block; the loop below emits the same
 * instruction sequence, bus accesses and cycles for each row. */
function drawWalkingParaImpl(c) {
  c.fetchConst(0xAD);                       // lda parwalk_x_lo
  { const v = absRead(c, 0x5B2A); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x0A);                       // asl A
  { c.readConst(c.pc, 0xAA); c.a = c.asl(c.a); }
  c.edge();
  c.fetchConst(0xAA);                       // tax
  { c.readConst(c.pc, 0xBD); c.x = c.a; c.nz(c.x); }
  c.edge();
  c.fetchConst(0xBD);                       // lda para_addrs,X
  { const v = absXRead(c, 0x5B4A); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x85);                       // sta $76
  zpWrite(c, 0x76, c.a);
  c.edge();
  c.fetchConst(0xBD);                       // lda para_addrs+1,X
  { const v = absXRead(c, 0x5B4B); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x85);                       // sta $77
  zpWrite(c, 0x77, c.a);
  c.edge();
  c.fetchConst(0xA0);                       // ldy #$0B
  { const v = c.fetchConst(0x0B); c.y = v; c.nz(v); }
  c.edge();

  for (;;) {                                // @Loop: copy 12 frame bytes
    c.fetchConst(0xB1);                     // lda ($76),Y
    { const v = indYRead(c, 0x76); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x99);                     // sta para_img_tmp,Y
    absYWrite(c, 0x5B58, c.a);
    c.edge();
    c.fetchConst(0x88);                     // dey
    { c.readConst(c.pc, 0x10); c.y = (c.y - 1) & 0xFF; c.nz(c.y); }
    c.edge();
    branch(c, 0x10, 0xF8, c.n === 0, 0xAE); // bpl @Loop
    if (c.n !== 0) break;
  }

  c.fetchConst(0xAE);                       // ldx parwalk_y
  { const v = absRead(c, 0x5B2B); c.x = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xAC);                       // ldy parwalk_x_hi
  { const v = absRead(c, 0x5B29); c.y = v; c.nz(v); }
  c.edge();

  for (let row = 0; row < 6; row++) {
    c.fetchConst(0xBD);                     // lda hires_addr_hi+row,X
    { const v = absXRead(c, 0x4D5E + row); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta $77
    zpWrite(c, 0x77, c.a);
    c.edge();
    c.fetchConst(0xBD);                     // lda hires_addr_lo+row,X
    { const v = absXRead(c, 0x4E1E + row); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta $76
    zpWrite(c, 0x76, c.a);
    c.edge();
    c.fetchConst(0xB1);                     // lda ($76),Y
    { const v = indYRead(c, 0x76); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x4D);                     // eor para_img_tmp+2*row
    { const v = absRead(c, 0x5B58 + row * 2); c.a ^= v; c.nz(c.a); }
    c.edge();
    c.fetchConst(0x91);                     // sta ($76),Y
    indYWrite(c, 0x76, c.a);
    c.edge();
    c.fetchConst(0xC8);                     // iny
    { c.readConst(c.pc, 0xB1); c.y = (c.y + 1) & 0xFF; c.nz(c.y); }
    c.edge();
    c.fetchConst(0xB1);                     // lda ($76),Y
    { const v = indYRead(c, 0x76); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x4D);                     // eor para_img_tmp+2*row+1
    { const v = absRead(c, 0x5B59 + row * 2); c.a ^= v; c.nz(c.a); }
    c.edge();
    c.fetchConst(0x91);                     // sta ($76),Y
    indYWrite(c, 0x76, c.a);
    c.edge();
    if (row < 5) {
      c.fetchConst(0x88);                   // dey (the last row falls through to RTS)
      { c.readConst(c.pc, 0xBD); c.y = (c.y - 1) & 0xFF; c.nz(c.y); }
      c.edge();
    }
  }
  doRts(c, 0x60);
}

const routines = [
  { name: "check_sabotage", entry: 0x58f8, spans: [[0x58f8, 0x5a6b]],
    doc: "Detect breached ground and walk a saboteur toward the gun." },
  { name: "draw_walking_para", entry: 0x5a6b, spans: [[0x5a6b, 0x5b26]], impl: drawWalkingParaImpl,
    doc: "XOR draw the walking trooper animation frames (hand-written JS)." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("sabotage", routines, functions, gen);
