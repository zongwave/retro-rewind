"use strict";
const { makeShell, makeImpl, doRts, branch, zpRead, zpWrite, absRead, absWrite, absXRead, absYRead, makeDomain } = require("./shell.js");

/* Read-modify-write ROL on an absolute address: the original 6502 performs a
 * dummy write of the old value before writing the rotated result. */
function rolAbs(c, addr) {
  c.fetchConst(0x2E);
  const elo = c.fetchConst(addr & 0xFF), ehi = c.fetchConst(addr >> 8);
  const ea = (ehi << 8) | elo;
  const v0 = c.read(ea); c.write(ea, v0);
  const v = c.rol(v0); c.write(ea, v);
}

/* STA abs,Y always performs the 6502 dummy read before the store. */
function absYWrite(c, base, v) {
  const elo = c.fetchConst(base & 0xFF), ehi = c.fetchConst(base >> 8);
  const eb = (ehi << 8) | elo, ea = (eb + c.y) & 0xFFFF;
  c.read((eb & 0xFF00) | (ea & 0xFF));
  c.write(ea, v);
}

/* $5C12-$5C9D: convert the 16-bit BCD score at $42EB/$42EC into four decimal
 * digits (MSB first) and XOR each 7-row glyph into the HIRES scoreboard at
 * columns $11-$14.  Leading zeroes are suppressed unless the digit is the
 * last one.  Hand-written semantic version: same bus accesses and cycles. */
function doDrawScoreImpl(c) {
  const GLYPH = 0x5C9D;
  const ROW_BASES = [0x3350, 0x3750, 0x3B50, 0x3F50, 0x23D0, 0x27D0, 0x2BD0];

  c.fetchConst(0xAD);                       // lda cur_score
  { const v = absRead(c, 0x42EB); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x8D);                       // sta score_tmp
  absWrite(c, 0x5BE0, c.a);
  c.edge();
  c.fetchConst(0xAD);                       // lda cur_score+1
  { const v = absRead(c, 0x42EC); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x8D);                       // sta score_tmp+1
  absWrite(c, 0x5BE1, c.a);
  c.edge();
  c.fetchConst(0xA0);                       // ldy #$11
  { const v = c.fetchConst(0x11); c.y = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xA9);                       // lda #$00
  { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x8D);                       // sta score_lz_flag
  absWrite(c, 0x5BE2, c.a);
  c.edge();

  for (;;) {                                // @DigitLoop
    c.fetchConst(0xA9);                     // lda #$00
    { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
    c.edge();
    for (let i = 0; i < 4; i++) {
      c.fetchConst(0x2E);                   // rol score_tmp
      { const elo = c.fetchConst(0xE0), ehi = c.fetchConst(0x5B); const ea = (ehi << 8) | elo; const v0 = c.read(ea); c.write(ea, v0); const v = c.rol(v0); c.write(ea, v); }
      c.edge();
      c.fetchConst(0x2E);                   // rol score_tmp+1
      { const elo = c.fetchConst(0xE1), ehi = c.fetchConst(0x5B); const ea = (ehi << 8) | elo; const v0 = c.read(ea); c.write(ea, v0); const v = c.rol(v0); c.write(ea, v); }
      c.edge();
      c.fetchConst(0x2A);                   // rol A
      { c.readConst(c.pc, 0x2E); c.a = c.rol(c.a); }
      c.edge();
    }
    c.fetchConst(0x0A);                     // asl A
    { c.readConst(c.pc, 0x0A); c.a = c.asl(c.a); }
    c.edge();
    c.fetchConst(0x0A);                     // asl A
    { c.readConst(c.pc, 0x0A); c.a = c.asl(c.a); }
    c.edge();
    c.fetchConst(0x0A);                     // asl A
    { c.readConst(c.pc, 0xAA); c.a = c.asl(c.a); }
    c.edge();
    c.fetchConst(0xAA);                     // tax
    { c.readConst(c.pc, 0xD0); c.x = c.a; c.nz(c.x); }
    c.edge();

    let doDraw = false;
    branch(c, 0xD0, 0x09, c.z === 0, 0xC0); // bne @NonZero
    if (c.z === 0) {
      c.fetchConst(0xA9);                   // lda #$01
      { const v = c.fetchConst(0x01); c.a = v; c.nz(v); }
      c.edge();
      c.fetchConst(0x8D);                   // sta score_lz_flag
      absWrite(c, 0x5BE2, c.a);
      c.edge();
      doDraw = true;
    } else {
      c.fetchConst(0xC0);                   // cpy #$14
      { const v = c.fetchConst(0x14); c.cmp(c.y, v); }
      c.edge();
      branch(c, 0xF0, 0x0A, c.z === 1, 0xAD); // beq @DoDraw
      if (c.z === 1) {
        doDraw = true;
      } else {
        c.fetchConst(0xAD);                 // lda score_lz_flag
        { const v = absRead(c, 0x5BE2); c.a = v; c.nz(v); }
        c.edge();
        branch(c, 0xF0, 0x44, c.z === 1, 0xA9); // beq @Next
        if (c.z !== 1) {
          c.fetchConst(0xA9);               // lda #$01
          { const v = c.fetchConst(0x01); c.a = v; c.nz(v); }
          c.edge();
          c.fetchConst(0x8D);               // sta score_lz_flag
          absWrite(c, 0x5BE2, c.a);
          c.edge();
          doDraw = true;
        }
      }
    }

    if (doDraw) {                           // @DoDraw
      for (let k = 0; k < 7; k++) {
        c.fetchConst(0xBD);                 // lda number_glyphs+k,X
        { const v = absXRead(c, GLYPH + k); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x59);                 // eor row_base,Y
        { const v = absYRead(c, ROW_BASES[k]); c.a ^= v; c.nz(c.a); }
        c.edge();
        c.fetchConst(0x99);                 // sta row_base,Y
        absYWrite(c, ROW_BASES[k], c.a);
        c.edge();
      }
    }

    c.fetchConst(0xC8);                     // iny
    { c.readConst(c.pc, 0xC0); c.y = (c.y + 1) & 0xFF; c.nz(c.y); }
    c.edge();
    c.fetchConst(0xC0);                     // cpy #$15
    { const v = c.fetchConst(0x15); c.cmp(c.y, v); }
    c.edge();
    branch(c, 0x90, 0x8A, c.c === 0, 0x60); // bcc @DigitLoop
    if (c.c === 0) continue;
    doRts(c, 0x60);
    return;
  }
}


/* Emulate the 6 bus cycles of a JSR to a target we inline below. */
function jsrPush(c, lo, hi) {
  c.fetchConst(0x20);
  const slo = c.fetchConst(lo);
  c.read(0x100 | c.sp);
  const sr = c.pc;
  c.push(sr >> 8);
  c.push(sr & 0xFF);
  const shi = c.readConst(c.pc, hi);
  c.pc = (shi << 8) | slo;
  c.edge();
}

/* $5BB8-$5BE0: stash the BCD addend in A/X, redraw the old score, add in
 * decimal mode, redraw.  The $42E4 eor/sta pair is the original's scratch
 * write; reproduced verbatim.  Hand-written semantic version. */
function increaseScoreImpl(c) {
  c.fetchConst(0x8D);                       // sta score_add
  absWrite(c, 0x5BE4, c.a);
  c.edge();
  c.fetchConst(0x8E);                       // stx score_add+1
  absWrite(c, 0x5BE5, c.x);
  c.edge();
  c.fetchConst(0x4D);                       // eor $42E4
  { const v = absRead(c, 0x42E4); c.a ^= v; c.nz(c.a); }
  c.edge();
  c.fetchConst(0x8D);                       // sta $42E4
  absWrite(c, 0x42E4, c.a);
  c.edge();
  jsrPush(c, 0x12, 0x5C);                   // jsr do_draw_score
  doDrawScoreImpl(c);

  c.fetchConst(0xF8);                       // sed
  { c.readConst(c.pc, 0x18); c.d = 1; }
  c.edge();
  c.fetchConst(0x18);                       // clc
  { c.readConst(c.pc, 0xAD); c.c = 0; }
  c.edge();
  c.fetchConst(0xAD);                       // lda cur_score
  { const v = absRead(c, 0x42EB); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x6D);                       // adc score_add
  { const v = absRead(c, 0x5BE4); c.adc(v); }
  c.edge();
  c.fetchConst(0x8D);                       // sta cur_score
  absWrite(c, 0x42EB, c.a);
  c.edge();
  c.fetchConst(0xAD);                       // lda cur_score+1
  { const v = absRead(c, 0x42EC); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x6D);                       // adc score_add+1
  { const v = absRead(c, 0x5BE5); c.adc(v); }
  c.edge();
  c.fetchConst(0x8D);                       // sta cur_score+1
  absWrite(c, 0x42EC, c.a);
  c.edge();
  c.fetchConst(0xD8);                       // cld
  { c.readConst(c.pc, 0x20); c.d = 0; }
  c.edge();
  jsrPush(c, 0x12, 0x5C);                   // jsr do_draw_score
  doDrawScoreImpl(c);
  doRts(c, 0x60);
}

/* $5BE6-$5C12: subtract the BCD subtrahend in A/X, clamp the score at zero
 * when the subtraction borrowed, redraw before and after.  Hand-written. */
function reduceScoreImpl(c) {
  c.fetchConst(0x8D);                       // sta score_sub
  absWrite(c, 0x5BE4, c.a);
  c.edge();
  c.fetchConst(0x8E);                       // stx score_sub+1
  absWrite(c, 0x5BE5, c.x);
  c.edge();
  jsrPush(c, 0x12, 0x5C);                   // jsr do_draw_score
  doDrawScoreImpl(c);

  c.fetchConst(0xF8);                       // sed
  { c.readConst(c.pc, 0xAD); c.d = 1; }
  c.edge();
  c.fetchConst(0xAD);                       // lda cur_score
  { const v = absRead(c, 0x42EB); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x38);                       // sec
  { c.readConst(c.pc, 0xED); c.c = 1; }
  c.edge();
  c.fetchConst(0xED);                       // sbc score_sub
  { const v = absRead(c, 0x5BE4); c.sbc(v); }
  c.edge();
  c.fetchConst(0x8D);                       // sta cur_score
  absWrite(c, 0x42EB, c.a);
  c.edge();
  c.fetchConst(0xAD);                       // lda cur_score+1
  { const v = absRead(c, 0x42EC); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xED);                       // sbc score_sub+1
  { const v = absRead(c, 0x5BE5); c.sbc(v); }
  c.edge();
  c.fetchConst(0x8D);                       // sta cur_score+1
  absWrite(c, 0x42EC, c.a);
  c.edge();
  c.fetchConst(0xD8);                       // cld
  { c.readConst(c.pc, 0xB0); c.d = 0; }
  c.edge();
  branch(c, 0xB0, 0x08, c.c === 1, 0xA9);   // bcs @redraw
  if (c.c !== 1) {
    c.fetchConst(0xA9);                     // lda #$00
    { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x8D);                     // sta cur_score
    absWrite(c, 0x42EB, c.a);
    c.edge();
    c.fetchConst(0x8D);                     // sta cur_score+1
    absWrite(c, 0x42EC, c.a);
    c.edge();
  }
  jsrPush(c, 0x12, 0x5C);                   // jsr do_draw_score
  doDrawScoreImpl(c);
  doRts(c, 0x60);
}

const routines = [
  { name: "increase_score", entry: 0x5bb8, spans: [[0x5bb8, 0x5be0]], impl: increaseScoreImpl,
    doc: "Add BCD score and redraw the scoreboard (hand-written JS)." },
  { name: "reduce_score", entry: 0x5be6, spans: [[0x5be6, 0x5c12]], impl: reduceScoreImpl,
    doc: "Subtract BCD score, clamp at zero, redraw (hand-written JS)." },
  { name: "do_draw_score", entry: 0x5c12, spans: [[0x5c12, 0x5c9d]], impl: doDrawScoreImpl,
    doc: "Convert score to four BCD digits and XOR glyphs into the HIRES scoreboard (hand-written JS)." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("score", routines, functions, gen);
module.exports.doDrawScoreImpl = doDrawScoreImpl;
module.exports.jsrPush = jsrPush;
module.exports.increaseScoreImpl = increaseScoreImpl;
