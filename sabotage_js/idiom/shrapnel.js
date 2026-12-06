"use strict";
const { makeShell, makeImpl, doRts, branch, zpRead, zpWrite, zpInc, zpXRead, absRead, absWrite, absXRead, absXWrite, absYRead, indYRead, indYWrite, makeDomain } = require("./shell.js");
const { jsrPush, increaseScoreImpl } = require("./score.js");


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


/* Micro-emitters for test_shrp_hit_para (house style: exact bus pattern, then
 * close the cycle edge; dummies are the real sequential ROM bytes). */
function ldxZp(c, zp) {
  c.fetchConst(0xA6);
  { const v = zpRead(c, zp); c.x = v; c.nz(v); }
  c.edge();
}
function stxZp(c, zp) {
  c.fetchConst(0x86);
  { const ea = c.fetchConst(zp); c.write(ea, c.x); }
  c.edge();
}
function ldaZp(c, zp) {
  c.fetchConst(0xA5);
  { const v = zpRead(c, zp); c.a = v; c.nz(v); }
  c.edge();
}
function staZp(c, zp) {
  c.fetchConst(0x85);
  { const ea = c.fetchConst(zp); c.write(ea, c.a); }
  c.edge();
}
function ldaAbsX(c, base) {
  c.fetchConst(0xBD);
  { const v = absXRead(c, base); c.a = v; c.nz(v); }
  c.edge();
}
function ldyAbsX(c, base) {
  c.fetchConst(0xBC);
  { const v = absXRead(c, base); c.y = v; c.nz(v); }
  c.edge();
}
function staAbsX(c, base) {
  c.fetchConst(0x9D);
  absXWrite(c, base, c.a);
  c.edge();
}
function sbcZp(c, zp) {
  c.fetchConst(0xE5);
  { const v = zpRead(c, zp); c.sbc(v); }
  c.edge();
}
function sbcAbsX(c, base) {
  c.fetchConst(0xFD);
  { const v = absXRead(c, base); c.sbc(v); }
  c.edge();
}
function andAbsY(c, base) {
  c.fetchConst(0x39);
  { const v = absYRead(c, base); c.a &= v; c.nz(c.a); }
  c.edge();
}
function ldaZpX(c, zp) {
  c.fetchConst(0xB5);
  { const v = zpXRead(c, zp); c.a = v; c.nz(v); }
  c.edge();
}
function adcZp(c, zp) {
  c.fetchConst(0x65);
  { const v = zpRead(c, zp); c.adc(v); }
  c.edge();
}
function adcImm(c, v0) {
  c.fetchConst(0x69);
  { const v = c.fetchConst(v0); c.adc(v); }
  c.edge();
}
function cmpImm(c, v0) {
  c.fetchConst(0xC9);
  { const v = c.fetchConst(v0); c.cmp(c.a, v); }
  c.edge();
}
function cpxImm(c, v0) {
  c.fetchConst(0xE0);
  { const v = c.fetchConst(v0); c.cmp(c.x, v); }
  c.edge();
}
function cpyImm(c, v0) {
  c.fetchConst(0xC0);
  { const v = c.fetchConst(v0); c.cmp(c.y, v); }
  c.edge();
}
function ldaImm(c, v0) {
  c.fetchConst(0xA9);
  { const v = c.fetchConst(v0); c.a = v; c.nz(v); }
  c.edge();
}
function ldxImm(c, v0) {
  c.fetchConst(0xA2);
  { const v = c.fetchConst(v0); c.x = v; c.nz(v); }
  c.edge();
}
function ldyImm(c, v0) {
  c.fetchConst(0xA0);
  { const v = c.fetchConst(v0); c.y = v; c.nz(v); }
  c.edge();
}
function eorImm(c, v0, dummy) {
  c.fetchConst(0x49);
  { const v = c.fetchConst(v0); c.a ^= v; c.nz(c.a); }
  c.edge();
}
function sec(c, dummy) {
  c.fetchConst(0x38);
  { c.readConst(c.pc, dummy); c.c = 1; }
  c.edge();
}
function clc(c, dummy) {
  c.fetchConst(0x18);
  { c.readConst(c.pc, dummy); c.c = 0; }
  c.edge();
}
function inx(c, dummy) {
  c.fetchConst(0xE8);
  { c.readConst(c.pc, dummy); c.x = (c.x + 1) & 0xFF; c.nz(c.x); }
  c.edge();
}
function iny(c, dummy) {
  c.fetchConst(0xC8);
  { c.readConst(c.pc, dummy); c.y = (c.y + 1) & 0xFF; c.nz(c.y); }
  c.edge();
}
function tax(c, dummy) {
  c.fetchConst(0xAA);
  { c.readConst(c.pc, dummy); c.x = c.a; c.nz(c.x); }
  c.edge();
}
function txa(c, dummy) {
  c.fetchConst(0x8A);
  { c.readConst(c.pc, dummy); c.a = c.x; c.nz(c.a); }
  c.edge();
}
function tay(c, dummy) {
  c.fetchConst(0xA8);
  { c.readConst(c.pc, dummy); c.y = c.a; c.nz(c.y); }
  c.edge();
}
function aslA(c, dummy) {
  c.fetchConst(0x0A);
  { c.readConst(c.pc, dummy); c.a = c.asl(c.a); }
  c.edge();
}
function pha(c, dummy) {
  c.fetchConst(0x48);
  { c.readConst(c.pc, dummy); c.push(c.a); }
  c.edge();
}
function jmpAbs(c, target) {
  c.fetchConst(0x4C);
  c.fetchConst(target & 0xFF);
  c.fetchConst(target >> 8);
  c.pc = target;
  c.edge();
}

function andImm(c, v0) {
  c.fetchConst(0x29);
  { const v = c.fetchConst(v0); c.a &= v; c.nz(c.a); }
  c.edge();
}
function andIndY(c, zp) {
  c.fetchConst(0x31);
  { const v = indYRead(c, zp); c.a &= v; c.nz(c.a); }
  c.edge();
}
function ldyZp(c, zp) {
  c.fetchConst(0xA4);
  { const v = zpRead(c, zp); c.y = v; c.nz(v); }
  c.edge();
}
function tya(c, dummy) {
  c.fetchConst(0x98);
  { c.readConst(c.pc, dummy); c.a = c.y; c.nz(c.a); }
  c.edge();
}
function lsrA(c, dummy) {
  c.fetchConst(0x4A);
  { c.readConst(c.pc, dummy); c.a = c.lsr(c.a); }
  c.edge();
}
function incZp(c, zp) {
  c.fetchConst(0xE6);
  zpInc(c, zp);
  c.edge();
}
function ldaAbsY(c, base) {
  c.fetchConst(0xB9);
  { const v = absYRead(c, base); c.a = v; c.nz(v); }
  c.edge();
}

/* $5491-$5552 test_shrp_hit_para: test the current shrapnel fragment
 * ($84/$87 scratch) against every live parachute slot.  Overlap resolution
 * shifts the 2x5 fragment window and ANDs it against the para image mask
 * $60AE,Y; a clash below row 4 pops the chute (status $FF, +0 pts), a body
 * hit clears the slot and scores +2, then six shrapnel spawn params are
 * pushed and add_shrapnel is called.  Hand-written through the JSR push at
 * $553B: add_shrapnel is still a span shell (cannot be inlined without
 * losing the RTS continuation), so its dispatch and the tail $553E-$5552
 * (re-arm $83/$86 + JSR $5402 + CLC/RTS) continue as compiled stubs. */
function testShrpHitParaImpl(c) {
  ldxZp(c, 0x85);                           // ldx shrap_index
  ldaAbsX(c, 0x587A);                       // lda shrp_y,x
  staZp(c, 0x84);                           // sta $84
  ldaAbsX(c, 0x585E);                       // lda shrp_xhi,x
  staZp(c, 0x87);                           // sta $87
  ldxImm(c, 0x00);                          // ldx #$00
  for (;;) {                                // @TestShrpHitPara_Loop_549F: para slots
    stxZp(c, 0x88);                         // stx $88 (slot index)
    ldyAbsX(c, 0x436D);                     // ldy para_status,x
    let taken = c.z === 1;
    branch(c, 0xF0, 0x53, taken, 0xBC);     // beq Next
    if (taken) { if (paraNext(c)) return; else continue; }
    ldyAbsX(c, 0x436E);                     // ldy para_old_status,x
    taken = c.z === 1;
    branch(c, 0xF0, 0x4E, taken, 0x38);     // beq Next
    if (taken) { if (paraNext(c)) return; else continue; }
    sec(c, 0xBD);                           // sec
    ldaAbsX(c, 0x436F);                     // lda para_xpos,x
    sbcZp(c, 0x87);                         // sbc $87
    cmpImm(c, 0x02);                        // cmp #$02
    taken = c.c === 1;
    branch(c, 0xB0, 0x44, taken, 0x85);     // bcs Next
    if (taken) { if (paraNext(c)) return; else continue; }
    staZp(c, 0x87);                         // sta $87 (dx window)
    ldaZp(c, 0x84);                         // lda $84
    sec(c, 0xFD);                           // sec
    sbcAbsX(c, 0x4371);                     // sbc para_old_ypos,x
    cpyImm(c, 0x00);                        // cpy #$00 (chute flag in Y sign)
    taken = c.n === 0;
    branch(c, 0x10, 0x06, taken, 0xC9);     // bpl HasChute
    let overlap = false, next = false;
    if (taken) {                            // @HasChute
      cmpImm(c, 0xFC);                      // cmp #$FC
      taken = c.c === 1;
      branch(c, 0xB0, 0x04, taken, 0xC9);   // bcs Overlap
      if (taken) overlap = true;
      else {
        cmpImm(c, 0x0A);                    // cmp #$0A
        taken = c.c === 1;
        branch(c, 0xB0, 0x2A, taken, 0xC9); // bcs Next
        if (taken) next = true; else overlap = true;
      }
    } else {
      cmpImm(c, 0x0A);                      // cmp #$0A
      taken = c.c === 0;
      branch(c, 0x90, 0x0A, taken, 0xB0);   // bcc Overlap
      if (taken) overlap = true;
      else {
        taken = c.c === 1;                  // bcs Next (C=1 after bcc not-taken)
        branch(c, 0xB0, 0x32, taken, 0xC9);
        if (taken) next = true; else overlap = true;
      }
    }
    if (next) { if (paraNext(c)) return; else continue; }
    /* @Overlap_54CF (overlap stays true also on fall-through) */
    cmpImm(c, 0x00);                        // cmp #$00
    taken = c.n === 1;
    branch(c, 0x30, 0x06, taken, 0xA8);     // bmi ParaBelow
    if (!taken) {
      tay(c, 0xA2);                         // tay (dy → Y)
      ldxImm(c, 0x00);                      // ldx #$00
      jmpAbs(c, 0x54E1);                    // jmp Comm
    } else {                                // @ParaBelow
      eorImm(c, 0xFF, 0x18);                // eor #$FF
      clc(c, 0x69);                         // clc
      adcImm(c, 0x01);                      // adc #$01
      tax(c, 0xA0);                         // tax (dy → X)
      ldyImm(c, 0x00);                      // ldy #$00
    }
    /* @Comm_54E1 */
    txa(c, 0x0A);                           // txa
    aslA(c, 0x18);                          // asl a
    clc(c, 0x65);                           // clc
    adcZp(c, 0x87);                         // adc $87
    tax(c, 0xB5);                           // tax
    let clash = false;
    for (;;) {                              // @Loop_54E7: 2x5 fragment window
      ldaZpX(c, 0x76);                      // lda $76,x
      andAbsY(c, 0x60AE);                   // and para_img,y
      taken = c.z === 0;
      branch(c, 0xD0, 0x16, taken, 0xC8);   // bne Clash
      if (taken) { clash = true; break; }
      iny(c, 0xC0);                         // iny
      cpyImm(c, 0x0A);                      // cpy #$0A
      taken = c.c === 1;
      branch(c, 0xB0, 0x06, taken, 0xE8);   // bcs Next
      if (taken) break;
      inx(c, 0xE8);                         // inx
      inx(c, 0xE0);                         // inx
      cpxImm(c, 0x0A);                      // cpx #$0A
      taken = c.c === 0;
      branch(c, 0x90, 0xEE, taken, 0xA5);   // bcc @Loop_54E7
      if (!taken) break;
    }
    if (clash) {                            // @Clash_5504
      ldxZp(c, 0x88);                       // ldx $88
      cpyImm(c, 0x04);                      // cpy #$04
      taken = c.c === 1;
      branch(c, 0xB0, 0x0A, taken, 0xA9);   // bcs BodyShot
      let popped = false;
      if (!taken) {
        ldaImm(c, 0xFF);                    // lda #$FF
        staAbsX(c, 0x436D);                 // sta para_status,x (chute popped)
        ldaImm(c, 0x01);                    // lda #$01
        jmpAbs(c, 0x5527);                  // jmp Explode
        popped = true;                      // skip the SkipZ score path
      } else {                              // @BodyShot
        ldaAbsX(c, 0x436D);                 // lda para_status,x
        taken = c.z === 1;
        branch(c, 0xF0, 0x05, taken, 0xA9); // beq SkipZ
        if (!taken) {
          ldaImm(c, 0x00);                  // lda #$00
          staAbsX(c, 0x436D);               // sta para_status,x
        }
      }
      if (!popped) {
        /* @SkipZ */
        ldaImm(c, 0x02);                    // lda #$02
        ldxImm(c, 0x00);                    // ldx #$00
        jsrPush(c, 0xB8, 0x5B);             // jsr increase_score
        increaseScoreImpl(c);               // (hand-written; RTS → $5525)
        if (c.pc !== 0x5525) return;
        ldaImm(c, 0x00);                    // lda #$00
      }
    } else {
      if (paraNext(c)) return;              // @Next_54F9 (window exhausted)
      continue;
    }
    /* @Explode_5527 */
    ldxZp(c, 0x88);                         // ldx $88
    pha(c, 0xBD);                           // pha (kind)
    ldaAbsX(c, 0x436F);                     // lda para_xpos,x
    pha(c, 0xA9);                           // pha
    ldaImm(c, 0x00);                        // lda #$00
    pha(c, 0xBD);                           // pha
    ldaAbsX(c, 0x4371);                     // lda para_old_ypos,x
    pha(c, 0xA9);                           // pha
    ldaImm(c, 0x00);                        // lda #$00
    pha(c, 0xA9);                           // pha
    ldaImm(c, 0x01);                        // lda #$01
    pha(c, 0x20);                           // pha
    jsrPush(c, 0x0E, 0x51);                 // jsr add_shrapnel (span shell, via dispatcher)
    return;                                 // tail $553E-$5552 continues as stubs
  }
}

/* @Next_54F9 advance: next para slot group (stride 5); returns true at RTS. */
function paraNext(c) {
  ldaZp(c, 0x88);                           // lda $88
  clc(c, 0x69);                             // clc
  adcImm(c, 0x05);                          // adc #$05
  tax(c, 0xE0);                             // tax
  cpxImm(c, 0x28);                          // cpx #$28
  const taken = c.c === 0;
  branch(c, 0x90, 0x9C, taken, 0x60);       // bcc @Loop_549F
  if (!taken) { doRts(c, 0x60); return true; } // rts (no clash on any slot)
  return false;
}

/* $5552-$5646 test_shrp_hit_flier: test the current shrapnel fragment
 * ($84/$87 scratch) against every live flier record.  X-overlap gate first
 * (dx<4 or dx==FF), then the dy window ($<0A or >=FC), then a 2-column
 * fragment window ANDed against the flier's CHR-derived bitmap through the
 * ($89) pointer; a clash clears the flier, pushes six add_shrapnel
 * arguments, scores +2 and re-arms $83/$86 before JSR $5402.  Hand-written
 * through the JSR $5402 at $5641: L_5402 and the CLC/RTS tail stay stubs. */
function testShrpHitFlierImpl(c) {
  ldxZp(c, 0x85);                           // ldx shrap_index
  ldaAbsX(c, 0x587A);                       // lda shrp_y,x
  staZp(c, 0x84);                           // sta $84
  ldaAbsX(c, 0x585E);                       // lda shrp_xhi,x
  staZp(c, 0x87);                           // sta $87
  ldxImm(c, 0x00);                          // ldx #$00
  for (;;) {                                // @FlierLoop_5560
    stxZp(c, 0x88);                         // stx $88 (record index)
    ldaAbsX(c, 0x4345);                     // lda flier_type,x
    let taken = c.z === 1;
    branch(c, 0xF0, 0x05, taken, 0xBD);     // beq NotActive
    let active = !taken;
    if (!taken) {
      ldaAbsX(c, 0x4349);                   // lda flier_status,x
      taken = c.z === 0;
      branch(c, 0xD0, 0x03, taken, 0x4C);   // bne Active
      active = taken;
    }
    if (!active) { if (flierNextViaJmp(c)) return; else continue; }
    sec(c, 0xA5);                           // sec
    ldaZp(c, 0x87);                         // lda $87
    sbcAbsX(c, 0x4347);                     // sbc flier_old_x_hi,x
    cmpImm(c, 0x04);                        // cmp #$04
    let xok = false;
    taken = c.c === 0;
    branch(c, 0x90, 0x07, taken, 0xC9);     // bcc XOverlap
    if (taken) xok = true;
    else {
      cmpImm(c, 0xFF);                      // cmp #$FF
      taken = c.z === 1;
      branch(c, 0xF0, 0x03, taken, 0x4C);   // beq XOverlap
      xok = taken;
    }
    if (!xok) { if (flierNextViaJmp(c)) return; else continue; }
    staZp(c, 0x8B);                         // sta $8B (dx window)
    ldaZp(c, 0x84);                         // lda $84
    sec(c, 0xFD);                           // sec
    sbcAbsX(c, 0x4346);                     // sbc flier_old_y,x
    cmpImm(c, 0x0A);                        // cmp #$0A
    let overlap = false;
    taken = c.c === 0;
    branch(c, 0x90, 0x04, taken, 0xC9);     // bcc Overlap
    if (taken) overlap = true;
    else {
      cmpImm(c, 0xFC);                      // cmp #$FC
      taken = c.c === 0;
      branch(c, 0x90, 0x6D, taken, 0xC9);   // bcc NextFlier
      if (taken) { if (flierNext(c)) return; else continue; }
      overlap = true;
    }
    /* @Overlap_5590: dy in A */
    cmpImm(c, 0x00);                        // cmp #$00
    taken = c.n === 1;
    branch(c, 0x30, 0x06, taken, 0xA8);     // bmi FlierBelow
    if (!taken) {
      tay(c, 0xA2);                         // tay (dy \u2192 Y)
      ldxImm(c, 0x00);                      // ldx #$00
      jmpAbs(c, 0x55A2);                    // jmp Comm
    } else {                                // @FlierBelow
      eorImm(c, 0xFF);                      // eor #$FF
      clc(c, 0x69);                         // clc
      adcImm(c, 0x01);                      // adc #$01
      tax(c, 0xA0);                         // tax (dy \u2192 X)
      ldyImm(c, 0x00);                      // ldy #$00
    }
    /* @Comm_55A2: window base = (2*dy)*5-ish via $8B, column offset via $8C */
    txa(c, 0x0A);                           // txa
    aslA(c, 0x85);                          // asl a
    staZp(c, 0x8C);                         // sta $8C
    tya(c, 0x0A);                           // tya
    aslA(c, 0x85);                          // asl a
    staZp(c, 0x82);                         // sta $82
    aslA(c, 0x0A);                          // asl a
    aslA(c, 0x65);                          // asl a
    adcZp(c, 0x82);                         // adc $82
    adcZp(c, 0x8B);                         // adc $8B
    staZp(c, 0x8B);                         // sta $8B
    ldxZp(c, 0x88);                         // ldx $88
    ldaAbsX(c, 0x4345);                     // lda flier_type,x
    tay(c, 0xB9);                           // tay
    ldaAbsY(c, 0x641F);                     // lda flier_addrs_lo,y
    staZp(c, 0x89);                         // sta $89
    ldaAbsY(c, 0x6420);                     // lda flier_addrs_hi,y
    staZp(c, 0x8A);                         // sta $8A
    ldyAbsX(c, 0x4348);                     // ldy flier_old_x_lo,x
    ldaAbsY(c, 0x6418);                     // lda flier_bmp_off,y
    clc(c, 0x65);                           // clc
    adcZp(c, 0x89);                         // adc $89
    staZp(c, 0x89);                         // sta $89
    taken = c.c === 0;
    branch(c, 0x90, 0x02, taken, 0xE6);     // bcc NoInc
    if (!taken) incZp(c, 0x8A);             // inc $8A
    /* @NoInc_55D1 */
    ldxZp(c, 0x8C);                         // ldx $8C
    ldyZp(c, 0x8B);                         // ldy $8B
    let clash = false, nextFlier = false;
    for (;;) {                              // @Loop_55D5
      ldaZp(c, 0x8B);                       // lda $8B
      taken = c.n === 1;
      branch(c, 0x30, 0x08, taken, 0xB5);   // bmi SkipNeg
      if (!taken) {
        ldaZpX(c, 0x76);                    // lda $76,x
        andImm(c, 0x7F);                    // and #$7F
        andIndY(c, 0x89);                   // and ($89),y
        taken = c.z === 0;
        branch(c, 0xD0, 0x2A, taken, 0xC8); // bne Clash
        if (taken) { clash = true; break; }
      }
      /* @SkipNeg_55E1 */
      iny(c, 0xE8);                         // iny
      inx(c, 0xA5);                         // inx
      ldaZp(c, 0x8B);                       // lda $8B
      cmpImm(c, 0x03);                      // cmp #$03
      taken = c.z === 1;
      branch(c, 0xF0, 0x08, taken, 0xB5);   // beq NoChk2
      if (!taken) {
        ldaZpX(c, 0x76);                    // lda $76,x
        andImm(c, 0x7F);                    // and #$7F
        andIndY(c, 0x89);                   // and ($89),y
        taken = c.z === 0;
        branch(c, 0xD0, 0x1A, taken, 0xC8); // bne Clash
        if (taken) { clash = true; break; }
      }
      /* @NoChk2_55F1 */
      iny(c, 0xC8);                         // iny
      iny(c, 0xC8);                         // iny
      iny(c, 0xE8);                         // iny
      inx(c, 0xC0);                         // inx
      cpyImm(c, 0x28);                      // cpy #$28
      taken = c.c === 1;
      branch(c, 0xB0, 0x04, taken, 0xE0);   // bcs NextFlier
      if (taken) { nextFlier = true; break; }
      cpxImm(c, 0x0A);                      // cpx #$0A
      taken = c.c === 0;
      branch(c, 0x90, 0xD8, taken, 0xA5);   // bcc @Loop_55D5
      if (!taken) { nextFlier = true; break; }
    }
    if (!clash) { if (flierNext(c)) return; else continue; }
    /* @Clash_560B */
    ldxZp(c, 0x88);                         // ldx $88
    ldaImm(c, 0x00);                        // lda #$00
    staAbsX(c, 0x4349);                     // sta flier_status,x
    ldaImm(c, 0x02);                        // lda #$02
    pha(c, 0xBD);                           // pha (kind)
    ldaAbsX(c, 0x4347);                     // lda flier_old_x_hi,x
    pha(c, 0xBD);                           // pha
    ldaAbsX(c, 0x4348);                     // lda flier_old_x_lo,x
    pha(c, 0xBD);                           // pha
    ldaAbsX(c, 0x4346);                     // lda flier_old_y,x
    pha(c, 0xBD);                           // pha
    ldaAbsX(c, 0x434D);                     // lda flier_x_vel,x
    pha(c, 0xA9);                           // pha
    ldaImm(c, 0x00);                        // lda #$00
    pha(c, 0x20);                           // pha
    jsrPush(c, 0x0E, 0x51);                 // jsr add_shrapnel
    functions[0x510e](c);                   // span shell; RTS leaves pc=$562B
    if (c.pc !== 0x562B) return;
    ldaImm(c, 0x05);                        // lda #$05
    ldxImm(c, 0x00);                        // ldx #$00
    jsrPush(c, 0xB8, 0x5B);                 // jsr increase_score
    increaseScoreImpl(c);                   // (hand-written; RTS \u2192 $5632)
    if (c.pc !== 0x5632) return;
    ldxZp(c, 0x85);                         // ldx shrap_index
    ldaAbsX(c, 0x5850);                     // lda shrp_xlo_x8,x
    lsrA(c, 0x4A);                          // lsr a
    lsrA(c, 0x4A);                          // lsr a
    lsrA(c, 0x85);                          // lsr a
    staZp(c, 0x83);                         // sta $83
    ldaAbsX(c, 0x5896);                     // lda shrp_status,x
    staZp(c, 0x86);                         // sta $86
    jsrPush(c, 0x02, 0x54);                 // jsr L_5402 (dispatcher continues; RTS \u2192 $5644)
    return;                                 // tail $5644-$5645 CLC/RTS stays a stub
  }
}

/* @NextFlier_55FD advance: next flier record (stride 10); true at RTS. */
function flierNext(c) {
  ldaZp(c, 0x88);                           // lda $88
  clc(c, 0x69);                             // clc
  adcImm(c, 0x0A);                          // adc #$0A
  tax(c, 0xE0);                             // tax
  cpxImm(c, 0x28);                          // cpx #$28
  const taken = c.c === 1;
  branch(c, 0xB0, 0x03, taken, 0x4C);       // bcs Return
  if (!taken) { jmpAbs(c, 0x5560); return false; } // jmp FlierLoop
  doRts(c, 0x60);                           // rts
  return true;
}

/* NotActive/JMP entries reach @NextFlier only through an explicit JMP $55FD. */
function flierNextViaJmp(c) {
  jmpAbs(c, 0x55FD);                        // jmp NextFlier
  return flierNext(c);
}


function callChain(c, retAddr) {
  for (let guard = 0; guard < 65536; guard++) {
    if (c.crashed || c.pendingNmi || c.pendingIrq) return;
    if (c.blockStop && c.blockStop()) return;
    if (c.pc === retAddr) return;
    const fn = c.compiled[c.pc];
    if (fn) fn(c); else c.step();
  }
}
function ldaAbs(c, base) { c.fetchConst(0xAD); const v = absRead(c, base); c.a = v; c.nz(v); c.edge(); }
function staAbs(c, base) { c.fetchConst(0x8D); absWrite(c, base, c.a); c.edge(); }
function ldyAbs(c, base) { c.fetchConst(0xAC); const v = absRead(c, base); c.y = v; c.nz(v); c.edge(); }
function ldxAbs(c, base) { c.fetchConst(0xAE); const v = absRead(c, base); c.x = v; c.nz(v); c.edge(); }
function adcAbsX(c, base) { c.fetchConst(0x7D); c.adc(absXRead(c, base)); c.edge(); }
function sbcImm(c, v0) { c.fetchConst(0xE9); c.sbc(c.fetchConst(v0)); c.edge(); }
function incAbsX(c, base) {                    // INC abs,X ($FE): X-indexed, dummy read always
  c.fetchConst(0xFE);
  const elo = c.fetchConst(base & 0xFF), ehi = c.fetchConst(base >> 8);
  const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xFFFF;
  c.read((eb & 0xFF00) | (ea & 0xFF));
  const v0 = c.read(ea); c.write(ea, v0);
  const v = (v0 + 1) & 0xFF; c.nz(v); c.write(ea, v);
  c.edge();
}
function decAbsX(c, base) {                    // DEC abs,X ($DE)
  c.fetchConst(0xDE);
  const elo = c.fetchConst(base & 0xFF), ehi = c.fetchConst(base >> 8);
  const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xFFFF;
  c.read((eb & 0xFF00) | (ea & 0xFF));
  const v0 = c.read(ea); c.write(ea, v0);
  const v = (v0 - 1) & 0xFF; c.nz(v); c.write(ea, v);
  c.edge();
}
function rorA(c, dummy) { c.fetchConst(0x6A); c.readConst(c.pc, dummy); c.a = c.ror(c.a); c.edge(); }
function php(c, dummy) { c.fetchConst(0x08); c.readConst(c.pc, dummy); c.push(c.status | 0x30); c.edge(); }
function plp(c, dummy) {
  c.fetchConst(0x28); c.readConst(c.pc, dummy);
  c.read(0x100 | c.sp); c.setFlagsFromStack(c.pull()); c.edge();
}

/* $52EE-$5401: two passes over the 14 shrapnel fragments.  Pass 1 redraws the
 * OLD frame from the *_old_* mirrors (XOR erase semantics); pass 2 advances
 * the RNG LCG (with the 6502's live carry chain — entry C is 1 on the first
 * pass, 0 on re-entry; reproduced, not normalized), probes collisions
 * (L_5460 ground/entity, para, flier), copies new state into the old mirrors,
 * then integrates x with the $38-base wrap and the PHP/ROR/PLP
 * sign-preserving yvel>>3 gravity shift.  Hand-written with full bus-access
 * and cycle fidelity. */
function updateShrapnelImpl(c) {
  ldxImm(c, 0x00);                            // $52EE
  stxZp(c, 0x85);                             // $52F0
  for (;;) {                                  // $52F2 pass 1 (old frame)
    ldaAbsX(c, 0x58B2);                       // shrp_old_xlo_x8 >>3
    lsrA(c, 0x4A); lsrA(c, 0x4A); lsrA(c, 0x85);
    staZp(c, 0x83);
    ldaAbsX(c, 0x58DC);                       // shrp_old_status
    staZp(c, 0x86);
    jsrPush(c, 0x02, 0x54); callChain(c, 0x5302);    // $52FF L_5402 bg save
    if (c.pc !== 0x5302) return;
    ldxZp(c, 0x85);
    ldyAbsX(c, 0x58C0);                       // old_xhi → Y
    ldaAbsX(c, 0x58EA);                       // old_color
    staZp(c, 0x8F);
    ldaAbsX(c, 0x58CE);                       // old_y → X
    tax(c, 0x20);
    jsrPush(c, 0x20, 0x54); callChain(c, 0x5313);    // draw_shrap_frag
    if (c.pc !== 0x5313) return;
    incZp(c, 0x85);                           // $5313
    ldxZp(c, 0x85);
    cpxImm(c, 0x0E);
    const more1 = c.c === 0;
    branch(c, 0x90, 0xD7, more1, 0xA2);       // $5319 bcc pass-1 loop
    if (!more1) break;
  }
  ldxImm(c, 0x00);                            // $531B (C=1 from CPX, live)
  for (;;) {                                  // $531D pass 2
    stxZp(c, 0x85);
    ldaAbs(c, 0x42E4);                        // $531F RNG LCG (live C in)
    adcImm(c, 0xCB);
    staAbs(c, 0x42E4);
    ldaAbs(c, 0x42E5);
    adcImm(c, 0x39);
    staAbs(c, 0x42E5);
    ldxZp(c, 0x85);
    ldaAbsX(c, 0x5850);                       // shrp_xlo_x8 >>3
    lsrA(c, 0x4A); lsrA(c, 0x4A); lsrA(c, 0x85);
    staZp(c, 0x83);
    ldaAbsX(c, 0x5896);                       // shrp_status
    staZp(c, 0x86);
    jsrPush(c, 0x02, 0x54); callChain(c, 0x5341);    // L_5402
    if (c.pc !== 0x5341) return;
    ldxZp(c, 0x85);
    ldyAbsX(c, 0x585E);                       // xhi → Y
    ldaAbsX(c, 0x587A);                       // y → X
    tax(c, 0x20);
    jsrPush(c, 0x60, 0x54); callChain(c, 0x534D);    // $534A L_5460 collide probe
    if (c.pc !== 0x534D) return;
    const noColl = c.c === 1;
    branch(c, 0xB0, 0x13, noColl, 0xA6);      // $534D bcs NoColl
    if (!noColl) {
      ldxZp(c, 0x85);
      ldaAbsX(c, 0x5896);
      cmpImm(c, 0x03);                        // $5354 only status>=3 hit tests
      const skip = c.c === 0;
      branch(c, 0x90, 0x0A, skip, 0x20);
      if (!skip) {
        jsrPush(c, 0x91, 0x54); callChain(c, 0x535B); // test_shrp_hit_para
        if (c.pc !== 0x535B) return;
        const pMiss = c.c === 0;
        branch(c, 0x90, 0x05, pMiss, 0x20);   // $535B bcc NoColl
        if (!pMiss) {
          jsrPush(c, 0x52, 0x55); callChain(c, 0x5360); // test_shrp_hit_flier
          if (c.pc !== 0x5360) return;
          const fMiss = c.c === 0;
          branch(c, 0x90, 0x00, fMiss, 0xA6); // $5360 bcc NoColl (off 0)
        }
      }
    }
    ldxZp(c, 0x85);                           // $5362 NoColl: draw + mirror
    ldyAbsX(c, 0x585E);
    ldaAbsX(c, 0x58A4);
    staZp(c, 0x8F);
    ldaAbsX(c, 0x587A);
    tax(c, 0x20);
    jsrPush(c, 0x20, 0x54); callChain(c, 0x5373);    // draw_shrap_frag
    if (c.pc !== 0x5373) return;
    ldxZp(c, 0x85);                           // $5373 new→old mirrors
    ldaAbsX(c, 0x58A4); staAbsX(c, 0x58EA);
    ldaAbsX(c, 0x5850); staAbsX(c, 0x58B2);
    ldaAbsX(c, 0x585E); staAbsX(c, 0x58C0);
    ldaAbsX(c, 0x587A); staAbsX(c, 0x58CE);
    ldaAbsX(c, 0x5896); staAbsX(c, 0x58DC);
    const dead = c.z === 1;                   // $5393 beq Next (status==0)
    branch(c, 0xF0, 0x64, dead, 0xBD);
    let stop = null;                          // "disable" | "next"
    if (!dead) {
      ldaAbsX(c, 0x5850);                     // $5395 x += xvel
      clc(c, 0x7D);
      adcAbsX(c, 0x586C);
      const nonNeg = c.n === 0;
      branch(c, 0x10, 0x09, nonNeg, 0x18);    // $539C bpl NotNeg
      if (!nonNeg) {
        clc(c, 0x69);                         // $539E wrap below 0
        adcImm(c, 0x38);
        decAbsX(c, 0x585E);
        jmpAbs(c, 0x53B0);                    // $53A4
      } else {
        cmpImm(c, 0x38);                      // $53A7 wrap above $37
        const inRange = c.c === 0;
        branch(c, 0x90, 0x05, inRange, 0xE9);
        if (!inRange) {
          sbcImm(c, 0x38);                    // $53AB C=1 from CMP — live
          incAbsX(c, 0x585E);
        }
      }
      staAbsX(c, 0x5850);                     // $53B0 Comm
      ldaAbsX(c, 0x585E);
      const t1 = c.n === 1;                   // $53B6 bmi Disable
      branch(c, 0x30, 0x3C, t1, 0xF0);
      if (t1) stop = "disable";
      if (!stop) {
        const t2 = c.z === 1;                 // $53B8 beq Disable
        branch(c, 0xF0, 0x3A, t2, 0xC9);
        if (t2) stop = "disable";
      }
      if (!stop) {
        cmpImm(c, 0x26);                      // $53BA bcs Disable
        const t3 = c.c === 1;
        branch(c, 0xB0, 0x36, t3, 0xAD);
        if (t3) stop = "disable";
      }
      if (!stop) {
        ldaAbs(c, 0x42E4);                    // $53BE random kill 1/32
        andImm(c, 0x1F);
        const t4 = c.z === 1;
        branch(c, 0xF0, 0x2F, t4, 0x38);
        if (t4) stop = "disable";
      }
      if (!stop) {
        sec(c, 0xFE);                         // $53C5 gravity yvel+=2
        incAbsX(c, 0x5888);
        incAbsX(c, 0x5888);
        const negY = c.n === 1;
        branch(c, 0x30, 0x01, negY, 0x18);    // $53CC bmi NegY (off 1)
        if (!negY) clc(c, 0x08);              // $53CE
        php(c, 0xBD);                         // $53CF yvel>>3, sign via saved C
        ldaAbsX(c, 0x5888);
        rorA(c, 0x28);
        plp(c, 0x08);
        php(c, 0x6A);
        rorA(c, 0x28);
        plp(c, 0x6A);
        rorA(c, 0x18);
        clc(c, 0x7D);                         // $53D9 y += delta
        adcAbsX(c, 0x587A);
        staAbsX(c, 0x587A);
        cmpImm(c, 0xBE);                      // $53E0 off bottom?
        const t5 = c.c === 1;
        branch(c, 0xB0, 0x10, t5, 0xAC);
        if (t5) stop = "disable";
      }
      if (!stop) {
        ldyAbs(c, 0x42E8);                    // $53E4 gun_destroy_timer
        const t6 = c.z === 0;                 // bne = Z 清零
        branch(c, 0xD0, 0x10, t6, 0xBC);      // bne Next
        if (t6) stop = "next";
      }
      if (!stop) {
        ldyAbsX(c, 0x5896);                   // $53E9 status>=3?
        cpyImm(c, 0x03);
        const t7 = c.c === 0;
        branch(c, 0x90, 0x09, t7, 0xC9);      // bcc Next
        if (t7) stop = "next";
      }
      if (!stop) {
        cmpImm(c, 0x96);                      // $53F0 above ground line?
        const t8 = c.c === 0;
        branch(c, 0x90, 0x05, t8, 0xA9);      // bcc Next
        if (t8) stop = "next";
      }
      if (!stop) stop = "disable";            // $53F4 fallthrough
    }
    if (stop === "disable") {                 // $53F4
      ldaImm(c, 0x00);
      staAbsX(c, 0x5896);
    }
    inx(c, 0xE0);                             // $53F9 Next
    cpxImm(c, 0x0E);
    const done2 = c.c === 1;
    branch(c, 0xB0, 0x03, done2, 0x4C);       // $53FC bcs Return
    if (done2) break;
    jmpAbs(c, 0x531D);                        // $53FE jmp pass-2 loop
  }
  doRts(c, 0x60);                             // $5401
}


function pla(c, dummy) {                         // NMOS 4 访问：opcode、pc+1 dummy、旧 sp dummy、pull
  c.fetchConst(0x68);
  { c.readConst(c.pc, dummy); c.read(0x100 | c.sp); c.a = c.pull(); c.nz(c.a); }
  c.edge();
}
function stxAbs(c, base) { c.fetchConst(0x8E); absWrite(c, base, c.x); c.edge(); }
function styAbs(c, base) { c.fetchConst(0x8C); absWrite(c, base, c.y); c.edge(); }
function rolA(c, dummy) { c.fetchConst(0x2A); c.readConst(c.pc, dummy); c.a = c.rol(c.a); c.edge(); }
function eorAbs(c, base) { c.fetchConst(0x4D); { const v = absRead(c, base); c.a ^= v; c.nz(c.a); } c.edge(); }
function cmpAbsY(c, base) { c.fetchConst(0xD9); c.cmp(c.a, absYRead(c, base)); c.edge(); }
function adcAbs(c, base) { c.fetchConst(0x6D); c.adc(absRead(c, base)); c.edge(); }
function adcAbsY(c, base) { c.fetchConst(0x79); c.adc(absYRead(c, base)); c.edge(); }
function aslAbsX(c, base) {                     // ASL abs,X ($1E) RMW：dummy 页低读+read+writeold+writenew
  c.fetchConst(0x1E);
  const elo = c.fetchConst(base & 0xFF), ehi = c.fetchConst(base >> 8);
  const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xFFFF;
  c.read((eb & 0xFF00) | (ea & 0xFF));
  const v0 = c.read(ea); c.write(ea, v0);
  const nv = c.asl(v0); c.write(ea, nv);
  c.edge();
}
function decAbs(c, base) {                      // DEC abs ($CE)：read+writeold+writenew
  c.fetchConst(0xCE);
  const elo = c.fetchConst(base & 0xFF), ehi = c.fetchConst(base >> 8);
  const ea = (ehi << 8) | elo;
  const v0 = c.read(ea); c.write(ea, v0);
  const v = (v0 - 1) & 0xFF; c.nz(v); c.write(ea, v);
  c.edge();
}
function decZp(c, addr) {                       // DEC zp ($C6)
  c.fetchConst(0xC6);
  const ea = c.fetchConst(addr);
  const v0 = c.read(ea); c.write(ea, v0);
  const v = (v0 - 1) & 0xFF; c.nz(v); c.write(ea, v);
  c.edge();
}

/* $510E-$526C add_shrapnel: allocate N shrapnel fragments of a type at a
 * column/row position.  Eight PLAs pop the JSR return address (parked in
 * X/Y and re-PHA'd for the RTS) plus six spawn params; the RNG ($42E4/$42E5)
 * is stepped per fragment, velocity/color come from the $526C..$52DC tables,
 * and the x/y offsets get sign-flipped when the rng half-byte lands below
 * the per-type half threshold.  Slot scan wraps X at $0E and gives up after
 * $0F misses unless the fragment type is >= 3. */
function addShrapnelImpl(c) {
  stxAbs(c, 0x52E3);                            // $510E save x/y
  styAbs(c, 0x52E4);
  pla(c, 0xAA); tax(c, 0x68);                    // $5114 ret lo → X
  pla(c, 0xA8); tay(c, 0x68);                    // $5116 ret hi → Y
  pla(c, 0x0A); aslA(c, 0x0A); aslA(c, 0x0A); aslA(c, 0x8D); staAbs(c, 0x52EC);  // $5118 yvel bias ×8
  pla(c, 0x0A); aslA(c, 0x0A); aslA(c, 0x0A); aslA(c, 0x8D); staAbs(c, 0x52EB);  // $511F xvel bias ×8
  pla(c, 0x8D); staAbs(c, 0x52EA);               // $5126 row
  pla(c, 0x8D); staAbs(c, 0x52E8);               // $512A col lo
  pla(c, 0x8D); staAbs(c, 0x52E9);               // $512E col hi
  pla(c, 0x8D); staAbs(c, 0x52E2);               // $5132 type
  aslA(c, 0x0A); aslA(c, 0x0A); aslA(c, 0x0A); aslA(c, 0x8D); staAbs(c, 0x52E7); // $5136 type×16
  tya(c, 0x48); pha(c, 0x8A);                    // $513D re-push ret hi/lo for the RTS
  txa(c, 0x48); pha(c, 0xA9);
  ldaImm(c, 0x01); staAbs(c, 0x52E0);            // $5141 pos75 = 1
  ldaAbs(c, 0x42E5); lsrA(c, 0x29); andImm(c, 0x03);   // $5146 rng 门：0 则强制 $FF
  const posKeep = c.z === 0;                     // $514C bne Pos
  branch(c, 0xD0, 0x05, posKeep, 0xA9);
  if (!posKeep) { ldaImm(c, 0xFF); staAbs(c, 0x52E0); }
  ldyAbs(c, 0x52E2);                             // $5153 计数 = rng&3 + count_tab[type]
  ldaAbs(c, 0x42E4); andImm(c, 0x03);
  adcAbsY(c, 0x52D0);
  staAbs(c, 0x52E6);
  ldxAbs(c, 0x52E5);                             // $5161 上次槽位续扫

  createLoop: for (;;) {
    ldaAbs(c, 0x42E4); adcImm(c, 0x7B); staAbs(c, 0x42E4);   // $5164 rng 步进(进位链跨两条 ADC)
    ldaAbs(c, 0x42E5); adcImm(c, 0xCF); staAbs(c, 0x42E5);
    ldaAbs(c, 0x42E4); andImm(c, 0x0F);                      // $5174 形态表索引
    clc(c, 0x6D); adcAbs(c, 0x52E7);
    tay(c, 0xB9); ldaAbsY(c, 0x526C);
    tay(c, 0xA9); ldaImm(c, 0x0F); staZp(c, 0x74);           // $5182 探测预算 15
    let useSlot = false;
    slotLoop: for (;;) {                           // $5186 槽循环
      inx(c, 0xE0); cpxImm(c, 0x0E);
      const noWrap = c.c === 0;                    // $5189 bcc NoWrap
      branch(c, 0x90, 0x02, noWrap, 0xA2);
      if (!noWrap) ldxImm(c, 0x00);
      ldaAbsX(c, 0x5896); cmpImm(c, 0x03);         // $518D 空槽?
      const free = c.c === 0;
      branch(c, 0x90, 0x0B, free, 0xC6);
      if (free) { useSlot = true; break; }
      decZp(c, 0x74);                              // $5194 预算耗尽?
      const retry = c.z === 0;                     // bne Loop(z=0=预算未耗尽)
      branch(c, 0xD0, 0xEE, retry, 0xC0);
      if (retry) continue;
      cpyImm(c, 0x03);                             // $5198 形态<3 才放弃
      const keep = c.c === 1;
      branch(c, 0xB0, 0x03, keep, 0x4C);
      if (keep) { useSlot = true; break; }
      jmpAbs(c, 0x525A);                           // $519C 放弃本颗粒 → Next
      break;
    }
    if (useSlot) {
      tya(c, 0x9D); staAbsX(c, 0x5896);            // $519F 占槽(形态=status)
      tay(c, 0xAD);
      ldaAbs(c, 0x42E5); andAbsY(c, 0x52D5); staAbsX(c, 0x586C);   // $51A4 xvel
      ldaAbs(c, 0x42E5); rolA(c, 0xAD);            // $51AD 用 ROL 借位7到 C
      ldaAbs(c, 0x42E4); rorA(c, 0x6A); rorA(c, 0x6A); rorA(c, 0x6A); rorA(c, 0x39);
      andAbsY(c, 0x52D5); staAbsX(c, 0x5888);      // $51B8 yvel
      ldaAbs(c, 0x52E2); cmpImm(c, 0x03);          // $51BE 炮型 → 速度×2
      const dbl = c.c === 1;
      branch(c, 0x90, 0x06, !dbl, 0x1E);
      if (dbl) { aslAbsX(c, 0x5888); aslAbsX(c, 0x586C); }
      ldaAbs(c, 0x52E9); staAbsX(c, 0x585E);       // $51CB xhi = col hi
      ldaAbs(c, 0x42E4); eorAbs(c, 0x42E5); pha(c, 0xAC);   // $51D1 rng 混存栈
      ldyAbs(c, 0x52E2); andAbsY(c, 0x52C6); cmpAbsY(c, 0x52CB);  // $51DB x 半区判定
      const dontNeg = c.c === 1;
      branch(c, 0xB0, 0x0C, dontNeg, 0x48);
      if (!dontNeg) {
        pha(c, 0xBD);                              // $51E3 取负(用 CMP 留下的 C=0)
        ldaAbsX(c, 0x586C); eorImm(c, 0xFF); adcImm(c, 0x01); staAbsX(c, 0x586C);
        pla(c, 0x18);
      }
      clc(c, 0x6D); adcAbs(c, 0x52E8);             // $51EF x = 混值&mask + col lo
      jmpAbs(c, 0x51FB);
      for (;;) {                                   // $51FB 除 7 化 tile 余数
        cmpImm(c, 0x07);
        const sub = c.c === 1;                     // bcs 用 CMP 留下的 C=1
        branch(c, 0xB0, 0xF7, sub, 0x0A);
        if (!sub) break;
        sbcImm(c, 0x07); incAbsX(c, 0x585E);
      }
      aslA(c, 0x0A); aslA(c, 0x0A); aslA(c, 0x9D); staAbsX(c, 0x5850);  // $51FF ×8
      pla(c, 0x4A);                                // $5205 y 半区(混值>>4)
      lsrA(c, 0x4A); lsrA(c, 0x4A); lsrA(c, 0x4A); lsrA(c, 0x39);
      andAbsY(c, 0x52BC); cpyImm(c, 0x04);
      const negY = c.z === 1;                      // $520F beq NegY($5216=取负块本体)
      branch(c, 0xF0, 0x05, negY, 0xD9);
      let doNeg = negY;                            // NegY 命中→取负；未命中走 fallthrough
      if (!negY) {
        cmpAbsY(c, 0x52C1);
        const posY = c.c === 1;                    // $5214 bcs PosY(跳过取负直达 $5222)
        branch(c, 0xB0, 0x0C, posY, 0x48);
        doNeg = !posY;
      }
      if (doNeg) {
        pha(c, 0xBD);                              // $5216 yvel 取负
        ldaAbsX(c, 0x5888); eorImm(c, 0xFF); adcImm(c, 0x01); staAbsX(c, 0x5888);
        pla(c, 0x18);
      }
      clc(c, 0x6D); adcAbs(c, 0x52EA); staAbsX(c, 0x587A);   // $5222 y = +row
      ldaAbs(c, 0x52EB); clc(c, 0x7D); adcAbsX(c, 0x586C); staAbsX(c, 0x586C);  // $5229 偏置
      ldaAbs(c, 0x52EC); clc(c, 0x7D); adcAbsX(c, 0x5888); staAbsX(c, 0x5888);
      ldaAbs(c, 0x52E0);                           // $523D 颜色：0 则沿用
      const reuse = c.z === 1;                     // beq ReUseColor
      branch(c, 0xF0, 0x12, reuse, 0xCE);
      if (!reuse) {
        decAbs(c, 0x52E0);
        ldaAbs(c, 0x42E4); eorAbs(c, 0x42E5); andImm(c, 0x03);
        tay(c, 0xB9); ldaAbsY(c, 0x52DC); staAbs(c, 0x52E1);
      }
      ldaAbs(c, 0x52E1); staAbsX(c, 0x58A4);       // $5254 写色
    }
    decAbs(c, 0x52E6);                             // $525A 颗粒计数--
    const done = c.z === 1;                        // beq Done
    branch(c, 0xF0, 0x03, done, 0x4C);
    if (done) break;
    jmpAbs(c, 0x5164);                             // $525F 下一颗粒
  }
  stxAbs(c, 0x52E5);                               // $5262 记录续扫槽 + 还原 X/Y
  ldxAbs(c, 0x52E3);
  ldyAbs(c, 0x52E4);
  doRts(c, 0x60);                                  // $526B
}

const routines = [
  { name: "add_shrapnel", entry: 0x510e, spans: [[0x510e, 0x526c]], impl: addShrapnelImpl,
    doc: "Allocate shrapnel fragments with velocity/color from a type." },
  { name: "update_shrapnel", entry: 0x52ee, spans: [[0x52ee, 0x5420]], impl: updateShrapnelImpl,
    doc: "Move/erase shrapnel, test ground and entity collisions." },
  { name: "draw_shrap_frag", entry: 0x5420, spans: [[0x5420, 0x5491]], impl: drawShrapFragImpl,
    doc: "XOR draw one shrapnel fragment and handle collision bits (hand-written JS)." },
  { name: "test_shrp_hit_para", entry: 0x5491, spans: [[0x5491, 0x5552]], impl: testShrpHitParaImpl,
    doc: "Test shrapnel against parachute/body masks (hand-written JS)." },
  { name: "test_shrp_hit_flier", entry: 0x5552, spans: [[0x5552, 0x5646]], impl: testShrpHitFlierImpl,
    doc: "Test shrapnel against helicopter/bomber sprite masks (hand-written JS)." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("shrapnel", routines, functions, gen);
