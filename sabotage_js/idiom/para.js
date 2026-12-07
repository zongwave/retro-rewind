"use strict";
const { makeShell, makeImpl, doRts, branch, zpRead, zpWrite, absWrite, absXRead, absXWrite,
        absYRead, indYRead, indYWrite, makeDomain } = require("./shell.js");
const { jsrPush } = require("./score.js");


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

/* $4ABE-$4BC2: per-frame paratrooper update.  Walks the five para records,
 * ages old_y/old_status, falls the chute (+1) or free-falls a bomber (+3,
 * decaying the countdown byte), tests the column's stop row against the
 * ground table, resolves landing (safe / ground-damage / plain) and then
 * repaints erase-old + draw-new through the drawing helpers.  The helpers
 * run through the dispatcher via callChain; every shared-block entry in the
 * original is reached by an explicit JMP, so each one is emitted here too. */
function callChain(c, retAddr) {
  for (let guard = 0; guard < 65536; guard++) {
    if (c.crashed || c.pendingNmi || c.pendingIrq) return;
    if (c.blockStop && c.blockStop()) return;
    if (c.pc === retAddr) return;
    const fn = c.compiled[c.pc];
    if (fn) fn(c); else c.step();
  }
}

function ldxImm(c, v) { c.fetchConst(0xA2); const b = c.fetchConst(v); c.x = b; c.nz(b); c.edge(); }
function ldaImm(c, v) { c.fetchConst(0xA9); const b = c.fetchConst(v); c.a = b; c.nz(b); c.edge(); }
function ldxZp(c, a) { c.fetchConst(0xA6); const v = zpRead(c, a); c.x = v; c.nz(v); c.edge(); }
function ldyZp(c, a) { c.fetchConst(0xA4); const v = zpRead(c, a); c.y = v; c.nz(v); c.edge(); }
function ldaZp(c, a) { c.fetchConst(0xA5); const v = zpRead(c, a); c.a = v; c.nz(v); c.edge(); }
function staZp(c, a) { c.fetchConst(0x85); zpWrite(c, a, c.a); c.edge(); }
function stxZp(c, a) { c.fetchConst(0x86); zpWrite(c, a, c.x); c.edge(); }
function staAbs(c, base) { c.fetchConst(0x8D); absWrite(c, base, c.a); c.edge(); }
function ldaAbsX(c, base) { c.fetchConst(0xBD); const v = absXRead(c, base); c.a = v; c.nz(v); c.edge(); }
function staAbsX(c, base) { c.fetchConst(0x9D); absXWrite(c, base, c.a); c.edge(); }
function ldaAbsY(c, base) { c.fetchConst(0xB9); const v = absYRead(c, base); c.a = v; c.nz(v); c.edge(); }
function cmpAbsX(c, base) { c.fetchConst(0xDD); const v = absXRead(c, base); c.cmp(c.a, v); c.edge(); }
function ldxAbsY(c, base) { c.fetchConst(0xBE); const v = absYRead(c, base); c.x = v; c.nz(v); c.edge(); }
function adcImm(c, v) { c.fetchConst(0x69); const b = c.fetchConst(v); c.adc(b); c.edge(); }
function cmpImm(c, v) { c.fetchConst(0xC9); const b = c.fetchConst(v); c.cmp(c.a, b); c.edge(); }
function cpxImm(c, v) { c.fetchConst(0xE0); const b = c.fetchConst(v); c.cmp(c.x, b); c.edge(); }
function clc2(c, d) { c.fetchConst(0x18); c.readConst(c.pc, d); c.c = 0; c.edge(); }
function tay2(c, d) { c.fetchConst(0xA8); c.readConst(c.pc, d); c.y = c.a; c.nz(c.y); c.edge(); }
function dey2(c, d) { c.fetchConst(0x88); c.readConst(c.pc, d); c.y = (c.y - 1) & 0xFF; c.nz(c.y); c.edge(); }
function decAbsX(c, base) {
  c.fetchConst(0xDE);
  const elo = c.fetchConst(base & 0xFF), ehi = c.fetchConst(base >> 8);
  const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xFFFF;
  c.read((eb & 0xFF00) | (ea & 0xFF));
  const v0 = c.read(ea); c.write(ea, v0);
  const v = (v0 - 1) & 0xFF; c.nz(v); c.write(ea, v);
  c.edge();
}
function incAbsX(c, base) {
  c.fetchConst(0xFE);
  const elo = c.fetchConst(base & 0xFF), ehi = c.fetchConst(base >> 8);
  const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xFFFF;
  c.read((eb & 0xFF00) | (ea & 0xFF));
  const v0 = c.read(ea); c.write(ea, v0);
  const v = (v0 + 1) & 0xFF; c.nz(v); c.write(ea, v);
  c.edge();
}
function jmpAbs(c, target) {
  c.fetchConst(0x4C);
  c.fetchConst(target & 0xFF);
  c.fetchConst(target >> 8);
  c.pc = target;
  c.edge();
}

function updateParasImpl(c) {
  ldxImm(c, 0x00);                              // $4ABE ldx #$00
  stxZp(c, 0x78);                               // $4AC0 stx $78
  for (;;) {                                    // $4AC2 @ParaLoop
    ldxZp(c, 0x78);                             // $4AC2 ldx $78
    ldaAbsX(c, 0x436E); staZp(c, 0x7A);         // $7A = old_status
    ldaAbsX(c, 0x436F); staZp(c, 0x7B);         // $7B = x column
    ldaAbsX(c, 0x4370); staZp(c, 0x7D);         // $7D = y
    ldaAbsX(c, 0x4371); staZp(c, 0x7C);         // $7C = old_y
    ldaAbsX(c, 0x4370); staAbsX(c, 0x4371);     // old_y = y
    ldaAbsX(c, 0x436D);                         // $4ADE A = status
    staZp(c, 0x79);                             // $4AE1 $79 = status
    staAbsX(c, 0x436E);                         // $4AE3 old_status = status
    branch(c, 0xD0, 0x03, c.z === 0, 0x4C);     // $4AE6 bne L_4AEB
    if (c.z === 1) {
      jmpAbs(c, 0x4B7A);                        // $4AE8 jmp EraseOld (skips Comm)
    } else {
      branch(c, 0x30, 0x08, c.n === 1, 0x18);   // $4AEB bmi FreeFall
    if (c.n === 0) {                            // not taken: normal descent
      clc2(c, 0xA5); ldaZp(c, 0x7D); adcImm(c, 0x01);
      jmpAbs(c, 0x4B01);                        // $4AF2 jmp Comm
    } else {                                    // $4AF5 @FreeFall
      cmpImm(c, 0xFF);
      branch(c, 0xF0, 0x03, c.z === 1, 0xDE);   // $4AF7 beq NoDec
      if (c.z === 0) decAbsX(c, 0x436D);        // $4AF9 dec status
      clc2(c, 0xA5); ldaZp(c, 0x7D); adcImm(c, 0x03);   // $4AFC NoDec
    }
    staAbsX(c, 0x4370);                         // $4B01 @Comm: ypos = new y
    ldyZp(c, 0x7B);                             // $4B04 ldy x column
    ldaAbsY(c, 0x43E5);                         // $4B06 lda ground[col]
    tay2(c, 0xB9);                              // $4B09 tay
    ldaAbsY(c, 0x4D4A);                         // $4B0A lda stop_row[ground]
    cmpAbsX(c, 0x4370);                         // $4B0D cmp ypos
    branch(c, 0xB0, 0x68, c.c === 1, 0x85);     // $4B10 bcs EraseOld
    if (c.c === 0) {                            // landed: clamp and resolve
      staZp(c, 0x7D);
      ldaImm(c, 0x00);
      staAbsX(c, 0x436D);
      staAbsX(c, 0x436E);
      ldxZp(c, 0x7B);
      ldaZp(c, 0x79);
      branch(c, 0x10, 0x49, c.n === 0, 0xBD);   // $4B20 bpl SafeLanding
      if (c.n !== 0) {                          // bomber: ground collateral
        ldaAbsX(c, 0x43E5);
        let bail = false;
        branch(c, 0xF0, 0x27, c.z === 1, 0xE0); // $4B25 beq NoCollateral
        if (c.z === 0) {
          cpxImm(c, 0x10);
          branch(c, 0xF0, 0x23, c.z === 1, 0xE0);
          if (c.z === 0) {
            cpxImm(c, 0x15);
            branch(c, 0xF0, 0x1F, c.z === 1, 0xDE);
            bail = c.z === 1;
          } else bail = true;
        } else bail = true;
        if (!bail) {
          decAbsX(c, 0x43E5);                   // $4B2F dec ground (A unchanged)
          tay2(c, 0x88);                        // $4B32 tay (pre-dec height)
          dey2(c, 0xA9);
          ldaImm(c, 0x01);
          staZp(c, 0x7E);
          ldxAbsY(c, 0x4D4A);                   // $4B38 ldx stop_row[ground-1]
          ldyZp(c, 0x7B);
          jsrPush(c, 0xCB, 0x4B);               // $4B3D jsr draw_para_no_chute
          callChain(c, 0x4B40);
          if (c.pc !== 0x4B40) return;
          ldxImm(c, 0x00);
          ldaImm(c, 0x02);
          jsrPush(c, 0xB8, 0x5B);               // $4B44 jsr increase_score
          callChain(c, 0x4B47);
          if (c.pc !== 0x4B47) return;
          ldxZp(c, 0x78);
          ldaImm(c, 0x00);
        }
        ldaImm(c, 0x07);                        // $4B4E @NoCollateral
        staAbs(c, 0x6CD5);
        ldxZp(c, 0x78);
        ldaImm(c, 0x00);
        staAbs(c, 0x6CD6);
        jsrPush(c, 0x36, 0x4D);                 // $4B5A jsr explode_para
        callChain(c, 0x4B5D);
        if (c.pc !== 0x4B5D) return;
        ldxImm(c, 0x00);
        ldaImm(c, 0x02);
        jsrPush(c, 0xB8, 0x5B);                 // $4B61 jsr increase_score
        callChain(c, 0x4B64);
        if (c.pc !== 0x4B64) return;
        ldaImm(c, 0x00);
        staZp(c, 0x79);
        jmpAbs(c, 0x4B7A);                      // $4B68 jmp EraseOld
      } else {                                  // $4B6B @SafeLanding
        ldaImm(c, 0x00);
        staAbs(c, 0x6CD5);
        staAbs(c, 0x6CD6);
        incAbsX(c, 0x43E5);                     // $4B73 inc ground[col]
        ldaImm(c, 0xFF);
        staZp(c, 0x79);
      }
    }
    }
    ldaImm(c, 0x01);                            // $4B7A @EraseOld
    staZp(c, 0x7E);
    ldyZp(c, 0x7B);
    ldxZp(c, 0x7C);
    ldaZp(c, 0x7A);
    branch(c, 0xF0, 0x0E, c.z === 1, 0x10);     // $4B84 beq NoErase
    if (c.z !== 1) {
      branch(c, 0x10, 0x06, c.n === 0, 0x20);   // $4B86 bpl HasChute
      if (c.n !== 0) {
        jsrPush(c, 0xCB, 0x4B);                 // $4B88 jsr draw_para_no_chute
        callChain(c, 0x4B8B);
        if (c.pc !== 0x4B8B) return;
        jmpAbs(c, 0x4B97);                      // $4B8B jmp Cont
      } else {
        jsrPush(c, 0xE0, 0x4B);                 // $4B8E jsr $4BE0 (chute erase)
        callChain(c, 0x4B91);
        if (c.pc !== 0x4B91) return;
        jmpAbs(c, 0x4B97);                      // $4B91 jmp Cont
      }
    } else {
      jsrPush(c, 0xC3, 0x4B);                   // $4B94 jsr delay_168
      callChain(c, 0x4B97);
      if (c.pc !== 0x4B97) return;
    }
    ldaImm(c, 0x00);                            // $4B97 @Cont: draw new frame
    staZp(c, 0x7E);
    ldyZp(c, 0x7B);
    ldxZp(c, 0x7D);
    ldaZp(c, 0x79);
    branch(c, 0xF0, 0x0E, c.z === 1, 0x10);     // $4BA1 beq Inactive
    if (c.z !== 1) {
      branch(c, 0x10, 0x06, c.n === 0, 0x20);   // $4BA3 bpl HasChute
      if (c.n !== 0) {
        jsrPush(c, 0xCB, 0x4B);                 // $4BA5 jsr draw_para_no_chute
        callChain(c, 0x4BA8);
        if (c.pc !== 0x4BA8) return;
        jmpAbs(c, 0x4BB4);                      // $4BA8 jmp Next
      } else {
        jsrPush(c, 0xE0, 0x4B);                 // $4BAB jsr $4BE0 (chute draw)
        callChain(c, 0x4BAE);
        if (c.pc !== 0x4BAE) return;
        jmpAbs(c, 0x4BB4);                      // $4BAE jmp Next
      }
    } else {
      jsrPush(c, 0xC3, 0x4B);                   // $4BB1 @Inactive: jsr delay_168
      callChain(c, 0x4BB4);
      if (c.pc !== 0x4BB4) return;
    }
    ldaZp(c, 0x78);                             // $4BB4 @Next
    clc2(c, 0x69);
    adcImm(c, 0x05);
    staZp(c, 0x78);
    cmpImm(c, 0x28);
    branch(c, 0xB0, 0x03, c.c === 1, 0x4C);     // $4BBD bcs Return
    if (c.c === 1) {
      doRts(c, 0x60);                           // $4BC2 rts
      return;
    }
    jmpAbs(c, 0x4AC2);                          // $4BBF jmp ParaLoop
  }
}


/* $4BCB-$4C32: draws the chute-less falling paratrooper row: bump X to the
 * body row, project the hires address through the column tables, XOR the
 * $08 body pixel and tail-jump into draw_para_body.  Hand-written; the tail
 * JMP leaves the dispatcher to run draw_para_body. */
function drawParaNoChuteImpl(c) {
  c.fetchConst(0xE8);                       // $4BCB inx
  { c.readConst(c.pc, 0xE8); c.x = (c.x + 1) & 0xFF; c.nz(c.x); }
  c.edge();
  c.fetchConst(0xE8);                       // inx
  { c.readConst(c.pc, 0xE8); c.x = (c.x + 1) & 0xFF; c.nz(c.x); }
  c.edge();
  c.fetchConst(0xE8);                       // inx
  { c.readConst(c.pc, 0xE8); c.x = (c.x + 1) & 0xFF; c.nz(c.x); }
  c.edge();
  c.fetchConst(0xE8);                       // inx
  { c.readConst(c.pc, 0xBD); c.x = (c.x + 1) & 0xFF; c.nz(c.x); }
  c.edge();
  c.fetchConst(0xBD);                       // lda $4D5E,X
  { const v = absXRead(c, 0x4D5E); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x85);                       // sta $77
  zpWrite(c, 0x77, c.a);
  c.edge();
  c.fetchConst(0xBD);                       // lda $4E1E,X
  { const v = absXRead(c, 0x4E1E); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x85);                       // sta $76
  zpWrite(c, 0x76, c.a);
  c.edge();
  c.fetchConst(0xB1);                       // lda ($76),Y
  { const v = indYRead(c, 0x76); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x49);                       // eor #$08
  { const v = c.fetchConst(0x08); c.a ^= v; c.nz(c.a); }
  c.edge();
  c.fetchConst(0x4C);                       // jmp draw_para_body
  c.fetchConst(0x32);
  c.fetchConst(0x4C);
  c.pc = 0x4C32;
  c.edge();
}

/* $4C32-$4CE6: draw the para body/chute rows.  Entry A is the already-XORed
 * first body pixel; $7E selects the chute rows (nonzero, plain XOR) or the
 * body rows (zero, each nonzero pixel calls check_fall_hit before the XOR).
 * Hand-written; the four check_fall_hit JSRs replay the real stack cycles and
 * bail to the dispatcher if the callee does not return normally. */
function drawParaBodyImpl(c) {
  c.fetchConst(0x91);                       // $4C32 sta ($76),Y
  indYWrite(c, 0x76, c.a);
  c.edge();
  c.fetchConst(0xE8);                       // $4C34 inx
  { c.readConst(c.pc, 0xBD); c.x = (c.x + 1) & 0xFF; c.nz(c.x); }
  c.edge();
  c.fetchConst(0xBD);                       // $4C35 lda $4D5E,X
  { const v = absXRead(c, 0x4D5E); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x85);                       // sta $77
  zpWrite(c, 0x77, c.a);
  c.edge();
  c.fetchConst(0xBD);                       // lda $4E1E,X
  { const v = absXRead(c, 0x4E1E); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x85);                       // sta $76
  zpWrite(c, 0x76, c.a);
  c.edge();
  c.fetchConst(0xB1);                       // lda ($76),Y
  { const v = indYRead(c, 0x76); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x49);                       // eor #$3E
  { const v = c.fetchConst(0x3E); c.a ^= v; c.nz(c.a); }
  c.edge();
  c.fetchConst(0x91);                       // sta ($76),Y
  indYWrite(c, 0x76, c.a);
  c.edge();
  c.fetchConst(0xE8);                       // $4C45 inx
  { c.readConst(c.pc, 0xA5); c.x = (c.x + 1) & 0xFF; c.nz(c.x); }
  c.edge();
  c.fetchConst(0xA5);                       // $4C46 lda $7E
  { const v = zpRead(c, 0x7E); c.a = v; c.nz(v); }
  c.edge();
  const chute = c.z === 0;
  branch(c, 0xF0, 0x44, !chute, 0xBD);      // beq DrawAndCheck ($4C8E)
  const imm = [0x5D, 0x1C, 0x14, 0x22];
  if (chute) {
    for (let i = 0; i < 4; i++) {
      c.fetchConst(0xBD);                   // lda $4D5E,X
      { const v = absXRead(c, 0x4D5E); c.a = v; c.nz(v); }
      c.edge();
      c.fetchConst(0x85);                   // sta $77
      zpWrite(c, 0x77, c.a);
      c.edge();
      c.fetchConst(0xBD);                   // lda $4E1E,X
      { const v = absXRead(c, 0x4E1E); c.a = v; c.nz(v); }
      c.edge();
      c.fetchConst(0x85);                   // sta $76
      zpWrite(c, 0x76, c.a);
      c.edge();
      c.fetchConst(0xB1);                   // lda ($76),Y
      { const v = indYRead(c, 0x76); c.a = v; c.nz(v); }
      c.edge();
      c.fetchConst(0x49);                   // eor #imm
      { const v = c.fetchConst(imm[i]); c.a ^= v; c.nz(c.a); }
      c.edge();
      c.fetchConst(0x91);                   // sta ($76),Y
      indYWrite(c, 0x76, c.a);
      c.edge();
      if (i !== 3) {
        c.fetchConst(0xE8);                 // inx
        { c.readConst(c.pc, 0xBD); c.x = (c.x + 1) & 0xFF; c.nz(c.x); }
        c.edge();
      }
    }
    doRts(c, 0x60);                         // $4C8D rts
    return;
  }
  const retAddr = [0x4C9F, 0x4CB5, 0x4CCB, 0x4CE1];
  for (let i = 0; i < 4; i++) {
    if (i !== 0) {
      c.fetchConst(0xE8);                   // inx
      { c.readConst(c.pc, 0xBD); c.x = (c.x + 1) & 0xFF; c.nz(c.x); }
      c.edge();
    }
    c.fetchConst(0xBD);                     // lda $4D5E,X
    { const v = absXRead(c, 0x4D5E); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta $77
    zpWrite(c, 0x77, c.a);
    c.edge();
    c.fetchConst(0xBD);                     // lda $4E1E,X
    { const v = absXRead(c, 0x4E1E); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta $76
    zpWrite(c, 0x76, c.a);
    c.edge();
    c.fetchConst(0xB1);                     // lda ($76),Y
    { const v = indYRead(c, 0x76); c.a = v; c.nz(v); }
    c.edge();
    const hit = c.z === 0;
    branch(c, 0xF0, 0x03, !hit, 0x20);      // beq NoColl
    if (hit) {
      jsrPush(c, 0xE6, 0x4C);               // jsr check_fall_hit
      callChain(c, retAddr[i]);
      if (c.pc !== retAddr[i]) return;
    }
    c.fetchConst(0x49);                     // eor #imm
    { const v = c.fetchConst(imm[i]); c.a ^= v; c.nz(c.a); }
    c.edge();
    c.fetchConst(0x91);                     // sta ($76),Y
    indYWrite(c, 0x76, c.a);
    c.edge();
  }
  doRts(c, 0x60);                           // $4CE5 rts
}

const routines = [
  { name: "try_drop_para", entry: 0x441c, spans: [[0x441c, 0x454d]],
    doc: "Scan fliers/lanes and decide whether to spawn a paratrooper." },
  { name: "drop_para", entry: 0x454d, spans: [[0x454d, 0x4571]], impl: dropParaImpl,
    doc: "Allocate a para slot at the chosen ground column (hand-written JS)." },
  { name: "update_paras", entry: 0x4abe, spans: [[0x4abe, 0x4bc3]], impl: updateParasImpl,
    doc: "Advance parachutes, handle landing/collateral, erase old sprites (hand-written JS)." },
  { name: "delay_168", entry: 0x4bc3, spans: [[0x4bc3, 0x4bcb]], impl: delay168Impl,
    doc: "Short busy-wait used around para drawing (hand-written JS)." },
  { name: "draw_para_no_chute", entry: 0x4bcb, spans: [[0x4bcb, 0x4c32]], impl: drawParaNoChuteImpl,
    doc: "Draw a falling paratrooper without a chute (hand-written JS)." },
  { name: "draw_para_body", entry: 0x4c32, spans: [[0x4c32, 0x4ce6]], impl: drawParaBodyImpl,
    doc: "Draw chute/body and test the four body quadrants (hand-written JS)." },

  { name: "check_fall_hit", entry: 0x4ce6, spans: [[0x4ce6, 0x4d36]], impl: checkFallHitImpl,
    doc: "Collision test for a falling para against the gun/ground (hand-written JS)." },
  { name: "explode_para", entry: 0x4d36, spans: [[0x4d36, 0x4d4a]], impl: explodeParaImpl,
    doc: "Turn a hit para into shrapnel and score (hand-written JS)." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("para", routines, functions, gen);
