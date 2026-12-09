"use strict";
const { makeShell, makeImpl, doRts, branch, absRead, absWrite, absInc, absDec, absXRead, absYRead, indYRead, indYWrite, zpWrite, makeDomain } = require("./shell.js");
const { jsrPush } = require("./score.js");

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


/* $58F8-$5A6B: detect a breached ground column and walk the saboteur toward
 * the gun.  The routine first bails while the gun explosion timer is live,
 * then scans the ground-height tables for a four-cell breach, picks a side,
 * waits for all paratroopers to clear, and finally animates the walker one
 * pixel at a time with the original frame/height tables.  Hand-written
 * semantic version: every branch dummy fetch, abs,X RMW dummy read and the
 * two draw_walking_para JSRs (replayed through the dispatcher) match the
 * original instruction stream. */
function aslAbs(c, addr) {
  c.fetchConst(0x0E);
  const elo = c.fetchConst(addr & 0xFF), ehi = c.fetchConst(addr >> 8);
  const ea = (ehi << 8) | elo;
  const v0 = c.read(ea); c.write(ea, v0);
  const v = c.asl(v0); c.write(ea, v);
  c.edge();
}
function absXIncSab(c, base) {
  c.fetchConst(0xFE);
  const elo = c.fetchConst(base & 0xFF), ehi = c.fetchConst(base >> 8);
  const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xFFFF;
  c.read((eb & 0xFF00) | (ea & 0xFF));
  const v0 = c.read(ea); c.write(ea, v0);
  const v = (v0 + 1) & 0xFF; c.nz(v); c.write(ea, v);
  c.edge();
}
function absXDecSab(c, base) {
  c.fetchConst(0xDE);
  const elo = c.fetchConst(base & 0xFF), ehi = c.fetchConst(base >> 8);
  const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xFFFF;
  c.read((eb & 0xFF00) | (ea & 0xFF));
  const v0 = c.read(ea); c.write(ea, v0);
  const v = (v0 - 1) & 0xFF; c.nz(v); c.write(ea, v);
  c.edge();
}

function checkSabotageImpl(c) {
  let st = "start";
  for (;;) {
    switch (st) {
      case "start": {                       // $58F8 lda $42E8
        c.fetchConst(0xAD);
        { const v = absRead(c, 0x42E8); c.a = v; c.nz(v); }
        c.edge();
        branch(c, 0xF0, 0x01, c.z === 1, 0x60);   // beq NoExplod
        st = c.z === 1 ? "noExplod" : "return";
        break;
      }
      case "noExplod": {                    // $58FE lda $5B27
        c.fetchConst(0xAD);
        { const v = absRead(c, 0x5B27); c.a = v; c.nz(v); }
        c.edge();
        branch(c, 0xD0, 0x6F, c.z === 0, 0xA9);   // bne SaboAnim
        if (c.z === 0) { st = "saboAnim"; break; }
        c.fetchConst(0xA9);                 // lda #$00
        { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x8D);                 // sta $5B28
        absWrite(c, 0x5B28, c.a);
        c.edge();
        c.fetchConst(0xAD);                 // lda $43F5
        { const v = absRead(c, 0x43F5); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xC9);                 // cmp #$04
        { const v = c.fetchConst(0x04); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0xB0, 0x34, c.c === 1, 0xAD);   // bcs SaboLeft
        if (c.c === 1) { st = "saboLeft"; break; }
        c.fetchConst(0xAD);                 // lda $43FA
        { const v = absRead(c, 0x43FA); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xC9);                 // cmp #$04
        { const v = c.fetchConst(0x04); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0xB0, 0x31, c.c === 1, 0xAD);   // bcs SaboRight
        if (c.c === 1) { st = "saboRight"; break; }
        c.fetchConst(0xAD);                 // lda $43F4
        { const v = absRead(c, 0x43F4); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xC9);                 // cmp #$03
        { const v = c.fetchConst(0x03); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0xB0, 0x26, c.c === 1, 0xAD);   // bcs SaboLeft
        if (c.c === 1) { st = "saboLeft"; break; }
        c.fetchConst(0xAD);                 // lda $43FB
        { const v = absRead(c, 0x43FB); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xC9);                 // cmp #$03
        { const v = c.fetchConst(0x03); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0xB0, 0x23, c.c === 1, 0xA2);   // bcs SaboRight
        if (c.c === 1) { st = "saboRight"; break; }
        c.fetchConst(0xA2);                 // ldx #$0F
        { const v = c.fetchConst(0x0F); c.x = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xA9);                 // lda #$00
        { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
        c.edge();
        st = "loop5928";
        break;
      }
      case "loop5928": {                    // $5928 clc
        c.fetchConst(0x18);
        { c.readConst(c.pc, 0x7D); c.c = 0; }
        c.edge();
        c.fetchConst(0x7D);                 // adc $43FA,X
        { const v = absXRead(c, 0x43FA); c.adc(v); }
        c.edge();
        c.fetchConst(0xCA);                 // dex
        { c.readConst(c.pc, 0xD0); c.x = (c.x - 1) & 0xFF; c.nz(c.x); }
        c.edge();
        branch(c, 0xD0, 0xF9, c.z === 0, 0xC9);   // bne Loop_5928
        if (c.z === 0) { st = "loop5928"; break; }
        c.fetchConst(0xC9);                 // cmp #$04
        { const v = c.fetchConst(0x04); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0xB0, 0x14, c.c === 1, 0xA2);   // bcs SaboRight
        if (c.c === 1) { st = "saboRight"; break; }
        c.fetchConst(0xA2);                 // ldx #$0F
        { const v = c.fetchConst(0x0F); c.x = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xA9);                 // lda #$00
        { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
        c.edge();
        st = "loop5937";
        break;
      }
      case "loop5937": {                    // $5937 clc
        c.fetchConst(0x18);
        { c.readConst(c.pc, 0x7D); c.c = 0; }
        c.edge();
        c.fetchConst(0x7D);                 // adc $43E5,X
        { const v = absXRead(c, 0x43E5); c.adc(v); }
        c.edge();
        c.fetchConst(0xCA);                 // dex
        { c.readConst(c.pc, 0xD0); c.x = (c.x - 1) & 0xFF; c.nz(c.x); }
        c.edge();
        branch(c, 0xD0, 0xF9, c.z === 0, 0xC9);   // bne Loop_5937
        if (c.z === 0) { st = "loop5937"; break; }
        c.fetchConst(0xC9);                 // cmp #$04
        { const v = c.fetchConst(0x04); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0xB0, 0x01, c.c === 1, 0x60);   // bcs SaboLeft
        st = c.c === 1 ? "saboLeft" : "return";
        break;
      }
      case "saboLeft": {                    // $5943 lda #$01
        c.fetchConst(0xA9);
        { const v = c.fetchConst(0x01); c.a = v; c.nz(v); }
        c.edge();
        branch(c, 0x10, 0x02, c.n === 0, 0xA9);   // bpl SaboComm
        st = c.n === 0 ? "saboComm" : "saboRight";
        break;
      }
      case "saboRight": {                   // $5947 lda #$02
        c.fetchConst(0xA9);
        { const v = c.fetchConst(0x02); c.a = v; c.nz(v); }
        c.edge();
        st = "saboComm";
        break;
      }
      case "saboComm": {                    // $5949 sta $5B28
        c.fetchConst(0x8D);
        absWrite(c, 0x5B28, c.a);
        c.edge();
        c.fetchConst(0xA2);                 // ldx #$00
        { const v = c.fetchConst(0x00); c.x = v; c.nz(v); }
        c.edge();
        st = "loop594E";
        break;
      }
      case "loop594E": {                    // $594E lda $436D,X
        c.fetchConst(0xBD);
        { const v = absXRead(c, 0x436D); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x1D);                 // ora $436E,X
        { const v = absXRead(c, 0x436E); c.a |= v; c.nz(c.a); }
        c.edge();
        c.fetchConst(0x0D);                 // ora $42D5
        { const v = absRead(c, 0x42D5); c.a |= v; c.nz(c.a); }
        c.edge();
        c.fetchConst(0x0D);                 // ora $6429
        { const v = absRead(c, 0x6429); c.a |= v; c.nz(c.a); }
        c.edge();
        branch(c, 0xD0, 0xE6, c.z === 0, 0x8A);   // bne Return
        if (c.z === 0) { st = "return"; break; }
        c.fetchConst(0x8A);                 // txa
        { c.readConst(c.pc, 0x18); c.a = c.x; c.nz(c.a); }
        c.edge();
        c.fetchConst(0x18);                 // clc
        { c.readConst(c.pc, 0x69); c.c = 0; }
        c.edge();
        c.fetchConst(0x69);                 // adc #$05
        { const v = c.fetchConst(0x05); c.adc(v); }
        c.edge();
        c.fetchConst(0xAA);                 // tax
        { c.readConst(c.pc, 0xE0); c.x = c.a; c.nz(c.x); }
        c.edge();
        c.fetchConst(0xE0);                 // cpx #$28
        { const v = c.fetchConst(0x28); c.cmp(c.x, v); }
        c.edge();
        branch(c, 0x90, 0xE9, c.c === 0, 0xA9);   // bcc Loop_594E
        if (c.c === 0) { st = "loop594E"; break; }
        c.fetchConst(0xA9);                 // lda #$01
        { const v = c.fetchConst(0x01); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x8D);                 // sta $5B27
        absWrite(c, 0x5B27, c.a);
        c.edge();
        c.fetchConst(0xA9);                 // lda #$00
        { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x8D);                 // sta $5B26
        absWrite(c, 0x5B26, c.a);
        c.edge();
        c.fetchConst(0x8D);                 // sta $5B2D
        absWrite(c, 0x5B2D, c.a);
        c.edge();
        st = "saboAnim";
        break;
      }
      case "saboAnim": {                    // $5972 lda $5B2D
        c.fetchConst(0xAD);
        { const v = absRead(c, 0x5B2D); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x0D);                 // ora $5B26
        { const v = absRead(c, 0x5B26); c.a |= v; c.nz(c.a); }
        c.edge();
        branch(c, 0xD0, 0x7F, c.z === 0, 0xAD);   // bne UpdateAnim
        if (c.z === 0) { st = "updateAnim"; break; }
        c.fetchConst(0xAD);                 // lda $5B28
        { const v = absRead(c, 0x5B28); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xC9);                 // cmp #$01
        { const v = c.fetchConst(0x01); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0xD0, 0x1E, c.z === 0, 0xA2);   // bne OnRight_599F
        if (c.z === 0) { st = "onRight599F"; break; }
        c.fetchConst(0xA2);                 // ldx #$11
        { const v = c.fetchConst(0x11); c.x = v; c.nz(v); }
        c.edge();
        st = "loop5983";
        break;
      }
      case "loop5983": {                    // $5983 dex
        c.fetchConst(0xCA);
        { c.readConst(c.pc, 0xBD); c.x = (c.x - 1) & 0xFF; c.nz(c.x); }
        c.edge();
        c.fetchConst(0xBD);                 // lda $43E5,X
        { const v = absXRead(c, 0x43E5); c.a = v; c.nz(v); }
        c.edge();
        branch(c, 0xF0, 0xFA, c.z === 1, 0x38);   // beq Loop_5983
        if (c.z === 1) { st = "loop5983"; break; }
        c.fetchConst(0x38);                 // sec
        { c.readConst(c.pc, 0xFD); c.c = 1; }
        c.edge();
        c.fetchConst(0xFD);                 // sbc $43E6,X
        { const v = absXRead(c, 0x43E6); c.sbc(v); }
        c.edge();
        branch(c, 0x90, 0xF4, c.c === 0, 0xE0);   // bcc Loop_5983
        if (c.c === 0) { st = "loop5983"; break; }
        c.fetchConst(0xE0);                 // cpx #$10
        { const v = c.fetchConst(0x10); c.cmp(c.x, v); }
        c.edge();
        branch(c, 0xD0, 0x06, c.z === 0, 0xA9);   // bne NeedMove
        st = c.z === 0 ? "needMove" : "explodeGun";
        break;
      }
      case "explodeGun": {                  // $5993 lda #$FF
        c.fetchConst(0xA9);
        { const v = c.fetchConst(0xFF); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x8D);                 // sta $42E8
        absWrite(c, 0x42E8, c.a);
        c.edge();
        st = "return";
        break;
      }
      case "needMove": {                    // $5999 inc $43E6,X
        absXIncSab(c, 0x43E6);
        c.fetchConst(0x4C);                 // jmp $59B4
        c.fetchConst(0xB4);
        c.fetchConst(0x59);
        c.pc = 0x59B4;
        c.edge();
        st = "prepAnim";
        break;
      }
      case "onRight599F": {                 // $599F ldx #$14
        c.fetchConst(0xA2);
        { const v = c.fetchConst(0x14); c.x = v; c.nz(v); }
        c.edge();
        st = "loop59A1";
        break;
      }
      case "loop59A1": {                    // $59A1 inx
        c.fetchConst(0xE8);
        { c.readConst(c.pc, 0xBD); c.x = (c.x + 1) & 0xFF; c.nz(c.x); }
        c.edge();
        c.fetchConst(0xBD);                 // lda $43E5,X
        { const v = absXRead(c, 0x43E5); c.a = v; c.nz(v); }
        c.edge();
        branch(c, 0xF0, 0xFA, c.z === 1, 0x38);   // beq Loop_59A1
        if (c.z === 1) { st = "loop59A1"; break; }
        c.fetchConst(0x38);                 // sec
        { c.readConst(c.pc, 0xFD); c.c = 1; }
        c.edge();
        c.fetchConst(0xFD);                 // sbc $43E4,X
        { const v = absXRead(c, 0x43E4); c.sbc(v); }
        c.edge();
        branch(c, 0x90, 0xF4, c.c === 0, 0xE0);   // bcc Loop_59A1
        if (c.c === 0) { st = "loop59A1"; break; }
        c.fetchConst(0xE0);                 // cpx #$15
        { const v = c.fetchConst(0x15); c.cmp(c.x, v); }
        c.edge();
        branch(c, 0xF0, 0xE2, c.z === 1, 0xFE);   // beq ExplodeGun
        if (c.z === 1) { st = "explodeGun"; break; }
        absXIncSab(c, 0x43E4);              // inc $43E4,X
        st = "prepAnim";
        break;
      }
      case "prepAnim": {                    // $59B4 ldy #$00
        c.fetchConst(0xA0);
        { const v = c.fetchConst(0x00); c.y = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x8C);                 // sty $5B2A
        absWrite(c, 0x5B2A, c.y);
        c.edge();
        c.fetchConst(0xA0);                 // ldy #$07
        { const v = c.fetchConst(0x07); c.y = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x8C);                 // sty $5B26
        absWrite(c, 0x5B26, c.y);
        c.edge();
        c.fetchConst(0x8E);                 // stx $5B29
        absWrite(c, 0x5B29, c.x);
        c.edge();
        absXDecSab(c, 0x43E5);              // dec $43E5,X
        c.fetchConst(0x8D);                 // sta $5B2C
        absWrite(c, 0x5B2C, c.a);
        c.edge();
        branch(c, 0xF0, 0x09, c.z === 1, 0xC9);   // beq GotHeight
        if (c.z === 1) { st = "gotHeight"; break; }
        c.fetchConst(0xC9);                 // cmp #$01
        { const v = c.fetchConst(0x01); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0xD0, 0x05, c.z === 0, 0xA0);   // bne GotHeight
        if (c.z === 0) { st = "gotHeight"; break; }
        c.fetchConst(0xA0);                 // ldy #$03
        { const v = c.fetchConst(0x03); c.y = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x8C);                 // sty $5B2C
        absWrite(c, 0x5B2C, c.y);
        c.edge();
        st = "gotHeight";
        break;
      }
      case "gotHeight": {                   // $59D2 sec
        c.fetchConst(0x38);
        { c.readConst(c.pc, 0xE9); c.c = 1; }
        c.edge();
        c.fetchConst(0xE9);                 // sbc #$02
        { const v = c.fetchConst(0x02); c.sbc(v); }
        c.edge();
        branch(c, 0x30, 0x15, c.n === 1, 0x8D);   // bmi SimpleMove
        if (c.n === 1) { st = "simpleMove"; break; }
        c.fetchConst(0x8D);                 // sta $5B2D
        absWrite(c, 0x5B2D, c.a);
        c.edge();
        aslAbs(c, 0x5B2D);                  // asl $5B2D
        aslAbs(c, 0x5B2D);                  // asl $5B2D
        c.fetchConst(0x18);                 // clc
        { c.readConst(c.pc, 0x6D); c.c = 0; }
        c.edge();
        c.fetchConst(0x6D);                 // adc $5B2D
        { const v = absRead(c, 0x5B2D); c.adc(v); }
        c.edge();
        c.fetchConst(0x8D);                 // sta $5B2D
        absWrite(c, 0x5B2D, c.a);
        c.edge();
        c.fetchConst(0xA9);                 // lda #$02
        { const v = c.fetchConst(0x02); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x8D);                 // sta $5B2C
        absWrite(c, 0x5B2C, c.a);
        c.edge();
        st = "simpleMove";
        break;
      }
      case "simpleMove": {                  // $59EC lda $43E5,X
        c.fetchConst(0xBD);
        { const v = absXRead(c, 0x43E5); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xAA);                 // tax
        { c.readConst(c.pc, 0xBD); c.x = c.a; c.nz(c.x); }
        c.edge();
        c.fetchConst(0xBD);                 // lda $4D4A,X
        { const v = absXRead(c, 0x4D4A); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x18);                 // clc
        { c.readConst(c.pc, 0x69); c.c = 0; }
        c.edge();
        c.fetchConst(0x69);                 // adc #$04
        { const v = c.fetchConst(0x04); c.adc(v); }
        c.edge();
        c.fetchConst(0x8D);                 // sta $5B2B
        absWrite(c, 0x5B2B, c.a);
        c.edge();
        st = "updateAnim";
        break;
      }
      case "updateAnim": {                  // $59F9 jsr draw_walking_para
        jsrPush(c, 0x6B, 0x5A);
        functions[0x5a6b](c);
        if (c.pc !== 0x59FC) return;
        c.fetchConst(0xAC);                 // ldy $5B26
        { const v = absRead(c, 0x5B26); c.y = v; c.nz(v); }
        c.edge();
        branch(c, 0xF0, 0x58, c.z === 1, 0xCE);   // beq MoveDown
        if (c.z === 1) { st = "moveDown"; break; }
        c.fetchConst(0xCE);                 // dec $5B26
        absDec(c, 0x5B26);
        c.edge();
        c.fetchConst(0xAD);                 // lda $5B2C
        { const v = absRead(c, 0x5B2C); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xC9);                 // cmp #$01
        { const v = c.fetchConst(0x01); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0x90, 0x12, c.c === 0, 0xF0);   // bcc Set0
        if (c.c === 0) { st = "set0"; break; }
        branch(c, 0xF0, 0x16, c.z === 1, 0xC9);   // beq Set1
        if (c.z === 1) { st = "set1"; break; }
        c.fetchConst(0xC9);                 // cmp #$03
        { const v = c.fetchConst(0x03); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0xD0, 0x06, c.z === 0, 0xB9);   // bne Set2
        st = c.z === 0 ? "set2" : "set3";
        break;
      }
      case "set3": {                        // $5A11 lda $5B3B,Y
        c.fetchConst(0xB9);
        { const v = absYRead(c, 0x5B3B); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x4C);                 // jmp GotSet
        c.fetchConst(0x26);
        c.fetchConst(0x5A);
        c.pc = 0x5A26;
        c.edge();
        st = "gotSet";
        break;
      }
      case "set2": {                        // $5A17 lda $5B42,Y
        c.fetchConst(0xB9);
        { const v = absYRead(c, 0x5B42); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x4C);                 // jmp GotSet
        c.fetchConst(0x26);
        c.fetchConst(0x5A);
        c.pc = 0x5A26;
        c.edge();
        st = "gotSet";
        break;
      }
      case "set0": {                        // $5A1D lda $5B2D,Y
        c.fetchConst(0xB9);
        { const v = absYRead(c, 0x5B2D); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x4C);                 // jmp GotSet
        c.fetchConst(0x26);
        c.fetchConst(0x5A);
        c.pc = 0x5A26;
        c.edge();
        st = "gotSet";
        break;
      }
      case "set1": {                        // $5A23 lda $5B34,Y
        c.fetchConst(0xB9);
        { const v = absYRead(c, 0x5B34); c.a = v; c.nz(v); }
        c.edge();
        st = "gotSet";
        break;
      }
      case "gotSet": {                      // $5A26 clc
        c.fetchConst(0x18);
        { c.readConst(c.pc, 0x6D); c.c = 0; }
        c.edge();
        c.fetchConst(0x6D);                 // adc $5B2B
        { const v = absRead(c, 0x5B2B); c.adc(v); }
        c.edge();
        c.fetchConst(0x8D);                 // sta $5B2B
        absWrite(c, 0x5B2B, c.a);
        c.edge();
        c.fetchConst(0xAD);                 // lda $5B28
        { const v = absRead(c, 0x5B28); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xC9);                 // cmp #$01
        { const v = c.fetchConst(0x01); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0xD0, 0x15, c.z === 0, 0xEE);   // bne OnRight_5A49
        if (c.z === 0) { st = "onRight5A49"; break; }
        c.fetchConst(0xEE);                 // inc $5B2A
        absInc(c, 0x5B2A);
        c.edge();
        c.fetchConst(0xAD);                 // lda $5B2A
        { const v = absRead(c, 0x5B2A); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xC9);                 // cmp #$07
        { const v = c.fetchConst(0x07); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0xD0, 0x29, c.z === 0, 0xEE);   // bne DoDraw
        if (c.z === 0) { st = "doDraw"; break; }
        c.fetchConst(0xEE);                 // inc $5B29
        absInc(c, 0x5B29);
        c.edge();
        c.fetchConst(0xA9);                 // lda #$00
        { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x8D);                 // sta $5B2A
        absWrite(c, 0x5B2A, c.a);
        c.edge();
        c.fetchConst(0x4C);                 // jmp DoDraw
        c.fetchConst(0x67);
        c.fetchConst(0x5A);
        c.pc = 0x5A67;
        c.edge();
        st = "doDraw";
        break;
      }
      case "onRight5A49": {                 // $5A49 dec $5B2A
        c.fetchConst(0xCE);
        absDec(c, 0x5B2A);
        c.edge();
        branch(c, 0x10, 0x19, c.n === 0, 0xCE);   // bpl DoDraw
        if (c.n === 0) { st = "doDraw"; break; }
        c.fetchConst(0xCE);                 // dec $5B29
        absDec(c, 0x5B29);
        c.edge();
        c.fetchConst(0xA9);                 // lda #$06
        { const v = c.fetchConst(0x06); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x8D);                 // sta $5B2A
        absWrite(c, 0x5B2A, c.a);
        c.edge();
        c.fetchConst(0x4C);                 // jmp DoDraw
        c.fetchConst(0x67);
        c.fetchConst(0x5A);
        c.pc = 0x5A67;
        c.edge();
        st = "doDraw";
        break;
      }
      case "moveDown": {                    // $5A59 inc $5B2B
        c.fetchConst(0xEE);
        absInc(c, 0x5B2B);
        c.edge();
        c.fetchConst(0xCE);                 // dec $5B2D
        absDec(c, 0x5B2D);
        c.edge();
        branch(c, 0xF0, 0x06, c.z === 1, 0xEE);   // beq DoDraw
        if (c.z === 1) { st = "doDraw"; break; }
        c.fetchConst(0xEE);                 // inc $5B2B
        absInc(c, 0x5B2B);
        c.edge();
        c.fetchConst(0xCE);                 // dec $5B2D
        absDec(c, 0x5B2D);
        c.edge();
        st = "doDraw";
        break;
      }
      case "doDraw": {                      // $5A67 jsr draw_walking_para
        jsrPush(c, 0x6B, 0x5A);
        functions[0x5a6b](c);
        if (c.pc !== 0x5A6A) return;
        st = "return";
        break;
      }
      case "return":                        // $5942 / $5A6A rts
        doRts(c, 0x60);
        return;
    }
  }
}
const routines = [
  { name: "check_sabotage", entry: 0x58f8, spans: [[0x58f8, 0x5a6b]], impl: checkSabotageImpl,
    doc: "Detect breached ground and walk a saboteur toward the gun (hand-written JS)." },
  { name: "draw_walking_para", entry: 0x5a6b, spans: [[0x5a6b, 0x5b26]], impl: drawWalkingParaImpl,
    doc: "XOR draw the walking trooper animation frames (hand-written JS)." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("sabotage", routines, functions, gen);
