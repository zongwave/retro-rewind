"use strict";
const { makeShell, makeImpl, doRts, branch, zpRead, zpWrite, zpDec, absRead, absWrite, absXRead, absXWrite, absYRead, indYRead, indYWrite, makeDomain } = require("./shell.js");

/* $5FCF-$6018: scan the two falling bombs, compute the shell's pixel/byte
 * position, test the bomb sprite mask, and on a clash clear the bomb and
 * call bomb_shot_fx.  Hand-written semantic version: the scan and clash
 * path reproduce the original bus accesses and cycle count. */
function testBombShotImpl(c) {
  c.fetchConst(0xA2);                       // ldx #$00
  { const v = c.fetchConst(0x00); c.x = v; c.nz(v); }
  c.edge();
  for (;;) {                                // @Loop_5FD1
    c.fetchConst(0xBD);                     // lda $6B49,X
    { const v = absXRead(c, 0x6B49); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x1D);                     // ora $6B51,X
    { const v = absXRead(c, 0x6B51); c.a |= v; c.nz(c.a); }
    c.edge();
    branch(c, 0xF0, 0x2F, c.z === 1, 0xA5); // beq @Next
    if (c.z !== 1) {
      c.fetchConst(0xA5);                   // lda $7F
      { const v = zpRead(c, 0x7F); c.a = v; c.nz(v); }
      c.edge();
      c.fetchConst(0x38);                   // sec
      { c.readConst(c.pc, 0xFD); c.c = 1; }
      c.edge();
      c.fetchConst(0xFD);                   // sbc $6B4F,X
      { const v = absXRead(c, 0x6B4F); c.sbc(v); }
      c.edge();
      c.fetchConst(0xC9);                   // cmp #$04
      { const v = c.fetchConst(0x04); c.cmp(c.a, v); }
      c.edge();
      branch(c, 0xB0, 0x25, c.c === 1, 0x0A);   // bcs @Next
      if (c.c !== 1) {
        c.fetchConst(0x0A);                 // asl a
        { c.readConst(c.pc, 0x85); c.a = c.asl(c.a); }
        c.edge();
        c.fetchConst(0x85);                 // sta $74
        { const ea = c.fetchConst(0x74); c.write(ea, c.a); }
        c.edge();
        c.fetchConst(0xA4);                 // ldy $7D
        { const ea = c.fetchConst(0x7D); const v = c.read(ea); c.y = v; c.nz(v); }
        c.edge();
        c.fetchConst(0xB9);                 // lda $4FF6,Y
        { const v = absYRead(c, 0x4FF6); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x85);                 // sta $87
        { const ea = c.fetchConst(0x87); c.write(ea, c.a); }
        c.edge();
        c.fetchConst(0xB9);                 // lda $4EDE,Y
        { const v = absYRead(c, 0x4EDE); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x38);                 // sec
        { c.readConst(c.pc, 0xFD); c.c = 1; }
        c.edge();
        c.fetchConst(0xFD);                 // sbc $6B4D,X
        { const v = absXRead(c, 0x6B4D); c.sbc(v); }
        c.edge();
        c.fetchConst(0xC9);                 // cmp #$02
        { const v = c.fetchConst(0x02); c.cmp(c.a, v); }
        c.edge();
        branch(c, 0xB0, 0x10, c.c === 1, 0x65);   // bcs @Next
        if (c.c !== 1) {
          c.fetchConst(0x65);               // adc $74
          { const ea = c.fetchConst(0x74); const v = c.read(ea); c.adc(v); }
          c.edge();
          c.fetchConst(0xBC);               // ldy $6B4B,X
          { const v = absXRead(c, 0x6B4B); c.y = v; c.nz(v); }
          c.edge();
          c.fetchConst(0x79);               // adc $6BC7,Y
          { const v = absYRead(c, 0x6BC7); c.adc(v); }
          c.edge();
          c.fetchConst(0xA8);               // tay
          { c.readConst(c.pc, 0xB9); c.y = c.a; c.nz(c.y); }
          c.edge();
          c.fetchConst(0xB9);               // lda $6BCE,Y
          { const v = absYRead(c, 0x6BCE); c.a = v; c.nz(v); }
          c.edge();
          c.fetchConst(0x25);               // and $87
          { const ea = c.fetchConst(0x87); const v = c.read(ea); c.a &= v; c.nz(c.a); }
          c.edge();
          branch(c, 0xD0, 0x06, c.z === 0, 0xE8);   // bne @Clash
          if (c.z === 0) {
            c.fetchConst(0xA9);             // lda #$00
            { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
            c.edge();
            c.fetchConst(0x9D);             // sta $6B51,X
            absXWrite(c, 0x6B51, c.a);
            c.edge();
            c.fetchConst(0x20);             // jsr bomb_shot_fx
            {
              const slo = c.fetchConst(0x1D);
              c.read(0x100 | c.sp);
              const sr = c.pc;
              c.push(sr >> 8); c.push(sr & 0xFF);
              const shi = c.readConst(c.pc, 0x6B);
              c.pc = (shi << 8) | slo;
            }
            c.edge();
            return;
          }
        }
      }
    }
    c.fetchConst(0xE8);                     // @Next: inx
    { c.readConst(c.pc, 0xE0); c.x = (c.x + 1) & 0xFF; c.nz(c.x); }
    c.edge();
    c.fetchConst(0xE0);                     // cpx #$02
    { const v = c.fetchConst(0x02); c.cmp(c.x, v); }
    c.edge();
    branch(c, 0x90, 0xC4, c.c === 0, 0x60); // bcc @Loop
    if (c.c === 0) continue;
    doRts(c, 0x60);
    return;
  }
}

/* $6018-$60AD: scan the five para records for one in the shell's column and
 * row window, test the para body mask, then spawn shrapnel and update the
 * para/score state.  Hand-written semantic version: all scans, branch dummy
 * fetches, indexed dummy reads and stack pushes mirror the original stream. */
function testParaShotImpl(c) {
  c.fetchConst(0xA6);                       // ldx $7D
  { const v = zpRead(c, 0x7D); c.x = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xBD);                       // lda $4EDE,X
  { const v = absXRead(c, 0x4EDE); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x85);                       // sta $81
  { const ea = c.fetchConst(0x81); c.write(ea, c.a); }
  c.edge();
  c.fetchConst(0xA2);                       // ldx #$00
  { const v = c.fetchConst(0x00); c.x = v; c.nz(v); }
  c.edge();
  for (;;) {                                // @Loop_6021
    c.fetchConst(0xBD);                     // lda $436E,X
    { const v = absXRead(c, 0x436E); c.a = v; c.nz(v); }
    c.edge();
    let taken = c.z === 1;
    branch(c, 0xF0, 0x29, taken, 0xBD);     // beq @Next
    if (!taken) {
      c.fetchConst(0xBD);                   // lda $436F,X
      { const v = absXRead(c, 0x436F); c.a = v; c.nz(v); }
      c.edge();
      c.fetchConst(0xC5);                   // cmp $81
      { const ea = c.fetchConst(0x81); const v = c.read(ea); c.cmp(c.a, v); }
      c.edge();
      taken = c.z === 0;
      branch(c, 0xD0, 0x22, taken, 0xA5);   // bne @Next
      if (!taken) {
        c.fetchConst(0xA5);                 // lda $7F
        { const v = zpRead(c, 0x7F); c.a = v; c.nz(v); }
        c.edge();
        c.fetchConst(0x38);                 // sec
        { c.readConst(c.pc, 0xFD); c.c = 1; }
        c.edge();
        c.fetchConst(0xFD);                 // sbc $4371,X
        { const v = absXRead(c, 0x4371); c.sbc(v); }
        c.edge();
        taken = c.n === 1;
        branch(c, 0x30, 0x1A, taken, 0xC9); // bmi @Next
        if (!taken) {
          c.fetchConst(0xC9);               // cmp #$0A
          { const v = c.fetchConst(0x0A); c.cmp(c.a, v); }
          c.edge();
          taken = c.c === 1;
          branch(c, 0xB0, 0x16, taken, 0xA8); // bcs @Next
          if (!taken) {
            c.fetchConst(0xA8);             // tay
            { c.readConst(c.pc, 0xBD); c.y = c.a; c.nz(c.y); }
            c.edge();
            c.fetchConst(0xBD);             // lda $436E,X
            { const v = absXRead(c, 0x436E); c.a = v; c.nz(v); }
            c.edge();
            taken = c.n === 0;
            branch(c, 0x10, 0x04, taken, 0xC0); // bpl @WithChute
            let withChute = taken;
            if (!taken) {
              c.fetchConst(0xC0);           // cpy #$04
              { const v = c.fetchConst(0x04); c.cmp(c.y, v); }
              c.edge();
              taken = c.c === 0;
              branch(c, 0x90, 0x0C, taken, 0x84); // bcc @Next
              withChute = !taken;
            }
            if (withChute) {                // @WithChute_6043
              c.fetchConst(0x84);           // sty $83
              { const ea = c.fetchConst(0x83); c.write(ea, c.y); }
              c.edge();
              c.fetchConst(0xB9);           // lda $60AE,Y
              { const v = absYRead(c, 0x60AE); c.a = v; c.nz(v); }
              c.edge();
              c.fetchConst(0xA4);           // ldy $7D
              { const ea = c.fetchConst(0x7D); const v = c.read(ea); c.y = v; c.nz(v); }
              c.edge();
              c.fetchConst(0x39);           // and $4FF6,Y
              { const v = absYRead(c, 0x4FF6); c.a &= v; c.nz(c.a); }
              c.edge();
              taken = c.z === 0;
              branch(c, 0xD0, 0x0A, taken, 0x8A); // bne @Clash
              if (taken) {
                c.fetchConst(0x86);         // stx $82
                { const ea = c.fetchConst(0x82); c.write(ea, c.x); }
                c.edge();
                c.fetchConst(0xA9);         // lda #$00
                { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
                c.edge();
                c.fetchConst(0xA4);         // ldy $83
                { const ea = c.fetchConst(0x83); const v = c.read(ea); c.y = v; c.nz(v); }
                c.edge();
                c.fetchConst(0xC0);         // cpy #$04
                { const v = c.fetchConst(0x04); c.cmp(c.y, v); }
                c.edge();
                taken = c.c === 1;
                branch(c, 0xB0, 0x02, taken, 0xA9); // bcs @HitBody
                if (!taken) {
                  c.fetchConst(0xA9);       // lda #$01
                  { const v = c.fetchConst(0x01); c.a = v; c.nz(v); }
                  c.edge();
                }
                c.fetchConst(0x48);         // pha
                { c.readConst(c.pc, 0xC9); c.push(c.a); }
                c.edge();
                c.fetchConst(0xC9);         // cmp #$00
                { const v = c.fetchConst(0x00); c.cmp(c.a, v); }
                c.edge();
                taken = c.z === 1;
                branch(c, 0xF0, 0x04, taken, 0xA9); // beq @HitBody1_606E
                if (taken) {
                  c.fetchConst(0xA9);       // lda #$04
                  { const v = c.fetchConst(0x04); c.a = v; c.nz(v); }
                  c.edge();
                } else {
                  c.fetchConst(0xA9);       // lda #$03
                  { const v = c.fetchConst(0x03); c.a = v; c.nz(v); }
                  c.edge();
                  branch(c, 0xD0, 0x02, true, 0xA9); // bne @SetSound
                }
                c.fetchConst(0x8D);         // sta $6CD5
                { const elo = c.fetchConst(0xD5), ehi = c.fetchConst(0x6C); c.write((ehi << 8) | elo, c.a); }
                c.edge();
                c.fetchConst(0xA9);         // lda #$00
                { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
                c.edge();
                c.fetchConst(0x8D);         // sta $6CD6
                { const elo = c.fetchConst(0xD6), ehi = c.fetchConst(0x6C); c.write((ehi << 8) | elo, c.a); }
                c.edge();
                c.fetchConst(0xBD);         // lda $436F,X
                { const v = absXRead(c, 0x436F); c.a = v; c.nz(v); }
                c.edge();
                c.fetchConst(0x48);         // pha
                { c.readConst(c.pc, 0xA9); c.push(c.a); }
                c.edge();
                c.fetchConst(0xA9);         // lda #$00
                { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
                c.edge();
                c.fetchConst(0x48);         // pha
                { c.readConst(c.pc, 0xBD); c.push(c.a); }
                c.edge();
                c.fetchConst(0xBD);         // lda $4371,X
                { const v = absXRead(c, 0x4371); c.a = v; c.nz(v); }
                c.edge();
                c.fetchConst(0x48);         // pha
                { c.readConst(c.pc, 0xA9); c.push(c.a); }
                c.edge();
                c.fetchConst(0xA9);         // lda #$00
                { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
                c.edge();
                c.fetchConst(0x48);         // pha
                { c.readConst(c.pc, 0xA9); c.push(c.a); }
                c.edge();
                c.fetchConst(0xA9);         // lda #$02
                { const v = c.fetchConst(0x02); c.a = v; c.nz(v); }
                c.edge();
                c.fetchConst(0x48);         // pha
                { c.readConst(c.pc, 0x20); c.push(c.a); }
                c.edge();
                c.fetchConst(0x20);         // jsr add_shrapnel
                {
                  const slo = c.fetchConst(0x0E);
                  c.read(0x100 | c.sp);
                  const sr = c.pc;
                  c.push(sr >> 8); c.push(sr & 0xFF);
                  const shi = c.readConst(c.pc, 0x51);
                  c.pc = (shi << 8) | slo;
                }
                c.edge();
                return;
              }
            }
          }
        }
      }
    }
    c.fetchConst(0x8A);                     // @Next: txa
    { c.readConst(c.pc, 0x18); c.a = c.x; c.nz(c.a); }
    c.edge();
    c.fetchConst(0x18);                     // clc
    { c.readConst(c.pc, 0x69); c.c = 0; }
    c.edge();
    c.fetchConst(0x69);                     // adc #$05
    { const v = c.fetchConst(0x05); c.adc(v); }
    c.edge();
    c.fetchConst(0xAA);                     // tax
    { c.readConst(c.pc, 0xC9); c.x = c.a; c.nz(c.x); }
    c.edge();
    c.fetchConst(0xC9);                     // cmp #$28
    { const v = c.fetchConst(0x28); c.cmp(c.a, v); }
    c.edge();
    branch(c, 0x90, 0xC9, c.c === 0, 0x60); // bcc @Loop
    if (c.c === 0) continue;
    doRts(c, 0x60);
    return;
  }
}


/* ---- shared tiny emitters for the hand-written update_shells ---- */
function ldaImm(c, v) { c.fetchConst(0xA9); const b = c.fetchConst(v); c.a = b; c.nz(b); c.edge(); }
function ldxImm(c, v) { c.fetchConst(0xA2); const b = c.fetchConst(v); c.x = b; c.nz(b); c.edge(); }
function ldyImm(c, v) { c.fetchConst(0xA0); const b = c.fetchConst(v); c.y = b; c.nz(b); c.edge(); }
function ldaZp(c, a) { c.fetchConst(0xA5); const v = zpRead(c, a); c.a = v; c.nz(v); c.edge(); }
function staZp(c, a) { c.fetchConst(0x85); zpWrite(c, a, c.a); c.edge(); }
function stxZp(c, a) { c.fetchConst(0x86); zpWrite(c, a, c.x); c.edge(); }
function styZp(c, a) { c.fetchConst(0x84); zpWrite(c, a, c.y); c.edge(); }
function ldxZp(c, a) { c.fetchConst(0xA6); const v = zpRead(c, a); c.x = v; c.nz(v); c.edge(); }
function ldyZp(c, a) { c.fetchConst(0xA4); const v = zpRead(c, a); c.y = v; c.nz(v); c.edge(); }
function ldaAbs(c, base) { c.fetchConst(0xAD); const v = absRead(c, base); c.a = v; c.nz(v); c.edge(); }
function ldaAbsX(c, base) { c.fetchConst(0xBD); const v = absXRead(c, base); c.a = v; c.nz(v); c.edge(); }
function ldyAbsX(c, base) { c.fetchConst(0xBC); const v = absXRead(c, base); c.y = v; c.nz(v); c.edge(); }
function ldxAbsY(c, base) { c.fetchConst(0xBE); const v = absYRead(c, base); c.x = v; c.nz(v); c.edge(); }
function ldaAbsY(c, base) { c.fetchConst(0xB9); const v = absYRead(c, base); c.a = v; c.nz(v); c.edge(); }
function staAbsY(c, base) {
  c.fetchConst(0x99);
  const elo = c.fetchConst(base & 0xFF), ehi = c.fetchConst(base >> 8);
  const eb = (ehi << 8) | elo, ea = (eb + c.y) & 0xFFFF;
  c.read((eb & 0xFF00) | (ea & 0xFF));      // STA abs,Y dummy read (always)
  c.write(ea, c.a);
  c.edge();
}
function adcZp(c, a) { c.fetchConst(0x65); c.adc(zpRead(c, a)); c.edge(); }
function sbcZp(c, a) { c.fetchConst(0xE5); c.sbc(zpRead(c, a)); c.edge(); }
function adcImm(c, v) { c.fetchConst(0x69); c.adc(c.fetchConst(v)); c.edge(); }
function cmpImm(c, v) { c.fetchConst(0xC9); c.cmp(c.a, c.fetchConst(v)); c.edge(); }
function cpxImm(c, v) { c.fetchConst(0xE0); c.cmp(c.x, c.fetchConst(v)); c.edge(); }
function cpyImm(c, v) { c.fetchConst(0xC0); c.cmp(c.y, c.fetchConst(v)); c.edge(); }
function eorImm(c, v) { c.fetchConst(0x49); const b = c.fetchConst(v); c.a ^= b; c.nz(c.a); c.edge(); }
function aslA(c, dummy) { c.fetchConst(0x0A); c.readConst(c.pc, dummy); c.a = c.asl(c.a); c.edge(); }
function tax(c, dummy) { c.fetchConst(0xAA); c.readConst(c.pc, dummy); c.x = c.a; c.nz(c.x); c.edge(); }
function tay(c, dummy) { c.fetchConst(0xA8); c.readConst(c.pc, dummy); c.y = c.a; c.nz(c.y); c.edge(); }
function tya(c, dummy) { c.fetchConst(0x98); c.readConst(c.pc, dummy); c.a = c.y; c.nz(c.a); c.edge(); }
function clc(c, dummy) { c.fetchConst(0x18); c.readConst(c.pc, dummy); c.c = 0; c.edge(); }
function sec(c, dummy) { c.fetchConst(0x38); c.readConst(c.pc, dummy); c.c = 1; c.edge(); }
function inx(c, dummy) { c.fetchConst(0xE8); c.readConst(c.pc, dummy); c.x = (c.x + 1) & 0xFF; c.nz(c.x); c.edge(); }
function dex(c, dummy) { c.fetchConst(0xCA); c.readConst(c.pc, dummy); c.x = (c.x - 1) & 0xFF; c.nz(c.x); c.edge(); }
function dey(c, dummy) { c.fetchConst(0x88); c.readConst(c.pc, dummy); c.y = (c.y - 1) & 0xFF; c.nz(c.y); c.edge(); }
function decZp(c, a) { c.fetchConst(0xC6); zpDec(c, a); c.edge(); }
function eorIndY(c, zp) { c.fetchConst(0x51); c.a ^= indYRead(c, zp); c.nz(c.a); c.edge(); }
function staIndY(c, zp) { c.fetchConst(0x91); indYWrite(c, zp, c.a); c.edge(); }
function andIndY(c, zp) { c.fetchConst(0x31); c.a &= indYRead(c, zp); c.nz(c.a); c.edge(); }
function jmpAbs(c, target) {
  c.fetchConst(0x4C); c.fetchConst(target & 0xFF); c.fetchConst(target >> 8);
  c.pc = target; c.edge();
}
function jsrPush(c, lo, hi) {
  c.fetchConst(0x20);
  const slo = c.fetchConst(lo);
  c.read(0x100 | c.sp);
  const sr = c.pc;
  c.push(sr >> 8); c.push(sr & 0xFF);
  const shi = c.readConst(c.pc, hi);
  c.pc = (shi << 8) | slo;
  c.edge();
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

/* $5EAC-$5FCF: walk the eight shell slots; erase the old pixel, integrate the
 * 16-bit dx/dy delta (gun-angle table when steerable, stored vector otherwise),
 * step the shell pixel by pixel testing hi-res pixels for a hit against
 * paras/bombs/fliers, redraw at the new position, disable off-screen shells.
 * Hand-written: full bus access and cycle fidelity, incl. the inactive-slot
 * busy-wait ($5EB5-$5EC3, ~5.5K cycles/slot) reproduced instruction by
 * instruction. */
function updateShellsImpl(c) {
  ldyImm(c, 0x00);                            // $5EAC
  for (;;) {                                  // $5EAE ShellLoop
    styZp(c, 0x78);                           // $5EAE
    ldaAbsY(c, 0x42F5);                       // $5EB0 status
    const active = c.z === 0;
    branch(c, 0xD0, 0x15, active, 0xA0);      // $5EB3 bne EraseShell
    let flow = "next";
    if (!active) {
      ldyImm(c, 0x08);                        // $5EB5
      for (;;) {                              // $5EB7 Loop1
        ldxImm(c, 0x00);                      // $5EB7
        for (;;) {                            // $5EB9 Loop2 (X++ per pass)
          inx(c, 0xCA); dex(c, 0xE8); inx(c, 0xCA); dex(c, 0xE8); inx(c, 0xE0);
          cpxImm(c, 0x30);                    // $5EBE
          const back = c.z === 1;
          branch(c, 0xF0, 0xF7, back, 0x88);  // $5EC0 beq Loop2
          if (!back) break;
        }
        dey(c, 0xD0);                         // $5EC2
        const again = c.z === 0;
        branch(c, 0xD0, 0xF2, again, 0xA4);   // $5EC3 bne Loop1
        if (!again) break;
      }
      ldyZp(c, 0x78);                         // $5EC5
      jmpAbs(c, 0x5FC2);                      // $5EC7
    } else {
      ldxAbsY(c, 0x42F8);                     // $5ECA X = shell_y_hi
      ldaAbsX(c, 0x4D5E); staZp(c, 0x77);     // $5ECD hires ptr (old y)
      ldaAbsX(c, 0x4E1E); staZp(c, 0x76);
      ldxAbsY(c, 0x42F6);                     // $5ED7 X = shell_x_hi
      ldyAbsX(c, 0x4EDE);                     // $5EDA Y = xc_to_byte
      ldaAbsX(c, 0x4FF6);                     // $5EDD A = xc_to_pixel
      eorIndY(c, 0x76);                       // $5EE0 erase old pixel
      staIndY(c, 0x76);
      ldaAbs(c, 0x60AD);                      // $5EE4 is_steerable
      const steerable = c.z === 0;
      branch(c, 0xD0, 0x19, steerable, 0xA6); // $5EE7
      if (!steerable) {
        ldxZp(c, 0x78);                       // $5EE9
        ldaAbsX(c, 0x42FA); staZp(c, 0x7A);   // dx hi/lo
        ldaAbsX(c, 0x42FB); staZp(c, 0x79);
        ldaAbsX(c, 0x42FC); staZp(c, 0x7C);   // dy hi/lo
        ldaAbsX(c, 0x42FD); staZp(c, 0x7B);
        jmpAbs(c, 0x5F1C);                    // $5EFF jmp Comm
      } else {
        ldaAbs(c, 0x42EA);                    // $5F02 gun angle
        aslA(c, 0x0A); aslA(c, 0xAA); tax(c, 0xBD);
        ldaAbsX(c, 0x60B8); staZp(c, 0x7B);   // dy lo/hi, dx lo/hi tables
        ldaAbsX(c, 0x60B9); staZp(c, 0x7C);
        ldaAbsX(c, 0x60BA); staZp(c, 0x79);
        ldaAbsX(c, 0x60BB); staZp(c, 0x7A);
      }
      ldxZp(c, 0x78);                         // $5F1C Comm: mirror pos
      ldaAbsX(c, 0x42F6); staZp(c, 0x7D);
      ldaAbsX(c, 0x42F7); staZp(c, 0x7E);
      ldaAbsX(c, 0x42F8); staZp(c, 0x7F);
      ldaAbsX(c, 0x42F9); staZp(c, 0x80);
      ldaAbs(c, 0x60AD);                      // $5F32 pixel-step counter
      eorImm(c, 0x01); aslA(c, 0x0A); aslA(c, 0x69);
      adcImm(c, 0x08); staZp(c, 0x84);
      flow = "move";
      for (;;) {                              // $5F3D MoveLoop
        ldaZp(c, 0x7E); clc(c, 0x65); adcZp(c, 0x79); staZp(c, 0x7E); // x lo
        ldaZp(c, 0x7D); adcZp(c, 0x7A); staZp(c, 0x7D);               // x hi
        const xOff = c.z === 1;
        branch(c, 0xF0, 0x6F, xOff, 0xA5);    // $5F4A beq DisableShell
        if (xOff) { flow = "disable"; break; }
        ldaZp(c, 0x80); sec(c, 0xE5); sbcZp(c, 0x7B); staZp(c, 0x80); // y lo
        ldaZp(c, 0x7F); sbcZp(c, 0x7C); staZp(c, 0x7F);               // y hi
        cmpImm(c, 0xBE);                      // $5F59 off the top?
        const yOff = c.c === 1;
        branch(c, 0xB0, 0x5E, yOff, 0xAA);    // $5F5B bcs DisableShell
        if (yOff) { flow = "disable"; break; }
        tax(c, 0xBD);                         // $5F5D X = y_hi
        ldaAbsX(c, 0x4D5E); staZp(c, 0x77);   // rebuild hires ptr (new y)
        ldaAbsX(c, 0x4E1E); staZp(c, 0x76);
        ldxZp(c, 0x7D);                       // $5F68 X = x_hi
        ldyAbsX(c, 0x4EDE); ldaAbsX(c, 0x4FF6);
        andIndY(c, 0x76);                     // $5F70 pixel hit?
        const noHit = c.z === 1;
        branch(c, 0xF0, 0x23, noHit, 0x86);   // $5F72 beq NoColl
        if (!noHit) {
          stxZp(c, 0x85); styZp(c, 0x86); ldxZp(c, 0x78);  // $5F74 save X/Y
          jsrPush(c, 0x18, 0x60); callChain(c, 0x5F7D);    // $5F7A test_para_shot
          if (c.pc !== 0x5F7D) return;
          const paraMiss = c.c === 0;
          branch(c, 0x90, 0x3C, paraMiss, 0x20);           // $5F7D bcc DisableShell
          if (paraMiss) { flow = "disable"; break; }
          jsrPush(c, 0xCF, 0x5F); callChain(c, 0x5F82);    // $5F7F test_bomb_shot
          if (c.pc !== 0x5F82) return;
          const bombMiss = c.c === 0;
          branch(c, 0x90, 0x37, bombMiss, 0xA4);           // $5F82
          if (bombMiss) { flow = "disable"; break; }
          ldyZp(c, 0x7D); ldxAbsY(c, 0x4EDE); ldaAbsY(c, 0x4FF6); ldyZp(c, 0x7F);
          jsrPush(c, 0x8A, 0x68); callChain(c, 0x5F91);    // $5F8E test_flier_shot
          if (c.pc !== 0x5F91) return;
          const flierMiss = c.c === 0;
          branch(c, 0x90, 0x28, flierMiss, 0xA6);          // $5F91
          if (flierMiss) { flow = "disable"; break; }
          ldxZp(c, 0x85); ldyZp(c, 0x86);                  // $5F93 restore
        }
        decZp(c, 0x84);                       // $5F97 NoColl
        const more = c.z === 0;
        branch(c, 0xD0, 0xA2, more, 0xBD);    // $5F99 bne MoveLoop
        if (more) continue;
        ldaAbsX(c, 0x4FF6);                   // $5F9B draw new pixel
        eorIndY(c, 0x76); staIndY(c, 0x76);
        ldyZp(c, 0x78);                       // $5FA2 store pos back
        ldaZp(c, 0x7D); staAbsY(c, 0x42F6);
        ldaZp(c, 0x7E); staAbsY(c, 0x42F7);
        ldaZp(c, 0x7F); staAbsY(c, 0x42F8);
        ldaZp(c, 0x80); staAbsY(c, 0x42F9);
        jmpAbs(c, 0x5FC2);                    // $5FB8
        flow = "next";
        break;
      }
    }
    if (flow === "disable") {                 // $5FBB DisableShell
      ldyZp(c, 0x78);
      ldaImm(c, 0x00);
      staAbsY(c, 0x42F5);
    }
    tya(c, 0x18); clc(c, 0x69);               // $5FC2 NextShell
    adcImm(c, 0x09); tay(c, 0xC0);
    cpyImm(c, 0x48);
    const done = c.c === 1;
    branch(c, 0xB0, 0x03, done, 0x4C);        // $5FC9 bcs Return
    if (done) break;
    jmpAbs(c, 0x5EAE);                        // $5FCB jmp ShellLoop
  }
  doRts(c, 0x60);                             // $5FCE
}


/* $5DEA-$5E83: find a free shell slot (stride 9, eight slots), seed its
 * position/velocity from the gun-angle tables, XOR the muzzle pixel into the
 * hires page, arm the fire sound and reduce the score.  Hand-written with the
 * original branch dummy fetches, abs,X write dummy reads and the reduce_score
 * JSR replayed through the dispatcher. */
function fireShellImpl(c) {
  c.fetchConst(0xAD);                       // $5DEA lda $42E8
  { const v = absRead(c, 0x42E8); c.a = v; c.nz(v); }
  c.edge();
  branch(c, 0xD0, 0x10, c.z === 0, 0xA2);   // bne Return
  if (c.z === 0) { doRts(c, 0x60); return; }
  c.fetchConst(0xA2);                       // $5DEF ldx #$00
  { const v = c.fetchConst(0x00); c.x = v; c.nz(v); }
  c.edge();
  for (;;) {                                // $5DF1 FindLoop
    c.fetchConst(0xBD);                     // lda $42F5,X
    { const v = absXRead(c, 0x42F5); c.a = v; c.nz(v); }
    c.edge();
    const found = c.z === 1;
    branch(c, 0xF0, 0x0A, found, 0x8A);     // beq FoundSlot
    if (found) break;
    c.fetchConst(0x8A);                     // txa
    { c.readConst(c.pc, 0x18); c.a = c.x; c.nz(c.a); }
    c.edge();
    c.fetchConst(0x18);                     // clc
    { c.readConst(c.pc, 0x69); c.c = 0; }
    c.edge();
    c.fetchConst(0x69);                     // adc #$09
    { const v = c.fetchConst(0x09); c.adc(v); }
    c.edge();
    c.fetchConst(0xAA);                     // tax
    { c.readConst(c.pc, 0xE0); c.x = c.a; c.nz(c.x); }
    c.edge();
    c.fetchConst(0xE0);                     // cpx #$48
    { const v = c.fetchConst(0x48); c.cmp(c.x, v); }
    c.edge();
    const more = c.c === 0;
    branch(c, 0x90, 0xF2, more, 0x60);      // bcc FindLoop
    if (!more) { doRts(c, 0x60); return; }
  }
  c.fetchConst(0xA9);                       // $5E00 lda #$01
  { const v = c.fetchConst(0x01); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x9D);                       // sta $42F5,X
  absXWrite(c, 0x42F5, c.a);
  c.edge();
  c.fetchConst(0xA9);                       // $5E05 lda #$00
  { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x9D);                       // sta $42F7,X
  absXWrite(c, 0x42F7, c.a);
  c.edge();
  c.fetchConst(0x9D);                       // $5E0A sta $42F9,X
  absXWrite(c, 0x42F9, c.a);
  c.edge();
  c.fetchConst(0xAD);                       // lda $42EA
  { const v = absRead(c, 0x42EA); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x0A);                       // asl A
  { c.readConst(c.pc, 0x0A); c.a = c.asl(c.a); }
  c.edge();
  c.fetchConst(0x0A);                       // asl A
  { c.readConst(c.pc, 0xA8); c.a = c.asl(c.a); }
  c.edge();
  c.fetchConst(0xA8);                       // tay
  { c.readConst(c.pc, 0xB9); c.y = c.a; c.nz(c.y); }
  c.edge();
  c.fetchConst(0xB9);                       // $5E13 lda $60B8,Y
  { const v = absYRead(c, 0x60B8); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x9D);                       // sta $42FD,X
  absXWrite(c, 0x42FD, c.a);
  c.edge();
  c.fetchConst(0xB9);                       // $5E19 lda $60B9,Y
  { const v = absYRead(c, 0x60B9); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x9D);                       // sta $42FC,X
  absXWrite(c, 0x42FC, c.a);
  c.edge();
  c.fetchConst(0xB9);                       // $5E1F lda $60BA,Y
  { const v = absYRead(c, 0x60BA); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x9D);                       // sta $42FB,X
  absXWrite(c, 0x42FB, c.a);
  c.edge();
  c.fetchConst(0xB9);                       // $5E25 lda $60BB,Y
  { const v = absYRead(c, 0x60BB); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x9D);                       // sta $42FA,X
  absXWrite(c, 0x42FA, c.a);
  c.edge();
  c.fetchConst(0xAC);                       // $5E2B ldy $42EA
  { const v = absRead(c, 0x42EA); c.y = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xB9);                       // lda $469D,Y
  { const v = absYRead(c, 0x469D); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xA8);                       // tay
  { c.readConst(c.pc, 0xB9); c.y = c.a; c.nz(c.y); }
  c.edge();
  c.fetchConst(0xB9);                       // $5E32 lda $5E83,Y
  { const v = absYRead(c, 0x5E83); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x9D);                       // sta $42F6,X
  absXWrite(c, 0x42F6, c.a);
  c.edge();
  c.fetchConst(0x4D);                       // $5E38 eor $42E4
  { const v = absRead(c, 0x42E4); c.a ^= v; c.nz(c.a); }
  c.edge();
  c.fetchConst(0x8D);                       // sta $42E4
  absWrite(c, 0x42E4, c.a);
  c.edge();
  c.fetchConst(0xB9);                       // $5E3E lda $5E84,Y
  { const v = absYRead(c, 0x5E84); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x9D);                       // sta $42F8,X
  absXWrite(c, 0x42F8, c.a);
  c.edge();
  c.fetchConst(0xA8);                       // tay
  { c.readConst(c.pc, 0xB9); c.y = c.a; c.nz(c.y); }
  c.edge();
  c.fetchConst(0xB9);                       // $5E45 lda $4D5E,Y
  { const v = absYRead(c, 0x4D5E); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x85);                       // sta $77
  zpWrite(c, 0x77, c.a);
  c.edge();
  c.fetchConst(0x4D);                       // eor $42E5
  { const v = absRead(c, 0x42E5); c.a ^= v; c.nz(c.a); }
  c.edge();
  c.fetchConst(0x8D);                       // sta $42E5
  absWrite(c, 0x42E5, c.a);
  c.edge();
  c.fetchConst(0xB9);                       // $5E50 lda $4E1E,Y
  { const v = absYRead(c, 0x4E1E); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x85);                       // sta $76
  zpWrite(c, 0x76, c.a);
  c.edge();
  c.fetchConst(0x4D);                       // eor $42E4
  { const v = absRead(c, 0x42E4); c.a ^= v; c.nz(c.a); }
  c.edge();
  c.fetchConst(0x8D);                       // sta $42E4
  absWrite(c, 0x42E4, c.a);
  c.edge();
  c.fetchConst(0xBD);                       // $5E5B lda $42F6,X
  { const v = absXRead(c, 0x42F6); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xAA);                       // tax
  { c.readConst(c.pc, 0xBC); c.x = c.a; c.nz(c.x); }
  c.edge();
  c.fetchConst(0xBC);                       // ldy $4EDE,X
  { const v = absXRead(c, 0x4EDE); c.y = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xBD);                       // lda $4FF6,X
  { const v = absXRead(c, 0x4FF6); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x51);                       // eor ($76),Y
  { const v = indYRead(c, 0x76); c.a ^= v; c.nz(c.a); }
  c.edge();
  c.fetchConst(0x91);                       // sta ($76),Y
  indYWrite(c, 0x76, c.a);
  c.edge();
  c.fetchConst(0xAD);                       // $5E69 lda $6CD5
  { const v = absRead(c, 0x6CD5); c.a = v; c.nz(v); }
  c.edge();
  const neg = c.n === 1;
  branch(c, 0x30, 0x04, neg, 0xC9);         // bmi Neg
  if (!neg) {
    c.fetchConst(0xC9);                     // cmp #$01
    { const v = c.fetchConst(0x01); c.cmp(c.a, v); }
    c.edge();
    const sub = c.z === 0;
    branch(c, 0xD0, 0x09, sub, 0xA2);       // bne SubPoint
    if (sub) { /* fall through to SubPoint */ }
    else {
      c.fetchConst(0xA2);                   // $5E72 ldx #$01
      { const v = c.fetchConst(0x01); c.x = v; c.nz(v); }
      c.edge();
      c.fetchConst(0x8E);                   // stx $6CD5
      absWrite(c, 0x6CD5, c.x);
      c.edge();
      c.fetchConst(0xCA);                   // dex
      { c.readConst(c.pc, 0x8E); c.x = (c.x - 1) & 0xFF; c.nz(c.x); }
      c.edge();
      c.fetchConst(0x8E);                   // stx $6CD6
      absWrite(c, 0x6CD6, c.x);
      c.edge();
    }
  } else {
    c.fetchConst(0xA2);                     // $5E72 ldx #$01
    { const v = c.fetchConst(0x01); c.x = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x8E);                     // stx $6CD5
    absWrite(c, 0x6CD5, c.x);
    c.edge();
    c.fetchConst(0xCA);                     // dex
    { c.readConst(c.pc, 0x8E); c.x = (c.x - 1) & 0xFF; c.nz(c.x); }
    c.edge();
    c.fetchConst(0x8E);                     // stx $6CD6
    absWrite(c, 0x6CD6, c.x);
    c.edge();
  }
  c.fetchConst(0xA9);                       // $5E7B lda #$01
  { const v = c.fetchConst(0x01); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xA2);                       // ldx #$00
  { const v = c.fetchConst(0x00); c.x = v; c.nz(v); }
  c.edge();
  jsrPush(c, 0xE6, 0x5B);                   // $5E7F jsr reduce_score
  callChain(c, 0x5E82);
  if (c.pc !== 0x5E82) return;
  doRts(c, 0x60);                           // $5E82 rts
}
const routines = [
  { name: "fire_shell", entry: 0x5dea, spans: [[0x5dea, 0x5e83]], impl: fireShellImpl,
    doc: "Allocate a shell, set velocity from gun angle, draw muzzle (hand-written JS)." },
  { name: "update_shells", entry: 0x5eac, spans: [[0x5eac, 0x5fcf]], impl: updateShellsImpl,
    doc: "Move shells, test para/bomb/flier collisions, erase old pixels (hand-written JS)." },
  { name: "test_bomb_shot", entry: 0x5fcf, spans: [[0x5fcf, 0x6018]], impl: testBombShotImpl,
    doc: "Test shell against the two falling bombs (hand-written JS)." },
  { name: "test_para_shot", entry: 0x6018, spans: [[0x6018, 0x60ad]],
    impl: testParaShotImpl,
    doc: "Test shell against para body masks and award score (hand-written JS)." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("shells", routines, functions, gen);
