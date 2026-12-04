"use strict";
const { makeShell, makeDomain } = require("./shell.js");

const routines = [
  { name: "explode_gun", entry: 0x6c06, spans: [[0x6c06, 0x6c31]],
    doc: "Reset gun angle, erase base once, spawn explosion shrapnel." },
  { name: "draw_gun_base", entry: 0x6c31, spans: [[0x6c31, 0x6c5b]],
    doc: "XOR the static gun-base bitmap." },
  { name: "make_sounds", entry: 0x6c5c, spans: [[0x6c5c, 0x6cd5]],
    doc: "Advance sound event and toggle speaker with per-event delay." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("sound", routines, functions, gen);
