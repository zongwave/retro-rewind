"use strict";
const { makeShell, makeImpl, makeDomain } = require("./shell.js");

/* Shared tail for a hand-written routine: reproduce the original RTS bus
 * accesses (dummy fetch, dummy stack read, two pulls, dummy return read). */
function doRts(c, opcode) {
  c.fetchConst(opcode);
  c.readConst(c.pc, 0x0);
  c.read(0x100 | c.sp);
  const lo = c.pull(), hi = c.pull();
  c.pc = ((hi << 8) | lo);
  c.read(c.pc);
  c.pc = (c.pc + 1) & 0xffff;
  c.edge();
}

/* $718A-$7199: latch the column and load the text-row pointer from
 * text_line_addrs[row*2].  Hand-written semantic version. */
function setTextPtrImpl(c) {
  c.fetchConst(0x86);                       // stx $78
  { const ea = c.fetchConst(0x78); c.write(ea, c.x); }
  c.edge();
  c.fetchConst(0x98);                       // tya
  { c.readConst(c.pc, 0x0A); c.a = c.y; c.nz(c.a); }
  c.edge();
  c.fetchConst(0x0A);                       // asl A
  { c.readConst(c.pc, 0xA8); c.a = c.asl(c.a); }
  c.edge();
  c.fetchConst(0xA8);                       // tay
  { c.readConst(c.pc, 0xB9); c.y = c.a; c.nz(c.y); }
  c.edge();
  c.fetchConst(0xB9);                       // lda text_line_addrs,Y
  {
    const elo = c.fetchConst(0xA3), ehi = c.fetchConst(0x71);
    const eb = (ehi << 8) | elo, ea = (eb + c.y) & 0xffff;
    if ((ea & 0xff00) !== (eb & 0xff00)) c.read((eb & 0xff00) | (ea & 0xff));
    const v = c.read(ea); c.a = v; c.nz(v);
  }
  c.edge();
  c.fetchConst(0x85);                       // sta $76
  { const ea = c.fetchConst(0x76); c.write(ea, c.a); }
  c.edge();
  c.fetchConst(0xB9);                       // lda text_line_addrs+1,Y
  {
    const elo = c.fetchConst(0xA4), ehi = c.fetchConst(0x71);
    const eb = (ehi << 8) | elo, ea = (eb + c.y) & 0xffff;
    if ((ea & 0xff00) !== (eb & 0xff00)) c.read((eb & 0xff00) | (ea & 0xff));
    const v = c.read(ea); c.a = v; c.nz(v);
  }
  c.edge();
  c.fetchConst(0x85);                       // sta $77
  { const ea = c.fetchConst(0x77); c.write(ea, c.a); }
  c.edge();
  doRts(c, 0x60);
}

/* $719A-$71A2: write A|$80 to (out_ptr),Y, then advance the column.  This is
 * a hand-written semantic version: same bus reads/writes and cycle count as
 * the five original instructions. */
function outputCharImpl(c) {
  c.fetchConst(0xA4);                       // ldy $78
  { const ea = c.fetchConst(0x78); const v = c.read(ea); c.y = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x09);                       // ora #$80
  { const v = c.fetchConst(0x80); c.a |= v; c.nz(c.a); }
  c.edge();
  c.fetchConst(0x91);                       // sta ($76),Y
  {
    const ez = c.fetchConst(0x76);
    const elo = c.read(ez), ehi = c.read((ez + 1) & 0xff);
    const eb = (ehi << 8) | elo, ea = (eb + c.y) & 0xffff;
    c.read((eb & 0xff00) | (ea & 0xff));    // 6502 dummy read
    c.write(ea, c.a);
  }
  c.edge();
  c.fetchConst(0xE6);                       // inc $78
  {
    const ea = c.fetchConst(0x78);
    const v0 = c.read(ea); c.write(ea, v0);
    const v = (v0 + 1) & 0xff; c.nz(v); c.write(ea, v);
  }
  c.edge();
  doRts(c, 0x60);
}

const routines = [
  { name: "print_title", entry: 0x6d8c, spans: [[0x6d8c, 0x7131]],
    doc: "Clear the text page and print title, score, high score and instructions." },
  { name: "print_dec16", entry: 0x7131, spans: [[0x7131, 0x7166]],
    doc: "Print the 16-bit value in $7C/$7D as four decimal digits." },
  { name: "print_string", entry: 0x7166, spans: [[0x7166, 0x718a]],
    doc: "Print a high-bit-terminated string through OutputChar." },
  { name: "set_text_ptr", entry: 0x718a, spans: [[0x718a, 0x719a]], impl: setTextPtrImpl,
    doc: "Load a text-page row pointer from text_line_addrs (hand-written JS)." },
  { name: "output_char", entry: 0x719a, spans: [[0x719a, 0x71a3]], impl: outputCharImpl,
    doc: "Store one high-bit-set character and advance the column (hand-written JS)." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("text", routines, functions, gen);
