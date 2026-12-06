"use strict";
const { makeShell, makeImpl, doRts, branch, zpRead, zpWrite, zpInc, absRead, absWrite, absInc, absXRead, indYRead, makeDomain } = require("./shell.js");
const { jsrPush } = require("./score.js");


/* $4207-$4211: 32×256 nested busy-wait (LDY #$20 / LDX #$00 / DEX-BNE /
 * DEY-BNE / RTS).  Hand-written semantic version: same bus accesses and
 * cycle count as the original instruction stream. */
function delay41kImpl(c) {
  c.fetchConst(0xA0);                       // ldy #$20
  { const v = c.fetchConst(0x20); c.y = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xA2);                       // ldx #$00
  { const v = c.fetchConst(0x00); c.x = v; c.nz(v); }
  c.edge();
  for (;;) {
    for (;;) {                              // @Loop: dex / bne @Loop
      c.fetchConst(0xCA);
      { c.readConst(c.pc, 0xD0); c.x = (c.x - 1) & 0xFF; c.nz(c.x); }
      c.edge();
      c.fetchConst(0xD0);
      c.fetchConst(0xFD);
      const taken = c.z === 0;
      if (taken) {
        if (c.onTakenBranch) c.onTakenBranch();
        c.readConst(c.pc, 0x88);
        const t = (c.pc + 0xFFFD) & 0xFFFF;
        if ((t & 0xFF00) !== (c.pc & 0xFF00)) c.read((c.pc & 0xFF00) | (t & 0xFF));
        c.pc = t;
      }
      c.edge();
      if (!taken) break;
    }
    c.fetchConst(0x88);                     // dey
    { c.readConst(c.pc, 0xD0); c.y = (c.y - 1) & 0xFF; c.nz(c.y); }
    c.edge();
    c.fetchConst(0xD0);                     // bne @Loop
    c.fetchConst(0xFA);
    const taken = c.z === 0;
    if (taken) {
      if (c.onTakenBranch) c.onTakenBranch();
      c.readConst(c.pc, 0x60);
      const t = (c.pc + 0xFFFA) & 0xFFFF;
      if ((t & 0xFF00) !== (c.pc & 0xFF00)) c.read((c.pc & 0xFF00) | (t & 0xFF));
      c.pc = t;
    }
    c.edge();
    if (!taken) break;
  }
  doRts(c, 0x60);
}


/* $4212-$423F: trigger the selected paddle, count until PADDL0,x bit 7
 * clears, then normalize/flip the count into a gun angle.  Hand-written
 * semantic version: same bus accesses and cycle count as the original. */
function readPaddleImpl(c) {
  c.fetchConst(0xAE);                       // ldx paddle_num
  { const elo = c.fetchConst(0xDE), ehi = c.fetchConst(0x42); const v = c.read((ehi << 8) | elo); c.x = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xAD);                       // lda PTRIG
  { const elo = c.fetchConst(0x70), ehi = c.fetchConst(0xC0); const v = c.read((ehi << 8) | elo); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xA0);                       // ldy #$00
  { const v = c.fetchConst(0x00); c.y = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xEA);                       // nop
  { c.readConst(c.pc, 0xEA); }
  c.edge();
  c.fetchConst(0xEA);                       // nop
  { c.readConst(c.pc, 0xBD); }
  c.edge();
  for (;;) {                                // @PdlLoop
    c.fetchConst(0xBD);                     // lda PADDL0,x
    {
      const elo = c.fetchConst(0x64), ehi = c.fetchConst(0xC0);
      const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xFFFF;
      if ((ea & 0xFF00) !== (eb & 0xFF00)) c.read((eb & 0xFF00) | (ea & 0xFF));
      const v = c.read(ea); c.a = v; c.nz(v);
    }
    c.edge();
    c.fetchConst(0x10);                     // bpl @PdlDone
    c.fetchConst(0x04);
    const done = c.n === 0;
    if (done) {
      if (c.onTakenBranch) c.onTakenBranch();
      c.readConst(c.pc, 0xC8);
      const t = (c.pc + 0x04) & 0xFFFF;
      if ((t & 0xFF00) !== (c.pc & 0xFF00)) c.read((c.pc & 0xFF00) | (t & 0xFF));
      c.pc = t;
    }
    c.edge();
    if (done) break;
    c.fetchConst(0xC8);                     // iny
    { c.readConst(c.pc, 0xD0); c.y = (c.y + 1) & 0xFF; c.nz(c.y); }
    c.edge();
    c.fetchConst(0xD0);                     // bne @PdlLoop
    c.fetchConst(0xF8);
    const loop = c.z === 0;
    if (loop) {
      if (c.onTakenBranch) c.onTakenBranch();
      c.readConst(c.pc, 0x88);
      const t = (c.pc + 0xFFF8) & 0xFFFF;
      if ((t & 0xFF00) !== (c.pc & 0xFF00)) c.read((c.pc & 0xFF00) | (t & 0xFF));
      c.pc = t;
    }
    c.edge();
    if (!loop) break;
  }
  if (c.pc === 0x4224) {                    // @PdlDone via Y overflow
    c.fetchConst(0x88);                     // dey
    { c.readConst(c.pc, 0x98); c.y = (c.y - 1) & 0xFF; c.nz(c.y); }
    c.edge();
  }
  c.fetchConst(0x98);                       // tya
  { c.readConst(c.pc, 0x4A); c.a = c.y; c.nz(c.a); }
  c.edge();
  c.fetchConst(0x4A);                       // lsr a
  { c.readConst(c.pc, 0x4A); c.a = c.lsr(c.a); }
  c.edge();
  c.fetchConst(0x4A);                       // lsr a
  { c.readConst(c.pc, 0x38); c.a = c.lsr(c.a); }
  c.edge();
  c.fetchConst(0x38);                       // sec
  { c.readConst(c.pc, 0xE9); c.c = 1; }
  c.edge();
  c.fetchConst(0xE9);                       // sbc #$08
  { const v = c.fetchConst(0x08); c.sbc(v); }
  c.edge();
  c.fetchConst(0x10);                       // bpl @NonNeg
  c.fetchConst(0x02);
  const nonNeg = c.n === 0;
  if (nonNeg) {
    if (c.onTakenBranch) c.onTakenBranch();
    c.readConst(c.pc, 0xA9);
    const t = (c.pc + 0x02) & 0xFFFF;
    if ((t & 0xFF00) !== (c.pc & 0xFF00)) c.read((c.pc & 0xFF00) | (t & 0xFF));
    c.pc = t;
  }
  c.edge();
  if (!nonNeg) {
    c.fetchConst(0xA9);                     // lda #$00
    { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
    c.edge();
  }
  c.fetchConst(0xC9);                       // cmp #49
  { const v = c.fetchConst(0x31); c.cmp(c.a, v); }
  c.edge();
  c.fetchConst(0x90);                       // bcc @NotBig
  c.fetchConst(0x02);
  const notBig = c.c === 0;
  if (notBig) {
    if (c.onTakenBranch) c.onTakenBranch();
    c.readConst(c.pc, 0xA9);
    const t = (c.pc + 0x02) & 0xFFFF;
    if ((t & 0xFF00) !== (c.pc & 0xFF00)) c.read((c.pc & 0xFF00) | (t & 0xFF));
    c.pc = t;
  }
  c.edge();
  if (!notBig) {
    c.fetchConst(0xA9);                     // lda #48
    { const v = c.fetchConst(0x30); c.a = v; c.nz(v); }
    c.edge();
  }
  c.fetchConst(0x85);                       // sta ]pdl_posn
  { const ea = c.fetchConst(0x74); c.write(ea, c.a); }
  c.edge();
  c.fetchConst(0xA9);                       // lda #48
  { const v = c.fetchConst(0x30); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x38);                       // sec
  { c.readConst(c.pc, 0xE5); c.c = 1; }
  c.edge();
  c.fetchConst(0xE5);                       // sbc ]pdl_posn
  { const ea = c.fetchConst(0x74); const v = c.read(ea); c.sbc(v); }
  c.edge();
  c.fetchConst(0x69);                       // adc #$03
  { const v = c.fetchConst(0x03); c.adc(v); }
  c.edge();
  doRts(c, 0x60);
}

/* $423F-$4260: debounce the fire button, then call FireShell on a new press.
 * Hand-written semantic version: same bus accesses and cycle count as the
 * original instruction stream. */
function checkButtonImpl(c) {
  c.fetchConst(0xAD);                       // lda button_enable
  { const v = absRead(c, 0x42DF); c.a = v; c.nz(v); }
  c.edge();
  branch(c, 0xF0, 0x1C, c.z === 1, 0xAE);   // beq @Return
  if (c.z === 1) { doRts(c, 0x60); return; }

  c.fetchConst(0xAE);                       // ldx button_debounce
  { const v = absRead(c, 0x42D8); c.x = v; c.nz(v); }
  c.edge();
  branch(c, 0xF0, 0x07, c.z === 1, 0xCA);   // beq @ReadButton
  if (c.z !== 1) {
    c.fetchConst(0xCA);                     // dex
    { c.readConst(c.pc, 0x8E); c.x = (c.x - 1) & 0xFF; c.nz(c.x); }
    c.edge();
    c.fetchConst(0x8E);                     // stx button_debounce
    absWrite(c, 0x42D8, c.x);
    c.edge();
    c.fetchConst(0x4C);                     // jmp @Return
    c.fetchConst(0x60);
    c.fetchConst(0x42);
    c.pc = 0x4260;
    c.edge();
    doRts(c, 0x60);
    return;
  }

  c.fetchConst(0xAE);                       // ldx button_index
  { const v = absRead(c, 0x42DE); c.x = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xBD);                       // lda $C061,X
  { const v = absXRead(c, 0xC061); c.a = v; c.nz(v); }
  c.edge();
  branch(c, 0x10, 0x08, c.n === 0, 0x20);   // bpl @Return
  if (c.n === 0) { doRts(c, 0x60); return; }

  c.fetchConst(0x20);                       // jsr fire_shell
  {
    const slo = c.fetchConst(0xEA);
    c.read(0x100 | c.sp);
    const sr = c.pc;
    c.push(sr >> 8); c.push(sr & 0xFF);
    const shi = c.readConst(c.pc, 0x5D);
    c.pc = (shi << 8) | slo;
  }
  c.edge();
}


/* $427A-$42BB: per-frame update fan-out.  Calls update_fliers, check_button,
 * make_sounds and update_shrapnel through the dispatcher (each JSR replayed
 * with its real stack cycles; a nested non-returning tail bails out so the
 * compiled continuation finishes).  Every 256th frame it runs the original
 * copy-protection hole check over eight $80-byte rows; a mismatch would call
 * self_destruct, which is left to the dispatcher. */
function doUpdatesImpl(c) {
  jsrPush(c, 0x8A, 0x62);                   // jsr update_fliers
  c.compiled[0x628a](c);
  if (c.pc !== 0x427D) return;
  jsrPush(c, 0x3F, 0x42);                   // jsr check_button
  c.compiled[0x423f](c);
  if (c.pc !== 0x4280) return;
  jsrPush(c, 0x5C, 0x6C);                   // jsr make_sounds
  c.compiled[0x6c5c](c);
  if (c.pc !== 0x4283) return;
  jsrPush(c, 0xEE, 0x52);                   // jsr update_shrapnel
  c.compiled[0x52ee](c);
  if (c.pc !== 0x4286) return;
  c.fetchConst(0xEE);                       // inc $42BB
  absInc(c, 0x42BB);
  c.edge();
  branch(c, 0xD0, 0x2F, c.z === 0, 0xA9);   // bne Return
  if (c.z === 0) { doRts(c, 0x60); return; }
  c.fetchConst(0xA9);                       // lda #$04
  { const v = c.fetchConst(0x04); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x85);                       // sta $01
  zpWrite(c, 0x01, c.a);
  c.edge();
  c.fetchConst(0xA9);                       // lda #$78
  { const v = c.fetchConst(0x78); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x85);                       // sta $00
  zpWrite(c, 0x00, c.a);
  c.edge();
  c.fetchConst(0xA2);                       // ldx #$08
  { const v = c.fetchConst(0x08); c.x = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xA9);                       // lda #$34
  { const v = c.fetchConst(0x34); c.a = v; c.nz(v); }
  c.edge();
  outer: for (;;) {                         // $4297 HolesLoop
    c.fetchConst(0xA0);                     // ldy #$07
    { const v = c.fetchConst(0x07); c.y = v; c.nz(v); }
    c.edge();
    inner: for (;;) {                       // $4299 HoleLoop
      c.fetchConst(0x49);                   // eor #$65
      { const v = c.fetchConst(0x65); c.a ^= v; c.nz(c.a); }
      c.edge();
      c.fetchConst(0x18);                   // clc
      { c.readConst(c.pc, 0x69); c.c = 0; }
      c.edge();
      c.fetchConst(0x69);                   // adc #$92
      { const v = c.fetchConst(0x92); c.adc(v); }
      c.edge();
      c.fetchConst(0xD1);                   // cmp ($00),Y
      { const v = indYRead(c, 0x00); c.cmp(c.a, v); }
      c.edge();
      branch(c, 0xF0, 0x03, c.z === 1, 0x20);   // beq Okay
      if (c.z !== 1) {
        jsrPush(c, 0x66, 0x42);             // jsr self_destruct
        return;
      }
      c.fetchConst(0x88);                   // $42A5 dey
      { c.readConst(c.pc, 0x10); c.y = (c.y - 1) & 0xFF; c.nz(c.y); }
      c.edge();
      branch(c, 0x10, 0xF1, c.n === 0, 0xCA);   // bpl HoleLoop
      if (c.n === 0) continue;
      c.fetchConst(0xCA);                   // $42A8 dex
      { c.readConst(c.pc, 0xF0); c.x = (c.x - 1) & 0xFF; c.nz(c.x); }
      c.edge();
      branch(c, 0xF0, 0x0F, c.z === 1, 0x48);   // beq Return
      if (c.z === 1) { doRts(c, 0x60); return; }
      c.fetchConst(0x48);                   // $42AB pha
      { c.readConst(c.pc, 0xA5); c.push(c.a); }
      c.edge();
      c.fetchConst(0xA5);                   // lda $00
      { const v = zpRead(c, 0x00); c.a = v; c.nz(v); }
      c.edge();
      c.fetchConst(0x18);                   // clc
      { c.readConst(c.pc, 0x69); c.c = 0; }
      c.edge();
      c.fetchConst(0x69);                   // adc #$80
      { const v = c.fetchConst(0x80); c.adc(v); }
      c.edge();
      c.fetchConst(0x85);                   // sta $00
      zpWrite(c, 0x00, c.a);
      c.edge();
      c.fetchConst(0x68);                   // pla——NMOS 4 访问：opcode、pc+1 dummy、
      // 旧 sp dummy、pull(新 sp)。缺旧 sp dummy 会 −1cyc/次(7 holes/帧=−7)。
      { c.readConst(c.pc, 0x90); c.read(0x100 | c.sp); c.a = c.pull(); c.nz(c.a); }
      c.edge();
      branch(c, 0x90, 0xE1, c.c === 0, 0xE6);   // bcc HolesLoop
      if (c.c === 0) continue outer;
      c.fetchConst(0xE6);                   // $42B6 inc $01
      zpInc(c, 0x01);
      c.edge();
      branch(c, 0xB0, 0xDD, c.c === 1, 0x60);   // bcs HolesLoop
      if (c.c === 1) continue outer;
      doRts(c, 0x60);
      return;
    }
  }
}

const routines = [
  { name: "delay_41k", entry: 0x4207, spans: [[0x4207, 0x4212]], impl: delay41kImpl,
    doc: "Busy-wait loop used by paddle/button timing (hand-written JS)." },
  { name: "read_paddle", entry: 0x4212, spans: [[0x4212, 0x423f]], impl: readPaddleImpl,
    doc: "Read selected paddle, normalize to gun angle 4..$34 (hand-written JS)." },
  { name: "check_button", entry: 0x423f, spans: [[0x423f, 0x4261]], impl: checkButtonImpl,
    doc: "Debounce fire button and call FireShell on a new press (hand-written JS)." },
  { name: "do_updates", entry: 0x427a, spans: [[0x427a, 0x42bb]], impl: doUpdatesImpl,
    doc: "Per-frame update fan-out plus copy-protection hole check (hand-written JS)." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("input", routines, functions, gen);
