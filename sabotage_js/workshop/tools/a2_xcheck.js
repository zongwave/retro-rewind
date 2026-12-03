#!/usr/bin/env node
"use strict";
/* Frame-boundary differential: our Apple II+ machine vs the apple2js golden.
 *
 *   SABOTAGE_BIN=/path/to/Sabotage node tools/a2_xcheck.js [--frames N] [--key Y]
 *       [--golden evidence/golden.trace.json] [--dump-ram out.bin]
 *
 * If --golden is omitted, the golden harness is run via `npx tsx` and its JSON
 * is captured from stdout. Comparison fields: CPU regs (B bit masked), cycles,
 * FNV-1a hashes of hi-res page 1, text page 1, and all 48K RAM, speaker
 * toggles, and the video-mode latch.
 */
const fs = require("fs");
const path = require("path");
const { execFileSync } = require("child_process");
const { SabotageMachine } = require("../boards/sabotage/machine.js");

const args = process.argv.slice(2);
function arg(name, def) { const i = args.indexOf(name); return i >= 0 && i + 1 < args.length ? args[i + 1] : def; }
const FRAMES = parseInt(arg("--frames", "120"), 10);
const KEY = (arg("--key", "Y"))[0].toUpperCase().charCodeAt(0);
const BIN = process.env.SABOTAGE_BIN || "/tmp/sabotage_zip/Sabotage";
const GOLDEN = arg("--golden", "");
const DUMP = arg("--dump-ram", "");
const COMPILED = args.includes("--compiled");

function runGolden() {
  const tool = path.join(__dirname, "a2_golden.ts");
  const out = execFileSync(
    "npx", ["--yes", "tsx@4.23.15", tool, "--frames", String(FRAMES), "--key", String.fromCharCode(KEY), "--json"],
    { cwd: path.join(__dirname, ".."), env: { ...process.env, SABOTAGE_BIN: BIN }, maxBuffer: 1 << 28 }
  );
  return JSON.parse(out.toString());
}

function runOurs(rom) {
  const m = new SabotageMachine(rom);
  if (COMPILED) m.enableCompiled(require("../gen/sabotage.prg.gen.js"));
  const MAIN = 0x40b4, KEYLOOP = 0x4044;
  let injected = false, frames = 0, steps = 0;
  const snaps = [];
  while (steps < 200_000_000) {
    const c = m.cpu;
    if (c.pc === KEYLOOP && !injected) { m.keyDown(KEY); injected = true; }
    if (c.pc === MAIN) {
      if (frames > 0) snaps.push({ frame: frames, ...m.snapshot() });
      frames++;
      if (frames > FRAMES) break;
    }
    m.step(); steps++;
  }
  return { machine: m, snaps, steps };
}

const rom = fs.readFileSync(BIN);
const golden = GOLDEN ? JSON.parse(fs.readFileSync(GOLDEN, "utf8")) : runGolden();
const ours = runOurs(rom);

const n = Math.min(golden.frames.length, ours.snaps.length);
const keys = ["pc", "a", "x", "y", "sp", "s", "cycles", "hires", "text", "ram", "spkr"];
let bad = 0;
for (let i = 0; i < n; i++) {
  const g = golden.frames[i], o = ours.snaps[i];
  const diff = keys.filter((k) => g[k] !== o[k]);
  const vg = g.video || {}, vo = o.video || {};
  for (const k of ["text", "mixed", "hires", "page"]) if (vg[k] !== vo[k]) diff.push("video." + k);
  if (diff.length) {
    bad++;
    if (bad <= 10) {
      console.log("frame " + g.frame + " DIFF:");
      for (const k of diff) console.log("  " + k + ": golden=" + JSON.stringify(g[k]) + " ours=" + JSON.stringify(o[k]));
    }
  }
}
console.log("frames compared: " + n + "  mismatched: " + bad + (COMPILED ? "  [compiled]" : ""));
if (golden.frames.length !== ours.snaps.length) {
  console.log("WARN frame count golden=" + golden.frames.length + " ours=" + ours.snaps.length);
}
if (DUMP && bad) {
  fs.writeFileSync(DUMP, Buffer.from(ours.machine.ram));
  console.log("dumped our RAM to " + DUMP);
}
process.exit(bad ? 1 : 0);
