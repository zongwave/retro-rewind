"use strict";
const { makeShell, makeImpl, doRts, absYRead, makeDomain } = require("./shell.js");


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


/* $454D-$4571: advance the RNG and, if below the drop threshold, scan the
 * eight para slots for a free one.  Hand-written semantic version: same bus
 * accesses and cycle count as the original instruction stream. */
function dropParaImpl(c) {
  c.fetchConst(0xAD);                       // lda rng_state
  { const elo = c.fetchConst(0xE4), ehi = c.fetchConst(0x42); const v = c.read((ehi << 8) | elo); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x69);                       // adc #$57
  { const v = c.fetchConst(0x57); c.adc(v); }
  c.edge();
  c.fetchConst(0x8D);                       // sta rng_state
  { const elo = c.fetchConst(0xE4), ehi = c.fetchConst(0x42); c.write((ehi << 8) | elo, c.a); }
  c.edge();
  c.fetchConst(0x4D);                       // eor rng_state+1
  { const elo = c.fetchConst(0xE5), ehi = c.fetchConst(0x42); const v = c.read((ehi << 8) | elo); c.a ^= v; c.nz(c.a); }
  c.edge();
  c.fetchConst(0xCD);                       // cmp para_drop_thresh
  { const elo = c.fetchConst(0xED), ehi = c.fetchConst(0x42); const v = c.read((ehi << 8) | elo); c.cmp(c.a, v); }
  c.edge();
  c.fetchConst(0xB0);                       // bcs @Return
  c.fetchConst(0x13);
  const bail = c.c === 1;
  if (bail) {
    if (c.onTakenBranch) c.onTakenBranch();
    c.readConst(c.pc, 0xA0);
    const t = (c.pc + 0x13) & 0xFFFF;
    if ((t & 0xFF00) !== (c.pc & 0xFF00)) c.read((c.pc & 0xFF00) | (t & 0xFF));
    c.pc = t;
  }
  c.edge();
  if (!bail) {
    c.fetchConst(0xA0);                     // ldy #$00
    { const v = c.fetchConst(0x00); c.y = v; c.nz(v); }
    c.edge();
    for (;;) {                              // @Loop
      c.fetchConst(0xB9);                   // lda para_status,y
      { const v = absYRead(c, 0x436D); c.a = v; c.nz(v); }
      c.edge();
      c.fetchConst(0x19);                   // ora para_old_status,y
      { const v = absYRead(c, 0x436E); c.a |= v; c.nz(c.a); }
      c.edge();
      c.fetchConst(0xF0);                   // beq @Cont
      c.fetchConst(0x0A);
      const cont = c.z === 1;
      if (cont) {
        if (c.onTakenBranch) c.onTakenBranch();
        c.readConst(c.pc, 0x98);
        const t = (c.pc + 0x0A) & 0xFFFF;
        if ((t & 0xFF00) !== (c.pc & 0xFF00)) c.read((c.pc & 0xFF00) | (t & 0xFF));
        c.pc = t;
      }
      c.edge();
      if (cont) break;
      c.fetchConst(0x98);                   // tya
      { c.readConst(c.pc, 0x18); c.a = c.y; c.nz(c.a); }
      c.edge();
      c.fetchConst(0x18);                   // clc
      { c.readConst(c.pc, 0x69); c.c = 0; }
      c.edge();
      c.fetchConst(0x69);                   // adc #5
      { const v = c.fetchConst(0x05); c.adc(v); }
      c.edge();
      c.fetchConst(0xA8);                   // tay
      { c.readConst(c.pc, 0xC0); c.y = c.a; c.nz(c.y); }
      c.edge();
      c.fetchConst(0xC0);                   // cpy #40
      { const v = c.fetchConst(0x28); c.cmp(c.y, v); }
      c.edge();
      c.fetchConst(0x90);                   // bcc @Loop
      c.fetchConst(0xEF);
      const loop = c.c === 0;
      if (loop) {
        if (c.onTakenBranch) c.onTakenBranch();
        c.readConst(c.pc, 0x60);
        const t = (c.pc + 0xFFEF) & 0xFFFF;
        if ((t & 0xFF00) !== (c.pc & 0xFF00)) c.read((c.pc & 0xFF00) | (t & 0xFF));
        c.pc = t;
      }
      c.edge();
      if (!loop) break;
    }
  }
  if (c.pc === 0x4570) doRts(c, 0x60);      // @Return / no free slot
}

const routines = [
  { name: "try_drop_para", entry: 0x441c, spans: [[0x441c, 0x454d]],
    doc: "Scan fliers/lanes and decide whether to spawn a paratrooper." },
  { name: "drop_para", entry: 0x454d, spans: [[0x454d, 0x4571]], impl: dropParaImpl,
    doc: "Allocate a para slot at the chosen ground column (hand-written JS)." },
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
