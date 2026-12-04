"use strict";
const { makeShell, makeDomain } = require("./shell.js");

const routines = [
  { name: "try_create_flier", entry: 0x619a, spans: [[0x619a, 0x6277]],
    doc: "Spawn a helicopter/bomber in a free flier slot." },
  { name: "update_fliers", entry: 0x628a, spans: [[0x628a, 0x6368]],
    doc: "Move fliers, update bomber counters, emit heli sound." },
  { name: "erase_draw_flier", entry: 0x6368, spans: [[0x6368, 0x6418]],
    doc: "XOR-erase old flier bitmap and draw the new one." },
  { name: "test_flier_shot", entry: 0x688a, spans: [[0x688a, 0x6923]],
    doc: "Test a shell against flier sprite masks." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("flier", routines, functions, gen);
