"use strict";
const { makeShell, makeImpl, doRts, zpXRead, absXRead, indYRead, indYWrite, makeDomain } = require("./shell.js");


/* $5420-$5491: XOR draw a 2×5 shrapnel fragment with even/odd color masks.
 * Hand-written semantic version: same bus accesses and cycle count. */
function drawShrapFragImpl(c) {
  c.fetchConst(0x86);                       // stx ]screen_row
  { const ea = c.fetchConst(0x84); c.write(ea, c.x); }
  c.edge();
  c.fetchConst(0x98);                       // tya
  { c.readConst(c.pc, 0x29); c.a = c.y; c.nz(c.a); }
  c.edge();
  c.fetchConst(0x29);                       // and #$01
  { const v = c.fetchConst(0x01); c.a &= v; c.nz(c.a); }
  c.edge();
  c.fetchConst(0x18);                       // clc
  { c.readConst(c.pc, 0x65); c.c = 0; }
  c.edge();
  c.fetchConst(0x65);                       // adc ]color_set
  { const ea = c.fetchConst(0x8F); const v = c.read(ea); c.adc(v); }
  c.edge();
  c.fetchConst(0xAA);                       // tax
  { c.readConst(c.pc, 0xBD); c.x = c.a; c.nz(c.x); }
  c.edge();
  c.fetchConst(0xBD);                       // lda colors_even,x
  { const v = absXRead(c, 0x5646); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x85);                       // sta ]colormask_0
  { const ea = c.fetchConst(0x8D); c.write(ea, c.a); }
  c.edge();
  c.fetchConst(0xBD);                       // lda colors_odd,x
  { const v = absXRead(c, 0x5647); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x85);                       // sta ]colormask_1
  { const ea = c.fetchConst(0x8E); c.write(ea, c.a); }
  c.edge();
  c.fetchConst(0xA2);                       // ldx #$00
  { const v = c.fetchConst(0x00); c.x = v; c.nz(v); }
  c.edge();
  for (;;) {                                // @Loop
    c.fetchConst(0x86);                     // stx ]index_tmp
    { const ea = c.fetchConst(0x82); c.write(ea, c.x); }
    c.edge();
    c.fetchConst(0xA6);                     // ldx ]screen_row
    { const ea = c.fetchConst(0x84); const v = c.read(ea); c.x = v; c.nz(v); }
    c.edge();
    c.fetchConst(0xBD);                     // lda hires_addr_hi,x
    { const v = absXRead(c, 0x4D5E); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta ]hires_ptr+1
    { const ea = c.fetchConst(0x81); c.write(ea, c.a); }
    c.edge();
    c.fetchConst(0xBD);                     // lda hires_addr_lo,x
    { const v = absXRead(c, 0x4E1E); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta ]hires_ptr
    { const ea = c.fetchConst(0x80); c.write(ea, c.a); }
    c.edge();
    c.fetchConst(0xE6);                     // inc ]screen_row
    {
      const ea = c.fetchConst(0x84);
      const v0 = c.read(ea); c.write(ea, v0);
      const v = (v0 + 1) & 0xFF; c.nz(v); c.write(ea, v);
    }
    c.edge();
    c.fetchConst(0xA6);                     // ldx ]index_tmp
    { const ea = c.fetchConst(0x82); const v = c.read(ea); c.x = v; c.nz(v); }
    c.edge();
    c.fetchConst(0xB5);                     // lda ]shrp_bitmap,x
    { const v = zpXRead(c, 0x76); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x25);                     // and ]colormask_0
    { const ea = c.fetchConst(0x8D); const v = c.read(ea); c.a &= v; c.nz(c.a); }
    c.edge();
    c.fetchConst(0x51);                     // eor (]hires_ptr),y
    { const v = indYRead(c, 0x80); c.a ^= v; c.nz(c.a); }
    c.edge();
    c.fetchConst(0x91);                     // sta (]hires_ptr),y
    indYWrite(c, 0x80, c.a);
    c.edge();
    c.fetchConst(0xC8);                     // iny
    { c.readConst(c.pc, 0xE8); c.y = (c.y + 1) & 0xFF; c.nz(c.y); }
    c.edge();
    c.fetchConst(0xE8);                     // inx
    { c.readConst(c.pc, 0xB5); c.x = (c.x + 1) & 0xFF; c.nz(c.x); }
    c.edge();
    c.fetchConst(0xB5);                     // lda ]shrp_bitmap,x
    { const v = zpXRead(c, 0x76); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x25);                     // and ]colormask_1
    { const ea = c.fetchConst(0x8E); const v = c.read(ea); c.a &= v; c.nz(c.a); }
    c.edge();
    c.fetchConst(0x51);                     // eor (]hires_ptr),y
    { const v = indYRead(c, 0x80); c.a ^= v; c.nz(c.a); }
    c.edge();
    c.fetchConst(0x91);                     // sta (]hires_ptr),y
    indYWrite(c, 0x80, c.a);
    c.edge();
    c.fetchConst(0x88);                     // dey
    { c.readConst(c.pc, 0xE8); c.y = (c.y - 1) & 0xFF; c.nz(c.y); }
    c.edge();
    c.fetchConst(0xE8);                     // inx
    { c.readConst(c.pc, 0xE0); c.x = (c.x + 1) & 0xFF; c.nz(c.x); }
    c.edge();
    c.fetchConst(0xE0);                     // cpx #10
    { const v = c.fetchConst(0x0A); c.cmp(c.x, v); }
    c.edge();
    c.fetchConst(0x90);                     // bcc @Loop
    c.fetchConst(0xD6);
    const loop = c.c === 0;
    if (loop) {
      if (c.onTakenBranch) c.onTakenBranch();
      c.readConst(c.pc, 0x60);
      const t = (c.pc + 0xFFD6) & 0xFFFF;
      if ((t & 0xFF00) !== (c.pc & 0xFF00)) c.read((c.pc & 0xFF00) | (t & 0xFF));
      c.pc = t;
    }
    c.edge();
    if (!loop) break;
  }
  doRts(c, 0x60);
}

const routines = [
  { name: "add_shrapnel", entry: 0x510e, spans: [[0x510e, 0x526c]],
    doc: "Allocate shrapnel fragments with velocity/color from a type." },
  { name: "update_shrapnel", entry: 0x52ee, spans: [[0x52ee, 0x5420]],
    doc: "Move/erase shrapnel, test ground and entity collisions." },
  { name: "draw_shrap_frag", entry: 0x5420, spans: [[0x5420, 0x5491]], impl: drawShrapFragImpl,
    doc: "XOR draw one shrapnel fragment and handle collision bits (hand-written JS)." },
  { name: "test_shrp_hit_para", entry: 0x5491, spans: [[0x5491, 0x5552]],
    doc: "Test shrapnel against parachute/body masks." },
  { name: "test_shrp_hit_flier", entry: 0x5552, spans: [[0x5552, 0x5646]],
    doc: "Test shrapnel against helicopter/bomber sprite masks." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("shrapnel", routines, functions, gen);
