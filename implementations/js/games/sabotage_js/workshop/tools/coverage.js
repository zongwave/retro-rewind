#!/usr/bin/env node
"use strict";
/* Instruction/data coverage for the compiled Sabotage translation.
 *
 *   SABOTAGE_BIN=/path/to/Sabotage node tools/coverage.js [--frames N]
 *       [--tape evidence/tape.fuzz20k.json] [--data-out evidence/data.refs.json]
 *
 * Runs the same frame loop as a2_xcheck.js, records every dispatched CPU
 * address, expands it to instruction bytes via gen/sabotage.listing.json, and
 * reports per-range byte coverage. With --data-out it also records non-fetch
 * reads in $4000-$73FF outside the compiled code ranges, which is the input
 * for the B6 data extractor. Reads inside code ranges are dummy operand reads
 * emitted by the compiler, not data references.
 */
const fs = require("fs");
const path = require("path");
const { SabotageMachine } = require("../boards/sabotage/machine.js");
const { loadTape } = require("../../../../machines/apple2-golden/tape.js");

const args = process.argv.slice(2);
function arg(name, def) { const i = args.indexOf(name); return i >= 0 && i + 1 < args.length ? args[i + 1] : def; }
const FRAMES = parseInt(arg("--frames", "20000"), 10);
const BIN = process.env.SABOTAGE_BIN || "/tmp/sabotage_zip/Sabotage";
const TAPE = arg("--tape", "evidence/tape.fuzz20k.json");
const DATA_OUT = arg("--data-out", "");
const COVERED_OUT = arg("--covered-out", "");
const KEY = (arg("--key", "Y"))[0].toUpperCase().charCodeAt(0);
const MAX_STEPS = parseInt(arg("--max-steps", "1000000000"), 10);
const INJECT = arg("--inject", "");
const inject = INJECT ? JSON.parse(fs.readFileSync(INJECT, "utf8")) : null;
const injectByFrame = new Map();
const injectByPc = new Map();
if (inject) for (const e of inject.events) {
  if (e.pc !== undefined) injectByPc.set(e.pc, e.writes);
  else injectByFrame.set(e.frame, e.writes);
}
const ROOT = path.join(__dirname, "..");
const layout = JSON.parse(fs.readFileSync(path.join(ROOT, "translated/layout.json"), "utf8"));
const listing = JSON.parse(fs.readFileSync(path.join(ROOT, "gen/sabotage.listing.json"), "utf8"));

const lenAt = new Map();
for (const insn of listing) lenAt.set(insn.addr, insn.bytes.length);
const codeMask = new Uint8Array(0xc000);
for (const [a, b] of layout.codeRanges) codeMask.fill(1, a, b);

const rom = fs.readFileSync(BIN);
const m = new SabotageMachine(rom);
m.enableCompiled(require("../gen/sabotage.prg.gen.js"));

const execCount = new Map();
const dataRefs = new Map();
const origStep = m.step.bind(m);
m.step = function () {
  const pc = this.cpu.pc;
  execCount.set(pc, (execCount.get(pc) || 0) + 1);
  origStep();
};
let recording = false;
if (DATA_OUT) {
  const origRead = m.read.bind(m);
  m.read = function (a, constVal) {
    if (recording && constVal === undefined && a >= 0x4000 && a < 0x7400 && !codeMask[a]) {
      dataRefs.set(a, (dataRefs.get(a) || 0) + 1);
    }
    return origRead(a, constVal);
  };
}

const tape = TAPE ? loadTape(TAPE) : null;
const MAIN = 0x40b4, KEYLOOP = 0x4044;
let injected = false, restartKey = false, frames = 0, steps = 0;
while (steps < MAX_STEPS) {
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
    if (frames === 0) recording = true;
    frames++;
    if (frames > FRAMES) break;
  }
  m.step(); steps++;
}

const covered = new Uint8Array(0xc000);
let unknown = 0;
for (const [pc, n] of execCount) {
  const len = lenAt.get(pc);
  if (len === undefined) { unknown++; continue; }
  covered.fill(1, pc, pc + len);
}
let total = 0, hit = 0;
const rows = [];
for (const [a, b] of layout.codeRanges) {
  let h = 0;
  for (let x = a; x < b; x++) if (covered[x]) h++;
  total += b - a; hit += h;
  rows.push({ a, b, size: b - a, hit: h, pct: (100 * h) / (b - a) });
}
rows.sort((x, y) => x.pct - y.pct);
console.log(`frames: ${frames - 1}  steps: ${steps}  dispatched addresses: ${execCount.size}`);
console.log(`code bytes: ${hit}/${total} (${(100 * hit / total).toFixed(2)}%)  unhit: ${total - hit}`);
if (unknown) console.log(`WARN ${unknown} dispatched addresses have no listing entry`);
console.log("lowest-coverage ranges:");
for (const r of rows.slice(0, 12)) {
  if (r.pct >= 100) break;
  console.log(`  $${r.a.toString(16).toUpperCase()}-$${(r.b - 1).toString(16).toUpperCase()}  ${r.hit}/${r.size}  ${r.pct.toFixed(1)}%`);
}
const unhit = [];
for (const [a, b] of layout.codeRanges) for (let x = a; x < b; x++) if (!covered[x]) unhit.push(x);
if (unhit.length) {
  const segs = [];
  for (const x of unhit) {
    const t = segs[segs.length - 1];
    if (t && x === t[1]) t[1] = x + 1; else segs.push([x, x + 1]);
  }
  console.log("unhit byte segments:");
  for (const [a, b] of segs) console.log(`  $${a.toString(16).toUpperCase()}-$${(b - 1).toString(16).toUpperCase()} (${b - a}B)`);
}
if (COVERED_OUT) {
  const segs = [];
  for (const [a, b] of layout.codeRanges) {
    let start = -1;
    for (let x = a; x <= b; x++) {
      const on = x < b && covered[x];
      if (on && start < 0) start = x;
      if (!on && start >= 0) { segs.push([start, x]); start = -1; }
    }
  }
  fs.writeFileSync(COVERED_OUT, JSON.stringify({ frames: frames - 1, segments: segs }));
  console.log(`covered segments: ${segs.length} -> ${COVERED_OUT}`);
}
if (DATA_OUT) {
  const refs = [...dataRefs.entries()].sort((x, y) => x[0] - y[0]).map(([a, n]) => ({ addr: a, reads: n }));
  fs.writeFileSync(DATA_OUT, JSON.stringify({ frames: frames - 1, refs }, null, 0));
  console.log(`data refs: ${refs.length} distinct bytes -> ${DATA_OUT}`);
}
