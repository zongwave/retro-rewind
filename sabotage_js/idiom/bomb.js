"use strict";
const { makeShell, makeImpl, doRts, branch, absRead, absDec, absXRead, absXWrite, absYRead, makeDomain } = require("./shell.js");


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

const routines = [
  { name: "try_drop_bomb", entry: 0x6928, spans: [[0x6928, 0x69d6]], impl: tryDropBombImpl,
    doc: "Pick a bomber lane and drop a bomb if conditions allow (hand-written JS)." },
  { name: "update_bombs", entry: 0x69d6, spans: [[0x69d6, 0x6a87]],
    doc: "Move bombs, erase old sprites, detect ground/gun impact." },
  { name: "draw_bomb", entry: 0x6a87, spans: [[0x6a87, 0x6b1d]],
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
