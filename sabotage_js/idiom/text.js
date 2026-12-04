"use strict";
const { makeShell, makeDomain } = require("./shell.js");

const routines = [
  { name: "print_title", entry: 0x6d8c, spans: [[0x6d8c, 0x7131]],
    doc: "Clear the text page and print title, score, high score and instructions." },
  { name: "print_dec16", entry: 0x7131, spans: [[0x7131, 0x7166]],
    doc: "Print the 16-bit value in $7C/$7D as four decimal digits." },
  { name: "print_string", entry: 0x7166, spans: [[0x7166, 0x718a]],
    doc: "Print a high-bit-terminated string through OutputChar." },
  { name: "set_text_ptr", entry: 0x718a, spans: [[0x718a, 0x719a]],
    doc: "Load a text-page row pointer from text_line_addrs." },
  { name: "output_char", entry: 0x719a, spans: [[0x719a, 0x71a3]],
    doc: "Store one high-bit-set character and advance the column." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("text", routines, functions, gen);
