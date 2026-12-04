"use strict";
const { makeShell, makeDomain } = require("./shell.js");

const routines = [
  { name: "cold_init", entry: 0x4000, spans: [[0x4000, 0x400e]],
    doc: "Clear score/high-score and fall into warm init." },
  { name: "warm_init", entry: 0x400e, spans: [[0x400e, 0x4044]],
    doc: "Update high score, clear text, delay and wait for start key." },
  { name: "init_game", entry: 0x5cec, spans: [[0x5cec, 0x5de9]],
    doc: "Clear entities, ground, playfield and draw the initial score." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("init", routines, functions, gen);
