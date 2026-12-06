"use strict";
const { makeShell, makeImpl, doRts, branch, absRead, absWrite, absXRead, absXWrite,
        zpRead, zpWrite, zpInc, absInc, absYRead, indYRead, indYWrite, makeDomain } = require("./shell.js");
const { jsrPush } = require("./score.js");
const shrapnel = require("./shrapnel.js");
const score = require("./score.js");

/* $688A-$6922: scan the four flier records, project the shell into the old
 * flier bitmap, test the sprite mask, and on a hit clear the status, push the
 * six add_shrapnel arguments, set the explosion sound and add score.
 * Hand-written semantic version. */
function testFlierShotImpl(c) {
  c.fetchConst(0x8D);                       // sta flier_c_pixel
  absWrite(c, 0x6923, c.a);
  c.edge();
  c.fetchConst(0x8E);                       // stx flier_c_x_hi
  absWrite(c, 0x6924, c.x);
  c.edge();
  c.fetchConst(0x8C);                       // sty flier_c_y
  absWrite(c, 0x6925, c.y);
  c.edge();
  c.fetchConst(0xA2);                       // ldx #$00
  { const v = c.fetchConst(0x00); c.x = v; c.nz(v); }
  c.edge();

  for (;;) {
    c.fetchConst(0x8E);                     // stx flier_c_idx
    absWrite(c, 0x6926, c.x);
    c.edge();
    c.fetchConst(0xBD);                     // lda flier_type,X
    { const v = absXRead(c, 0x4345); c.a = v; c.nz(v); }
    c.edge();
    branch(c, 0xF0, 0x4F, c.z === 1, 0xBD); // beq Next
    if (c.z === 1) { if (!testFlierShotNext(c)) return; continue; }
    c.fetchConst(0xBD);                     // lda flier_status,X
    { const v = absXRead(c, 0x4349); c.a = v; c.nz(v); }
    c.edge();
    branch(c, 0xF0, 0x4A, c.z === 1, 0x38); // beq Next
    if (c.z === 1) { if (!testFlierShotNext(c)) return; continue; }
    c.fetchConst(0x38);                     // sec
    { c.readConst(c.pc, 0xAD); c.c = 1; }
    c.edge();
    c.fetchConst(0xAD);                     // lda flier_c_x_hi
    { const v = absRead(c, 0x6924); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0xFD);                     // sbc flier_old_x_hi,X
    { const v = absXRead(c, 0x4347); c.sbc(v); }
    c.edge();
    c.fetchConst(0xC9);                     // cmp #$04
    { const v = c.fetchConst(0x04); c.cmp(c.a, v); }
    c.edge();
    branch(c, 0xB0, 0x3F, c.c === 1, 0xA8); // bcs Next
    if (c.c === 1) { if (!testFlierShotNext(c)) return; continue; }
    c.fetchConst(0xA8);                     // tay
    { c.readConst(c.pc, 0x38); c.y = c.a; c.nz(c.y); }
    c.edge();
    c.fetchConst(0x38);                     // sec
    { c.readConst(c.pc, 0xAD); c.c = 1; }
    c.edge();
    c.fetchConst(0xAD);                     // lda flier_c_y
    { const v = absRead(c, 0x6925); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0xFD);                     // sbc flier_old_y,X
    { const v = absXRead(c, 0x4346); c.sbc(v); }
    c.edge();
    c.fetchConst(0xC9);                     // cmp #$0A
    { const v = c.fetchConst(0x0A); c.cmp(c.a, v); }
    c.edge();
    branch(c, 0xB0, 0x33, c.c === 1, 0x0A); // bcs Next
    if (c.c === 1) { if (!testFlierShotNext(c)) return; continue; }
    c.fetchConst(0x0A);                     // asl A
    { c.readConst(c.pc, 0x0A); c.a = c.asl(c.a); }
    c.edge();
    c.fetchConst(0x0A);                     // asl A
    { c.readConst(c.pc, 0x84); c.a = c.asl(c.a); }
    c.edge();
    c.fetchConst(0x84);                     // sty $74
    zpWrite(c, 0x74, c.y);
    c.edge();
    c.fetchConst(0x65);                     // adc $74
    { const v = zpRead(c, 0x74); c.adc(v); }
    c.edge();
    c.fetchConst(0x8D);                     // sta flier_c_off
    absWrite(c, 0x6927, c.a);
    c.edge();
    c.fetchConst(0xBC);                     // ldy flier_old_x_lo,X
    { const v = absXRead(c, 0x4348); c.y = v; c.nz(v); }
    c.edge();
    c.fetchConst(0xB9);                     // lda flier_bmp_off,Y
    { const v = absYRead(c, 0x6418); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0xBC);                     // ldy flier_type,X
    { const v = absXRead(c, 0x4345); c.y = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x18);                     // clc
    { c.readConst(c.pc, 0x79); c.c = 0; }
    c.edge();
    c.fetchConst(0x79);                     // adc flier_addrs,Y
    { const v = absYRead(c, 0x641F); c.adc(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta $74
    zpWrite(c, 0x74, c.a);
    c.edge();
    c.fetchConst(0xB9);                     // lda flier_addrs+1,Y
    { const v = absYRead(c, 0x6420); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta $75
    zpWrite(c, 0x75, c.a);
    c.edge();
    branch(c, 0x90, 0x02, c.c === 0, 0xE6); // bcc NoInc
    if (c.c !== 0) {
      c.fetchConst(0xE6);                   // inc $75
      zpInc(c, 0x75);
      c.edge();
    }
    c.fetchConst(0xAC);                     // ldy flier_c_off
    { const v = absRead(c, 0x6927); c.y = v; c.nz(v); }
    c.edge();
    c.fetchConst(0xB1);                     // lda ($74),Y
    { const v = indYRead(c, 0x74); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x2D);                     // and flier_c_pixel
    { const v = absRead(c, 0x6923); c.a &= v; c.nz(c.a); }
    c.edge();
    branch(c, 0xF0, 0x08, c.z === 1, 0xA9); // beq Next
    if (c.z === 1) { if (!testFlierShotNext(c)) return; continue; }
    c.fetchConst(0xA9);                     // lda #$00
    { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x9D);                     // sta flier_status,X
    absXWrite(c, 0x4349, c.a);
    c.edge();
    c.fetchConst(0x4C);                     // jmp FlierHit
    { c.fetchConst(0xF8); c.fetchConst(0x68); c.pc = 0x68F8; }
    c.edge();
    break;
  }

  c.fetchConst(0xA9);                       // lda #$02
  { const v = c.fetchConst(0x02); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x48);                       // pha
  { c.readConst(c.pc, 0xBD); c.push(c.a); }
  c.edge();
  c.fetchConst(0xBD);                       // lda flier_old_x_hi,X
  { const v = absXRead(c, 0x4347); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x48);                       // pha
  { c.readConst(c.pc, 0xBD); c.push(c.a); }
  c.edge();
  c.fetchConst(0xBD);                       // lda flier_old_x_lo,X
  { const v = absXRead(c, 0x4348); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x48);                       // pha
  { c.readConst(c.pc, 0xBD); c.push(c.a); }
  c.edge();
  c.fetchConst(0xBD);                       // lda flier_old_y,X
  { const v = absXRead(c, 0x4346); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x48);                       // pha
  { c.readConst(c.pc, 0xBD); c.push(c.a); }
  c.edge();
  c.fetchConst(0xBD);                       // lda flier_x_vel,X
  { const v = absXRead(c, 0x434D); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x48);                       // pha
  { c.readConst(c.pc, 0xBD); c.push(c.a); }
  c.edge();
  c.fetchConst(0xBD);                       // lda flier_y_vel,X
  { const v = absXRead(c, 0x434E); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x48);                       // pha
  { c.readConst(c.pc, 0x20); c.push(c.a); }
  c.edge();
  jsrPush(c, 0x0E, 0x51);                   // jsr add_shrapnel
  shrapnel.functions[0x510e](c);            // span shell; RTS leaves pc=$6912
  if (c.pc !== 0x6912) return;
  c.fetchConst(0xA9);                       // lda #$08
  { const v = c.fetchConst(0x08); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x8D);                       // sta sound_event_num
  absWrite(c, 0x6CD5, c.a);
  c.edge();
  c.fetchConst(0xA9);                       // lda #$05
  { const v = c.fetchConst(0x05); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xA2);                       // ldx #$00
  { const v = c.fetchConst(0x00); c.x = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x8E);                       // stx sound_event_ctr
  absWrite(c, 0x6CD6, c.x);
  c.edge();
  jsrPush(c, 0xB8, 0x5B);                   // jsr increase_score
  score.functions[0x5bb8](c);               // RTS leaves pc=$6921
  if (c.pc !== 0x6921) return;
  c.fetchConst(0x18);                       // clc
  { c.readConst(c.pc, 0x60); c.c = 0; }
  c.edge();
  doRts(c, 0x60);                           // rts
}

/* $68EC-$68F7: advance to the next flier record or return.  Shared by every
 * miss path in test_flier_shot. */
function testFlierShotNext(c) {
  c.fetchConst(0xAD);                       // lda flier_c_idx
  { const v = absRead(c, 0x6926); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x18);                       // clc
  { c.readConst(c.pc, 0x69); c.c = 0; }
  c.edge();
  c.fetchConst(0x69);                       // adc #$0A
  { const v = c.fetchConst(0x0A); c.adc(v); }
  c.edge();
  c.fetchConst(0xAA);                       // tax
  { c.readConst(c.pc, 0xC9); c.x = c.a; c.nz(c.x); }
  c.edge();
  c.fetchConst(0xC9);                       // cmp #$28
  { const v = c.fetchConst(0x28); c.cmp(c.a, v); }
  c.edge();
  branch(c, 0x90, 0x9E, c.c === 0, 0x60);   // bcc Loop
  if (c.c === 0) return true;               // caller's for(;;) continues
  doRts(c, 0x60);                           // rts
  return false;
}

/* $6368-$6417: copy four bytes from each of the old/new flier bitmaps into
 * $85-$8C, resolve the HIRES row addresses, then XOR four-byte runs into the
 * old and new rows (skipping bytes at/after column $26).  Hand-written
 * semantic version. */
function eraseDrawFlierImpl(c) {
  c.fetchConst(0xA0);                       // ldy #$00
  { const v = c.fetchConst(0x00); c.y = v; c.nz(v); }
  c.edge();

  for (;;) {
    for (let i = 0; i < 4; i++) {
      c.fetchConst(0xB1);                   // lda ($76),Y
      { const v = indYRead(c, 0x76); c.a = v; c.nz(v); }
      c.edge();
      c.fetchConst(0x85);                   // sta $85+i
      zpWrite(c, 0x85 + i, c.a);
      c.edge();
      c.fetchConst(0xB1);                   // lda ($7B),Y
      { const v = indYRead(c, 0x7B); c.a = v; c.nz(v); }
      c.edge();
      c.fetchConst(0x85);                   // sta $89+i
      zpWrite(c, 0x89 + i, c.a);
      c.edge();
      c.fetchConst(0xC8);                   // iny
      { c.readConst(c.pc, i === 3 ? 0x84 : 0xB1); c.y = (c.y + 1) & 0xFF; c.nz(c.y); }
      c.edge();
    }
    c.fetchConst(0x84);                     // sty $84
    zpWrite(c, 0x84, c.y);
    c.edge();

    c.fetchConst(0xA6);                     // ldx $7E
    { const v = zpRead(c, 0x7E); c.x = v; c.nz(v); }
    c.edge();
    c.fetchConst(0xBD);                     // lda hires_addr_hi,X
    { const v = absXRead(c, 0x4D5E); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta $83
    zpWrite(c, 0x83, c.a);
    c.edge();
    c.fetchConst(0xBD);                     // lda hires_addr_lo,X
    { const v = absXRead(c, 0x4E1E); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta $82
    zpWrite(c, 0x82, c.a);
    c.edge();
    c.fetchConst(0xE6);                     // inc $7E
    zpInc(c, 0x7E);
    c.edge();
    c.fetchConst(0xA6);                     // ldx $7F
    { const v = zpRead(c, 0x7F); c.x = v; c.nz(v); }
    c.edge();
    c.fetchConst(0xBD);                     // lda hires_addr_hi,X
    { const v = absXRead(c, 0x4D5E); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta $8E
    zpWrite(c, 0x8E, c.a);
    c.edge();
    c.fetchConst(0xBD);                     // lda hires_addr_lo,X
    { const v = absXRead(c, 0x4E1E); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta $8D
    zpWrite(c, 0x8D, c.a);
    c.edge();
    c.fetchConst(0xE6);                     // inc $7F
    zpInc(c, 0x7F);
    c.edge();

    c.fetchConst(0xA5);                     // lda $79 (old status)
    { const v = zpRead(c, 0x79); c.a = v; c.nz(v); }
    c.edge();
    branch(c, 0xF0, 0x2D, c.z === 1, 0xA4); // beq NoErase
    if (c.z === 0) {
      c.fetchConst(0xA4);                   // ldy $80
      { const v = zpRead(c, 0x80); c.y = v; c.nz(v); }
      c.edge();
      for (let i = 0; i < 4; i++) {
        c.fetchConst(0xC0);                 // cpy #$26
        { const v = c.fetchConst(0x26); c.cmp(c.y, v); }
        c.edge();
        branch(c, 0xB0, 0x06, c.c === 1, 0xA5); // bcs Skip
        if (c.c !== 1) {
          c.fetchConst(0xA5);               // lda $85+i
          { const v = zpRead(c, 0x85 + i); c.a = v; c.nz(v); }
          c.edge();
          c.fetchConst(0x51);               // eor ($82),Y
          { const v = indYRead(c, 0x82); c.a ^= v; c.nz(c.a); }
          c.edge();
          c.fetchConst(0x91);               // sta ($82),Y
          indYWrite(c, 0x82, c.a);
          c.edge();
        }
        if (i < 3) {
          c.fetchConst(0xC8);               // iny
          { c.readConst(c.pc, 0xC0); c.y = (c.y + 1) & 0xFF; c.nz(c.y); }
          c.edge();
        }
      }
    }

    c.fetchConst(0xA5);                     // lda $7A (new status)
    { const v = zpRead(c, 0x7A); c.a = v; c.nz(v); }
    c.edge();
    branch(c, 0xF0, 0x2D, c.z === 1, 0xA4); // beq NoDraw
    if (c.z === 0) {
      c.fetchConst(0xA4);                   // ldy $81
      { const v = zpRead(c, 0x81); c.y = v; c.nz(v); }
      c.edge();
      for (let i = 0; i < 4; i++) {
        c.fetchConst(0xC0);                 // cpy #$26
        { const v = c.fetchConst(0x26); c.cmp(c.y, v); }
        c.edge();
        branch(c, 0xB0, 0x06, c.c === 1, 0xA5); // bcs Skip
        if (c.c !== 1) {
          c.fetchConst(0xA5);               // lda $89+i
          { const v = zpRead(c, 0x89 + i); c.a = v; c.nz(v); }
          c.edge();
          c.fetchConst(0x51);               // eor ($8D),Y
          { const v = indYRead(c, 0x8D); c.a ^= v; c.nz(c.a); }
          c.edge();
          c.fetchConst(0x91);               // sta ($8D),Y
          indYWrite(c, 0x8D, c.a);
          c.edge();
        }
        if (i < 3) {
          c.fetchConst(0xC8);               // iny
          { c.readConst(c.pc, 0xC0); c.y = (c.y + 1) & 0xFF; c.nz(c.y); }
          c.edge();
        }
      }
    }

    c.fetchConst(0xA4);                     // ldy $84
    { const v = zpRead(c, 0x84); c.y = v; c.nz(v); }
    c.edge();
    c.fetchConst(0xC0);                     // cpy #$26
    { const v = c.fetchConst(0x26); c.cmp(c.y, v); }
    c.edge();
    branch(c, 0xB0, 0x03, c.c === 1, 0x4C); // bcs Return
    if (c.c === 1) { doRts(c, 0x60); return; }
    c.fetchConst(0x4C);                     // jmp DrawLoop
    { c.fetchConst(0x6A); c.fetchConst(0x63); c.pc = 0x636A; }
    c.edge();
  }
}

/* $628A-$6368 update_fliers: per-frame flier pass — mirror status into the
 * type/slot fields, arm the heli/bomber counters, rebuild old/new bitmap
 * pointers (flier_bmp_off + $641F/$6420 + old_x_lo), JSR erase_draw_flier,
 * move x with the $07 quarter-cell wrap and screen-edge kill window
 * (x_hi in [FD..2B)), move y, then the rotor speaker delay loop
 * (BIT $C030/NOP/DEY/BNE, bounded by #$23-4*heli_ctr).  Hand-written;
 * erase_draw_flier is the in-domain hand-written impl called directly
 * (RTS resumes at $6304). */
function updateFliersImpl(c) {
  c.fetchConst(0xA2);                       // ldx #$00
  { const v = c.fetchConst(0x00); c.x = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x8E);                       // stx heli_ctr
  absWrite(c, 0x6429, c.x);
  c.edge();
  c.fetchConst(0x8E);                       // stx bomber_ctr
  absWrite(c, 0x42D5, c.x);
  c.edge();
  for (;;) {                                // @Loop_6292: four flier records
    c.fetchConst(0x86);                     // stx $7D (record index)
    zpWrite(c, 0x7D, c.x);
    c.edge();
    c.fetchConst(0xBD);                     // lda flier_type,x
    { const v = absXRead(c, 0x4345); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta $79 (old status copy)
    zpWrite(c, 0x79, c.a);
    c.edge();
    c.fetchConst(0xA8);                     // tay
    { c.readConst(c.pc, 0xB9); c.y = c.a; c.nz(c.y); }
    c.edge();
    c.fetchConst(0xB9);                     // lda flier_addrs_lo,y
    { const v = absYRead(c, 0x641F); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta $76
    zpWrite(c, 0x76, c.a);
    c.edge();
    c.fetchConst(0xB9);                     // lda flier_addrs_hi,y
    { const v = absYRead(c, 0x6420); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta $77
    zpWrite(c, 0x77, c.a);
    c.edge();
    c.fetchConst(0xBD);                     // lda flier_status,x
    { const v = absXRead(c, 0x4349); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x9D);                     // sta flier_type,x (status mirror)
    absXWrite(c, 0x4345, c.a);
    c.edge();
    c.fetchConst(0x85);                     // sta $7A (new status)
    zpWrite(c, 0x7A, c.a);
    c.edge();
    let taken = c.z === 1;
    branch(c, 0xF0, 0x0C, taken, 0xC9);     // beq NowInactive
    if (!taken) {
      c.fetchConst(0xC9);                   // cmp #$06
      { const v = c.fetchConst(0x06); c.cmp(c.a, v); }
      c.edge();
      taken = c.c === 1;
      branch(c, 0xB0, 0x05, taken, 0xEE);   // bcs IsBomber
      if (!taken) {
        c.fetchConst(0xEE);                 // inc heli_ctr
        absInc(c, 0x6429);
        c.edge();
        taken = c.c === 0;                  // bcc NowInactive (INC keeps C=0: always)
        branch(c, 0x90, 0x03, taken, 0xEE);
      } else {                              // @IsBomber
        c.fetchConst(0xEE);                 // inc bomber_ctr
        absInc(c, 0x42D5);
        c.edge();
      }
    }
    /* @NowInactive_62BA: rebuild old/new bitmap pointers via type and x_lo */
    c.fetchConst(0xA8);                     // tay (Y = status)
    { c.readConst(c.pc, 0xB9); c.y = c.a; c.nz(c.y); }
    c.edge();
    c.fetchConst(0xB9);                     // lda flier_addrs_lo,y
    { const v = absYRead(c, 0x641F); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta $7B
    zpWrite(c, 0x7B, c.a);
    c.edge();
    c.fetchConst(0xB9);                     // lda flier_addrs_hi,y
    { const v = absYRead(c, 0x6420); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta $7C
    zpWrite(c, 0x7C, c.a);
    c.edge();
    c.fetchConst(0xBC);                     // ldy flier_old_x_lo,x
    { const v = absXRead(c, 0x4348); c.y = v; c.nz(v); }
    c.edge();
    c.fetchConst(0xB9);                     // lda flier_bmp_off,y
    { const v = absYRead(c, 0x6418); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x18);                     // clc
    { c.readConst(c.pc, 0x65); c.c = 0; }
    c.edge();
    c.fetchConst(0x65);                     // adc $76
    { const v = zpRead(c, 0x76); c.adc(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta $76
    zpWrite(c, 0x76, c.a);
    c.edge();
    taken = c.c === 0;
    branch(c, 0x90, 0x02, taken, 0xE6);     // bcc NoInc
    if (!taken) {
      c.fetchConst(0xE6);                   // inc $77
      zpInc(c, 0x77);
      c.edge();
    }
    c.fetchConst(0xBC);                     // ldy flier_x_lo,x
    { const v = absXRead(c, 0x434C); c.y = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x98);                     // tya
    { c.readConst(c.pc, 0x9D); c.a = c.y; c.nz(c.a); }
    c.edge();
    c.fetchConst(0x9D);                     // sta flier_old_x_lo,x
    absXWrite(c, 0x4348, c.a);
    c.edge();
    c.fetchConst(0xB9);                     // lda flier_bmp_off,y
    { const v = absYRead(c, 0x6418); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x18);                     // clc
    { c.readConst(c.pc, 0x65); c.c = 0; }
    c.edge();
    c.fetchConst(0x65);                     // adc $7B
    { const v = zpRead(c, 0x7B); c.adc(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta $7B
    zpWrite(c, 0x7B, c.a);
    c.edge();
    taken = c.c === 0;
    branch(c, 0x90, 0x02, taken, 0xE6);     // bcc NoInc
    if (!taken) {
      c.fetchConst(0xE6);                   // inc $7C
      zpInc(c, 0x7C);
      c.edge();
    }
    c.fetchConst(0xBD);                     // lda flier_old_y,x
    { const v = absXRead(c, 0x4346); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta $7E (old row index)
    zpWrite(c, 0x7E, c.a);
    c.edge();
    c.fetchConst(0xBD);                     // lda flier_y,x
    { const v = absXRead(c, 0x434A); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x9D);                     // sta flier_old_y,x
    absXWrite(c, 0x4346, c.a);
    c.edge();
    c.fetchConst(0x85);                     // sta $7F (new row index)
    zpWrite(c, 0x7F, c.a);
    c.edge();
    c.fetchConst(0xBD);                     // lda flier_old_x_hi,x
    { const v = absXRead(c, 0x4347); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta $80 (old column)
    zpWrite(c, 0x80, c.a);
    c.edge();
    c.fetchConst(0xBD);                     // lda flier_x_hi,x
    { const v = absXRead(c, 0x434B); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x9D);                     // sta flier_old_x_hi,x
    absXWrite(c, 0x4347, c.a);
    c.edge();
    c.fetchConst(0x85);                     // sta $81 (new column)
    zpWrite(c, 0x81, c.a);
    c.edge();
    jsrPush(c, 0x68, 0x63);                 // jsr erase_draw_flier
    functions[0x6368](c);                   // in-domain hand-written impl
    if (c.pc !== 0x6304) return;
    c.fetchConst(0xA6);                     // ldx $7D
    { const v = zpRead(c, 0x7D); c.x = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x18);                     // clc
    { c.readConst(c.pc, 0xBD); c.c = 0; }
    c.edge();
    c.fetchConst(0xBD);                     // lda flier_x_vel,x
    { const v = absXRead(c, 0x434D); c.a = v; c.nz(v); }
    c.edge();
    taken = c.n === 1;
    branch(c, 0x30, 0x0F, taken, 0x7D);     // bmi Leftward
    if (!taken) {                           // rightward
      c.fetchConst(0x7D);                   // adc flier_x_lo,x
      { const v = absXRead(c, 0x434C); c.adc(v); }
      c.edge();
      c.fetchConst(0xC9);                   // cmp #$07
      { const v = c.fetchConst(0x07); c.cmp(c.a, v); }
      c.edge();
      taken = c.c === 0;
      branch(c, 0x90, 0x13, taken, 0xFE);   // bcc Comm
      if (!taken) {
        c.fetchConst(0xFE);                 // inc flier_x_hi,x
        { const elo = c.fetchConst(0x4B), ehi = c.fetchConst(0x43);
          const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xFFFF;
          c.read((eb & 0xFF00) | (ea & 0xFF));
          const v0 = c.read(ea); c.write(ea, v0);
          const v = (v0 + 1) & 0xFF; c.nz(v); c.write(ea, v); }
        c.edge();
        c.fetchConst(0xE9);                 // sbc #$07
        { const v = c.fetchConst(0x07); c.sbc(v); }
        c.edge();
        c.fetchConst(0x4C);                 // jmp Comm
        { c.fetchConst(0x26); c.fetchConst(0x63); c.pc = 0x6326; }
        c.edge();
      }
    } else {                                // @Leftward_631B
      c.fetchConst(0x7D);                   // adc flier_x_lo,x
      { const v = absXRead(c, 0x434C); c.adc(v); }
      c.edge();
      taken = c.n === 0;
      branch(c, 0x10, 0x06, taken, 0xDE);   // bpl Comm
      if (!taken) {
        c.fetchConst(0xDE);                 // dec flier_x_hi,x
        { const elo = c.fetchConst(0x4B), ehi = c.fetchConst(0x43);
          const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xFFFF;
          c.read((eb & 0xFF00) | (ea & 0xFF));
          const v0 = c.read(ea); c.write(ea, v0);
          const v = (v0 - 1) & 0xFF; c.nz(v); c.write(ea, v); }
        c.edge();
        c.fetchConst(0x18);                 // clc
        { c.readConst(c.pc, 0x69); c.c = 0; }
        c.edge();
        c.fetchConst(0x69);                 // adc #$07
        { const v = c.fetchConst(0x07); c.adc(v); }
        c.edge();
      }
    }
    /* @Comm_6326 */
    c.fetchConst(0x9D);                     // sta flier_x_lo,x
    absXWrite(c, 0x434C, c.a);
    c.edge();
    c.fetchConst(0xBD);                     // lda flier_x_hi,x
    { const v = absXRead(c, 0x434B); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0xC9);                     // cmp #$2B (right screen edge)
    { const v = c.fetchConst(0x2B); c.cmp(c.a, v); }
    c.edge();
    taken = c.c === 0;
    branch(c, 0x90, 0x09, taken, 0xC9);     // bcc UpdateY
    if (!taken) {
      c.fetchConst(0xC9);                   // cmp #$FD (left screen edge)
      { const v = c.fetchConst(0xFD); c.cmp(c.a, v); }
      c.edge();
      taken = c.c === 1;
      branch(c, 0xB0, 0x05, taken, 0xA9);   // bcs UpdateY
      if (!taken) {                         // off-screen: kill the flier
        c.fetchConst(0xA9);                 // lda #$00
        { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x9D);                 // sta flier_status,x
        absXWrite(c, 0x4349, c.a);
        c.edge();
      }
    }
    /* @UpdateY_6339 */
    c.fetchConst(0xBD);                     // lda flier_y,x
    { const v = absXRead(c, 0x434A); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x18);                     // clc
    { c.readConst(c.pc, 0x7D); c.c = 0; }
    c.edge();
    c.fetchConst(0x7D);                     // adc flier_y_vel,x
    { const v = absXRead(c, 0x434E); c.adc(v); }
    c.edge();
    c.fetchConst(0x9D);                     // sta flier_y,x
    absXWrite(c, 0x434A, c.a);
    c.edge();
    c.fetchConst(0x8A);                     // txa
    { c.readConst(c.pc, 0x18); c.a = c.x; c.nz(c.a); }
    c.edge();
    c.fetchConst(0x18);                     // clc
    { c.readConst(c.pc, 0x69); c.c = 0; }
    c.edge();
    c.fetchConst(0x69);                     // adc #$0A (next record)
    { const v = c.fetchConst(0x0A); c.adc(v); }
    c.edge();
    c.fetchConst(0xAA);                     // tax
    { c.readConst(c.pc, 0xC9); c.x = c.a; c.nz(c.x); }
    c.edge();
    c.fetchConst(0xC9);                     // cmp #$28
    { const v = c.fetchConst(0x28); c.cmp(c.a, v); }
    c.edge();
    taken = c.c === 1;
    branch(c, 0xB0, 0x03, taken, 0xAD);     // bcs HeliSound
    if (!taken) {
      c.fetchConst(0x4C);                   // jmp Loop
      { c.fetchConst(0x92); c.fetchConst(0x62); c.pc = 0x6292; }
      c.edge();
      continue;
    }
    /* @HeliSound_634F: rotor tone, #$23-4*ctr toggles of the speaker */
    c.fetchConst(0xAD);                     // lda heli_ctr
    { const v = absRead(c, 0x6429); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x0A);                     // asl a
    { c.readConst(c.pc, 0x0A); c.a = c.asl(c.a); }
    c.edge();
    c.fetchConst(0x0A);                     // asl a
    { c.readConst(c.pc, 0x8D); c.a = c.asl(c.a); }
    c.edge();
    c.fetchConst(0x8D);                     // sta heli_ctr
    absWrite(c, 0x6429, c.a);
    c.edge();
    taken = c.z === 1;
    branch(c, 0xF0, 0x0E, taken, 0xA9);     // beq Return
    if (taken) { doRts(c, 0x60); return; }
    c.fetchConst(0xA9);                     // lda #$23
    { const v = c.fetchConst(0x23); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x38);                     // sec
    { c.readConst(c.pc, 0xED); c.c = 1; }
    c.edge();
    c.fetchConst(0xED);                     // sbc heli_ctr
    { const elo = c.fetchConst(0x29), ehi = c.fetchConst(0x64);
      const v = c.read((ehi << 8) | elo); c.sbc(v); }
    c.edge();
    c.fetchConst(0xA8);                     // tay
    { c.readConst(c.pc, 0x2C); c.y = c.a; c.nz(c.y); }
    c.edge();
    for (;;) {                              // @ToneLoop_6360
      c.fetchConst(0x2C);                   // bit $C030 (SPKR toggle)
      { const elo = c.fetchConst(0x30), ehi = c.fetchConst(0xC0);
        const v = c.read((ehi << 8) | elo);
        c.v = (v >> 6) & 1; c.z = (v & c.a) ? 0 : 1; c.n = v >> 7; }
      c.edge();
      c.fetchConst(0xEA);                   // nop
      { c.readConst(c.pc, 0x88); }
      c.edge();
      c.fetchConst(0x88);                   // dey
      { c.readConst(c.pc, 0xD0); c.y = (c.y - 1) & 0xFF; c.nz(c.y); }
      c.edge();
      taken = c.z === 0;
      branch(c, 0xD0, 0xF9, taken, 0x60);   // bne @ToneLoop_6360
      if (!taken) break;
    }
    doRts(c, 0x60);                         // rts
    return;
  }
}

const routines = [
  { name: "try_create_flier", entry: 0x619a, spans: [[0x619a, 0x6277]],
    doc: "Spawn a helicopter/bomber in a free flier slot." },
  { name: "update_fliers", entry: 0x628a, spans: [[0x628a, 0x6368]], impl: updateFliersImpl,
    doc: "Move fliers, update bomber counters, emit heli sound (hand-written JS)." },
  { name: "erase_draw_flier", entry: 0x6368, spans: [[0x6368, 0x6418]], impl: eraseDrawFlierImpl,
    doc: "XOR-erase old flier bitmap and draw the new one (hand-written JS)." },
  { name: "test_flier_shot", entry: 0x688a, spans: [[0x688a, 0x6923]], impl: testFlierShotImpl,
    doc: "Test a shell against flier sprite masks (hand-written JS)." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("flier", routines, functions, gen);
