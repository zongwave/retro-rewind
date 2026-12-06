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

const routines = [
  { name: "fire_shell", entry: 0x5dea, spans: [[0x5dea, 0x5e83]],
    doc: "Allocate a shell, set velocity from gun angle, draw muzzle." },
  { name: "update_shells", entry: 0x5eac, spans: [[0x5eac, 0x5fcf]],
    doc: "Move shells, test para/bomb/flier collisions, erase old pixels." },
  { name: "test_bomb_shot", entry: 0x5fcf, spans: [[0x5fcf, 0x6018]], impl: testBombShotImpl,
    doc: "Test shell against the two falling bombs (hand-written JS)." },
  { name: "test_para_shot", entry: 0x6018, spans: [[0x6018, 0x60ad]],
    doc: "Test shell against para body masks and award score." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("shells", routines, functions, gen);
