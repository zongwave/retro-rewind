"use strict";
const { makeShell, makeDomain } = require("./shell.js");

const routines = [
  { name: "redraw_gun", entry: 0x4624, spans: [[0x4624, 0x469d]],
    doc: "XOR-erase old gun sprite and draw the new angle's sprite." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("gun", routines, functions, gen);
