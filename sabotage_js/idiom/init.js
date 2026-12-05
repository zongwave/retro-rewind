"use strict";
const { makeShell, makeImpl, makeDomain } = require("./shell.js");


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

const routines = [
  { name: "cold_init", entry: 0x4000, spans: [[0x4000, 0x400e]], impl: coldInitImpl,
    doc: "Clear score/high-score and fall into warm init (hand-written JS)." },
  { name: "warm_init", entry: 0x400e, spans: [[0x400e, 0x4044]],
    doc: "Update high score, clear text, delay and wait for start key." },
  { name: "init_game", entry: 0x5cec, spans: [[0x5cec, 0x5de9]],
    doc: "Clear entities, ground, playfield and draw the initial score." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("init", routines, functions, gen);
