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
const { loadTape } = require("../../../../machines/apple2-golden/tape.js");

const args = process.argv.slice(2);
function arg(name, def) { const i = args.indexOf(name); return i >= 0 && i + 1 < args.length ? args[i + 1] : def; }
const FRAMES = parseInt(arg("--frames", "120"), 10);
const KEY = (arg("--key", "Y"))[0].toUpperCase().charCodeAt(0);
const BIN = process.env.SABOTAGE_BIN || "/tmp/sabotage_zip/Sabotage";
const GOLDEN = arg("--golden", "");
const DUMP = arg("--dump-ram", "");
const COMPILED = args.includes("--compiled");
const DATA = args.includes("--data");
const IDIOM = args.includes("--idiom");
const FETCH_CHECK = args.includes("--fetch-check");
const TAPE = arg("--tape", "");
const tape = TAPE ? loadTape(TAPE) : null;
const INJECT = arg("--inject", "");
const inject = INJECT ? JSON.parse(fs.readFileSync(INJECT, "utf8")) : null;
const injectByFrame = new Map();
const injectByPc = new Map();
if (inject) for (const e of inject.events) {
  if (e.pc !== undefined) injectByPc.set(e.pc, e.writes);
  else injectByFrame.set(e.frame, e.writes);
}

function runGolden() {
  const tool = path.join(__dirname, "a2_golden.ts");
  const out = execFileSync(
    "npx", ["--yes", "tsx@4.23.15", tool, "--frames", String(FRAMES), "--key", String.fromCharCode(KEY), "--json",
      ...(TAPE ? ["--tape", TAPE] : []), ...(INJECT ? ["--inject", INJECT] : []), ...(COMPILED ? ["--compiled"] : [])],
    { cwd: path.join(__dirname, ".."), env: { ...process.env, SABOTAGE_BIN: BIN }, maxBuffer: 1 << 28 }
  );
  return JSON.parse(out.toString());
}

function runOurs(rom) {
  const m = new SabotageMachine();
  if (DATA) m.loadData(require("../gen/sabotage.data.gen.js"));
  else m.load(rom);
  if (COMPILED) {
    m.enableCompiled(require("../gen/sabotage.prg.gen.js"));
    if (IDIOM) m.applyIdioms(require("../../idiom"));
    if (FETCH_CHECK) {
      // fetchConst does NOT validate its byte against memory (compiled stubs
      // bake the operand and RAM gets erased), so a hand-written impl that
      // skips an instruction silently desynchronises pc.  Snapshot the ROM
      // before eraseCode and assert every fetch byte: misaligned handwritten
      // streams then die loudly instead of drifting ~48k cycles.
      // Sabotage self-relocates ($2000-$5FFF -> $4000-$7FFF via fill_holes),
      // so the raw image is not the executed byte stream: use the compiler's
      // per-instruction byte comments from the generated map as the oracle.
      const rom = new Int16Array(0xC000).fill(-1);
      const genTxt = fs.readFileSync(require.resolve("../gen/sabotage.prg.gen.js"), "utf8");
      for (const mLine of genTxt.matchAll(/^\/\/ \$([0-9A-Fa-f]{4}) ((?:[0-9A-Fa-f]{2} )+)\s*I_/gm)) {
        const base = parseInt(mLine[1], 16);
        const bytes = mLine[2].trim().split(" ");
        bytes.forEach((b, i) => { if (base + i < 0xC000) rom[base + i] = parseInt(b, 16); });
      }
      const c0 = m.cpu, origFetch = c0.fetchConst;
      c0.fetchConst = function (v) {
        const a = this.pc;
        if (a < 0xC000 && rom[a] >= 0 && rom[a] !== (v & 0xFF))
          throw new Error("fetch byte mismatch pc=$" + a.toString(16) +
            " stream=$" + (v & 0xFF).toString(16) + " rom=$" + rom[a].toString(16));
        return origFetch.call(this, v);
      };
    }
  }
  const MAIN = 0x40b4, KEYLOOP = 0x4044;
  let injected = false, restartKey = false, frames = 0, steps = 0;
  const snaps = [];
  // pc-triggered injections must fire at every instruction boundary, not just
  // at the outer dispatcher: hand-written idioms and shells run many compiled
  // instructions inside one m.step(), so (e.g.) the flier-band poke at $5552
  // would otherwise be skipped whenever update_shrapnel is an idiom.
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
