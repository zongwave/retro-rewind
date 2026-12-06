"use strict";
const { makeShell, makeImpl, doRts, branch, zpRead, absXRead, absXWrite, absYRead, makeDomain } = require("./shell.js");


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

/* $4CE6-$4D36: scan the five para records for one that overlaps the gun's
 * column/row window, mark it hit and call explode_para.  Hand-written
 * semantic version: the scan, window tests and stack save/restore mirror
 * the original instruction stream. */
function checkFallHitImpl(c) {
  c.fetchConst(0x48);                       // pha
  { c.readConst(c.pc, 0x8A); c.push(c.a); }
  c.edge();
  c.fetchConst(0x8A);                       // txa
  { c.readConst(c.pc, 0x48); c.a = c.x; c.nz(c.a); }
  c.edge();
  c.fetchConst(0x48);                       // pha
  { c.readConst(c.pc, 0xA2); c.push(c.a); }
  c.edge();
  c.fetchConst(0xA2);                       // ldx #$00
  { const v = c.fetchConst(0x00); c.x = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x86);                       // stx $7F
  { const ea = c.fetchConst(0x7F); c.write(ea, c.x); }
  c.edge();
  for (;;) {                                // @Loop_4CED
    c.fetchConst(0xA6);                     // ldx $7F
    { const ea = c.fetchConst(0x7F); const v = c.read(ea); c.x = v; c.nz(v); }
    c.edge();
    c.fetchConst(0xBD);                     // lda $436D,X
    { const v = absXRead(c, 0x436D); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x1D);                     // ora $436E,X
    { const v = absXRead(c, 0x436E); c.a |= v; c.nz(c.a); }
    c.edge();
    branch(c, 0xF0, 0x30, c.z === 1, 0xBD); // beq @Next
    if (c.z !== 1) {
      c.fetchConst(0xBD);                   // lda $436F,X
      { const v = absXRead(c, 0x436F); c.a = v; c.nz(v); }
      c.edge();
      c.fetchConst(0xC5);                   // cmp $7B
      { const ea = c.fetchConst(0x7B); const v = c.read(ea); c.cmp(c.a, v); }
      c.edge();
      branch(c, 0xD0, 0x29, c.z === 0, 0xE4);   // bne @Next
      if (c.z === 0) { /* fall through to @Next */ }
      else {
        c.fetchConst(0xE4);                 // cpx $78
        { const ea = c.fetchConst(0x78); const v = c.read(ea); c.cmp(c.x, v); }
        c.edge();
        branch(c, 0xF0, 0x25, c.z === 1, 0xA5);   // beq @Next
        if (c.z !== 1) {
          c.fetchConst(0xA5);               // lda $7D
          { const v = zpRead(c, 0x7D); c.a = v; c.nz(v); }
          c.edge();
          c.fetchConst(0x18);               // clc
          { c.readConst(c.pc, 0x69); c.c = 0; }
          c.edge();
          c.fetchConst(0x69);               // adc #$09
          { const v = c.fetchConst(0x09); c.adc(v); }
          c.edge();
          c.fetchConst(0xDD);               // cmp $4370,X
          { const v = absXRead(c, 0x4370); c.cmp(c.a, v); }
          c.edge();
          branch(c, 0x90, 0x1B, c.c === 0, 0xBD);   // bcc @Next
          if (c.c !== 0) {
            c.fetchConst(0xBD);             // lda $4370,X
            { const v = absXRead(c, 0x4370); c.a = v; c.nz(v); }
            c.edge();
            c.fetchConst(0x18);             // clc
            { c.readConst(c.pc, 0x69); c.c = 0; }
            c.edge();
            c.fetchConst(0x69);             // adc #$04
            { const v = c.fetchConst(0x04); c.adc(v); }
            c.edge();
            c.fetchConst(0xC5);             // cmp $7D
            { const ea = c.fetchConst(0x7D); const v = c.read(ea); c.cmp(c.a, v); }
            c.edge();
            branch(c, 0x90, 0x11, c.c === 0, 0xBD);   // bcc @Next
            if (c.c !== 0) {
              c.fetchConst(0xBD);           // lda $436D,X
              { const v = absXRead(c, 0x436D); c.a = v; c.nz(v); }
              c.edge();
              c.fetchConst(0xC9);           // cmp #$FF
              { const v = c.fetchConst(0xFF); c.cmp(c.a, v); }
              c.edge();
              branch(c, 0xF0, 0x0A, c.z === 1, 0xA9);   // beq @Next
              if (c.z !== 1) {
                c.fetchConst(0xA9);         // lda #$FF
                { const v = c.fetchConst(0xFF); c.a = v; c.nz(v); }
                c.edge();
                c.fetchConst(0x9D);         // sta $436D,X
                absXWrite(c, 0x436D, c.a);
                c.edge();
                c.fetchConst(0xA9);         // lda #$01
                { const v = c.fetchConst(0x01); c.a = v; c.nz(v); }
                c.edge();
                c.fetchConst(0x20);         // jsr explode_para
                {
                  const slo = c.fetchConst(0x36);
                  c.read(0x100 | c.sp);
                  const sr = c.pc;
                  c.push(sr >> 8); c.push(sr & 0xFF);
                  const shi = c.readConst(c.pc, 0x4D);
                  c.pc = (shi << 8) | slo;
                }
                c.edge();
                return;
              }
            }
          }
        }
      }
    }
    c.fetchConst(0xA5);                     // @Next: lda $7F
    { const v = zpRead(c, 0x7F); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x18);                     // clc
    { c.readConst(c.pc, 0x69); c.c = 0; }
    c.edge();
    c.fetchConst(0x69);                     // adc #$05
    { const v = c.fetchConst(0x05); c.adc(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta $7F
    { const ea = c.fetchConst(0x7F); c.write(ea, c.a); }
    c.edge();
    c.fetchConst(0xC9);                     // cmp #$28
    { const v = c.fetchConst(0x28); c.cmp(c.a, v); }
    c.edge();
    branch(c, 0x90, 0xBB, c.c === 0, 0xA6); // bcc @Loop
    if (c.c === 0) continue;
    c.fetchConst(0x68);                     // pla
    { c.readConst(c.pc, 0xAA); c.read(0x100 | c.sp); c.a = c.pull(); c.nz(c.a); }
    c.edge();
    c.fetchConst(0xAA);                     // tax
    { c.readConst(c.pc, 0x68); c.x = c.a; c.nz(c.x); }
    c.edge();
    c.fetchConst(0x68);                     // pla
    { c.readConst(c.pc, 0x60); c.read(0x100 | c.sp); c.a = c.pull(); c.nz(c.a); }
    c.edge();
    doRts(c, 0x60);
    return;
  }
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

  { name: "check_fall_hit", entry: 0x4ce6, spans: [[0x4ce6, 0x4d36]], impl: checkFallHitImpl,
    doc: "Collision test for a falling para against the gun/ground (hand-written JS)." },
  { name: "explode_para", entry: 0x4d36, spans: [[0x4d36, 0x4d4a]], impl: explodeParaImpl,
    doc: "Turn a hit para into shrapnel and score (hand-written JS)." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("para", routines, functions, gen);
