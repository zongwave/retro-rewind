"use strict";
const { makeShell, makeImpl, doRts, branch, zpRead, absXRead, absXWrite, absYRead, makeDomain } = require("./shell.js");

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

const routines = [
  { name: "fire_shell", entry: 0x5dea, spans: [[0x5dea, 0x5e83]],
    doc: "Allocate a shell, set velocity from gun angle, draw muzzle." },
  { name: "update_shells", entry: 0x5eac, spans: [[0x5eac, 0x5fcf]],
    doc: "Move shells, test para/bomb/flier collisions, erase old pixels." },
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
