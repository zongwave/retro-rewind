"use strict";
/* Deterministic input tapes shared by the golden oracle and our machine.
 * Each event is applied at a MAIN-loop frame boundary before that frame runs.
 * Keys are Apple II ASCII (high bit is added by the machine). */
function lcg(seed) {
  let s = seed >>> 0;
  return () => (s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296;
}
function makeTape(frames, seed = 1, opts = {}) {
  const rnd = lcg(seed);
  const events = [];
  // apple2js paddles are normalized 0..1 floats (delta < paddle * 2756).
  let paddle0 = 0.5, paddle1 = 0.5;
  for (let f = 0; f < frames; f++) {
    const ev = { frame: f };
    if (f % 7 === 0) {
      const r = rnd();
      if (r < 0.34) ev.key = 0x44;      // D
      else if (r < 0.68) ev.key = 0x46; // F
      else if (r < 0.86) ev.key = 0x20; // space / fire
      if (ev.key !== undefined) events.push({ frame: f + 1, keyUp: true });
    }
    if (f % 23 === 0) {
      paddle0 = rnd();
      paddle1 = rnd();
      ev.paddle0 = paddle0;
      ev.paddle1 = paddle1;
    }
    if (f % 31 === 0) ev.btn0 = rnd() < 0.5;
    if (f % 37 === 0) ev.btn1 = rnd() < 0.5;
    if (Object.keys(ev).length > 1) events.push(ev);
  }
  return { frames, seed, events };
}
function loadTape(file) {
  const t = JSON.parse(require("fs").readFileSync(file, "utf8"));
  const byFrame = new Map();
  for (const e of t.events) byFrame.set(e.frame, Object.assign(byFrame.get(e.frame) || {}, e));
  return { meta: t, byFrame };
}
module.exports = { makeTape, loadTape };
