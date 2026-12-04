"use strict";
const { makeShell, makeDomain } = require("./shell.js");

const routines = [
  { name: "check_sabotage", entry: 0x58f8, spans: [[0x58f8, 0x5a6b]],
    doc: "Detect breached ground and walk a saboteur toward the gun." },
  { name: "draw_walking_para", entry: 0x5a6b, spans: [[0x5a6b, 0x5b26]],
    doc: "XOR draw the walking trooper animation frames." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("sabotage", routines, functions, gen);
