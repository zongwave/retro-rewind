"use strict";
const { makeShell, makeDomain } = require("./shell.js");

const routines = [
  { name: "delay_41k", entry: 0x4207, spans: [[0x4207, 0x4212]],
    doc: "Busy-wait loop used by paddle/button timing." },
  { name: "read_paddle", entry: 0x4212, spans: [[0x4212, 0x423f]],
    doc: "Read selected paddle, normalize to gun angle 4..$34." },
  { name: "check_button", entry: 0x423f, spans: [[0x423f, 0x4261]],
    doc: "Debounce fire button and call FireShell on a new press." },
  { name: "do_updates", entry: 0x427a, spans: [[0x427a, 0x42bb]],
    doc: "Per-frame update fan-out plus copy-protection hole check." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("input", routines, functions, gen);
