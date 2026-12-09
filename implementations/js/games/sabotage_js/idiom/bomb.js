"use strict";
const { makeShell, makeImpl, doRts, branch, absRead, absDec, absInc, absWrite, zpRead, zpWrite,
        zpInc, zpDec, absXRead, absXWrite, absYRead, indYRead, indYWrite, makeDomain } = require("./shell.js");
const { jsrPush } = require("./score.js");


/* $6B1D-$6B2F: spawn bomb debris, set the explosion sound and tail into the
 * score routine.  The JSR leaves the post-call tail to the compiled map. */
function bombShotFxImpl(c) {
  c.fetchConst(0x20);                       // jsr add_bomb_shrapnel
  {
    const slo = c.fetchConst(0x2F);
    c.read(0x100 | c.sp);
    const sr = c.pc;
    c.push(sr >> 8); c.push(sr & 0xFF);
    const shi = c.readConst(c.pc, 0x6B);
    c.pc = (shi << 8) | slo;
  }
  c.edge();
}


/* $6B2F-$6B49: push type 3, bomb x (hi/lo+3) and y plus two zero bytes, then
 * tail into AddShrapnel.  Hand-written semantic version: same stack/bus
 * accesses and cycle count as the original instruction stream. */
function addBombShrapnelImpl(c) {
  c.fetchConst(0xA9);                       // lda #3
  { const v = c.fetchConst(0x03); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x48);                       // pha (type)
  { c.readConst(c.pc, 0xBD); c.push(c.a); }
  c.edge();
  c.fetchConst(0xBD);                       // lda bomb_x_hi,x
  {
    const elo = c.fetchConst(0x55), ehi = c.fetchConst(0x6B);
    const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xffff;
    if ((ea & 0xff00) !== (eb & 0xff00)) c.read((eb & 0xff00) | (ea & 0xff));
    const v = c.read(ea); c.a = v; c.nz(v);
  }
  c.edge();
  c.fetchConst(0x48);                       // pha (x hi)
  { c.readConst(c.pc, 0xBD); c.push(c.a); }
  c.edge();
  c.fetchConst(0xBD);                       // lda bomb_x_lo,x
  {
    const elo = c.fetchConst(0x53), ehi = c.fetchConst(0x6B);
    const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xffff;
    if ((ea & 0xff00) !== (eb & 0xff00)) c.read((eb & 0xff00) | (ea & 0xff));
    const v = c.read(ea); c.a = v; c.nz(v);
  }
  c.edge();
  c.fetchConst(0x18);                       // clc
  { c.readConst(c.pc, 0x69); c.c = 0; }
  c.edge();
  c.fetchConst(0x69);                       // adc #$03
  { const v = c.fetchConst(0x03); c.adc(v); }
  c.edge();
  c.fetchConst(0x48);                       // pha (x lo + 3)
  { c.readConst(c.pc, 0xBD); c.push(c.a); }
  c.edge();
  c.fetchConst(0xBD);                       // lda bomb_y,x
  {
    const elo = c.fetchConst(0x57), ehi = c.fetchConst(0x6B);
    const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xffff;
    if ((ea & 0xff00) !== (eb & 0xff00)) c.read((eb & 0xff00) | (ea & 0xff));
    const v = c.read(ea); c.a = v; c.nz(v);
  }
  c.edge();
  c.fetchConst(0x48);                       // pha (y)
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


/* $6928-$69D6: pick a free bomb slot, scan the flier table for a bomber
 * crossing a drop lane, and initialise the bomb record.  Hand-written
 * semantic version: a state machine mirrors every basic block so the bus
 * accesses and cycle count match the original instruction stream exactly. */
function tryDropBombImpl(c) {
  let st = "start";
  for (;;) {
    switch (st) {
      case "start": {                       // $6928 lda $42DA
        c.fetchConst(0xAD);
        { const v = absRead(c, 0x42DA); c.a = v; c.nz(v); }
        c.edge();
        branch(c, 0xF0, 0x0A, c.z === 1, 0xAD);   // beq @Return_6937
        st = c.z === 1 ? "return" : "start2";
        break;
      }
      case "start2": {                      // $692D lda $42D9
        c.fetchConst(0xAD);
        { const v = absRead(c, 0x42D9); c.a = v; c.nz(v); }
        c.edge();
        branch(c, 0xD0, 0x05, c.z === 0, 0xAD);   // bne @Return_6937
        st = c.z === 0 ? "return" : "start3";
        break;
      }
      case "start3": {                      // $6932 lda $42DB
        c.fetchConst(0xAD);
        { const v = absRead(c, 0x42DB); c.a = v; c.nz(v); }
        c.edge();
        branch(c, 0xD0, 0x01, c.z === 0, 0x60);   // bne @DoDrop
        st = c.z === 0 ? "doDrop" : "return";
        break;
      }
      case "return":                        // $6937 / $69B5 rts
        doRts(c, 0x60);
        return;
      case "doDrop": {                      // $6938 ldx #$02
        c.fetchConst(0xA2);
        { const v = c.fetchConst(0x02); c.x = v; c.nz(v); }
        c.edge();
        st = "loop693A";
        break;
      }
      case "loop693A": {                    // $693A dex
        c.fetchConst(0xCA);
        { c.readConst(c.pc, 0x30); c.x = (c.x - 1) & 0xFF; c.nz(c.x); }
        c.edge();
        branch(c, 0x30, 0x78, c.n === 1, 0xBD);   // bmi @Return_69B5
        if (c.n === 1) { st = "return"; break; }
        c.fetchConst(0xBD);                 // lda $6B51,X
        { const v = absXRead(c, 0x6B51); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x1D);                 // ora $6B49,X
        { const v = absXRead(c, 0x6B49); c.a |= v; c.nz(c.a); }
        c.edge();
        branch(c, 0xD0, 0xF5, c.z === 0, 0x86);   // bne @Loop_693A
        st = c.z === 0 ? "loop693A" : "afterSlot";
        break;
      }
      case "afterSlot": {                   // $6945 stx $76
        c.fetchConst(0x86);
        { const ea = c.fetchConst(0x76); c.write(ea, c.x); }
        c.edge();
        c.fetchConst(0xA0);                 // ldy #$00
        { const v = c.fetchConst(0x00); c.y = v; c.nz(v); }
        c.edge();
        st = "loop6949";
        break;
      }
      case "loop6949": {                    // $6949 lda $4345,Y
        c.fetchConst(0xB9);
        { const v = absYRead(c, 0x4345); c.a = v; c.nz(v); }
        c.edge();
        branch(c, 0xF0, 0x5E, c.z === 1, 0xB9);   // beq @Next
        if (c.z === 1) { st = "next"; break; }
        c.fetchConst(0xB9);                 // lda $434D,Y
        { const v = absYRead(c, 0x434D); c.a = v; c.nz(v); }
        c.edge();
        branch(c, 0x30, 0x0F, c.n === 1, 0xB9);   // bmi @FlyLeft
        if (c.n === 1) { st = "flyLeft"; break; }
        c.fetchConst(0xB9);                 // lda $4347,Y
        { const v = absYRead(c, 0x4347); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xC9);                 // cmp #$04
        { const v = c.fetchConst(0x04); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0x90, 0x52, c.c === 0, 0xC9);   // bcc @Next
        if (c.c === 0) { st = "next"; break; }
        c.fetchConst(0xC9);                 // cmp #$08
        { const v = c.fetchConst(0x08); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0xB0, 0x4E, c.c === 1, 0x69);   // bcs @Next
        if (c.c === 1) { st = "next"; break; }
        c.fetchConst(0x69);                 // adc #$03
        { const v = c.fetchConst(0x03); c.adc(v); }
        c.edge();
        branch(c, 0x90, 0x0D, c.c === 0, 0xB9);   // bcc @TryDrop
        st = c.c === 0 ? "tryDrop" : "flyLeft";
        break;
      }
      case "flyLeft": {                     // $6962 lda $4347,Y
        c.fetchConst(0xB9);
        { const v = absYRead(c, 0x4347); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xC9);                 // cmp #$1C
        { const v = c.fetchConst(0x1C); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0x90, 0x43, c.c === 0, 0xC9);   // bcc @Next
        if (c.c === 0) { st = "next"; break; }
        c.fetchConst(0xC9);                 // cmp #$20
        { const v = c.fetchConst(0x20); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0xB0, 0x3F, c.c === 1, 0xE9);   // bcs @Next
        if (c.c === 1) { st = "next"; break; }
        c.fetchConst(0xE9);                 // sbc #$00
        { const v = c.fetchConst(0x00); c.sbc(v); }
        c.edge();
        st = "tryDrop";
        break;
      }
      case "tryDrop": {                     // $696F ldx $76
        c.fetchConst(0xA6);
        { const ea = c.fetchConst(0x76); const v = c.read(ea); c.x = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x9D);                 // sta $6B55,X
        absXWrite(c, 0x6B55, c.a);
        c.edge();
        c.fetchConst(0x18);                 // clc
        { c.readConst(c.pc, 0x69); c.c = 0; }
        c.edge();
        c.fetchConst(0x69);                 // adc #$08
        { const v = c.fetchConst(0x08); c.adc(v); }
        c.edge();
        c.fetchConst(0x85);                 // sta $78
        { const ea = c.fetchConst(0x78); c.write(ea, c.a); }
        c.edge();
        c.fetchConst(0x38);                 // sec
        { c.readConst(c.pc, 0xE9); c.c = 1; }
        c.edge();
        c.fetchConst(0xE9);                 // sbc #$0D
        { const v = c.fetchConst(0x0D); c.sbc(v); }
        c.edge();
        c.fetchConst(0x85);                 // sta $77
        { const ea = c.fetchConst(0x77); c.write(ea, c.a); }
        c.edge();
        c.fetchConst(0xB9);                 // lda $4346,Y
        { const v = absYRead(c, 0x4346); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xCD);                 // cmp $6277
        {
          const elo = c.fetchConst(0x77), ehi = c.fetchConst(0x62);
          const ea = (ehi << 8) | elo, v = c.read(ea);
          c.cmp(c.a, v);
        }
        c.edge();
        branch(c, 0xD0, 0x30, c.z === 0, 0xA2);   // bne @DropBomb
        if (c.z !== 0) { st = "dropBomb"; break; }
        c.fetchConst(0xA2);                 // ldx #$00
        { const v = c.fetchConst(0x00); c.x = v; c.nz(v); }
        c.edge();
        st = "checkLoop";
        break;
      }
      case "checkLoop": {                   // $6988 stx $74
        c.fetchConst(0x86);
        { const ea = c.fetchConst(0x74); c.write(ea, c.x); }
        c.edge();
        c.fetchConst(0xC4);                 // cpy $74
        { const ea = c.fetchConst(0x74); const v = c.read(ea); c.cmp(c.y, v); }
        c.edge();
        branch(c, 0xF0, 0x13, c.z === 1, 0xBD);   // beq @Next1
        if (c.z === 1) { st = "next1"; break; }
        c.fetchConst(0xBD);                 // lda $4346,X
        { const v = absXRead(c, 0x4346); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xCD);                 // cmp $6277
        {
          const elo = c.fetchConst(0x77), ehi = c.fetchConst(0x62);
          const ea = (ehi << 8) | elo, v = c.read(ea);
          c.cmp(c.a, v);
        }
        c.edge();
        branch(c, 0xF0, 0x0B, c.z === 1, 0xBD);   // beq @Next1
        if (c.z === 1) { st = "next1"; break; }
        c.fetchConst(0xBD);                 // lda $4347,X
        { const v = absXRead(c, 0x4347); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xC5);                 // cmp $77
        { const ea = c.fetchConst(0x77); const v = c.read(ea); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0x90, 0x04, c.c === 0, 0xC5);   // bcc @Next1
        if (c.c === 0) { st = "next1"; break; }
        c.fetchConst(0xC5);                 // cmp $78
        { const ea = c.fetchConst(0x78); const v = c.read(ea); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0x90, 0x0B, c.c === 0, 0x8A);   // bcc @Next
        st = c.c === 0 ? "next" : "next1";
        break;
      }
      case "next1": {                       // $69A1 txa
        c.fetchConst(0x8A);
        { c.readConst(c.pc, 0x18); c.a = c.x; c.nz(c.a); }
        c.edge();
        c.fetchConst(0x18);                 // clc
        { c.readConst(c.pc, 0x69); c.c = 0; }
        c.edge();
        c.fetchConst(0x69);                 // adc #$0A
        { const v = c.fetchConst(0x0A); c.adc(v); }
        c.edge();
        c.fetchConst(0xAA);                 // tax
        { c.readConst(c.pc, 0xE0); c.x = c.a; c.nz(c.x); }
        c.edge();
        c.fetchConst(0xE0);                 // cpx #$28
        { const v = c.fetchConst(0x28); c.cmp(c.x, v); }
        c.edge();
        branch(c, 0x90, 0xDE, c.c === 0, 0x86);   // bcc @CheckLoop
        if (c.c === 0) { st = "checkLoop"; break; }
        branch(c, 0xB0, 0x0A, true, 0x98);        // bcs @DropBomb
        st = "dropBomb";
        break;
      }
      case "next": {                        // $69AC tya
        c.fetchConst(0x98);
        { c.readConst(c.pc, 0x18); c.a = c.y; c.nz(c.a); }
        c.edge();
        c.fetchConst(0x18);                 // clc
        { c.readConst(c.pc, 0x69); c.c = 0; }
        c.edge();
        c.fetchConst(0x69);                 // adc #$0A
        { const v = c.fetchConst(0x0A); c.adc(v); }
        c.edge();
        c.fetchConst(0xA8);                 // tay
        { c.readConst(c.pc, 0xC0); c.y = c.a; c.nz(c.y); }
        c.edge();
        c.fetchConst(0xC0);                 // cpy #$28
        { const v = c.fetchConst(0x28); c.cmp(c.y, v); }
        c.edge();
        branch(c, 0x90, 0x94, c.c === 0, 0x60);   // bcc @Loop_6949
        st = c.c === 0 ? "loop6949" : "return";
        break;
      }
      case "dropBomb": {                    // $69B6 ldx $76
        c.fetchConst(0xA6);
        { const ea = c.fetchConst(0x76); const v = c.read(ea); c.x = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xB9);                 // lda $434D,Y
        { const v = absYRead(c, 0x434D); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x9D);                 // sta $6B51,X
        absXWrite(c, 0x6B51, c.a);
        c.edge();
        c.fetchConst(0xB9);                 // lda $4348,Y
        { const v = absYRead(c, 0x4348); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x9D);                 // sta $6B53,X
        absXWrite(c, 0x6B53, c.a);
        c.edge();
        c.fetchConst(0xB9);                 // lda $4346,Y
        { const v = absYRead(c, 0x4346); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x18);                 // clc
        { c.readConst(c.pc, 0x69); c.c = 0; }
        c.edge();
        c.fetchConst(0x69);                 // adc #$0B
        { const v = c.fetchConst(0x0B); c.adc(v); }
        c.edge();
        c.fetchConst(0x9D);                 // sta $6B57,X
        absXWrite(c, 0x6B57, c.a);
        c.edge();
        c.fetchConst(0xA9);                 // lda #$00
        { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x9D);                 // sta $6B59,X
        absXWrite(c, 0x6B59, c.a);
        c.edge();
        c.fetchConst(0xCE);                 // dec $42DB
        absDec(c, 0x42DB);
        c.edge();
        doRts(c, 0x60);
        return;
      }
    }
  }
}

/* $69D6-$6A87: per-frame bomb update.  Two bomb slots (X=0,1).  Each slot
 * erases the old sprite (draw_bomb XOR at old_x/old_y), ages old_status,
 * redraws at the current position while an "active count" $7F brackets the
 * draw, then advances the sub-pixel x through the $07-wide tile wrap
 * (carry adjusts x_hi), steps the velocity index and applies the dy table to
 * y.  A y past $9B/$AC detonates the bomb at the gun (add_bomb_shrapnel tail
 * entry at $6B2F + gun destroy timer).  draw_bomb and the shrapnel tail run
 * through the dispatcher via callChain. */
function callChain(c, retAddr) {
  for (let guard = 0; guard < 65536; guard++) {
    if (c.crashed || c.pendingNmi || c.pendingIrq) return;
    if (c.blockStop && c.blockStop()) return;
    if (c.pc === retAddr) return;
    const fn = c.compiled[c.pc];
    if (fn) fn(c); else c.step();
  }
}

function ldaImm(c, v) { c.fetchConst(0xA9); const b = c.fetchConst(v); c.a = b; c.nz(b); c.edge(); }
function ldxImm(c, v) { c.fetchConst(0xA2); const b = c.fetchConst(v); c.x = b; c.nz(b); c.edge(); }
function ldxZp(c, a) { c.fetchConst(0xA6); const v = zpRead(c, a); c.x = v; c.nz(v); c.edge(); }
function ldyZp(c, a) { c.fetchConst(0xA4); const v = zpRead(c, a); c.y = v; c.nz(v); c.edge(); }
function staZp(c, a) { c.fetchConst(0x85); zpWrite(c, a, c.a); c.edge(); }
function stxZp(c, a) { c.fetchConst(0x86); zpWrite(c, a, c.x); c.edge(); }
function stxAbs(c, base) { c.fetchConst(0x8E); absWrite(c, base, c.x); c.edge(); }
function staAbs(c, base) { c.fetchConst(0x8D); absWrite(c, base, c.a); c.edge(); }
function ldaAbsX(c, base) { c.fetchConst(0xBD); const v = absXRead(c, base); c.a = v; c.nz(v); c.edge(); }
function staAbsX(c, base) { c.fetchConst(0x9D); absXWrite(c, base, c.a); c.edge(); }
function ldyAbsX(c, base) { c.fetchConst(0xBC); const v = absXRead(c, base); c.y = v; c.nz(v); c.edge(); }
function tax(c, d) { c.fetchConst(0xAA); c.readConst(c.pc, d); c.x = c.a; c.nz(c.x); c.edge(); }
function inx(c, d) { c.fetchConst(0xE8); c.readConst(c.pc, d); c.x = (c.x + 1) & 0xFF; c.nz(c.x); c.edge(); }
function clc2(c, d) { c.fetchConst(0x18); c.readConst(c.pc, d); c.c = 0; c.edge(); }
function sec2(c, d) { c.fetchConst(0x38); c.readConst(c.pc, d); c.c = 1; c.edge(); }
function adcImm(c, v) { c.fetchConst(0x69); const b = c.fetchConst(v); c.adc(b); c.edge(); }
function sbcImm(c, v) { c.fetchConst(0xE9); const b = c.fetchConst(v); c.sbc(b); c.edge(); }
function cmpImm(c, v) { c.fetchConst(0xC9); const b = c.fetchConst(v); c.cmp(c.a, b); c.edge(); }
function cpxImm(c, v) { c.fetchConst(0xE0); const b = c.fetchConst(v); c.cmp(c.x, b); c.edge(); }
function adcAbsY(c, base) { c.fetchConst(0x79); const v = absYRead(c, base); c.adc(v); c.edge(); }
function sbcAbsY(c, base) { c.fetchConst(0xF9); const v = absYRead(c, base); c.sbc(v); c.edge(); }
function zpInc2(c, op, a) { c.fetchConst(op); zpInc(c, a); c.edge(); }
function zpDec2(c, op, a) { c.fetchConst(op); zpDec(c, a); c.edge(); }
function absInc2(c, op, base) { c.fetchConst(op); absInc(c, base); c.edge(); }
function absXInc(c, base) {                    // INC abs,X ($FE): dummy read always
  c.fetchConst(0xFE);
  const elo = c.fetchConst(base & 0xFF), ehi = c.fetchConst(base >> 8);
  const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xFFFF;
  c.read((eb & 0xFF00) | (ea & 0xFF));
  const v0 = c.read(ea); c.write(ea, v0);
  const v = (v0 + 1) & 0xFF; c.nz(v); c.write(ea, v);
  c.edge();
}
function absXDec(c, base) {                    // DEC abs,X ($DE)
  c.fetchConst(0xDE);
  const elo = c.fetchConst(base & 0xFF), ehi = c.fetchConst(base >> 8);
  const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xFFFF;
  c.read((eb & 0xFF00) | (ea & 0xFF));
  const v0 = c.read(ea); c.write(ea, v0);
  const v = (v0 - 1) & 0xFF; c.nz(v); c.write(ea, v);
  c.edge();
}
function jmpAbs(c, target) {
  c.fetchConst(0x4C);
  c.fetchConst(target & 0xFF);
  c.fetchConst(target >> 8);
  c.pc = target;
  c.edge();
}

function updateBombsImpl(c) {
  ldxImm(c, 0x00);                              // $69D6 ldx #$00
  stxAbs(c, 0x6CD7);                            // $69D8 stx bomb_active_count
  stxZp(c, 0x7F);                               // $69DB stx $7F
  for (;;) {                                    // $69DD @Loop
    stxZp(c, 0x76);                             // $69DD stx $76 (slot)
    ldaImm(c, 0x00);
    staZp(c, 0x81);                             // $69E1 hit-mode flag = 0
    ldaAbsX(c, 0x6B49);                         // $69E3 old_status
    branch(c, 0xF0, 0x11, c.z === 1, 0xBD);     // $69E6 beq SkipErase
    if (c.z !== 1) {                            // erase the old sprite
      ldaAbsX(c, 0x6B4F);                       // $69E8 old_y
      staZp(c, 0x77);
      ldyAbsX(c, 0x6B4D);                       // $69ED old_x_hi → Y
      ldaAbsX(c, 0x6B4B);                       // $69F0 old_x_lo → A
      tax(c, 0x20);                             // $69F3 tax
      jsrPush(c, 0x87, 0x6A);                   // $69F4 jsr draw_bomb (erase)
      callChain(c, 0x69F7);
      if (c.pc !== 0x69F7) return;
      ldxZp(c, 0x76);                           // $69F7 ldx $76
    }
    ldaAbsX(c, 0x6B51);                         // $69F9 @SkipErase: status
    staAbsX(c, 0x6B49);                         // $69FC old_status = status
    branch(c, 0xF0, 0x7D, c.z === 1, 0xE6);     // $69FF beq Next
    if (c.z !== 1) {
      zpInc2(c, 0xE6, 0x7F);                    // $6A01 inc $7F
      ldaAbsX(c, 0x6B57);                       // $6A03 y
      staZp(c, 0x77);
      ldyAbsX(c, 0x6B55);                       // $6A08 x_hi → Y
      ldaAbsX(c, 0x6B53);                       // $6A0B x_lo → A
      tax(c, 0x20);                             // $6A0E tax
      jsrPush(c, 0x87, 0x6A);                   // $6A0F jsr draw_bomb (draw)
      callChain(c, 0x6A12);
      if (c.pc !== 0x6A12) return;
      absInc2(c, 0xEE, 0x6CD7);                 // $6A12 inc bomb_active_count
      zpDec2(c, 0xC6, 0x7F);                    // $6A15 dec $7F
      ldxZp(c, 0x76);                           // $6A17 ldx $76
      ldyAbsX(c, 0x6B59);                       // $6A19 vel_idx → Y
      ldaAbsX(c, 0x6B55);                       // $6A1C x_hi
      staAbsX(c, 0x6B4D);                       // $6A1F old_x_hi = x_hi
      ldaAbsX(c, 0x6B51);                       // $6A22 status
      branch(c, 0x30, 0x16, c.n === 1, 0xBD);   // $6A25 bmi ToLeft
      if (c.n === 0) {                          // rightward
        ldaAbsX(c, 0x6B53);                     // $6A27 x_lo
        staAbsX(c, 0x6B4B);                     // $6A2A old_x_lo = x_lo
        clc2(c, 0x79);
        adcAbsY(c, 0x6B5B);                     // $6A2E adc bomb_dx,Y
        cmpImm(c, 0x07);                        // $6A31 cmp #$07
        branch(c, 0x90, 0x19, c.c === 0, 0xE9); // $6A33 bcc NoOvfl
        if (c.c !== 0) {                        // wrapped into next tile
          sbcImm(c, 0x07);                      // $6A35 sbc #$07
          absXInc(c, 0x6B55);                   // $6A37 inc x_hi
          jmpAbs(c, 0x6A4E);                    // $6A3A jmp NoOvfl
        }
      } else {                                  // $6A3D @ToLeft
        ldaAbsX(c, 0x6B53);                     // $6A3D x_lo
        staAbsX(c, 0x6B4B);                     // $6A40 old_x_lo = x_lo
        sec2(c, 0xF9);
        sbcAbsY(c, 0x6B5B);                     // $6A44 sbc bomb_dx,Y
        branch(c, 0xB0, 0x05, c.c === 1, 0x69); // $6A47 bcs NoOvfl
        if (c.c === 0) {                        // wrapped into prev tile
          adcImm(c, 0x07);                      // $6A49 adc #$07
          absXDec(c, 0x6B55);                   // $6A4B dec x_hi
        }
      }
      staAbsX(c, 0x6B53);                       // $6A4E @NoOvfl: x_lo = A
      absXInc(c, 0x6B59);                       // $6A51 inc vel_idx
      ldaAbsX(c, 0x6B57);                       // $6A54 y
      staAbsX(c, 0x6B4F);                       // $6A57 old_y = y
      clc2(c, 0x79);
      adcAbsY(c, 0x6B91);                       // $6A5B adc bomb_dy,Y
      staAbsX(c, 0x6B57);                       // $6A5E y = A
      cmpImm(c, 0x9B);                          // $6A61 cmp #$9B
      branch(c, 0x90, 0x19, c.c === 0, 0xA4);   // $6A63 bcc Next
      if (c.c !== 0) {
        ldyZp(c, 0x81);                         // $6A65 ldy $81
        const gunFlag = c.z;                    // 0 → flag set, jump to HitGun
        branch(c, 0xD0, 0x04, gunFlag === 0, 0xC9); // $6A67 bne HitGun
        if (gunFlag === 1) {
          cmpImm(c, 0xAC);                      // $6A69 cmp #$AC
          branch(c, 0x90, 0x11, c.c === 0, 0xA9); // $6A6B bcc Next
        }
        if (gunFlag === 0 || c.c !== 0) {       // $6A6D @HitGun
          ldaImm(c, 0x00);
          staAbsX(c, 0x6B51);                   // $6A6F status = 0
          ldxZp(c, 0x76);                       // $6A72 ldx $76
          jsrPush(c, 0x2F, 0x6B);               // $6A74 jsr $6B2F (shrapnel tail)
          callChain(c, 0x6A77);
          if (c.pc !== 0x6A77) return;
          ldaImm(c, 0xFF);
          staAbs(c, 0x42E8);                    // $6A79 gun_destroy_timer = $FF
          ldxZp(c, 0x76);                       // $6A7C ldx $76
        }
      }
    }
    inx(c, 0xE0);                               // $6A7E @Next: inx
    cpxImm(c, 0x02);                            // $6A7F cpx #$02
    branch(c, 0xB0, 0x03, c.c === 1, 0x4C);     // $6A81 bcs Return
    if (c.c === 1) {
      doRts(c, 0x60);                           // $6A86 rts
      return;
    }
    jmpAbs(c, 0x69DD);                          // $6A83 jmp Loop
  }
}


/* $6A87-$6B1D: XOR the bomb bitmap into the hires page.  The outer loop runs
 * four scan lines; the two bytes of each sprite row are XORed in and compared
 * against the original bitmap to detect a set pixel.  A mismatch enters the
 * shell-collision scan, which walks five shell records and, on a pixel hit,
 * clears the bomb and tail-calls bomb_shot_fx.  The internal JSRs to
 * CheckColl1/2 and the JSR to bomb_shot_fx replay the real stack cycles, so
 * a nested non-returning tail bails out to the compiled continuation. */
function checkBombCollImpl(c, entry) {
  if (entry === 0x6AC9) {
    c.fetchConst(0xBD);                   // lda $6BCE,X
    { const v = absXRead(c, 0x6BCE); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x4C);                   // jmp $6AD2
    c.fetchConst(0xD2);
    c.fetchConst(0x6A);
    c.pc = 0x6AD2;
    c.edge();
  } else {
    c.fetchConst(0xBD);                   // lda $6BCF,X
    { const v = absXRead(c, 0x6BCF); c.a = v; c.nz(v); }
    c.edge();
  }
  c.fetchConst(0x85);                     // $6AD2 sta $7C
  zpWrite(c, 0x7C, c.a);
  c.edge();
  c.fetchConst(0xA5);                     // lda $7F
  { const v = zpRead(c, 0x7F); c.a = v; c.nz(v); }
  c.edge();
  branch(c, 0xF0, 0x44, c.z === 1, 0xA9); // beq Return
  if (c.z === 1) { doRts(c, 0x60); return true; }
  c.fetchConst(0xA9);                     // lda #$01
  { const v = c.fetchConst(0x01); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x85);                     // sta $81
  zpWrite(c, 0x81, c.a);
  c.edge();
  c.fetchConst(0x86);                     // stx $7A
  zpWrite(c, 0x7A, c.x);
  c.edge();
  c.fetchConst(0x84);                     // sty $7B
  zpWrite(c, 0x7B, c.y);
  c.edge();
  c.fetchConst(0xA2);                     // ldx #$00
  { const v = c.fetchConst(0x00); c.x = v; c.nz(v); }
  c.edge();
  for (;;) {
    c.fetchConst(0xBC);                   // $6AE2 ldy $42F5,X
    { const v = absXRead(c, 0x42F5); c.y = v; c.nz(v); }
    c.edge();
    branch(c, 0xF0, 0x28, c.z === 1, 0xBC);   // beq NextShell
    if (c.z !== 1) {
      c.fetchConst(0xBC);                 // ldy $42F8,X
      { const v = absXRead(c, 0x42F8); c.y = v; c.nz(v); }
      c.edge();
      c.fetchConst(0xC4);                 // cpy $77
      { const v = zpRead(c, 0x77); c.cmp(c.y, v); }
      c.edge();
      branch(c, 0xD0, 0x21, c.z === 0, 0xBC);   // bne NextShell
      if (c.z !== 0) {
        c.fetchConst(0xBC);               // ldy $42F6,X
        { const v = absXRead(c, 0x42F6); c.y = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xB9);               // lda $4EDE,Y
        { const v = absYRead(c, 0x4EDE); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xC5);               // cmp $7B
        { const v = zpRead(c, 0x7B); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0xD0, 0x17, c.z === 0, 0xB9);   // bne NextShell
        if (c.z !== 0) {
          c.fetchConst(0xB9);             // lda $4FF6,Y
          { const v = absYRead(c, 0x4FF6); c.a = v; c.nz(v); }
          c.edge();
          c.fetchConst(0x25);             // and $7C
          { const v = zpRead(c, 0x7C); c.a &= v; c.nz(c.a); }
          c.edge();
          branch(c, 0xF0, 0x10, c.z === 1, 0xA9);   // beq NextShell
          if (c.z !== 1) {
            c.fetchConst(0xA9);           // $6AFF lda #$00
            { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
            c.edge();
            c.fetchConst(0x9D);           // sta $431D,X
            absXWrite(c, 0x431D, c.a);
            c.edge();
            c.fetchConst(0xA6);           // ldx $76
            { const v = zpRead(c, 0x76); c.x = v; c.nz(v); }
            c.edge();
            c.fetchConst(0x9D);           // sta $6B51,X
            absXWrite(c, 0x6B51, c.a);
            c.edge();
            jsrPush(c, 0x1D, 0x6B);       // jsr bomb_shot_fx
            functions[0x6b1d](c);
            if (c.pc !== 0x6B0C) return false;
            c.fetchConst(0x4C);           // jmp $6B18 (Bail)
            c.fetchConst(0x18);
            c.fetchConst(0x6B);
            c.pc = 0x6B18;
            c.edge();
            c.fetchConst(0xA4);           // ldy $7B
            { const v = zpRead(c, 0x7B); c.y = v; c.nz(v); }
            c.edge();
            c.fetchConst(0xA6);           // ldx $7A
            { const v = zpRead(c, 0x7A); c.x = v; c.nz(v); }
            c.edge();
            doRts(c, 0x60);
            return true;
          }
        }
      }
    }
    c.fetchConst(0x8A);                   // $6B0F txa
    { c.readConst(c.pc, 0x18); c.a = c.x; c.nz(c.a); }
    c.edge();
    c.fetchConst(0x18);                   // clc
    { c.readConst(c.pc, 0x69); c.c = 0; }
    c.edge();
    c.fetchConst(0x69);                   // adc #$05
    { const v = c.fetchConst(0x05); c.adc(v); }
    c.edge();
    c.fetchConst(0xAA);                   // tax
    { c.readConst(c.pc, 0xE0); c.x = c.a; c.nz(c.x); }
    c.edge();
    c.fetchConst(0xE0);                   // cpx #$28
    { const v = c.fetchConst(0x28); c.cmp(c.x, v); }
    c.edge();
    branch(c, 0x90, 0xCA, c.c === 0, 0xA4);   // bcc Loop_6AE2
    if (c.c === 0) continue;
    c.fetchConst(0xA4);                   // $6B18 ldy $7B
    { const v = zpRead(c, 0x7B); c.y = v; c.nz(v); }
    c.edge();
    c.fetchConst(0xA6);                   // ldx $7A
    { const v = zpRead(c, 0x7A); c.x = v; c.nz(v); }
    c.edge();
    doRts(c, 0x60);
    return true;
  }
}

function drawBombImpl(c) {
  c.fetchConst(0xA9);                     // $6A87 lda #$04
  { const v = c.fetchConst(0x04); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x85);                     // sta $79
  zpWrite(c, 0x79, c.a);
  c.edge();
  c.fetchConst(0xBD);                     // lda $6BC7,X
  { const v = absXRead(c, 0x6BC7); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x85);                     // sta $78
  zpWrite(c, 0x78, c.a);
  c.edge();
  for (;;) {
    c.fetchConst(0xA6);                   // $6A90 ldx $77
    { const v = zpRead(c, 0x77); c.x = v; c.nz(v); }
    c.edge();
    c.fetchConst(0xBD);                   // lda $4E1E,X
    { const v = absXRead(c, 0x4E1E); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                   // sta $7D
    zpWrite(c, 0x7D, c.a);
    c.edge();
    c.fetchConst(0xBD);                   // lda $4D5E,X
    { const v = absXRead(c, 0x4D5E); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                   // sta $7E
    zpWrite(c, 0x7E, c.a);
    c.edge();
    c.fetchConst(0xE6);                   // inc $77
    zpInc(c, 0x77);
    c.edge();
    c.fetchConst(0xA6);                   // ldx $78
    { const v = zpRead(c, 0x78); c.x = v; c.nz(v); }
    c.edge();
    c.fetchConst(0xBD);                   // lda $6BCE,X
    { const v = absXRead(c, 0x6BCE); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x51);                   // eor ($7D),Y
    { const v = indYRead(c, 0x7D); c.a ^= v; c.nz(c.a); }
    c.edge();
    c.fetchConst(0x91);                   // sta ($7D),Y
    indYWrite(c, 0x7D, c.a);
    c.edge();
    c.fetchConst(0xDD);                   // cmp $6BCE,X
    { const v = absXRead(c, 0x6BCE); c.cmp(c.a, v); }
    c.edge();
    branch(c, 0xF0, 0x03, c.z === 1, 0x20);   // beq NoColl1
    if (c.z !== 1) {
      jsrPush(c, 0xC9, 0x6A);             // jsr CheckColl1
      if (!checkBombCollImpl(c, 0x6AC9)) return;
    }
    c.fetchConst(0xC8);                   // $6AAF iny
    { c.readConst(c.pc, 0xBD); c.y = (c.y + 1) & 0xFF; c.nz(c.y); }
    c.edge();
    c.fetchConst(0xBD);                   // lda $6BCF,X
    { const v = absXRead(c, 0x6BCF); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x51);                   // eor ($7D),Y
    { const v = indYRead(c, 0x7D); c.a ^= v; c.nz(c.a); }
    c.edge();
    c.fetchConst(0x91);                   // sta ($7D),Y
    indYWrite(c, 0x7D, c.a);
    c.edge();
    c.fetchConst(0xDD);                   // cmp $6BCF,X
    { const v = absXRead(c, 0x6BCF); c.cmp(c.a, v); }
    c.edge();
    branch(c, 0xF0, 0x03, c.z === 1, 0x20);   // beq NoColl2
    if (c.z !== 1) {
      jsrPush(c, 0xCF, 0x6A);             // jsr CheckColl2
      if (!checkBombCollImpl(c, 0x6ACF)) return;
    }
    c.fetchConst(0x88);                   // $6ABF dey
    { c.readConst(c.pc, 0xE8); c.y = (c.y - 1) & 0xFF; c.nz(c.y); }
    c.edge();
    c.fetchConst(0xE8);                   // inx
    { c.readConst(c.pc, 0xE8); c.x = (c.x + 1) & 0xFF; c.nz(c.x); }
    c.edge();
    c.fetchConst(0xE8);                   // inx
    { c.readConst(c.pc, 0x86); c.x = (c.x + 1) & 0xFF; c.nz(c.x); }
    c.edge();
    c.fetchConst(0x86);                   // stx $78
    zpWrite(c, 0x78, c.x);
    c.edge();
    c.fetchConst(0xC6);                   // dec $79
    zpDec(c, 0x79);
    c.edge();
    branch(c, 0xD0, 0xC8, c.z === 0, 0x60);   // bne Loop_6A90
    if (c.z === 0) continue;
    doRts(c, 0x60);                       // $6AC8 rts
    return;
  }
}
const routines = [
  { name: "try_drop_bomb", entry: 0x6928, spans: [[0x6928, 0x69d6]], impl: tryDropBombImpl,
    doc: "Pick a bomber lane and drop a bomb if conditions allow (hand-written JS)." },
  { name: "update_bombs", entry: 0x69d6, spans: [[0x69d6, 0x6a87]], impl: updateBombsImpl,
    doc: "Move bombs, erase old sprites, detect ground/gun impact (hand-written JS)." },
  { name: "draw_bomb", entry: 0x6a87, spans: [[0x6a87, 0x6b1d]], impl: drawBombImpl,
    doc: "XOR draw bomb bitmap and test shell collisions." },
  { name: "bomb_shot_fx", entry: 0x6b1d, spans: [[0x6b1d, 0x6b2f]], impl: bombShotFxImpl,
    doc: "Bomb destruction shrapnel, sound and score (hand-written JS)." },
  { name: "add_bomb_shrapnel", entry: 0x6b2f, spans: [[0x6b2f, 0x6b49]], impl: addBombShrapnelImpl,
    doc: "Spawn bomb debris at the bomb position (hand-written JS)." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("bomb", routines, functions, gen);
