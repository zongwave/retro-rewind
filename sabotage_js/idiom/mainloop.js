"use strict";
const { makeShell, makeImpl, makeDomain, branch, absRead, absWrite, absDec } = require("./shell.js");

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

const routines = [
  { name: "main_loop", entry: 0x40b4, spans: [[0x40b4, 0x40dd]], impl: mainLoopImpl,
    doc: "Frame entry: difficulty/bomb delay dispatch into LateEntry (hand-written JS)." },
  { name: "late_entry", entry: 0x40dd, spans: [[0x40dd, 0x4207]],
    doc: "Per-frame game update, input, gun angle and explosion timer." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("mainloop", routines, functions, gen);
