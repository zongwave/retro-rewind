"use strict";
const { makeShell, makeImpl, makeDomain } = require("./shell.js");


/* $6B2F-$6B49: push type 3, bomb x (hi/lo+3) and y plus two zero bytes, then
 * tail into AddShrapnel.  Hand-written semantic version: same stack/bus
 * accesses and cycle count as the original instruction stream. */
function addBombShrapnelImpl(c) {
  c.fetchConst(0xA9);                       // lda #3
  { const v = c.fetchConst(0x03); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x48);                       // pha (type)
  { c.readConst(c.pc, 0xBD); c.push(c.a); }
  c.edge();
  c.fetchConst(0xBD);                       // lda bomb_x_hi,x
  {
    const elo = c.fetchConst(0x55), ehi = c.fetchConst(0x6B);
    const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xffff;
    if ((ea & 0xff00) !== (eb & 0xff00)) c.read((eb & 0xff00) | (ea & 0xff));
    const v = c.read(ea); c.a = v; c.nz(v);
  }
  c.edge();
  c.fetchConst(0x48);                       // pha (x hi)
  { c.readConst(c.pc, 0xBD); c.push(c.a); }
  c.edge();
  c.fetchConst(0xBD);                       // lda bomb_x_lo,x
  {
    const elo = c.fetchConst(0x53), ehi = c.fetchConst(0x6B);
    const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xffff;
    if ((ea & 0xff00) !== (eb & 0xff00)) c.read((eb & 0xff00) | (ea & 0xff));
    const v = c.read(ea); c.a = v; c.nz(v);
  }
  c.edge();
  c.fetchConst(0x18);                       // clc
  { c.readConst(c.pc, 0x69); c.c = 0; }
  c.edge();
  c.fetchConst(0x69);                       // adc #$03
  { const v = c.fetchConst(0x03); c.adc(v); }
  c.edge();
  c.fetchConst(0x48);                       // pha (x lo + 3)
  { c.readConst(c.pc, 0xBD); c.push(c.a); }
  c.edge();
  c.fetchConst(0xBD);                       // lda bomb_y,x
  {
    const elo = c.fetchConst(0x57), ehi = c.fetchConst(0x6B);
    const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xffff;
    if ((ea & 0xff00) !== (eb & 0xff00)) c.read((eb & 0xff00) | (ea & 0xff));
    const v = c.read(ea); c.a = v; c.nz(v);
  }
  c.edge();
  c.fetchConst(0x48);                       // pha (y)
  { c.readConst(c.pc, 0xA9); c.push(c.a); }
  c.edge();
  c.fetchConst(0xA9);                       // lda #$00
  { const v = c.fetchConst(0x00); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x48);                       // pha (0)
  { c.readConst(c.pc, 0x48); c.push(c.a); }
  c.edge();
  c.fetchConst(0x48);                       // pha (0)
  { c.readConst(c.pc, 0x20); c.push(c.a); }
  c.edge();
  c.fetchConst(0x20);                       // jsr AddShrapnel
  {
    const slo = c.fetchConst(0x0E);
    c.read(0x100 | c.sp);
    const sr = c.pc;
    c.push(sr >> 8); c.push(sr & 0xFF);
    const shi = c.readConst(c.pc, 0x51);
    c.pc = (shi << 8) | slo;
  }
  c.edge();
}

const routines = [
  { name: "try_drop_bomb", entry: 0x6928, spans: [[0x6928, 0x69d6]],
    doc: "Pick a bomber lane and drop a bomb if conditions allow." },
  { name: "update_bombs", entry: 0x69d6, spans: [[0x69d6, 0x6a87]],
    doc: "Move bombs, erase old sprites, detect ground/gun impact." },
  { name: "draw_bomb", entry: 0x6a87, spans: [[0x6a87, 0x6b1d]],
    doc: "XOR draw bomb bitmap and test shell collisions." },
  { name: "bomb_shot_fx", entry: 0x6b1d, spans: [[0x6b1d, 0x6b2f]],
    doc: "Bomb destruction shrapnel, sound and score." },
  { name: "add_bomb_shrapnel", entry: 0x6b2f, spans: [[0x6b2f, 0x6b49]], impl: addBombShrapnelImpl,
    doc: "Spawn bomb debris at the bomb position (hand-written JS)." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("bomb", routines, functions, gen);
