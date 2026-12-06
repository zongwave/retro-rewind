"use strict";
/* Browser runtime for the Sabotage JS port.
 *
 * Loads the compiled instruction map plus the extracted post-boot data map;
 * the original ROM image is never fetched. One animation frame runs one game
 * loop iteration (the same $40B4 boundary used by the golden differential).
 */
const { SabotageMachine } = require("../boards/sabotage/machine.js");
const PROG = require("../gen/sabotage.prg.gen.js");
const DATA = require("../gen/sabotage.data.gen.js");
const DEMO_TAPE = require("./demo_tape.js").frames;
const HighScore = require("./highscore.js");

const MAIN = 0x40b4;
const KEYLOOP = 0x4044;
const WARM_INIT = 0x400e;
const W = 280;
const H = 192;
const CPU_HZ = 1023000;        // Apple II 6502 clock
const MAX_FRAME_MS = 100;      // clamp catch-up after tab switches
const MAX_LAG_CYCLES = 120000; // never simulate more than ~2.5 frames behind
const AUDIO_HZ = 48000;        // speaker PCM sample rate
const AUDIO_LEAD = 0.06;       // schedule this far ahead to absorb rAF jitter

const COL = {
  black: [0, 0, 0],
  white: [255, 255, 255],
  violet: [255, 68, 253],
  green: [20, 245, 60],
  blue: [20, 207, 253],
  orange: [255, 106, 60],
};

function createMachine() {
  const m = new SabotageMachine();
  m.loadData(DATA);
  m.enableCompiled(PROG);
  m.spkrToggles = [];
  return m;
}

function hiresBase(y) {
  return 0x2000 + (y & 7) * 0x400 + ((y >> 3) & 7) * 0x80 + (y >> 6) * 0x28;
}

function renderText(m, ctx) {
  const ram = m.ram;
  ctx.fillStyle = "#000";
  ctx.fillRect(0, 0, W, H);
  ctx.fillStyle = "#fff";
  ctx.font = "7px monospace";
  ctx.textBaseline = "top";
  for (let row = 0; row < 24; row++) {
    const base = 0x400 + (row & 7) * 0x80 + (row >> 3) * 0x28;
    for (let col = 0; col < 40; col++) {
      const ch = ram[base + col] & 0x7f;
      if (ch >= 0x20 && ch < 0x7f) ctx.fillText(String.fromCharCode(ch), col * 7, row * 8);
    }
  }
}

function dim(c) {
  return [Math.floor(c[0] * 0.75), Math.floor(c[1] * 0.75), Math.floor(c[2] * 0.75)];
}

function render(m, ctx, img) {
  if (!m.video.hires) { renderText(m, ctx); return; }
  const ram = m.ram;
  const d = img.data;
  const row = new Array(W);
  for (let y = 0; y < H; y++) {
    const base = hiresBase(y);
    for (let x = 0; x < W; x++) row[x] = COL.black;
    for (let col = 0; col < 40; col++) {
      const b0 = col > 0 ? ram[base + col - 1] : 0;
      const b2 = col < 39 ? ram[base + col + 1] : 0;
      let val = ram[base + col];
      const hbs = val & 0x80;
      val &= 0x7f;
      val |= (b2 & 0x3) << 7;
      let v0 = b0 & 0x20;
      let v1 = b0 & 0x40;
      let v2 = val & 0x1;
      let odd = !(col & 1);
      const oddCol = hbs ? COL.orange : COL.green;
      const evenCol = hbs ? COL.blue : COL.violet;
      for (let idx = 0; idx < 9; idx++) {
        val >>= 1;
        let c;
        if (v1) {
          if (v0 || v2) c = COL.white;
          else c = odd ? oddCol : evenCol;
        } else {
          if (odd && v2 && v0) c = v0 ? dim(evenCol) : evenCol;
          else if (!odd && v0 && v2) c = v2 ? dim(oddCol) : oddCol;
          else c = COL.black;
        }
        const dx = col * 14 - 2 + idx * 2;
        if (dx >= 0 && dx < W * 2 && (dx & 1) === 0) row[dx >> 1] = c;
        v0 = v1;
        v1 = v2;
        v2 = val & 1;
        odd = !odd;
      }
    }
    for (let x = 0; x < W; x++) {
      const c = row[x];
      const o = (y * W + x) * 4;
      d[o] = c[0]; d[o + 1] = c[1]; d[o + 2] = c[2]; d[o + 3] = 255;
    }
  }
  ctx.putImageData(img, 0, 0);
}

function boot() {
  const canvas = document.getElementById("screen");
  canvas.width = W;
  canvas.height = H;
  const ctx = canvas.getContext("2d", { alpha: false });
  const img = ctx.createImageData(W, H);

  let m = createMachine();

  /* The Apple II speaker is a 1-bit latch toggled by $C030.  The game makes
   * clicks with cycle-timed loops, so we turn the recorded toggle cycles into
   * PCM and schedule it against the same 1.023 MHz clock.  Audio starts on the
   * first user gesture (browser autoplay policy); M mutes. */
  let audio = null;
  function initAudio() {
    if (audio) { if (audio.ctx.state === "suspended") audio.ctx.resume(); return; }
    const AC = window.AudioContext || window.webkitAudioContext;
    if (!AC) return;
    const ctx = new AC();
    const gain = ctx.createGain();
    gain.gain.value = 0.18;
    const hp = ctx.createBiquadFilter();
    hp.type = "highpass";
    hp.frequency.value = 30;
    gain.connect(hp).connect(ctx.destination);
    audio = { ctx, gain, nextCycle: null, nextTime: 0, state: 0 };
    if (ctx.state === "suspended") ctx.resume();
  }
  function pumpAudio() {
    if (!audio) { if (m.spkrToggles) m.spkrToggles.length = 0; return; }
    const toggles = m.spkrToggles;
    const endCycle = m.cpu.accesses;
    if (audio.nextCycle === null) {
      audio.nextCycle = endCycle;
      audio.nextTime = audio.ctx.currentTime + AUDIO_LEAD;
    }
    const startCycle = audio.nextCycle;
    if (endCycle <= startCycle) { toggles.length = 0; return; }
    const dur = (endCycle - startCycle) / CPU_HZ;
    const n = Math.max(1, Math.round(dur * AUDIO_HZ));
    const buf = audio.ctx.createBuffer(1, n, AUDIO_HZ);
    const data = buf.getChannelData(0);
    let ti = 0, state = audio.state;
    const span = endCycle - startCycle;
    for (let i = 0; i < n; i++) {
      const cyc = startCycle + ((i + 0.5) / n) * span;
      while (ti < toggles.length && toggles[ti] <= cyc) { state ^= 1; ti++; }
      data[i] = state ? 0.18 : -0.18;
    }
    audio.state = state;
    toggles.length = 0;
    const src = audio.ctx.createBufferSource();
    src.buffer = buf;
    src.connect(audio.gain);
    const t = Math.max(audio.nextTime, audio.ctx.currentTime + 0.01);
    src.start(t);
    audio.nextTime = t + dur;
    audio.nextCycle = endCycle;
  }

  let paddle = 0.5;
  let fire = false;
  let keyL = false, keyR = false;
  let waiting = false;
  let startRequested = false;
  let startKeyDown = false;
  const DEMO = typeof location !== "undefined" && location.search.indexOf("demo") >= 0;
  const DEMO_FRAMES = (typeof location !== "undefined" && parseInt((location.search.match(/demo=(\d+)/) || [])[1] || "0", 10)) || 0;
  const TAPE_FRAMES = (typeof location !== "undefined" && parseInt((location.search.match(/tape=(\d+)/) || [])[1] || "0", 10)) || 0;
  const BARE = typeof location !== "undefined" && location.search.indexOf("bare") >= 0;
  let demoFrame = 0;

  if (BARE) {
    document.body.style.margin = "0";
    document.body.style.display = "block";
    document.body.style.background = "#000";
    for (const id of ["status"]) { const el = document.getElementById(id); if (el) el.style.display = "none"; }
    const h = document.querySelector("h1"); if (h) h.style.display = "none";
    const hint = document.querySelector(".hint"); if (hint) hint.style.display = "none";
    canvas.style.width = "560px";
    canvas.style.height = "384px";
    canvas.style.border = "0";
    canvas.style.boxShadow = "none";
  }

  const status = document.getElementById("status");

  function runToBoundary(limit) {
    const max = limit || 400000;
    for (let i = 0; i < max; i++) {
      const pc = m.cpu.pc;
      if (pc === MAIN || pc === KEYLOOP) return pc;
      m.step();
    }
    return m.cpu.pc;
  }

  /* Run the original boot/cold-init path, then seed the persisted high score
   * just before warm_init prints the title screen.  This is a browser-layer
   * restore only: warm_init still performs the original compare/update. */
  function bootToTitle() {
    for (let i = 0; i < 400000; i++) {
      const pc = m.cpu.pc;
      if (pc === WARM_INIT || pc === MAIN || pc === KEYLOOP) break;
      m.step();
    }
    if (m.cpu.pc === WARM_INIT) HighScore.restore(m);
    return runToBoundary();
  }

  function runFrame(limit) {
    const max = limit || 400000;
    for (let i = 0; i < max; i++) {
      m.step();
      const pc = m.cpu.pc;
      if (pc === MAIN || pc === KEYLOOP) return pc;
    }
    return m.cpu.pc;
  }

  function applyInput() {
    if (keyL) paddle = Math.max(0.2, paddle - 0.02);
    if (keyR) paddle = Math.min(0.9, paddle + 0.02);
    m.setPaddle(0, paddle);
    m.buttonDown(0, fire);
  }

  let lastTs = 0;
  let clockCycles = m.cpu.accesses;
  let frameCount = 0;

  if (typeof window !== "undefined" && location.search.indexOf("debug") >= 0) {
    window.__sabotage = {
      stats: () => ({ frames: frameCount, cycles: m.cpu.accesses, waiting, spkr: m.spkr, highScore: HighScore.read(m) }),
      audio: () => (audio ? { state: audio.ctx.state, gain: audio.gain.gain.value, nextTime: audio.nextTime } : null),
    };
  }

  /* The original main loop is not a 60 Hz vblank loop: it takes ~47.7k CPU
   * cycles per iteration (≈21.4 fps at 1.023 MHz). Advance the machine by
   * wall-clock cycles instead of one iteration per rAF, so the port keeps the
   * game's designed speed. */
  function frame(ts) {
    if (!lastTs) {
      lastTs = ts;
      clockCycles = m.cpu.accesses;
      requestAnimationFrame(frame);
      return;
    }
    const elapsed = Math.min(MAX_FRAME_MS, Math.max(0, ts - lastTs));
    lastTs = ts;

    if (waiting) {
      clockCycles = m.cpu.accesses;
      if (audio) {
        m.spkrToggles.length = 0;
        audio.nextCycle = m.cpu.accesses;
        audio.nextTime = audio.ctx.currentTime + AUDIO_LEAD;
        audio.state = 0;
      }
      render(m, ctx, img);
      if (DEMO) startRequested = true;
      if (startRequested) {
        startRequested = false;
        m.keyDown(0x59);
        startKeyDown = true;
        waiting = false;
        runFrame();
        if (startKeyDown) { m.keyUp(); startKeyDown = false; }
        clockCycles = m.cpu.accesses;
        if (audio) { m.spkrToggles.length = 0; audio.nextCycle = m.cpu.accesses; audio.nextTime = audio.ctx.currentTime + AUDIO_LEAD; }
        status.textContent = "D/F or mouse: aim   SPACE: fire   R: reset";
      }
      requestAnimationFrame(frame);
      return;
    }

    clockCycles += (elapsed * CPU_HZ) / 1000;
    if (clockCycles > m.cpu.accesses + MAX_LAG_CYCLES) {
      clockCycles = m.cpu.accesses + MAX_LAG_CYCLES;
    }
    if (m.cpu.accesses < clockCycles) {
      if (DEMO) {
        paddle = 0.5 + 0.35 * Math.sin(demoFrame / 40);
        fire = (demoFrame % 18) < 2;
        demoFrame++;
      }
      applyInput();
      const pc = runFrame();
      frameCount++;
      pumpAudio();
      render(m, ctx, img);
      if (pc === KEYLOOP) {
        waiting = true;
        HighScore.save(m);
        clockCycles = m.cpu.accesses;
        status.textContent = "GAME OVER - press any key / click to play again";
      }
    }
    requestAnimationFrame(frame);
  }

  function reset() {
    m = createMachine();
    if (audio) { audio.nextCycle = null; audio.nextTime = 0; audio.state = 0; }
    paddle = 0.5;
    fire = false;
    waiting = false;
    startRequested = false;
    startKeyDown = false;
    bootToTitle();
    waiting = m.cpu.pc === KEYLOOP;
    render(m, ctx, img);
    lastTs = 0;
    clockCycles = m.cpu.accesses;
    status.textContent = waiting ? "Press any key / click to start" : "D/F or mouse: aim   SPACE: fire   R: reset";
  }

  window.addEventListener("keydown", (e) => {
    initAudio();
    const k = e.key.toLowerCase();
    if (k === "m" && audio) {
      audio.gain.gain.value = audio.gain.gain.value ? 0 : 0.18;
      return;
    }
    if (k === " " || k === "arrowleft" || k === "arrowright" || k === "d" || k === "f") e.preventDefault();
    if (k === "d" || k === "arrowleft") keyL = true;
    if (k === "f" || k === "arrowright") keyR = true;
    if (k === " ") fire = true;
    if (k === "r") { reset(); return; }
    if (waiting) startRequested = true;
  });
  window.addEventListener("keyup", (e) => {
    const k = e.key.toLowerCase();
    if (k === "d" || k === "arrowleft") keyL = false;
    if (k === "f" || k === "arrowright") keyR = false;
    if (k === " ") fire = false;
  });
  canvas.addEventListener("mousemove", (e) => {
    const r = canvas.getBoundingClientRect();
    const nx = Math.max(0, Math.min(1, (e.clientX - r.left) / r.width));
    paddle = 0.2 + 0.7 * nx;
  });
  canvas.addEventListener("mousedown", (e) => {
    e.preventDefault();
    initAudio();
    fire = true;
    if (waiting) startRequested = true;
  });
  window.addEventListener("mouseup", () => { fire = false; });
  canvas.addEventListener("touchstart", (e) => {
    e.preventDefault();
    initAudio();
    const r = canvas.getBoundingClientRect();
    const t = e.touches[0];
    paddle = 0.2 + 0.7 * Math.max(0, Math.min(1, (t.clientX - r.left) / r.width));
    fire = true;
    if (waiting) startRequested = true;
  }, { passive: false });
  canvas.addEventListener("touchmove", (e) => {
    e.preventDefault();
    const r = canvas.getBoundingClientRect();
    const t = e.touches[0];
    paddle = 0.2 + 0.7 * Math.max(0, Math.min(1, (t.clientX - r.left) / r.width));
  }, { passive: false });
  canvas.addEventListener("touchend", (e) => { e.preventDefault(); fire = false; }, { passive: false });
  window.addEventListener("pagehide", () => HighScore.save(m));

  bootToTitle();
  render(m, ctx, img);
  waiting = m.cpu.pc === KEYLOOP;
  if (TAPE_FRAMES > 0 && waiting) {
    m.keyDown(0x59);
    runFrame();
    m.keyUp();
    const n = Math.min(TAPE_FRAMES, DEMO_TAPE.length);
    for (let i = 0; i < n; i++) {
      const [p, f] = DEMO_TAPE[i];
      paddle = p;
      fire = !!f;
      applyInput();
      if (runFrame() === KEYLOOP) break;
    }
    render(m, ctx, img);
    status.textContent = "tape frame " + n;
    return;
  }
  if (DEMO_FRAMES > 0 && waiting) {
    m.keyDown(0x59);
    runFrame();
    m.keyUp();
    for (let i = 0; i < DEMO_FRAMES; i++) {
      paddle = 0.5 + 0.35 * Math.sin(i / 40);
      fire = (i % 18) < 2;
      applyInput();
      if (runFrame() === KEYLOOP) break;
    }
    render(m, ctx, img);
    status.textContent = "demo frame " + DEMO_FRAMES;
    return;
  }
  status.textContent = waiting ? "Press any key / click to start" : "D/F or mouse: aim   SPACE: fire   R: reset";
  clockCycles = m.cpu.accesses;
  lastTs = 0;
  requestAnimationFrame(frame);
}

if (typeof window !== "undefined") {
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", boot);
  else boot();
}
