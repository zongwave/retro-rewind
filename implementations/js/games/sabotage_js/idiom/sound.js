"use strict";
const { makeShell, makeImpl, doRts, branch, zpRead, zpWrite, absRead, absWrite, absInc, absXRead, indYRead, indYWrite, makeDomain } = require("./shell.js");


/* $6C06-$6C31: reset the gun angle and redraw the gun.  The JSR leaves the
 * one-time base erase and shrapnel burst to the compiled continuation. */
function explodeGunImpl(c) {
  c.fetchConst(0xA2);                       // ldx #$00
  { const v = c.fetchConst(0x00); c.x = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x8E);                       // stx $42EA
  {
    const elo = c.fetchConst(0xEA), ehi = c.fetchConst(0x42);
    c.write((ehi << 8) | elo, c.x);
  }
  c.edge();
  c.fetchConst(0x20);                       // jsr redraw_gun
  {
    const slo = c.fetchConst(0x24);
    c.read(0x100 | c.sp);
    const sr = c.pc;
    c.push(sr >> 8); c.push(sr & 0xFF);
    const shi = c.readConst(c.pc, 0x46);
    c.pc = (shi << 8) | slo;
  }
  c.edge();
}


/* $6C31-$6C5B: XOR the six-row gun-base bitmap.  Hand-written semantic
 * version: same bus accesses and cycle count as the original loop. */
function drawGunBaseImpl(c) {
  c.fetchConst(0xA2);                       // ldx #174
  { const v = c.fetchConst(0xAE); c.x = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xA0);                       // ldy #18
  { const v = c.fetchConst(0x12); c.y = v; c.nz(v); }
  c.edge();
  for (;;) {                                // @Loop
    c.fetchConst(0xBD);                     // lda hires_addr_hi,x
    { const v = absXRead(c, 0x4D5E); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta ]hires_ptr+1
    zpWrite(c, 0x75, c.a);
    c.edge();
    c.fetchConst(0xBD);                     // lda hires_addr_lo,x
    { const v = absXRead(c, 0x4E1E); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta ]hires_ptr
    zpWrite(c, 0x74, c.a);
    c.edge();
    c.fetchConst(0xA9);                     // lda #$AA
    { const v = c.fetchConst(0xAA); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x51);                     // eor (]hires_ptr),y
    { const v = indYRead(c, 0x74); c.a ^= v; c.nz(c.a); }
    c.edge();
    c.fetchConst(0x91);                     // sta (]hires_ptr),y
    indYWrite(c, 0x74, c.a);
    c.edge();
    c.fetchConst(0xC8);                     // iny
    { c.readConst(c.pc, 0xA9); c.y = (c.y + 1) & 0xFF; c.nz(c.y); }
    c.edge();
    c.fetchConst(0xA9);                     // lda #$D5
    { const v = c.fetchConst(0xD5); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x51);                     // eor (]hires_ptr),y
    { const v = indYRead(c, 0x74); c.a ^= v; c.nz(c.a); }
    c.edge();
    c.fetchConst(0x91);                     // sta (]hires_ptr),y
    indYWrite(c, 0x74, c.a);
    c.edge();
    c.fetchConst(0xC8);                     // iny
    { c.readConst(c.pc, 0xA9); c.y = (c.y + 1) & 0xFF; c.nz(c.y); }
    c.edge();
    c.fetchConst(0xA9);                     // lda #$80
    { const v = c.fetchConst(0x80); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x51);                     // eor (]hires_ptr),y
    { const v = indYRead(c, 0x74); c.a ^= v; c.nz(c.a); }
    c.edge();
    c.fetchConst(0x91);                     // sta (]hires_ptr),y
    indYWrite(c, 0x74, c.a);
    c.edge();
    c.fetchConst(0x88);                     // dey
    { c.readConst(c.pc, 0x88); c.y = (c.y - 1) & 0xFF; c.nz(c.y); }
    c.edge();
    c.fetchConst(0x88);                     // dey
    { c.readConst(c.pc, 0xCA); c.y = (c.y - 1) & 0xFF; c.nz(c.y); }
    c.edge();
    c.fetchConst(0xCA);                     // dex
    { c.readConst(c.pc, 0xE0); c.x = (c.x - 1) & 0xFF; c.nz(c.x); }
    c.edge();
    c.fetchConst(0xE0);                     // cpx #$A9
    { const v = c.fetchConst(0xA9); c.cmp(c.x, v); }
    c.edge();
    c.fetchConst(0xB0);                     // bcs @Loop
    c.fetchConst(0xDB);
    const taken = c.c === 1;
    if (taken) {
      if (c.onTakenBranch) c.onTakenBranch();
      c.readConst(c.pc, 0x60);
      const t = (c.pc + 0xFFDB) & 0xFFFF;
      if ((t & 0xFF00) !== (c.pc & 0xFF00)) c.read((c.pc & 0xFF00) | (t & 0xFF));
      c.pc = t;
    }
    c.edge();
    if (!taken) break;
  }
  doRts(c, 0x60);
}


/* $6C5C-$6CD5: advance the current sound event and toggle the speaker.
 * Event number lives at $6CD5, its 4-bit counter at $6CD6; $6CD7 selects the
 * "always play" path.  The event's duration is read from the pointer table at
 * $6D78/$6D79, then the speaker is toggled once per delay loop. */
function makeSoundsImpl(c) {
  const L_6C7E = 1, L_6C8D = 2, L_6CA6 = 3, L_6CB8 = 4;
  const L_6CBA = 5, L_6CC1 = 6, L_6CC3 = 7;
  let state = 0;
  for (;;) {
    switch (state) {
      case 0:
        c.fetchConst(0x08);                   // php
        { c.readConst(c.pc, 0x48); c.push(c.status | 0x30); }
        c.edge();
        c.fetchConst(0x48);                   // pha
        { c.readConst(c.pc, 0x8A); c.push(c.a); }
        c.edge();
        c.fetchConst(0x8A);                   // txa
        { c.readConst(c.pc, 0x48); c.a = c.x; c.nz(c.a); }
        c.edge();
        c.fetchConst(0x48);                   // pha
        { c.readConst(c.pc, 0x98); c.push(c.a); }
        c.edge();
        c.fetchConst(0x98);                   // tya
        { c.readConst(c.pc, 0x48); c.a = c.y; c.nz(c.a); }
        c.edge();
        c.fetchConst(0x48);                   // pha
        { c.readConst(c.pc, 0xA9); c.push(c.a); }
        c.edge();
        c.fetchConst(0xA9);                   // lda #$00
        { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x85);                   // sta $79
        zpWrite(c, 0x79, c.a);
        c.edge();
        c.fetchConst(0xA9);                   // lda #$08
        { const v = c.fetchConst(0x08); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x85);                   // sta $76
        zpWrite(c, 0x76, c.a);
        c.edge();
        c.fetchConst(0xAD);                   // lda $6CD7
        { const v = absRead(c, 0x6CD7); c.a = v; c.nz(v); }
        c.edge();
        branch(c, 0xF0, 0x0F, c.z === 1, 0xAD); // beq @NoForce
        if (c.z === 1) { state = L_6C7E; continue; }
        c.fetchConst(0xAD);                   // lda $6CD5
        { const v = absRead(c, 0x6CD5); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xC9);                   // cmp #$06
        { const v = c.fetchConst(0x06); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0xF0, 0x17, c.z === 1, 0xA9); // beq @Advance
        if (c.z === 1) { state = L_6C8D; continue; }
        c.fetchConst(0xA9);                   // lda #$05
        { const v = c.fetchConst(0x05); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x85);                   // sta $79
        zpWrite(c, 0x79, c.a);
        c.edge();
        c.fetchConst(0x85);                   // sta $76
        zpWrite(c, 0x76, c.a);
        c.edge();
        branch(c, 0xD0, 0x3A, true, 0xAD);    // bne @Play (always)
        state = L_6CB8; continue;

      case L_6C7E:
        c.fetchConst(0xAD);                   // lda $6CD5
        { const v = absRead(c, 0x6CD5); c.a = v; c.nz(v); }
        c.edge();
        branch(c, 0x10, 0x0A, c.n === 0, 0xAD); // bpl @Advance
        if (c.n === 0) { state = L_6C8D; continue; }
        c.fetchConst(0xAD);                   // lda $42D5
        { const v = absRead(c, 0x42D5); c.a = v; c.nz(v); }
        c.edge();
        branch(c, 0xF0, 0x30, c.z === 1, 0xA9); // beq @Play
        if (c.z === 1) { state = L_6CB8; continue; }
        c.fetchConst(0xA9);                   // lda #$09
        { const v = c.fetchConst(0x09); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x8D);                   // sta $6CD5
        absWrite(c, 0x6CD5, c.a);
        c.edge();
        state = L_6C8D; continue;

      case L_6C8D:
        c.fetchConst(0xAD);                   // lda $6CD6
        { const v = absRead(c, 0x6CD6); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x29);                   // and #$0F
        { const v = c.fetchConst(0x0F); c.a &= v; c.nz(c.a); }
        c.edge();
        c.fetchConst(0xA8);                   // tay
        { c.readConst(c.pc, 0xAD); c.y = c.a; c.nz(c.y); }
        c.edge();
        c.fetchConst(0xAD);                   // lda $6CD5
        { const v = absRead(c, 0x6CD5); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xEE);                   // inc $6CD6
        absInc(c, 0x6CD6);
        c.edge();
        c.fetchConst(0xC0);                   // cpy #$0F
        { const v = c.fetchConst(0x0F); c.cmp(c.y, v); }
        c.edge();
        branch(c, 0xD0, 0x09, c.z === 0, 0xA2); // bne @Lookup
        if (c.z === 0) { state = L_6CA6; continue; }
        c.fetchConst(0xA2);                   // ldx #$FF
        { const v = c.fetchConst(0xFF); c.x = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x8E);                   // stx $6CD5
        absWrite(c, 0x6CD5, c.x);
        c.edge();
        c.fetchConst(0xE8);                   // inx
        { c.readConst(c.pc, 0x8E); c.x = (c.x + 1) & 0xFF; c.nz(c.x); }
        c.edge();
        c.fetchConst(0x8E);                   // stx $6CD6
        absWrite(c, 0x6CD6, c.x);
        c.edge();
        state = L_6CA6; continue;

      case L_6CA6:
        c.fetchConst(0x0A);                   // asl A
        { c.readConst(c.pc, 0xAA); c.a = c.asl(c.a); }
        c.edge();
        c.fetchConst(0xAA);                   // tax
        { c.readConst(c.pc, 0xBD); c.x = c.a; c.nz(c.x); }
        c.edge();
        c.fetchConst(0xBD);                   // lda $6D78,X
        { const v = absXRead(c, 0x6D78); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x85);                   // sta $77
        zpWrite(c, 0x77, c.a);
        c.edge();
        c.fetchConst(0xBD);                   // lda $6D79,X
        { const v = absXRead(c, 0x6D79); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x85);                   // sta $78
        zpWrite(c, 0x78, c.a);
        c.edge();
        c.fetchConst(0xB1);                   // lda ($77),Y
        { const v = indYRead(c, 0x77); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x85);                   // sta $79
        zpWrite(c, 0x79, c.a);
        c.edge();
        c.fetchConst(0x85);                   // sta $76
        zpWrite(c, 0x76, c.a);
        c.edge();
        state = L_6CB8; continue;

      case L_6CB8:
        c.fetchConst(0xA2);                   // ldx #$09
        { const v = c.fetchConst(0x09); c.x = v; c.nz(v); }
        c.edge();
        state = L_6CBA; continue;

      case L_6CBA:
        c.fetchConst(0xA5);                   // lda $79
        { const v = zpRead(c, 0x79); c.a = v; c.nz(v); }
        c.edge();
        branch(c, 0xF0, 0x03, c.z === 1, 0xAD); // beq @Delay
        if (c.z === 1) { state = L_6CC1; continue; }
        c.fetchConst(0xAD);                   // lda $C030 (speaker toggle)
        { const v = absRead(c, 0xC030); c.a = v; c.nz(v); }
        c.edge();
        state = L_6CC1; continue;

      case L_6CC1:
        c.fetchConst(0xA4);                   // ldy $76
        { const v = zpRead(c, 0x76); c.y = v; c.nz(v); }
        c.edge();
        state = L_6CC3; continue;

      case L_6CC3:
        c.fetchConst(0xEA);                   // nop
        { c.readConst(c.pc, 0xEA); }
        c.edge();
        c.fetchConst(0xEA);                   // nop
        { c.readConst(c.pc, 0xEA); }
        c.edge();
        c.fetchConst(0xEA);                   // nop
        { c.readConst(c.pc, 0xEA); }
        c.edge();
        c.fetchConst(0xEA);                   // nop
        { c.readConst(c.pc, 0xEA); }
        c.edge();
        c.fetchConst(0xEA);                   // nop
        { c.readConst(c.pc, 0x88); }
        c.edge();
        c.fetchConst(0x88);                   // dey
        { c.readConst(c.pc, 0x10); c.y = (c.y - 1) & 0xFF; c.nz(c.y); }
        c.edge();
        branch(c, 0x10, 0xF8, c.n === 0, 0xCA); // bpl @DelayLoop
        if (c.n === 0) { state = L_6CC3; continue; }
        c.fetchConst(0xCA);                   // dex
        { c.readConst(c.pc, 0xD0); c.x = (c.x - 1) & 0xFF; c.nz(c.x); }
        c.edge();
        branch(c, 0xD0, 0xEC, c.z === 0, 0x68); // bne @Pulse
        if (c.z === 0) { state = L_6CBA; continue; }
        c.fetchConst(0x68);                   // pla
        { c.readConst(c.pc, 0xA8); c.read(0x100 | c.sp); c.a = c.pull(); c.nz(c.a); }
        c.edge();
        c.fetchConst(0xA8);                   // tay
        { c.readConst(c.pc, 0x68); c.y = c.a; c.nz(c.y); }
        c.edge();
        c.fetchConst(0x68);                   // pla
        { c.readConst(c.pc, 0xAA); c.read(0x100 | c.sp); c.a = c.pull(); c.nz(c.a); }
        c.edge();
        c.fetchConst(0xAA);                   // tax
        { c.readConst(c.pc, 0x68); c.x = c.a; c.nz(c.x); }
        c.edge();
        c.fetchConst(0x68);                   // pla
        { c.readConst(c.pc, 0x28); c.read(0x100 | c.sp); c.a = c.pull(); c.nz(c.a); }
        c.edge();
        c.fetchConst(0x28);                   // plp
        { c.readConst(c.pc, 0x60); c.read(0x100 | c.sp); c.setFlagsFromStack(c.pull()); }
        c.edge();
        doRts(c, 0x60);
        return;
    }
  }
}

const routines = [
  { name: "explode_gun", entry: 0x6c06, spans: [[0x6c06, 0x6c31]], impl: explodeGunImpl,
    doc: "Reset gun angle, erase base once, spawn explosion shrapnel (hand-written JS)." },
  { name: "draw_gun_base", entry: 0x6c31, spans: [[0x6c31, 0x6c5b]], impl: drawGunBaseImpl,
    doc: "XOR the static gun-base bitmap (hand-written JS)." },
  { name: "make_sounds", entry: 0x6c5c, spans: [[0x6c5c, 0x6cd5]], impl: makeSoundsImpl,
    doc: "Advance sound event and toggle speaker with per-event delay (hand-written JS)." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("sound", routines, functions, gen);
module.exports.drawGunBaseImpl = drawGunBaseImpl;
