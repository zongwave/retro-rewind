"use strict";
const { makeShell, makeDomain } = require("./shell.js");

const routines = [
  { name: "main_loop", entry: 0x40b4, spans: [[0x40b4, 0x40dd]],
    doc: "Frame entry: difficulty/bomb delay dispatch into LateEntry." },
  { name: "late_entry", entry: 0x40dd, spans: [[0x40dd, 0x4207]],
    doc: "Per-frame game update, input, gun angle and explosion timer." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("mainloop", routines, functions, gen);
