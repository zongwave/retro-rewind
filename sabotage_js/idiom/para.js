"use strict";
const { makeShell, makeImpl, doRts, makeDomain } = require("./shell.js");


/* $4D36-$4D4A: push x/y position plus three zero bytes and tail into
 * AddShrapnel.  Hand-written semantic version: same stack/bus accesses and
 * cycle count as the original instruction stream. */
function explodeParaImpl(c) {
  c.fetchConst(0x48);                       // pha (caller's A)
  { c.readConst(c.pc, 0xBD); c.push(c.a); }
  c.edge();
  c.fetchConst(0xBD);                       // lda para_xpos,x
  {
    const elo = c.fetchConst(0x6F), ehi = c.fetchConst(0x43);
    const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xffff;
    if ((ea & 0xff00) !== (eb & 0xff00)) c.read((eb & 0xff00) | (ea & 0xff));
    const v = c.read(ea); c.a = v; c.nz(v);
  }
  c.edge();
  c.fetchConst(0x48);                       // pha (x position)
  { c.readConst(c.pc, 0xA9); c.push(c.a); }
  c.edge();
  c.fetchConst(0xA9);                       // lda #$00
  { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x48);                       // pha (0)
  { c.readConst(c.pc, 0xBD); c.push(c.a); }
  c.edge();
  c.fetchConst(0xBD);                       // lda para_ypos,x
  {
    const elo = c.fetchConst(0x70), ehi = c.fetchConst(0x43);
    const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xffff;
    if ((ea & 0xff00) !== (eb & 0xff00)) c.read((eb & 0xff00) | (ea & 0xff));
    const v = c.read(ea); c.a = v; c.nz(v);
  }
  c.edge();
  c.fetchConst(0x48);                       // pha (y position)
  { c.readConst(c.pc, 0xA9); c.push(c.a); }
  c.edge();
  c.fetchConst(0xA9);                       // lda #$00
  { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x48);                       // pha (0)
  { c.readConst(c.pc, 0x48); c.push(c.a); }
  c.edge();
  c.fetchConst(0x48);                       // pha (0)
  { c.readConst(c.pc, 0x20); c.push(c.a); }
  c.edge();
  c.fetchConst(0x20);                       // jsr AddShrapnel
  {
    const slo = c.fetchConst(0x0E);
    c.read(0x100 | c.sp);
    const sr = c.pc;
    c.push(sr >> 8); c.push(sr & 0xFF);
    const shi = c.readConst(c.pc, 0x51);
    c.pc = (shi << 8) | slo;
  }
  c.edge();
}


/* $4BC3-$4BCB: 18× (DEX / INX / DEX / BNE) short busy-wait.  Hand-written
 * semantic version: same bus accesses and cycle count as the original. */
function delay168Impl(c) {
  c.fetchConst(0xA2);                       // ldx #$12
  { const v = c.fetchConst(0x12); c.x = v; c.nz(v); }
  c.edge();
  for (;;) {                                // @Loop
    c.fetchConst(0xCA);                     // dex
    { c.readConst(c.pc, 0xE8); c.x = (c.x - 1) & 0xFF; c.nz(c.x); }
    c.edge();
    c.fetchConst(0xE8);                     // inx
    { c.readConst(c.pc, 0xCA); c.x = (c.x + 1) & 0xFF; c.nz(c.x); }
    c.edge();
    c.fetchConst(0xCA);                     // dex
    { c.readConst(c.pc, 0xD0); c.x = (c.x - 1) & 0xFF; c.nz(c.x); }
    c.edge();
    c.fetchConst(0xD0);                     // bne @Loop
    c.fetchConst(0xFB);
    const taken = c.z === 0;
    if (taken) {
      if (c.onTakenBranch) c.onTakenBranch();
      c.readConst(c.pc, 0x60);
      const t = (c.pc + 0xFFFB) & 0xFFFF;
      if ((t & 0xFF00) !== (c.pc & 0xFF00)) c.read((c.pc & 0xFF00) | (t & 0xFF));
      c.pc = t;
    }
    c.edge();
    if (!taken) break;
  }
  doRts(c, 0x60);
}

const routines = [
  { name: "try_drop_para", entry: 0x441c, spans: [[0x441c, 0x454d]],
    doc: "Scan fliers/lanes and decide whether to spawn a paratrooper." },
  { name: "drop_para", entry: 0x454d, spans: [[0x454d, 0x4571]],
    doc: "Allocate a para slot at the chosen ground column." },
  { name: "update_paras", entry: 0x4abe, spans: [[0x4abe, 0x4bc3]],
    doc: "Advance parachutes, handle landing/collateral, erase old sprites." },
  { name: "delay_168", entry: 0x4bc3, spans: [[0x4bc3, 0x4bcb]], impl: delay168Impl,
    doc: "Short busy-wait used around para drawing (hand-written JS)." },
  { name: "draw_para_no_chute", entry: 0x4bcb, spans: [[0x4bcb, 0x4c32]],
    doc: "Draw a falling paratrooper without a chute." },
  { name: "draw_para_body", entry: 0x4c32, spans: [[0x4c32, 0x4ce6]],
    doc: "Draw chute/body and test the four body quadrants." },
  { name: "check_fall_hit", entry: 0x4ce6, spans: [[0x4ce6, 0x4d36]],
    doc: "Collision test for a falling para against the gun/ground." },
  { name: "explode_para", entry: 0x4d36, spans: [[0x4d36, 0x4d4a]], impl: explodeParaImpl,
    doc: "Turn a hit para into shrapnel and score (hand-written JS)." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("para", routines, functions, gen);
