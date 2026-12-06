"use strict";
const { makeShell, makeImpl, doRts, branch, absRead, absWrite, absXRead, makeDomain } = require("./shell.js");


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

const routines = [
  { name: "delay_41k", entry: 0x4207, spans: [[0x4207, 0x4212]], impl: delay41kImpl,
    doc: "Busy-wait loop used by paddle/button timing (hand-written JS)." },
  { name: "read_paddle", entry: 0x4212, spans: [[0x4212, 0x423f]], impl: readPaddleImpl,
    doc: "Read selected paddle, normalize to gun angle 4..$34 (hand-written JS)." },
  { name: "check_button", entry: 0x423f, spans: [[0x423f, 0x4261]], impl: checkButtonImpl,
    doc: "Debounce fire button and call FireShell on a new press (hand-written JS)." },
  { name: "do_updates", entry: 0x427a, spans: [[0x427a, 0x42bb]],
    doc: "Per-frame update fan-out plus copy-protection hole check." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("input", routines, functions, gen);
