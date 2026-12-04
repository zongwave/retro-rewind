#!/usr/bin/env node
"use strict";
/* Regression guard for the semantic idiom layer.
 *
 * Every JSR/JMP target inside the compiled program should belong to a named
 * idiom span, except the boot stub and the copy-protection self-destruct
 * routine (documented but never executed by the reconstructed runtime).
 *
 *   node tools/check_idiom_coverage.js
 */
const path = require("path");
const ROOT = path.join(__dirname, "..");
const BASE = path.join(ROOT, "..");
const listing = require(path.join(ROOT, "gen/sabotage.listing.json"));
const layout = require(path.join(ROOT, "translated/layout.json"));

const DOMAINS = ["mainloop", "init", "input", "gun", "para", "flier", "shells",
  "bomb", "shrapnel", "sabotage", "score", "sound", "text"];
const ALLOW = new Map([
  [0x4266, "SelfDestruct (copy protection; never runs in the reconstruction)"],
  [0x4270, "SelfDestruct_Loop (copy protection)"],
  [0x42bc, "EraseAndStart (boot stub; data layer starts after it)"],
]);

const spans = [];
let routines = 0;
for (const d of DOMAINS) {
  const mod = require(path.join(BASE, "idiom", d + ".js"));
  routines += mod.routines.length;
  for (const rt of mod.routines) for (const [a, b] of rt.spans) spans.push([a, b, rt.name]);
}
const covered = (a) => spans.some(([x, y]) => a >= x && a < y);

const insn = new Set(listing.map((i) => i.addr));
const targets = new Map();
for (const i of listing) {
  if (i.mn !== "jsr" && i.mn !== "jmp") continue;
  const m = (i.text || "").match(/^\$([0-9a-fA-F]{4})/);
  if (!m) continue;
  const a = parseInt(m[1], 16);
  if (a < 0x4000 || a >= 0x7400) continue;
  if (!insn.has(a)) continue; // data byte misdecoded as a branch target
  targets.set(a, (targets.get(a) || 0) + 1);
}

const missing = [...targets.keys()].filter((a) => !covered(a) && !ALLOW.has(a)).sort((a, b) => a - b);
console.log(`idiom routines: ${routines}  spans: ${spans.length}  jsr/jmp targets: ${targets.size}`);
for (const [a, why] of ALLOW) console.log(`  allowed $${a.toString(16).toUpperCase()}: ${why}`);
if (missing.length) {
  console.log("UNCOVERED targets:");
  for (const a of missing) {
    const label = layout.labels[a.toString(16)] || "";
    console.log(`  $${a.toString(16).toUpperCase()} ${label}`);
  }
  process.exit(1);
}
console.log("all callable targets are covered by named idiom spans");
