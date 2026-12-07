"use strict";
const { makeShell, makeImpl, doRts, branch, makeDomain,
        absRead, absXRead, zpWrite, indYWrite } = require("./shell.js");

/* $718A-$7199: latch the column and load the text-row pointer from
 * text_line_addrs[row*2].  Hand-written semantic version. */
function setTextPtrImpl(c) {
  c.fetchConst(0x86);                       // stx $78
  { const ea = c.fetchConst(0x78); c.write(ea, c.x); }
  c.edge();
  c.fetchConst(0x98);                       // tya
  { c.readConst(c.pc, 0x0A); c.a = c.y; c.nz(c.a); }
  c.edge();
  c.fetchConst(0x0A);                       // asl A
  { c.readConst(c.pc, 0xA8); c.a = c.asl(c.a); }
  c.edge();
  c.fetchConst(0xA8);                       // tay
  { c.readConst(c.pc, 0xB9); c.y = c.a; c.nz(c.y); }
  c.edge();
  c.fetchConst(0xB9);                       // lda text_line_addrs,Y
  {
    const elo = c.fetchConst(0xA3), ehi = c.fetchConst(0x71);
    const eb = (ehi << 8) | elo, ea = (eb + c.y) & 0xffff;
    if ((ea & 0xff00) !== (eb & 0xff00)) c.read((eb & 0xff00) | (ea & 0xff));
    const v = c.read(ea); c.a = v; c.nz(v);
  }
  c.edge();
  c.fetchConst(0x85);                       // sta $76
  { const ea = c.fetchConst(0x76); c.write(ea, c.a); }
  c.edge();
  c.fetchConst(0xB9);                       // lda text_line_addrs+1,Y
  {
    const elo = c.fetchConst(0xA4), ehi = c.fetchConst(0x71);
    const eb = (ehi << 8) | elo, ea = (eb + c.y) & 0xffff;
    if ((ea & 0xff00) !== (eb & 0xff00)) c.read((eb & 0xff00) | (ea & 0xff));
    const v = c.read(ea); c.a = v; c.nz(v);
  }
  c.edge();
  c.fetchConst(0x85);                       // sta $77
  { const ea = c.fetchConst(0x77); c.write(ea, c.a); }
  c.edge();
  doRts(c, 0x60);
}

/* $719A-$71A2: write A|$80 to (out_ptr),Y, then advance the column.  This is
 * a hand-written semantic version: same bus reads/writes and cycle count as
 * the five original instructions. */
function outputCharImpl(c) {
  c.fetchConst(0xA4);                       // ldy $78
  { const ea = c.fetchConst(0x78); const v = c.read(ea); c.y = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x09);                       // ora #$80
  { const v = c.fetchConst(0x80); c.a |= v; c.nz(c.a); }
  c.edge();
  c.fetchConst(0x91);                       // sta ($76),Y
  {
    const ez = c.fetchConst(0x76);
    const elo = c.read(ez), ehi = c.read((ez + 1) & 0xff);
    const eb = (ehi << 8) | elo, ea = (eb + c.y) & 0xffff;
    c.read((eb & 0xff00) | (ea & 0xff));    // 6502 dummy read
    c.write(ea, c.a);
  }
  c.edge();
  c.fetchConst(0xE6);                       // inc $78
  {
    const ea = c.fetchConst(0x78);
    const v0 = c.read(ea); c.write(ea, v0);
    const v = (v0 + 1) & 0xff; c.nz(v); c.write(ea, v);
  }
  c.edge();
  doRts(c, 0x60);
}

/* Emulate the 6 bus cycles of a JSR to a target we are about to inline. */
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

/* $7160-$7165: CLC / ADC #$30 / JMP output_char.  Inlined so the caller keeps
 * control after output_char's RTS. */
function printDec16Char(c) {
  c.fetchConst(0x18);                       // clc
  { c.readConst(c.pc, 0x69); c.c = 0; }
  c.edge();
  c.fetchConst(0x69);                       // adc #$30
  { const v = c.fetchConst(0x30); c.adc(v); }
  c.edge();
  c.fetchConst(0x4C);                       // jmp output_char
  { c.fetchConst(0x9A); c.fetchConst(0x71); c.pc = 0x719A; }
  c.edge();
  outputCharImpl(c);                        // RTS back to the JSR caller
}

/* $7155-$7165: suppress leading zeroes, then print one BCD digit. */
function printDec16Maybe(c) {
  c.fetchConst(0xA6);                       // ldx $7E
  { const ea = c.fetchConst(0x7E); const v = c.read(ea); c.x = v; c.nz(v); }
  c.edge();
  branch(c, 0xD0, 0x07, c.z === 0, 0x85);   // bne PrintChar
  if (c.z === 0) { printDec16Char(c); return; }
  c.fetchConst(0x85);                       // sta $7E
  { const ea = c.fetchConst(0x7E); c.write(ea, c.a); }
  c.edge();
  c.fetchConst(0xC9);                       // cmp #$00
  { const v = c.fetchConst(0x00); c.cmp(c.a, v); }
  c.edge();
  branch(c, 0xD0, 0x01, c.z === 0, 0x60);   // bne PrintChar
  if (c.z === 0) { printDec16Char(c); return; }
  doRts(c, 0x60);                           // rts
}

/* $7131-$7165: print $7C/$7D as four BCD digits, suppressing leading zeroes
 * except for the final digit.  Hand-written semantic version. */
function printDec16Impl(c) {
  c.fetchConst(0xA2);                       // ldx #$00
  { const v = c.fetchConst(0x00); c.x = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x86);                       // stx $7E
  { const ea = c.fetchConst(0x7E); c.write(ea, c.x); }
  c.edge();

  c.fetchConst(0xA5);                       // lda $7D
  { const ea = c.fetchConst(0x7D); const v = c.read(ea); c.a = v; c.nz(v); }
  c.edge();
  for (let i = 0; i < 4; i++) {             // lsr A x4
    c.fetchConst(0x4A);
    { c.readConst(c.pc, 0x4A); c.a = c.lsr(c.a); }
    c.edge();
  }
  jsrPush(c, 0x55, 0x71);                   // jsr PrintMaybe
  printDec16Maybe(c);

  c.fetchConst(0xA5);                       // lda $7D
  { const ea = c.fetchConst(0x7D); const v = c.read(ea); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x29);                       // and #$0F
  { const v = c.fetchConst(0x0F); c.a &= v; c.nz(c.a); }
  c.edge();
  jsrPush(c, 0x55, 0x71);                   // jsr PrintMaybe
  printDec16Maybe(c);

  c.fetchConst(0xA5);                       // lda $7C
  { const ea = c.fetchConst(0x7C); const v = c.read(ea); c.a = v; c.nz(v); }
  c.edge();
  for (let i = 0; i < 4; i++) {             // lsr A x4
    c.fetchConst(0x4A);
    { c.readConst(c.pc, 0x4A); c.a = c.lsr(c.a); }
    c.edge();
  }
  jsrPush(c, 0x55, 0x71);                   // jsr PrintMaybe
  printDec16Maybe(c);

  c.fetchConst(0xA5);                       // lda $7C
  { const ea = c.fetchConst(0x7C); const v = c.read(ea); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x29);                       // and #$0F
  { const v = c.fetchConst(0x0F); c.a &= v; c.nz(c.a); }
  c.edge();
  c.fetchConst(0x4C);                       // jmp PrintChar
  { c.fetchConst(0x60); c.fetchConst(0x71); c.pc = 0x7160; }
  c.edge();
  printDec16Char(c);
}

/* $7166-$7189: print the high-bit-terminated string that follows the JSR in
 * the caller's instruction stream.  PLA reads the pushed return address as
 * data, then the loop starts one byte later (the last JSR operand byte).
 * Hand-written semantic version. */
function printStringImpl(c) {
  jsrPush(c, 0x8A, 0x71);                   // jsr set_text_ptr
  setTextPtrImpl(c);                        // RTS to $7169

  c.fetchConst(0x68);                       // pla
  { c.readConst(c.pc, 0x85); c.read(0x100 | c.sp); c.a = c.pull(); c.nz(c.a); }
  c.edge();
  c.fetchConst(0x85);                       // sta $7A
  { const ea = c.fetchConst(0x7A); c.write(ea, c.a); }
  c.edge();
  c.fetchConst(0x68);                       // pla
  { c.readConst(c.pc, 0x85); c.read(0x100 | c.sp); c.a = c.pull(); c.nz(c.a); }
  c.edge();
  c.fetchConst(0x85);                       // sta $7B
  { const ea = c.fetchConst(0x7B); c.write(ea, c.a); }
  c.edge();

  for (;;) {
    c.fetchConst(0xE6);                     // inc $7A
    { const ea = c.fetchConst(0x7A); const v0 = c.read(ea); c.write(ea, v0); const v = (v0 + 1) & 0xFF; c.nz(v); c.write(ea, v); }
    c.edge();
    branch(c, 0xD0, 0x02, c.z === 0, 0xE6); // bne NoInc
    if (c.z === 1) {
      c.fetchConst(0xE6);                   // inc $7B
      { const ea = c.fetchConst(0x7B); const v0 = c.read(ea); c.write(ea, v0); const v = (v0 + 1) & 0xFF; c.nz(v); c.write(ea, v); }
      c.edge();
    }
    c.fetchConst(0xA0);                     // ldy #$00
    { const v = c.fetchConst(0x00); c.y = v; c.nz(v); }
    c.edge();
    c.fetchConst(0xB1);                     // lda ($7A),Y
    {
      const ez = c.fetchConst(0x7A);
      const elo = c.read(ez), ehi = c.read((ez + 1) & 0xFF);
      const eb = (ehi << 8) | elo, ea = (eb + c.y) & 0xFFFF;
      if ((ea & 0xFF00) !== (eb & 0xFF00)) c.read((eb & 0xFF00) | (ea & 0xFF));
      const v = c.read(ea); c.a = v; c.nz(v);
    }
    c.edge();
    branch(c, 0xF0, 0x08, c.z === 1, 0x09); // beq Bail
    if (c.z === 1) break;
    c.fetchConst(0x09);                     // ora #$80
    { const v = c.fetchConst(0x80); c.a |= v; c.nz(c.a); }
    c.edge();
    jsrPush(c, 0x9A, 0x71);                 // jsr output_char
    outputCharImpl(c);                      // RTS to $7180
    c.fetchConst(0x4C);                     // jmp Loop
    { c.fetchConst(0x6F); c.fetchConst(0x71); c.pc = 0x716F; }
    c.edge();
  }

  c.fetchConst(0xA5);                       // lda $7B
  { const ea = c.fetchConst(0x7B); const v = c.read(ea); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x48);                       // pha
  { c.readConst(c.pc, 0xA5); c.push(c.a); }
  c.edge();
  c.fetchConst(0xA5);                       // lda $7A
  { const ea = c.fetchConst(0x7A); const v = c.read(ea); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x48);                       // pha
  { c.readConst(c.pc, 0x60); c.push(c.a); }
  c.edge();
  doRts(c, 0x60);                           // rts
}


/* $6D8C-$7130: clear the 24 text rows and print the title, score, high score
 * and instruction page.  The 24 print_string calls each carry their string
 * inline, so the JSR return address is pushed normally and print_string's
 * PLA-based reader returns to the first instruction after the string.
 * Hand-written semantic version: same bus accesses and cycle count. */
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
function ldaAbs(c, base) {
  c.fetchConst(0xAD);
  const v = absRead(c, base);
  c.a = v; c.nz(v);
  c.edge();
}
function ldaAbsX(c, base) {
  c.fetchConst(0xBD);
  const v = absXRead(c, base);
  c.a = v; c.nz(v);
  c.edge();
}
function staZp(c, addr) {
  c.fetchConst(0x85);
  zpWrite(c, addr, c.a);
  c.edge();
}
function callPrintString(czv, ret) {
  jsrPush(czv, 0x66, 0x71);                 // jsr print_string
  printStringImpl(czv);
  return czv.pc === ret;
}
function callPrintDec16(c, ret) {
  jsrPush(c, 0x31, 0x71);                   // jsr print_dec16
  printDec16Impl(c);
  return c.pc === ret;
}

function printTitleImpl(c) {
  ldxImm(c, 0x2E);                          // ldx #$2E
  for (;;) {
    ldaAbsX(c, 0x71A3);                     // lda text_line_addrs,X
    staZp(c, 0x76);                         // sta $76
    ldaAbsX(c, 0x71A4);                     // lda text_line_addrs+1,X
    staZp(c, 0x77);                         // sta $77
    ldaImm(c, 0xA0);                        // lda #$A0
    ldyImm(c, 0x27);                        // ldy #$27
    for (;;) {
      c.fetchConst(0x91);                   // sta ($76),Y
      indYWrite(c, 0x76, c.a);
      c.edge();
      c.fetchConst(0x88);                   // dey
      { c.readConst(c.pc, 0x10); c.y = (c.y - 1) & 0xFF; c.nz(c.y); }
      c.edge();
      const taken = c.n === 0;
      branch(c, 0x10, 0xFB, taken, 0xCA);   // bpl LineLoop
      if (!taken) break;
    }
    c.fetchConst(0xCA);                     // dex
    { c.readConst(c.pc, 0xCA); c.x = (c.x - 1) & 0xFF; c.nz(c.x); }
    c.edge();
    c.fetchConst(0xCA);                     // dex
    { c.readConst(c.pc, 0x10); c.x = (c.x - 1) & 0xFF; c.nz(c.x); }
    c.edge();
    const taken = c.n === 0;
    branch(c, 0x10, 0xE9, taken, 0xA2);     // bpl ClearLoop
    if (!taken) break;
  }

  ldxImm(c, 0x06); ldyImm(c, 0x00);         // ******** SABOTAGE ********
  if (!callPrintString(c, 0x6DC9)) return;
  ldxImm(c, 0x06); ldyImm(c, 0x01);         // **BY MARK ALLEN**
  if (!callPrintString(c, 0x6DED)) return;
  ldxImm(c, 0x05); ldyImm(c, 0x03);         // SCORE:
  if (!callPrintString(c, 0x6DFB)) return;

  ldaAbs(c, 0x42EC); staZp(c, 0x7D);        // lda cur_score+1
  ldaAbs(c, 0x42EB); staZp(c, 0x7C);        // lda cur_score
  if (!callPrintDec16(c, 0x6E08)) return;

  ldxImm(c, 0x15); ldyImm(c, 0x03);         // HIGH SCORE:
  if (!callPrintString(c, 0x6E1B)) return;

  ldaAbs(c, 0x42E7); staZp(c, 0x7D);        // lda high_score+1
  ldaAbs(c, 0x42E6); staZp(c, 0x7C);        // lda high_score
  if (!callPrintDec16(c, 0x6E28)) return;

  ldxImm(c, 0x00); ldyImm(c, 0x05);         // THE OBJECT OF  SABOTAGE ...
  if (!callPrintString(c, 0x6E58)) return;
  ldxImm(c, 0x00); ldyImm(c, 0x06);         // MANY POINTS AS POSSIBLE ...
  if (!callPrintString(c, 0x6E88)) return;
  ldxImm(c, 0x00); ldyImm(c, 0x07);         // DESTROYS YOUR GUN  EMPLACEMENT.
  if (!callPrintString(c, 0x6EB8)) return;
  ldxImm(c, 0x00); ldyImm(c, 0x08);         // MAY BE DESTROYED EITHER ...
  if (!callPrintString(c, 0x6EE8)) return;
  ldxImm(c, 0x00); ldyImm(c, 0x09);         // ENEMY BOMB  OR  BY  SABOTAGE ...
  if (!callPrintString(c, 0x6F18)) return;
  ldxImm(c, 0x00); ldyImm(c, 0x0A);         // PARATROOPERS  HAVE  REACHED ...
  if (!callPrintString(c, 0x6F48)) return;
  ldxImm(c, 0x00); ldyImm(c, 0x0B);         // THE GUN MAY BE CONTROLLED ...
  if (!callPrintString(c, 0x6F78)) return;
  ldxImm(c, 0x00); ldyImm(c, 0x0C);         // OR THE  KEYBOARD.  IF YOU ARE ...
  if (!callPrintString(c, 0x6FA8)) return;
  ldxImm(c, 0x00); ldyImm(c, 0x0D);         // KEYBOARD
  if (!callPrintString(c, 0x6FB8)) return;

  ldaImm(c, 0x2C);                          // lda #$2C
  jsrPush(c, 0x9A, 0x71);                   // jsr output_char
  outputCharImpl(c);
  if (c.pc !== 0x6FBD) return;

  ldxImm(c, 0x09); ldyImm(c, 0x0D);         //   PRESSING  'D'  WILL MOVE  THE
  if (!callPrintString(c, 0x6FE4)) return;
  ldxImm(c, 0x00); ldyImm(c, 0x0E);         // GUN COUNTER-CLOCKWISE AND  'F' ...
  if (!callPrintString(c, 0x7014)) return;
  ldxImm(c, 0x00); ldyImm(c, 0x0F);         // IT CLOCKWISE.  ANY OTHER KEY ...
  if (!callPrintString(c, 0x7044)) return;
  ldxImm(c, 0x00); ldyImm(c, 0x10);         // SHELL.  FIRING A SHELL  COSTS ...
  if (!callPrintString(c, 0x7074)) return;
  ldxImm(c, 0x0C); ldyImm(c, 0x11);         // TARGET  POINTS
  if (!callPrintString(c, 0x708C)) return;
  ldxImm(c, 0x0C); ldyImm(c, 0x12);         // ======    ======
  if (!callPrintString(c, 0x70A4)) return;
  ldxImm(c, 0x0C); ldyImm(c, 0x13);         // BOMB          25
  if (!callPrintString(c, 0x70BC)) return;
  ldxImm(c, 0x0C); ldyImm(c, 0x14);         // HELICOPTER     5
  if (!callPrintString(c, 0x70D4)) return;
  ldxImm(c, 0x0C); ldyImm(c, 0x15);         // JET            5
  if (!callPrintString(c, 0x70EC)) return;
  ldxImm(c, 0x0C); ldyImm(c, 0x16);         // PARATROOPER    2
  if (!callPrintString(c, 0x7104)) return;
  ldxImm(c, 0x02); ldyImm(c, 0x17);         // DO YOU WANT  STEERABLE SHELLS (Y/N)?
  if (!callPrintString(c, 0x7130)) return;

  doRts(c, 0x60);                           // rts
}

const routines = [
  { name: "print_title", entry: 0x6d8c, spans: [[0x6d8c, 0x7131]], impl: printTitleImpl,
    doc: "Clear the text page and print title, score, high score and instructions (hand-written JS)." },
  { name: "print_dec16", entry: 0x7131, spans: [[0x7131, 0x7166]], impl: printDec16Impl,
    doc: "Print the 16-bit value in $7C/$7D as four decimal digits (hand-written JS)." },
  { name: "print_string", entry: 0x7166, spans: [[0x7166, 0x718a]], impl: printStringImpl,
    doc: "Print a high-bit-terminated string through OutputChar (hand-written JS)." },
  { name: "set_text_ptr", entry: 0x718a, spans: [[0x718a, 0x719a]], impl: setTextPtrImpl,
    doc: "Load a text-page row pointer from text_line_addrs (hand-written JS)." },
  { name: "output_char", entry: 0x719a, spans: [[0x719a, 0x71a3]], impl: outputCharImpl,
    doc: "Store one high-bit-set character and advance the column (hand-written JS)." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("text", routines, functions, gen);
