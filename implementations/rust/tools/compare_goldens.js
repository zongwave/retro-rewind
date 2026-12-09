#!/usr/bin/env node
"use strict";
/* Compare two frame-boundary golden JSON files produced by emit_golden.js.
 *
 *   node tools/compare_goldens.js a.json b.json
 *
 * Exits non-zero on the first mismatching frame. Used by three_way.sh to
 * check Original (ROM interpreter) against the JS semantic/idiom layer.
 */
const fs = require("fs");

const [aPath, bPath] = process.argv.slice(2);
if (!aPath || !bPath) {
  console.error("usage: compare_goldens.js <a.json> <b.json>");
  process.exit(2);
}
const a = JSON.parse(fs.readFileSync(aPath, "utf8"));
const b = JSON.parse(fs.readFileSync(bPath, "utf8"));
const keys = ["pc", "a", "x", "y", "sp", "s", "cycles", "hires", "text", "ram", "spkr"];
const videoKeys = ["text", "mixed", "hires", "page"];

const n = Math.min(a.frames.length, b.frames.length);
let bad = 0;
for (let i = 0; i < n; i++) {
  const fa = a.frames[i], fb = b.frames[i];
  const diff = keys.filter((k) => fa[k] !== fb[k]);
  for (const k of videoKeys) {
    if ((fa.video || {})[k] !== (fb.video || {})[k]) diff.push("video." + k);
  }
  if (diff.length) {
    bad++;
    if (bad <= 10) {
      console.log("frame " + fa.frame + " DIFF:");
      for (const k of diff) console.log("  " + k + ": a=" + JSON.stringify(fa[k]) + " b=" + JSON.stringify(fb[k]));
    }
  }
}
if (a.frames.length !== b.frames.length) {
  console.log("WARN frame count a=" + a.frames.length + " b=" + b.frames.length);
}
console.log("frames compared: " + n + "  mismatched: " + bad);
process.exit(bad || a.frames.length !== b.frames.length ? 1 : 0);
