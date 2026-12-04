"use strict";
const { makeShell, makeDomain } = require("./shell.js");

const routines = [
  { name: "fire_shell", entry: 0x5dea, spans: [[0x5dea, 0x5e83]],
    doc: "Allocate a shell, set velocity from gun angle, draw muzzle." },
  { name: "update_shells", entry: 0x5eac, spans: [[0x5eac, 0x5fcf]],
    doc: "Move shells, test para/bomb/flier collisions, erase old pixels." },
  { name: "test_bomb_shot", entry: 0x5fcf, spans: [[0x5fcf, 0x6018]],
    doc: "Test shell against the two falling bombs." },
  { name: "test_para_shot", entry: 0x6018, spans: [[0x6018, 0x60ad]],
    doc: "Test shell against para body masks and award score." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("shells", routines, functions, gen);
