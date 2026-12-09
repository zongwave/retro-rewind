#!/usr/bin/env node
"use strict";
/* Emit frame-boundary golden snapshots from the JavaScript reference
 * interpreter (not the compiled layer). The Rust core consumes this JSON in
 * `crates/games/sabotage/tests/golden.rs`.
 *
 *   SABOTAGE_BIN=/path/to/Sabotage node tools/emit_golden.js \
 *       --frames 2000 --tape implementations/js/games/sabotage_js/evidence/tape.fuzz20000.json \
 *       --out /tmp/golden.json
 *
 * The driver is the same one used by
 * `sabotage_js/workshop/tools/a2_xcheck.js`.
 */
const fs = require("fs");
const path = require("path");
const ROOT = path.join(__dirname, "..", "..", "..");
const { SabotageMachine } = require(path.join(ROOT, "implementations/js/games/sabotage_js/workshop/boards/sabotage/machine.js"));
const { loadTape } = require(path.join(ROOT, "implementations/js/games/sabotage_js/workshop/tools/tape.js"));

function arg(name, def) {
  const i = process.argv.indexOf(name);
  return i >= 0 && i + 1 < process.argv.length ? process.argv[i + 1] : def;
}
const FRAMES = parseInt(arg("--frames", "2000"), 10);
const KEY = (arg("--key", "Y"))[0].toUpperCase().charCodeAt(0);
const BIN = process.env.SABOTAGE_BIN || "/tmp/sabotage_zip/Sabotage";
const TAPE = arg("--tape", "");
const INJECT = arg("--inject", "");
const OUT = arg("--out", "");
const MASK_CODE = process.argv.includes("--mask-code");
const COMPILED = process.argv.includes("--compiled");
const IDIOM = process.argv.includes("--idiom");

const tape = TAPE ? loadTape(TAPE) : null;
const inject = INJECT ? JSON.parse(fs.readFileSync(INJECT, "utf8")) : null;
const injectByFrame = new Map();
const injectByPc = new Map();
if (inject) for (const e of inject.events) {
  if (e.pc !== undefined) injectByPc.set(e.pc, e.writes);
  else injectByFrame.set(e.frame, e.writes);
}

const rom = fs.readFileSync(BIN);
const m = new SabotageMachine();
m.load(rom);
if (COMPILED) {
  m.enableCompiled(require(path.join(ROOT, "implementations/js/games/sabotage_js/workshop/gen/sabotage.prg.gen.js")));
  if (IDIOM) m.applyIdioms(require(path.join(ROOT, "implementations/js/games/sabotage_js/idiom")));
}
if (MASK_CODE) {
  const layout = JSON.parse(fs.readFileSync(path.join(ROOT, "implementations/js/games/sabotage_js/workshop/translated/layout.json"), "utf8"));
  m.codeMask = new Uint8Array(0xc000);
  for (const [a, b] of layout.codeRanges) m.codeMask.fill(1, a, b);
}

const MAIN = 0x40b4, KEYLOOP = 0x4044;
let injected = false, restartKey = false, frames = 0, steps = 0;
const snaps = [];

if (injectByPc.size) {
  const c0 = m.cpu, prevOnEnd = c0.onEnd;
  c0.onEnd = function () {
    if (prevOnEnd) prevOnEnd.call(this);
    const w = injectByPc.get(this.pc);
    if (w) for (const x of w) m.ram[x.addr] = x.value;
  };
}

while (steps < 1_000_000_000) {
  const c = m.cpu;
  const pcWrites = injectByPc.get(c.pc);
  if (pcWrites) for (const w of pcWrites) m.ram[w.addr] = w.value;
  if (c.pc === KEYLOOP && !injected) { m.keyDown(KEY); injected = true; }
  else if (c.pc === KEYLOOP && tape && !restartKey) { m.keyDown(0xd9); restartKey = true; }
  if (c.pc === MAIN) {
    if (restartKey) { m.keyUp(); restartKey = false; }
    const ev = tape && tape.byFrame.get(frames);
    if (ev) {
      if (ev.key !== undefined) m.keyDown(ev.key);
      if (ev.keyUp) m.keyUp();
      if (ev.paddle0 !== undefined) m.setPaddle(0, ev.paddle0);
      if (ev.paddle1 !== undefined) m.setPaddle(1, ev.paddle1);
      if (ev.btn0 !== undefined) m.buttonDown(0, ev.btn0);
      if (ev.btn1 !== undefined) m.buttonDown(1, ev.btn1);
    }
    const writes = injectByFrame.get(frames);
    if (writes) for (const w of writes) m.ram[w.addr] = w.value;
    if (frames > 0) snaps.push({ frame: frames, ...m.snapshot() });
    frames++;
    if (frames > FRAMES) break;
  }
  m.step();
  steps++;
}

const json = JSON.stringify({ frames: snaps, steps });
if (OUT) fs.writeFileSync(OUT, json);
else process.stdout.write(json);
console.error(`emitted ${snaps.length} frames, ${steps} steps`);
