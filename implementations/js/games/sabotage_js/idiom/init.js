"use strict";
const { makeShell, makeImpl, makeDomain, doRts, branch,
        absRead, absWrite, absXRead, absXWrite, zpWrite, zpInc, indYWrite } = require("./shell.js");
const { doDrawScoreImpl, jsrPush } = require("./score.js");
const { drawGunBaseImpl } = require("./sound.js");
const { functions: textFunctions } = require("./text.js");   // print_title span shell

/* $4000-$400E: zero the current/high score and fall through into WarmInit.
 * Hand-written semantic version: same bus accesses and cycle count. */
function coldInitImpl(c) {
  c.fetchConst(0xA9);                       // lda #$00
  { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x8D);                       // sta cur_score
  { const elo = c.fetchConst(0xEB), ehi = c.fetchConst(0x42); c.write((ehi << 8) | elo, c.a); }
  c.edge();
  c.fetchConst(0x8D);                       // sta cur_score+1
  { const elo = c.fetchConst(0xEC), ehi = c.fetchConst(0x42); c.write((ehi << 8) | elo, c.a); }
  c.edge();
  c.fetchConst(0x8D);                       // sta high_score
  { const elo = c.fetchConst(0xE6), ehi = c.fetchConst(0x42); c.write((ehi << 8) | elo, c.a); }
  c.edge();
  c.fetchConst(0x8D);                       // sta high_score+1
  { const elo = c.fetchConst(0xE7), ehi = c.fetchConst(0x42); c.write((ehi << 8) | elo, c.a); }
  c.edge();
}

/* Instruction micro-emitters: each reproduces the exact opcode/operand
 * fetches, dummy reads and flag writes of the original instruction, then
 * closes the cycle edge (house style of the hand-written domains). */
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
function staAbs(c, base) {
  c.fetchConst(0x8D);
  absWrite(c, base, c.a);
  c.edge();
}
function staZp(c, addr) {
  c.fetchConst(0x85);
  zpWrite(c, addr, c.a);
  c.edge();
}
function staAbsX(c, base) {
  c.fetchConst(0x9D);
  absXWrite(c, base, c.a);                  // STA abs,X: dummy read always
  c.edge();
}
function ldaAbsX(c, base) {
  c.fetchConst(0xBD);
  { const v = absXRead(c, base); c.a = v; c.nz(v); }
  c.edge();
}
function ldaAbs(c, base) {
  c.fetchConst(0xAD);
  { const v = absRead(c, base); c.a = v; c.nz(v); }
  c.edge();
}
function cmpAbs(c, base) {
  c.fetchConst(0xCD);
  { const v = absRead(c, base); c.cmp(c.a, v); }
  c.edge();
}
function jmpAbs(c, target) {
  c.fetchConst(0x4C);
  c.fetchConst(target & 0xFF);
  c.fetchConst(target >> 8);
  c.pc = target;
  c.edge();
}
function staIndY(c, zp) {
  c.fetchConst(0x91);
  indYWrite(c, zp, c.a);                    // STA (zp),Y: dummy read always
  c.edge();
}
function dex(c, dummy) {
  c.fetchConst(0xCA);
  { c.readConst(c.pc, dummy); c.x = (c.x - 1) & 0xFF; c.nz(c.x); }
  c.edge();
}
function dey(c, dummy) {
  c.fetchConst(0x88);
  { c.readConst(c.pc, dummy); c.y = (c.y - 1) & 0xFF; c.nz(c.y); }
  c.edge();
}
function iny(c, dummy) {
  c.fetchConst(0xC8);
  { c.readConst(c.pc, dummy); c.y = (c.y + 1) & 0xFF; c.nz(c.y); }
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

/* $5CEC-$5DE9 init_game: clear the shell/bomb/flier/shrapnel entity arrays,
 * reset gun state, wipe $2000-$3FFF (32 pages through the ($76),Y pointer),
 * repaint the ground rows (two lines $BF/$BE) and score-box frames ($BD..$AF),
 * redraw the gun base, zero the score and tail-jump DrawScore.
 * Hand-written semantic version: same bus accesses and cycle count as the
 * original instruction stream, loops instead of per-instruction stubs. */
function initGameImpl(c) {
  ldxImm(c, 0x48);                          // ldx #$48
  ldaImm(c, 0x00);                          // lda #$00
  for (;;) {                                // @Loop_5CF0 clear shell block
    staAbsX(c, 0x42F4);                     // sta shell_base,X
    dex(c, 0xD0);                           // dex (dummy reads the BNE opcode)
    const taken = c.z === 0;
    branch(c, 0xD0, 0xFA, taken, 0xA2);     // bne @Loop_5CF0
    if (!taken) break;
  }
  ldxImm(c, 0x01);                          // ldx #$01
  for (;;) {                                // @Loop_5CF8 clear bomb old/current arrays
    staAbsX(c, 0x6B49); staAbsX(c, 0x6B4B); staAbsX(c, 0x6B4D); staAbsX(c, 0x6B4F);
    staAbsX(c, 0x6B51); staAbsX(c, 0x6B53); staAbsX(c, 0x6B55); staAbsX(c, 0x6B57);
    dex(c, 0x10);                           // dex (dummy reads the BPL opcode)
    const taken = c.n === 0;
    branch(c, 0x10, 0xE5, taken, 0xA2);     // bpl @Loop_5CF8
    if (!taken) break;
  }
  ldxImm(c, 0x28);                          // ldx #$28
  ldaImm(c, 0x00);                          // lda #$00
  for (;;) {                                // @Loop_5D17 clear flier array
    staAbsX(c, 0x4344);                     // sta flier_base,X
    dex(c, 0xD0);
    const taken = c.z === 0;
    branch(c, 0xD0, 0xFA, taken, 0xA2);     // bne @Loop_5D17
    if (!taken) break;
  }
  ldxImm(c, 0x0D);                          // ldx #$0D
  for (;;) {                                // @Loop_5D1F clear shrapnel arrays
    ldaImm(c, 0x00);                        // lda #$00
    staAbsX(c, 0x58A4); staAbsX(c, 0x58EA); staAbsX(c, 0x5896);
    staAbsX(c, 0x58DC); staAbsX(c, 0x586C); staAbsX(c, 0x5888);
    ldaImm(c, 0x03);                        // lda #$03 (ground line home for fragments)
    staAbsX(c, 0x587A); staAbsX(c, 0x58CE); staAbsX(c, 0x585E);
    staAbsX(c, 0x585E);                     // (original stores shrp_xhi twice)
    staAbsX(c, 0x58B2); staAbsX(c, 0x58C0);
    dex(c, 0x10);
    const taken = c.n === 0;
    branch(c, 0x10, 0xD5, taken, 0xA9);     // bpl @Loop_5D1F
    if (!taken) break;
  }
  ldaImm(c, 0x34);                          // lda #$34
  staAbs(c, 0x42EA);                        // sta cur_gun_angle
  ldaImm(c, 0x00);                          // lda #$00
  staAbs(c, 0x42E8);                        // sta gun_destroy_timer
  staAbs(c, 0x5B28);                        // sta sabotage_side
  staAbs(c, 0x5B27);
  staAbs(c, 0x6C5B);
  ldaImm(c, 0x00);                          // lda #$00
  ldxImm(c, 0x24);                          // ldx #$24
  for (;;) {                                // @Loop_5D61 clear ground height tables
    staAbsX(c, 0x43E5);                     // sta ground_height_0,X
    staAbsX(c, 0x43BD);                     // sta unused_43bd?,X
    dex(c, 0xD0);
    const taken = c.z === 0;
    branch(c, 0xD0, 0xF7, taken, 0xA9);     // bne @Loop_5D61
    if (!taken) break;
  }
  ldaImm(c, 0x04);                          // lda #$04
  staAbs(c, 0x43F6); staAbs(c, 0x43F7); staAbs(c, 0x43F8); staAbs(c, 0x43F9);
  ldaImm(c, 0x03);                          // lda #$03
  staAbs(c, 0x43F5); staAbs(c, 0x43FA);
  ldaImm(c, 0x20);                          // lda #$20
  staZp(c, 0x77);                           // sta $77 (page pointer hi)
  ldaImm(c, 0x00);                          // lda #$00
  staZp(c, 0x76);                           // sta $76
  ldxImm(c, 0x20);                          // ldx #$20
  c.fetchConst(0xA8);                       // tay (Y=0; dummy reads the STA opcode)
  { c.readConst(c.pc, 0x91); c.y = c.a; c.nz(c.y); }
  c.edge();
  for (;;) {                                // @ClearLoop: wipe $20 pages via ($76),Y
    for (;;) {
      staIndY(c, 0x76);                     // sta ($76),Y
      iny(c, 0xD0);                         // iny (dummy reads the BNE opcode)
      const takenY = c.z === 0;
      branch(c, 0xD0, 0xFB, takenY, 0xE6);  // bne @ClearLoop (inner 256 bytes)
      if (!takenY) break;
    }
    c.fetchConst(0xE6); zpInc(c, 0x77);     // inc $77 (next page)
    c.edge();
    dex(c, 0xD0);                           // dex
    const takenX = c.z === 0;
    branch(c, 0xD0, 0xF6, takenX, 0xA2);    // bne @ClearLoop
    if (!takenX) break;
  }
  ldxImm(c, 0xBF);                          // ldx #$BF
  for (;;) {                                // @GroundLoop: repaint ground lines $BF,$BE (each twice)
    ldaAbsX(c, 0x4D5E);                     // lda hires_addr_hi,X
    staZp(c, 0x77);                         // sta $77
    ldaAbsX(c, 0x4E1E);                     // lda hires_addr_lo,X
    staZp(c, 0x76);                         // sta $76
    ldyImm(c, 0x24);                        // ldy #$24
    for (;;) {                              // @GroundLoop1: e/orange byte pairs down to Y=0
      c.fetchConst(0xAD);                   // lda ground_color_e
      { const v = absRead(c, 0x5649); c.a = v; c.nz(v); }
      c.edge();
      staIndY(c, 0x76);                     // sta ($76),Y
      dey(c, 0xAD);                         // dey (dummy reads the LDA opcode)
      c.fetchConst(0xAD);                   // lda ground_color_o
      { const v = absRead(c, 0x564A); c.a = v; c.nz(v); }
      c.edge();
      staIndY(c, 0x76);                     // sta ($76),Y
      dey(c, 0xD0);                         // dey (dummy reads the BNE opcode)
      const takenY = c.z === 0;
      branch(c, 0xD0, 0xF2, takenY, 0xCA);  // bne @GroundLoop1
      if (!takenY) break;
    }
    dex(c, 0xE0);                           // dex (dummy reads the CPX opcode)
    cpxImm(c, 0xBE);                        // cpx #$BE
    const taken = c.z === 1;
    branch(c, 0xF0, 0xE1, taken, 0xA2);     // beq @GroundLoop
    if (!taken) break;
  }
  ldxImm(c, 0xBD);                          // ldx #$BD
  for (;;) {                                // @BoxLoop: score-box frames $BD..$AF
    ldaAbsX(c, 0x4D5E);                     // lda hires_addr_hi,X
    staZp(c, 0x77);                         // sta $77
    ldaAbsX(c, 0x4E1E);                     // lda hires_addr_lo,X
    staZp(c, 0x76);                         // sta $76
    ldyImm(c, 0x10);                        // ldy #$10
    ldaImm(c, 0x7E);                        // lda #$7E
    staIndY(c, 0x76);                       // sta ($76),Y
    iny(c, 0xA9);                           // iny (dummy reads the LDA opcode)
    ldaImm(c, 0x7F);                        // lda #$7F
    for (;;) {                              // @BoxLoop1: top edge run $11..$14
      staIndY(c, 0x76);                     // sta ($76),Y
      iny(c, 0xC0);                         // iny (dummy reads the CPY opcode)
      cpyImm(c, 0x15);                      // cpy #$15
      const takenY = c.c === 0;
      branch(c, 0x90, 0xF9, takenY, 0xA9);  // bcc @BoxLoop1
      if (!takenY) break;
    }
    ldaImm(c, 0x3F);                        // lda #$3F
    staIndY(c, 0x76);                       // sta ($76),Y
    dex(c, 0xE0);                           // dex
    cpxImm(c, 0xAF);                        // cpx #$AF
    const taken = c.c === 1;
    branch(c, 0xB0, 0xDD, taken, 0x20);     // bcs @BoxLoop
    if (!taken) break;
  }
  jsrPush(c, 0x31, 0x6C);                   // jsr draw_gun_base
  drawGunBaseImpl(c);
  ldaImm(c, 0x00);                          // lda #$00
  staAbs(c, 0x42EB);                        // sta cur_score
  staAbs(c, 0x42EC);                        // sta cur_score+1
  c.fetchConst(0x4C);                       // jmp DrawScore ($5BDC)
  c.fetchConst(0xDC);
  c.fetchConst(0x5B);
  c.pc = 0x5BDC;
  c.edge();
  jsrPush(c, 0x12, 0x5C);                   // DrawScore: jsr do_draw_score
  doDrawScoreImpl(c);
  doRts(c, 0x60);                           // DrawScore: rts → back to init_game's caller
}

/* $400E-$4044 warm_init head: promote cur_score to high_score when it wins
 * (two-word compare $42EC/$42EB vs $42E7/$42E6), redraw the title page,
 * set text mode ($C051/$C054 reads, harmless latching) and prepare the
 * key-wait delay.  Hand-written up to $4037 (ldx #$00); the 256x65536
 * DEX/BNE pause loop ($4039) and its STX $C010 epilogue keep running from
 * the compiled stubs so tape pokes/buttons stay frame-interleaved
 * (makeImpl has no blockStop checkpoint).  print_title is still a span
 * shell: it is called inline and must come back by RTS at $402F. */
function warmInitImpl(c) {
  const notHigh = (function compare() {
    ldaAbs(c, 0x42EC);                        // lda cur_score+1
    cmpAbs(c, 0x42E7);                        // cmp high_score+1
    let taken = c.c === 0;
    branch(c, 0x90, 0x16, taken, 0xD0);       // bcc WarmInit_NotHigh
    if (taken) return true;
    taken = c.z === 0;
    branch(c, 0xD0, 0x08, taken, 0xAD);       // bne WarmInit_NewHigh
    if (taken) return false;
    ldaAbs(c, 0x42EB);                        // lda cur_score
    cmpAbs(c, 0x42E6);                        // cmp high_score
    taken = c.c === 0;
    branch(c, 0x90, 0x0C, taken, 0xAD);       // bcc WarmInit_NotHigh
    return taken;
  })();
  if (!notHigh) {                             // WarmInit_NewHigh
    ldaAbs(c, 0x42EC);                        // lda cur_score+1
    staAbs(c, 0x42E7);                        // sta high_score+1
    ldaAbs(c, 0x42EB);                        // lda cur_score
    staAbs(c, 0x42E6);                        // sta high_score
  }
  jsrPush(c, 0x8C, 0x6D);                     // jsr print_title
  textFunctions[0x6d8c](c);                   // span shell; RTS leaves pc=$402F
  if (c.pc !== 0x402F) return;                // early shell exit (stop/interrupt)
  ldaAbs(c, 0xC051);                          // lda $C051 TXTSET read
  ldaAbs(c, 0xC054);                          // lda $C054 TXTPAGE1 read
  ldyImm(c, 0x00);                            // ldy #$00
  ldxImm(c, 0x00);                            // ldx #$00
  // pc = $4039: DEX/BNE pause loop + STX $C010 continue as compiled stubs.
}

/* $42BC-$42D5 erase_and_start: the relocated-start stub wipes its own boot
 * pages $1D00-$1FFF (four pages through the ($74),Y pointer) and jumps into
 * cold_init.  Hand-written semantic version: same bus accesses and cycles. */
function eraseAndStartImpl(c) {
  ldxImm(c, 0x03);                          // ldx #$03
  ldaImm(c, 0x1D);                          // lda #$1D
  staZp(c, 0x75);                           // sta $75 (page hi)
  ldaImm(c, 0x00);                          // lda #$00
  staZp(c, 0x74);                           // sta $74
  ldyImm(c, 0x00);                          // ldy #$00
  for (;;) {                                // @EraseAndStart_Loop: 4 pages x 256
    for (;;) {
      staIndY(c, 0x74);                     // sta ($74),Y
      iny(c, 0xD0);                         // iny (dummy reads the BNE opcode)
      const takenY = c.z === 0;
      branch(c, 0xD0, 0xFB, takenY, 0xE6);  // bne @EraseAndStart_Loop (inner)
      if (!takenY) break;
    }
    c.fetchConst(0xE6); zpInc(c, 0x75);     // inc $75 (next page)
    c.edge();
    dex(c, 0xD0);                           // dex (dummy reads the BNE opcode)
    const takenX = c.z === 0;
    branch(c, 0xD0, 0xF6, takenX, 0x4C);    // bne @EraseAndStart_Loop
    if (!takenX) break;
  }
  jmpAbs(c, 0x4000);                        // jmp cold_init
}

const routines = [
  { name: "cold_init", entry: 0x4000, spans: [[0x4000, 0x400e]], impl: coldInitImpl,
    doc: "Clear score/high-score and fall into warm init (hand-written JS)." },
  { name: "warm_init", entry: 0x400e, spans: [[0x400e, 0x4044]], impl: warmInitImpl,
    doc: "Update high score, clear text, delay and wait for start key (hand-written JS head; delay loop stays stubbed)." },
  { name: "init_game", entry: 0x5cec, spans: [[0x5cec, 0x5de9]], impl: initGameImpl,
    doc: "Clear entities, ground, playfield and draw the initial score (hand-written JS)." },
  { name: "erase_and_start", entry: 0x42bc, spans: [[0x42bc, 0x42d5]], impl: eraseAndStartImpl,
    doc: "Startup stub: clear $1D00-$1FFF, then jump to cold_init (hand-written JS)." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("init", routines, functions, gen);
