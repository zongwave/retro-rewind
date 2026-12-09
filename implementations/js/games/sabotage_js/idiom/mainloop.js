"use strict";
const { makeShell, makeImpl, makeDomain, branch, absRead, absWrite, absInc, absDec, absXRead, absXWrite } = require("./shell.js");
const { jsrPush } = require("./score.js");

/* Micro-emitters (house style, cf. init.js): reproduce the exact
 * opcode/operand fetches, dummy reads and flags, then close the cycle edge. */
function ldaAbs(c, base) {
  c.fetchConst(0xAD);
  { const v = absRead(c, base); c.a = v; c.nz(v); }
  c.edge();
}
function ldaImm(c, v0) {
  c.fetchConst(0xA9);
  { const v = c.fetchConst(v0); c.a = v; c.nz(v); }
  c.edge();
}
function staAbs(c, base) {
  c.fetchConst(0x8D);
  absWrite(c, base, c.a);
  c.edge();
}
function ldxAbs(c, base) {
  c.fetchConst(0xAE);
  { const v = absRead(c, base); c.x = v; c.nz(v); }
  c.edge();
}
function cpxImm(c, v0) {
  c.fetchConst(0xE0);
  { const v = c.fetchConst(v0); c.cmp(c.x, v); }
  c.edge();
}
function decAbs(c, base) {
  c.fetchConst(0xCE);
  absDec(c, base);
  c.edge();
}
function jmpAbs(c, target) {
  c.fetchConst(0x4C);
  c.fetchConst(target & 0xFF);
  c.fetchConst(target >> 8);
  c.pc = target;
  c.edge();
}


function stxAbs(c, base) {
  c.fetchConst(0x8E);
  absWrite(c, base, c.x);
  c.edge();
}
function incAbs(c, base) {
  c.fetchConst(0xEE);
  absInc(c, base);
  c.edge();
}
function txa(c, d) {
  c.fetchConst(0x8A);
  c.readConst(c.pc, d);
  c.a = c.x; c.nz(c.a);
  c.edge();
}
function tya(c, d) {
  c.fetchConst(0x98);
  c.readConst(c.pc, d);
  c.a = c.y; c.nz(c.a);
  c.edge();
}
function tay(c, d) {
  c.fetchConst(0xA8);
  c.readConst(c.pc, d);
  c.y = c.a; c.nz(c.y);
  c.edge();
}
function aslA(c, d) {
  c.fetchConst(0x0A);
  c.readConst(c.pc, d);
  const b = c.a;
  c.c = (b >> 7) & 1;
  c.a = (b << 1) & 0xFF;
  c.nz(c.a);
  c.edge();
}
function eorImm(c, v) {
  c.fetchConst(0x49);
  { const b = c.fetchConst(v); c.a ^= b; c.nz(c.a); }
  c.edge();
}
function cmpImm(c, v) {
  c.fetchConst(0xC9);
  { const b = c.fetchConst(v); c.cmp(c.a, b); }
  c.edge();
}
function adcImm(c, v) {
  c.fetchConst(0x69);
  { const b = c.fetchConst(v); c.adc(b); }
  c.edge();
}
function sbcImm(c, v) {
  c.fetchConst(0xE9);
  { const b = c.fetchConst(v); c.sbc(b); }
  c.edge();
}
function sbcAbsX(c, base) {
  c.fetchConst(0xFD);
  { const v = absXRead(c, base); c.sbc(v); }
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
function jsrTo(c, lo, hi, ret) {
  jsrPush(c, lo, hi);
  callChain(c, ret);
  return c.pc === ret;
}

/* $40B4-$40DD main_loop: per-frame entry dispatch.
 *  - delay_ctr $42D9 != 0: DEC it, jump straight into the update tail ($412A).
 *  - $42DA == 0: jump into the heli-mode counter block ($40F0, inside late_entry).
 *  - bomb_drop_ctr $42DB != 0: jump to the update tail.
 *  - otherwise arm the 100-frame delay ($42D9=$64), clear wave_counter/$42DA,
 *    and if difficulty != 5 fall through into late_entry ($40DD) to bump it.
 * Branch dummies are the real sequential bytes ($40B9=CE, $40C4=AD, $40C9=A9,
 * $40DD=E8).  Targets $412A/$40F0/$40DD stay in the late_entry span and are
 * picked up by the machine dispatcher on return. */
function mainLoopImpl(c) {
  ldaAbs(c, 0x42D9);                        // lda delay_ctr
  let taken = c.z === 1;
  branch(c, 0xF0, 0x06, taken, 0xCE);       // beq MainLoop_NotDelay
  if (!taken) {
    decAbs(c, 0x42D9);                      // dec delay_ctr
    jmpAbs(c, 0x412A);                      // jmp LateEntry_UpdateGame
    return;
  }
  ldaAbs(c, 0x42DA);                        // MainLoop_NotDelay: lda $42DA
  taken = c.z === 1;
  branch(c, 0xF0, 0x2C, taken, 0xAD);       // beq LateEntry_UpdModeCtr
  if (taken) return;                        // pc = $40F0 (late_entry span)
  ldaAbs(c, 0x42DB);                        // lda bomb_drop_ctr
  taken = c.z === 0;
  branch(c, 0xD0, 0x61, taken, 0xA9);       // bne LateEntry_UpdateGame
  if (taken) return;                        // pc = $412A
  ldaImm(c, 0x64);                          // lda #$64
  staAbs(c, 0x42D9);                        // sta delay_ctr
  ldaImm(c, 0x00);                          // lda #$00
  staAbs(c, 0x42EF);                        // sta wave_counter
  staAbs(c, 0x42DA);                        // sta $42DA
  ldxAbs(c, 0x42E0);                        // ldx difficulty
  cpxImm(c, 0x05);                          // cpx #$05
  taken = c.z === 1;
  branch(c, 0xF0, 0x4D, taken, 0xE8);       // beq LateEntry_UpdateGame
  // not taken: pc = $40DD, falls into late_entry span; dispatcher picks it up
}


/* $40DD-$4207 late_entry: the per-frame game update reached from main_loop.
 * Difficulty/wave bookkeeping, the scripted update fan-out, keyboard and
 * paddle gun aiming, shell firing, and the gun-destruction timer.  Tail JMPs
 * back to main_loop/$400E leave the dispatcher to run the next routine.
 * Hand-written; every JSR replays the real stack cycles and bails out if the
 * callee does not return normally. */
function lateEntryImpl(c) {
  c.fetchConst(0xE8);                           // $40DD inx
  { c.readConst(c.pc, 0x8E); c.x = (c.x + 1) & 0xFF; c.nz(c.x); }
  c.edge();
  stxAbs(c, 0x42E0);                            // $40DE stx difficulty
  staAbs(c, 0x42DB);                            // $40E1 sta bomb_drop_ctr
  c.fetchConst(0xBD);                           // $40E4 lda $440D,X
  { const v = absXRead(c, 0x440D); c.a = v; c.nz(v); }
  c.edge();
  staAbs(c, 0x42ED);                            // $40E7 sta para_drop_threshold
  c.fetchConst(0xBD);                           // $40EA lda $4413,X
  { const v = absXRead(c, 0x4413); c.a = v; c.nz(v); }
  c.edge();
  staAbs(c, 0x42EE);                            // $40ED sta flier_create_threshold
  incAbs(c, 0x42E2);                            // $40F0 inc heli_mode_ctr
  branch(c, 0xD0, 0x35, c.z === 0, 0xEE);       // $40F3 bne UpdateGame
  let skip = c.z === 0;
  if (!skip) {
    incAbs(c, 0x42E3);                          // $40F5
    ldaAbs(c, 0x42E3);                          // $40F8
    cmpImm(c, 0x03);                            // $40FB
    branch(c, 0x90, 0x2B, c.c === 0, 0xA9);     // $40FD bcc UpdateGame
    if (c.c === 0) skip = true;
  }
  if (!skip) {
    ldaImm(c, 0x00);                            // $40FF
    staAbs(c, 0x42E3);                          // $4101
    ldaImm(c, 0x06);                            // $4104
    staAbs(c, 0x42D9);                          // $4106
    incAbs(c, 0x42EF);                          // $4109 inc wave_counter
    ldaAbs(c, 0x42EF);                          // $410C
    cmpImm(c, 0x06);                            // $410F
    branch(c, 0x90, 0x17, c.c === 0, 0xA9);     // $4111 bcc UpdateGame
    if (c.c === 0) skip = true;
  }
  if (!skip) {
    ldaImm(c, 0x01);                            // $4113
    staAbs(c, 0x42EF);                          // $4115
    ldaImm(c, 0x64);                            // $4118
    staAbs(c, 0x42D9);                          // $411A
    staAbs(c, 0x42DA);                          // $411D
    ldxAbs(c, 0x42E0);                          // $4120
    c.fetchConst(0xE8);                         // $4123 inx
    { c.readConst(c.pc, 0x8A); c.x = (c.x + 1) & 0xFF; c.nz(c.x); }
    c.edge();
    txa(c, 0x0A);                               // $4124
    aslA(c, 0x0A);                              // $4125
    aslA(c, 0x8D);                              // $4126
    staAbs(c, 0x42DB);                          // $4127
  }
  ldaAbs(c, 0x4263);                            // $412A lda set_to_one
  branch(c, 0xF0, 0x22, c.z === 1, 0x20);       // $412D beq SkipMost
  if (c.z !== 1) {
    if (!jsrTo(c, 0xF8, 0x58, 0x4132)) return;  // $412F jsr check_sabotage
    if (!jsrTo(c, 0xBE, 0x4A, 0x4135)) return;  // $4132 jsr update_paras
    if (!jsrTo(c, 0x3F, 0x42, 0x4138)) return;  // $4135 jsr check_button
    if (!jsrTo(c, 0x5C, 0x6C, 0x413B)) return;  // $4138 jsr make_sounds
    if (!jsrTo(c, 0xAC, 0x5E, 0x413E)) return;  // $413B jsr update_shells
    if (!jsrTo(c, 0xD6, 0x69, 0x4141)) return;  // $413E jsr update_bombs
    decAbs(c, 0x42D6);                          // $4141 dec drop_event_ctr
    branch(c, 0xD0, 0x0B, c.z === 0, 0xA9);     // $4144 bne SkipMost
    if (c.z === 1) {
      ldaImm(c, 0x15);                          // $4146
      staAbs(c, 0x42D6);                        // $4148
      if (!jsrTo(c, 0x1C, 0x44, 0x414E)) return; // $414B jsr try_drop_para
      if (!jsrTo(c, 0x28, 0x69, 0x4151)) return; // $414E jsr try_drop_bomb
    }
  }
  if (!jsrTo(c, 0x7A, 0x42, 0x4154)) return;    // $4151 jsr do_updates
  ldaAbs(c, 0x42E8);                            // $4154 lda gun_destroy_timer
  branch(c, 0xD0, 0x03, c.z === 0, 0x20);       // $4157 bne SkipDraw
  if (c.z === 1) {
    if (!jsrTo(c, 0x24, 0x46, 0x415C)) return;  // $4159 jsr redraw_gun
  }
  if (!jsrTo(c, 0x3F, 0x42, 0x415F)) return;    // $415C jsr check_button
  decAbs(c, 0x42D7);                            // $415F dec $42D7
  branch(c, 0xD0, 0x08, c.z === 0, 0xA9);       // $4162 bne ReadKeyboard
  if (c.z === 1) {
    ldaImm(c, 0x0A);                            // $4164
    staAbs(c, 0x42D7);                          // $4166
    if (!jsrTo(c, 0x9A, 0x61, 0x416C)) return;  // $4169 jsr try_create_flier
  }
  ldaAbs(c, 0xC000);                            // $416C lda KBD
  branch(c, 0x10, 0x30, c.n === 0, 0xA2);       // $416F bpl NoKeyHit
  if (c.n !== 0) {
    c.fetchConst(0xA2);                         // $4171 ldx #$00
    { const v = c.fetchConst(0x00); c.x = v; c.nz(v); }
    c.edge();
    stxAbs(c, 0xC010);                          // $4173 stx KBDSTRB
    cmpImm(c, 0xC4);                            // $4176 cmp #$C4
    branch(c, 0xD0, 0x0D, c.z === 0, 0xAD);     // $4178 bne NotLfKey
    let setNew = false;
    if (c.z !== 1) {
      ldaAbs(c, 0x42E1);                        // $417A lda target_gun_angle
      adcImm(c, 0x05);                          // $417D adc #$05 (carry from CMP)
      cmpImm(c, 0x35);                          // $417F
      branch(c, 0x90, 0x15, c.c === 0, 0xA9);   // $4181 bcc SetNewPosn
      if (c.c === 0) setNew = true;
      else {
        ldaImm(c, 0x34);                        // $4183
        branch(c, 0xB0, 0x11, c.c === 1, 0xC9); // $4185 bcs SetNewPosn
        setNew = true;
      }
    }
    if (!setNew) {
      cmpImm(c, 0xC6);                          // $4187 cmp #$C6
      branch(c, 0xD0, 0x13, c.z === 0, 0xAD);   // $4189 bne NotRtKey
      if (c.z === 1) {
        ldaAbs(c, 0x42E1);                      // $418B
        sbcImm(c, 0x06);                        // $418E sbc #$06 (carry from CMP)
        branch(c, 0x30, 0x04, c.n === 1, 0xC9); // $4190 bmi IsNeg

        if (c.n !== 1) {
          cmpImm(c, 0x04);                      // $4192
          branch(c, 0xB0, 0x02, c.c === 1, 0xA9); // $4194 bcs SetNewPosn
          if (c.c !== 1) ldaImm(c, 0x04);       // $4196 IsNeg
        } else {
          ldaImm(c, 0x04);                      // $4196 IsNeg
        }
        setNew = true;
      }
    }
    if (setNew) {
      staAbs(c, 0x42E1);                        // $4198
      jmpAbs(c, 0x41A1);                        // $419B
    } else {
      if (!jsrTo(c, 0xEA, 0x5D, 0x41A1)) return; // $419E jsr fire_shell
    }
  }
  if (!jsrTo(c, 0x12, 0x42, 0x41A4)) return;    // $41A1 jsr read_paddle
  tay(c, 0x38);                                 // $41A4
  c.fetchConst(0x38);                           // $41A5 sec
  c.readConst(c.pc, 0xFD);
  c.c = 1;
  c.edge();
  sbcAbsX(c, 0x42DC);                           // $41A6 sbc paddle_prev,X
  cmpImm(c, 0xFF);                              // $41A9
  branch(c, 0xB0, 0x10, c.c === 1, 0xC9);       // $41AB bcs SmallMove
  if (c.c !== 1) {
    cmpImm(c, 0x02);                            // $41AD
    branch(c, 0x90, 0x0C, c.c === 0, 0x98);     // $41AF bcc SmallMove
    if (c.c !== 0) {
      tya(c, 0x9D);                             // $41B1
      absXWrite(c, 0x42DC, c.a);                // $41B2 sta paddle_prev,X
      c.edge();
      staAbs(c, 0x42E1);                        // $41B5
      ldaImm(c, 0x01);                          // $41B8
      staAbs(c, 0x42DF);                        // $41BA
    }
  }
  ldaAbs(c, 0x42DF);                            // $41BD
  branch(c, 0xD0, 0x08, c.z === 0, 0xAD);       // $41C0 bne NoFlip
  if (c.z === 1) {
    ldaAbs(c, 0x42DE);                          // $41C2
    eorImm(c, 0x01);                            // $41C5
    staAbs(c, 0x42DE);                          // $41C7
  }
  ldaAbs(c, 0x42E1);                            // $41CA
  c.fetchConst(0x38);                           // $41CD sec
  c.readConst(c.pc, 0xED);
  c.c = 1;
  c.edge();
  c.fetchConst(0xED);                           // $41CE sbc cur_gun_angle
  { const v = absRead(c, 0x42EA); c.sbc(v); }
  c.edge();
  branch(c, 0x10, 0x08, c.n === 0, 0xC9);       // $41D1 bpl AnglePos
  if (c.n !== 0) {
    cmpImm(c, 0xFC);                            // $41D3
    branch(c, 0xB0, 0x0A, c.c === 1, 0xA9);     // $41D5 bcs DeltaOkay
    if (c.c !== 1) {
      ldaImm(c, 0xFC);                          // $41D7
      branch(c, 0x30, 0x06, c.n === 1, 0xC9);   // $41D9 bmi DeltaOkay
    }
  } else {
    cmpImm(c, 0x05);                            // $41DB
    branch(c, 0x90, 0x02, c.c === 0, 0xA9);     // $41DD bcc DeltaOkay
    if (c.c !== 0) ldaImm(c, 0x04);             // $41DF
  }
  c.fetchConst(0x18);                           // $41E1 clc
  c.readConst(c.pc, 0x6D);
  c.c = 0;
  c.edge();
  c.fetchConst(0x6D);                           // $41E2 adc cur_gun_angle
  { const v = absRead(c, 0x42EA); c.adc(v); }
  c.edge();
  staAbs(c, 0x42EA);                            // $41E5
  ldaAbs(c, 0x42E8);                            // $41E8
  branch(c, 0xD0, 0x03, c.z === 0, 0xC9);       // $41EB bne Explode
  if (c.z === 1) {
    jmpAbs(c, 0x40B4);                          // $41ED jmp main_loop
    return;
  }
  cmpImm(c, 0xFF);                              // $41F0
  branch(c, 0xD0, 0x08, c.z === 0, 0x20);       // $41F2 bne NotNew
  if (c.z === 1) {
    if (!jsrTo(c, 0x06, 0x6C, 0x41F7)) return;  // $41F4 jsr explode_gun
    ldaImm(c, 0x64);                            // $41F7
    staAbs(c, 0x42E8);                          // $41F9
  }
  decAbs(c, 0x42E8);                            // $41FC
  branch(c, 0xF0, 0x03, c.z === 1, 0x4C);       // $41FF beq JumpWarmInit
  if (c.z === 1) {
    jmpAbs(c, 0x400E);                          // $4204 jmp warm_init
    return;
  }
  jmpAbs(c, 0x40B4);                            // $4201 jmp main_loop
}

const routines = [
  { name: "main_loop", entry: 0x40b4, spans: [[0x40b4, 0x40dd]], impl: mainLoopImpl,
    doc: "Frame entry: difficulty/bomb delay dispatch into LateEntry (hand-written JS)." },
  { name: "late_entry", entry: 0x40dd, spans: [[0x40dd, 0x4207]], impl: lateEntryImpl,
    doc: "Per-frame game update, input, gun angle and explosion timer (hand-written JS)." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("mainloop", routines, functions, gen);
