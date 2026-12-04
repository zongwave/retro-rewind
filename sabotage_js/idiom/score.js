"use strict";
const { makeShell, makeDomain } = require("./shell.js");

const routines = [
  { name: "increase_score", entry: 0x5bb8, spans: [[0x5bb8, 0x5be0]],
    doc: "Add BCD score and redraw the scoreboard." },
  { name: "reduce_score", entry: 0x5be6, spans: [[0x5be6, 0x5c12]],
    doc: "Subtract BCD score, clamp at zero, redraw." },
  { name: "do_draw_score", entry: 0x5c12, spans: [[0x5c12, 0x5c9d]],
    doc: "Convert score to six BCD digits and XOR glyphs into text page." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("score", routines, functions, gen);
