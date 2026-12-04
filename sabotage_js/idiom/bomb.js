"use strict";
const { makeShell, makeDomain } = require("./shell.js");

const routines = [
  { name: "try_drop_bomb", entry: 0x6928, spans: [[0x6928, 0x69d6]],
    doc: "Pick a bomber lane and drop a bomb if conditions allow." },
  { name: "update_bombs", entry: 0x69d6, spans: [[0x69d6, 0x6a87]],
    doc: "Move bombs, erase old sprites, detect ground/gun impact." },
  { name: "draw_bomb", entry: 0x6a87, spans: [[0x6a87, 0x6b1d]],
    doc: "XOR draw bomb bitmap and test shell collisions." },
  { name: "bomb_shot_fx", entry: 0x6b1d, spans: [[0x6b1d, 0x6b2f]],
    doc: "Bomb destruction shrapnel, sound and score." },
  { name: "add_bomb_shrapnel", entry: 0x6b2f, spans: [[0x6b2f, 0x6b49]],
    doc: "Spawn bomb debris at the bomb position." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("bomb", routines, functions, gen);
