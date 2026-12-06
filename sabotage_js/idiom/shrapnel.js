"use strict";
const { makeShell, makeImpl, doRts, branch, zpRead, zpXRead, absRead, absXRead, absXWrite, absYRead, indYRead, indYWrite, makeDomain } = require("./shell.js");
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

const routines = [
  { name: "add_shrapnel", entry: 0x510e, spans: [[0x510e, 0x526c]],
    doc: "Allocate shrapnel fragments with velocity/color from a type." },
  { name: "update_shrapnel", entry: 0x52ee, spans: [[0x52ee, 0x5420]],
    doc: "Move/erase shrapnel, test ground and entity collisions." },
  { name: "draw_shrap_frag", entry: 0x5420, spans: [[0x5420, 0x5491]], impl: drawShrapFragImpl,
    doc: "XOR draw one shrapnel fragment and handle collision bits (hand-written JS)." },
  { name: "test_shrp_hit_para", entry: 0x5491, spans: [[0x5491, 0x5552]], impl: testShrpHitParaImpl,
    doc: "Test shrapnel against parachute/body masks (hand-written JS)." },
  { name: "test_shrp_hit_flier", entry: 0x5552, spans: [[0x5552, 0x5646]],
    doc: "Test shrapnel against helicopter/bomber sprite masks." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("shrapnel", routines, functions, gen);
