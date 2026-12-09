#!/usr/bin/env node
"use strict";
/* Generate a deterministic "aim and fire" input tape by running the compiled
 * translation and reading game state at each MAIN-loop boundary.
 *
 *   SABOTAGE_BIN=... node tools/make_survival_tape.js --frames 20000 --out evidence/tape.survival20k.json
 *
 * The resulting tape only contains key/paddle events, so the golden oracle can
 * replay it independently.
 */
const fs = require("fs");
const path = require("path");
const { SabotageMachine } = require("../boards/sabotage/machine.js");

const args = process.argv.slice(2);
function arg(name, def) { const i = args.indexOf(name); return i >= 0 && i + 1 < args.length ? args[i + 1] : def; }
const FRAMES = parseInt(arg("--frames", "20000"), 10);
const OUT = arg("--out", "evidence/tape.survival20k.json");
const INJECT_OUT = arg("--inject-out", "");
const IMMORTAL = args.includes("--immortal");
const BIN = process.env.SABOTAGE_BIN || "/tmp/sabotage_zip/Sabotage";
const ROOT = path.join(__dirname, "..");
const img = fs.readFileSync(BIN);
function rd(a) { if (a < 0x4000) return img[a - 0x1d00]; return img[0x300 + (a - 0x4000)]; }
const idxTab = []; for (let a = 0; a < 0x100; a++) idxTab[a] = rd(0x469d + a);
const sxTab = []; for (let a = 0; a < 0x100; a++) sxTab[a] = rd(0x5e83 + a);
const syTab = []; for (let a = 0; a < 0x100; a++) syTab[a] = rd(0x5e84 + a);
const s16 = (lo, hi) => ((hi << 8) | lo) >= 0x8000 ? ((hi << 8) | lo) - 0x10000 : ((hi << 8) | lo);
const vel = [];
for (let ang = 0; ang < 0x100; ang++) {
  const y = ang * 4;
  vel[ang] = { dx: s16(rd(0x60ba + y), rd(0x60bb + y)), dy: s16(rd(0x60b8 + y), rd(0x60b9 + y)) };
}

const rom = fs.readFileSync(BIN);
const m = new SabotageMachine(rom);
m.enableCompiled(require("../gen/sabotage.prg.gen.js"));
m.runTo(0x4044, 300000);
m.keyDown(0x59);
m.runTo(0x40b4, 300000);

const events = [];
const injectEvents = [];
const MAIN = 0x40b4;
let frames = 0;
let deaths = 0;
let lastGameOver = 0;
let maxDifficulty = 0, maxBombers = 0;

function chooseAngle() {
  const ram = m.ram;
  let best = null;
  // paratroopers: base $4369, stride 5, status at +4, x at +6, y at +7
  for (let x = 0; x < 0x28; x += 5) {
    const st = ram[0x436d + x];
    if (!st) continue;
    const px = (ram[0x436f + x] - 1) * 7 + 3;
    const py = ram[0x4370 + x];
    const score = st < 0 ? 1000 + py : py; // walking paras are urgent
    if (!best || score > best.score) best = { score, tx: px, ty: py };
  }
  // fliers: base $4344, stride 10, status +5, y +6, x_hi +7, x_lo +8
  for (let x = 0; x < 0x28; x += 10) {
    const st = ram[0x4349 + x];
    if (!st) continue;
    const px = (ram[0x434b + x] << 8) | ram[0x434c + x];
    const py = ram[0x434a + x];
    const score = 500 + py;
    if (!best || score > best.score) best = { score, tx: px, ty: py };
  }
  // bombs: base $6B49, stride 9, status +4, x_hi +6, x_lo +5, y +7
  for (let x = 0; x < 0x12; x += 9) {
    const st = ram[0x6B4D + x];
    if (!st) continue;
    const px = (ram[0x6B4F + x] << 8) | ram[0x6B4E + x];
    const py = ram[0x6B50 + x];
    const score = 2000 + py;
    if (!best || score > best.score) best = { score, tx: px, ty: py };
  }
  if (!best) return 0x1d;
  let bestAng = 0x1d, bestDot = -2;
  for (let ang = 4; ang <= 0x34; ang++) {
    const idx = idxTab[ang];
    const mx = sxTab[idx], my = syTab[idx];
    const v = vel[ang];
    const ax = best.tx - mx, ay = best.ty - my;
    const vx = v.dx, vy = -v.dy;
    const na = Math.hypot(ax, ay) || 1, nv = Math.hypot(vx, vy) || 1;
    const dot = (ax * vx + ay * vy) / (na * nv);
    if (dot > bestDot) { bestDot = dot; bestAng = ang; }
  }
  return bestAng;
}
function angleToPaddle(ang) {
  // empirical inverse of ReadPaddle: angle ~= 62.8 - 65.7*paddle
  let p = (62.8 - ang) / 65.7;
  return Math.max(0.2, Math.min(0.9, p));
}

while (frames <= FRAMES) {
  if (m.cpu.pc !== MAIN) { m.step(); continue; }
  const ram = m.ram;
  if (IMMORTAL) {
    const writes = [];
    if (ram[0x42e8] !== 0) { ram[0x42e8] = 0; writes.push({ addr: 0x42e8, value: 0 }); }
    for (let a = 0x43e5; a <= 0x440c; a++) {
      if (ram[a] !== 0) { ram[a] = 0; writes.push({ addr: a, value: 0 }); }
    }
    if (writes.length) injectEvents.push({ frame: frames, writes });
  }
  if (ram[0x42e0] > maxDifficulty) maxDifficulty = ram[0x42e0];
  if (ram[0x42d5] > maxBombers) maxBombers = ram[0x42d5];
  const ang = chooseAngle();
  const p = angleToPaddle(ang);
  const ev = { frame: frames, key: 0x20, paddle0: p, paddle1: p };
  events.push(ev);
  m.keyDown(0x20);
  m.setPaddle(0, p); m.setPaddle(1, p);
  frames++;
  if (frames > FRAMES) break;
  // advance to next MAIN
  do { m.step(); } while (m.cpu.pc !== MAIN && m.cpu.pc !== 0x4044);
  if (m.cpu.pc === 0x4044) { deaths++; m.keyDown(0xd9); m.step(); }
}
fs.writeFileSync(OUT, JSON.stringify({ frames: FRAMES, seed: 0, events }));
if (INJECT_OUT) fs.writeFileSync(INJECT_OUT, JSON.stringify({ frames: FRAMES, events: injectEvents }));
console.log(`wrote ${OUT}: ${events.length} events, deaths=${deaths}, maxDifficulty=${maxDifficulty}, maxBombers=${maxBombers}`);
if (INJECT_OUT) console.log(`wrote ${INJECT_OUT}: ${injectEvents.length} inject events`);
