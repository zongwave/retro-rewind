"use strict";
const { makeShell, makeDomain } = require("./shell.js");

const routines = [
  { name: "add_shrapnel", entry: 0x510e, spans: [[0x510e, 0x526c]],
    doc: "Allocate shrapnel fragments with velocity/color from a type." },
  { name: "update_shrapnel", entry: 0x52ee, spans: [[0x52ee, 0x5420]],
    doc: "Move/erase shrapnel, test ground and entity collisions." },
  { name: "draw_shrap_frag", entry: 0x5420, spans: [[0x5420, 0x5491]],
    doc: "XOR draw one shrapnel fragment and handle collision bits." },
  { name: "test_shrp_hit_para", entry: 0x5491, spans: [[0x5491, 0x5552]],
    doc: "Test shrapnel against parachute/body masks." },
  { name: "test_shrp_hit_flier", entry: 0x5552, spans: [[0x5552, 0x5646]],
    doc: "Test shrapnel against helicopter/bomber sprite masks." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("shrapnel", routines, functions, gen);
