"use strict";
const { makeShell, makeDomain } = require("./shell.js");

const routines = [
  { name: "try_drop_para", entry: 0x441c, spans: [[0x441c, 0x454d]],
    doc: "Scan fliers/lanes and decide whether to spawn a paratrooper." },
  { name: "drop_para", entry: 0x454d, spans: [[0x454d, 0x4571]],
    doc: "Allocate a para slot at the chosen ground column." },
  { name: "update_paras", entry: 0x4abe, spans: [[0x4abe, 0x4bc3]],
    doc: "Advance parachutes, handle landing/collateral, erase old sprites." },
  { name: "delay_168", entry: 0x4bc3, spans: [[0x4bc3, 0x4bcb]],
    doc: "Short busy-wait used around para drawing." },
  { name: "draw_para_no_chute", entry: 0x4bcb, spans: [[0x4bcb, 0x4c32]],
    doc: "Draw a falling paratrooper without a chute." },
  { name: "draw_para_body", entry: 0x4c32, spans: [[0x4c32, 0x4ce6]],
    doc: "Draw chute/body and test the four body quadrants." },
  { name: "check_fall_hit", entry: 0x4ce6, spans: [[0x4ce6, 0x4d36]],
    doc: "Collision test for a falling para against the gun/ground." },
  { name: "explode_para", entry: 0x4d36, spans: [[0x4d36, 0x4d4a]],
    doc: "Turn a hit para into shrapnel and score." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("para", routines, functions, gen);
