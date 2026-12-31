import init, { SabotageWasm } from "./pkg/sabotage_wasm.js";
import { DOMAIN, pickEngine, ROM, SEMANTIC } from "./engine.js";

const CPU_HZ = 1023000;
const MAX_FRAME_MS = 100;
const MAX_LAG_CYCLES = 120000;
const AUDIO_HZ = 48000;
const AUDIO_LEAD = 0.05;

const KEYLOOP = 0x4044;
const W = 280;
const H = 192;
const HS_KEY = "retro-rewind.sabotage.high-score";

const canvas = document.getElementById("screen");
const ctx = canvas.getContext("2d", { alpha: false });
const off = document.createElement("canvas");
off.width = W;
off.height = H;
const offCtx = off.getContext("2d", { alpha: false });
const statusEl = document.getElementById("status");
const hudEl = document.getElementById("hud");
const fileEl = document.getElementById("rom");

let wasm = null;
let game = null;
let romBytes = null;
/* ★【P204b】Which of the three cores the current `game` is, plus the honesty note
 * the chooser says this core owes the user (see engine.js). */
let engineKind = SEMANTIC;
let engineNotice = null;
let paddle = 0.5;
let fire = false;
let pointerFire = false;
let waiting = true;
let startRequested = false;
let clockCycles = 0;
let lastTs = 0;
let spkrTotal = 0;
const keys = new Set();

/* The Apple II speaker is a 1-bit latch toggled by $C030. The WASM backend
 * records cycle-stamped toggles; turn them into PCM and schedule them against
 * the same 1.023 MHz clock. Audio starts on the first user gesture. */
let audio = null;
function initAudio() {
  if (audio) {
    if (audio.ctx.state === "suspended") audio.ctx.resume();
    return;
  }
  const AC = window.AudioContext || window.webkitAudioContext;
  if (!AC) return;
  let ctx;
  try {
    ctx = new AC();
  } catch (_) {
    return;
  }
  const gain = ctx.createGain();
  gain.gain.value = 0.18;
  const hp = ctx.createBiquadFilter();
  hp.type = "highpass";
  hp.frequency.value = 30;
  gain.connect(hp).connect(ctx.destination);
  audio = { ctx, gain, nextCycle: null, nextTime: 0, state: 0, muted: false };
  if (ctx.state === "suspended") ctx.resume();
}
function resetAudioClock() {
  if (!game) return;
  game.clear_spkr_toggles();
  if (audio) {
    audio.nextCycle = game.cycles();
    audio.nextTime = audio.ctx.currentTime + AUDIO_LEAD;
    audio.state = 0;
  }
}
function pumpAudio() {
  if (!game) return;
  const n = game.spkr_toggle_count();
  spkrTotal += n;
  if (!audio) {
    if (n) game.clear_spkr_toggles();
    return;
  }
  const endCycle = game.cycles();
  if (audio.nextCycle === null) {
    audio.nextCycle = endCycle;
    audio.nextTime = audio.ctx.currentTime + AUDIO_LEAD;
  }
  const startCycle = audio.nextCycle;
  if (endCycle <= startCycle) {
    game.clear_spkr_toggles();
    return;
  }
  const dur = (endCycle - startCycle) / CPU_HZ;
  const samples = Math.max(1, Math.round(dur * AUDIO_HZ));
  const buf = audio.ctx.createBuffer(1, samples, AUDIO_HZ);
  const data = buf.getChannelData(0);
  let ti = 0;
  let state = audio.state;
  const span = endCycle - startCycle;
  for (let i = 0; i < samples; i++) {
    const cyc = startCycle + ((i + 0.5) / samples) * span;
    while (ti < n && game.spkr_toggle_at(ti) <= cyc) {
      state ^= 1;
      ti++;
    }
    data[i] = state ? 0.18 : -0.18;
  }
  audio.state = state;
  game.clear_spkr_toggles();
  const src = audio.ctx.createBufferSource();
  src.buffer = buf;
  src.connect(audio.gain);
  const t = Math.max(audio.nextTime, audio.ctx.currentTime + 0.01);
  src.start(t);
  audio.nextTime = t + dur;
  audio.nextCycle = endCycle;
}

function loadHighScore() {
  try {
    const raw = localStorage.getItem(HS_KEY);
    if (raw === null) return 0;
    const n = Number(raw);
    return Number.isInteger(n) && n >= 0 ? Math.min(9999, n) : 0;
  } catch (_) {
    return 0;
  }
}

function saveHighScore(value) {
  try {
    const previous = loadHighScore();
    if (value < previous) return;
    localStorage.setItem(HS_KEY, String(Math.min(9999, value)));
  } catch (_) {
    /* localStorage may be disabled */
  }
}

function render() {
  const ptr = game.framebuffer_ptr();
  const rgba = new Uint8Array(wasm.memory.buffer, ptr, W * H * 4);
  offCtx.putImageData(new ImageData(new Uint8ClampedArray(rgba), W, H), 0, 0);
  ctx.imageSmoothingEnabled = false;
  ctx.drawImage(off, 0, 0, canvas.width, canvas.height);
  hudEl.textContent = `score ${game.current_score()} · high ${game.high_score()}`;
}

function newGame() {
  if (game) game.free();
  const pick = pickEngine({
    search: location.search,
    // Capability probe, not a version check: a pkg built before 【P204a】 exports no
    // `domain` at all, and calling it would take the page down.
    hasDomain: typeof SabotageWasm.domain === "function",
    hasRom: !!romBytes,
  });
  engineKind = pick.engine;
  engineNotice = pick.notice;
  // ★【P337a】Second capability probe, same reason: a pkg built **without** the crate's
  // `oracle` feature links no 6502 and no bus at all, so `?engine=semantic` and a dropped-in
  // ROM are questions it cannot answer — its constructors answer with an exception now.
  // "no such export" means ★available★ here, because a pkg built before 【P337a】 exports
  // neither `oracle_enabled` nor a reason to refuse.
  const hasOracle =
    typeof SabotageWasm.oracle_enabled !== "function" || SabotageWasm.oracle_enabled();
  if (engineKind !== DOMAIN && !hasOracle) {
    // Visible fallback, never a silent one — the same rule that makes a stale pkg say so
    // when it cannot ride the domain core, applied in the other direction.
    engineKind = DOMAIN;
    engineNotice =
      "this pkg was built without the `oracle` feature: it links no 6502/bus machine, so " +
      "the domain core rides (rebuild with --features sabotage-wasm/oracle for a machine)";
  }
  // ★【P338a】Constructing the core is the one boot step that can fail for a reason the
  // user can see but cannot fix: a pkg that exports no `domain` (built before 【P204a】)
  // ★and★ has no `oracle` machine (built without `--features sabotage-wasm/oracle`) holds
  // no core at all, and each constructor answers with an exception. Letting that escape the
  // boot IIFE is the black canvas plus a console line this host has been chasing since
  // 【P204b】, so name the refusal on the status line and stay up instead.
  try {
    game =
      engineKind === ROM
        ? new SabotageWasm(romBytes)
        : engineKind === DOMAIN
          ? SabotageWasm.domain()
          : SabotageWasm.semantic();
  } catch (err) {
    game = null;
    const why = String((err && err.message) || err);
    statusEl.textContent =
      "no core available in this pkg — " + why + (engineNotice ? ` (${engineNotice})` : "");
    return;
  }
  game.set_capture_spkr(true);
  const pc = game.boot_to_title(loadHighScore());
  resetAudioClock();
  waiting = pc === KEYLOOP;
  paddle = 0.5;
  fire = false;
  startRequested = false;
  clockCycles = game.cycles();
  lastTs = 0;
  const coreName =
    engineKind === ROM
      ? "ROM core"
      : engineKind === DOMAIN
        ? "domain core (no emulator) · press any key to start"
        : "zero-ROM semantic core · press any key to start";
  statusEl.textContent = coreName + (engineNotice ? ` — ${engineNotice}` : "");
  render();
}

async function frame(ts) {
  if (!game) return;
  if (!lastTs) {
    lastTs = ts;
    clockCycles = game.cycles();
    requestAnimationFrame(frame);
    return;
  }
  const elapsed = Math.min(MAX_FRAME_MS, Math.max(0, ts - lastTs));
  lastTs = ts;

  if (waiting) {
    clockCycles = game.cycles();
    if (startRequested) {
      startRequested = false;
      game.key_down(0x59);
      game.run_frame(400000);
      game.key_up();
      waiting = false;
      clockCycles = game.cycles();
      resetAudioClock();
      statusEl.textContent = "D/F or arrows: aim · Space: fire · R: reset · M: mute";
    }
    pumpAudio();
    render();
    requestAnimationFrame(frame);
    return;
  }

  clockCycles += (elapsed * CPU_HZ) / 1000;
  if (clockCycles > game.cycles() + MAX_LAG_CYCLES) {
    clockCycles = game.cycles() + MAX_LAG_CYCLES;
  }
  while (game.cycles() < clockCycles) {
    if (keys.has("d") || keys.has("arrowleft")) paddle = Math.max(0.2, paddle - 0.02);
    if (keys.has("f") || keys.has("arrowright")) paddle = Math.min(0.9, paddle + 0.02);
    game.set_paddle(0, paddle);
    game.set_fire(fire || pointerFire);
    const pc = game.run_frame(400000);
    if (pc === KEYLOOP) {
      waiting = true;
      saveHighScore(game.high_score());
      clockCycles = game.cycles();
      statusEl.textContent = "game over — press any key / R to play again";
      break;
    }
  }
  pumpAudio();
  render();
  requestAnimationFrame(frame);
}

fileEl.addEventListener("change", async () => {
  const file = fileEl.files && fileEl.files[0];
  if (!file) return;
  const buf = new Uint8Array(await file.arrayBuffer());
  if (buf.length !== 0x3700) {
    statusEl.textContent = `expected 14,080 bytes, got ${buf.length}`;
    return;
  }
  romBytes = buf;
  if (!wasm) wasm = await init();
  statusEl.textContent = "booting ROM core…";
  newGame();
  if (!lastTs) requestAnimationFrame(frame);
});

window.addEventListener("keydown", (e) => {
  initAudio();
  const k = e.key.toLowerCase();
  if (k === " " || k === "arrowleft" || k === "arrowright" || k === "d" || k === "f") {
    e.preventDefault();
  }
  keys.add(k);
  if (k === " ") fire = true;
  if (k === "m" && audio) {
    audio.muted = !audio.muted;
    audio.gain.gain.value = audio.muted ? 0 : 0.18;
  }
  if (k === "r") {
    if (game) newGame();
    return;
  }
  if (waiting) startRequested = true;
});

window.addEventListener("keyup", (e) => {
  const k = e.key.toLowerCase();
  keys.delete(k);
  if (k === " ") fire = false;
});

window.addEventListener("blur", () => {
  keys.clear();
  fire = false;
  pointerFire = false;
});

function aimFromPointer(e) {
  const r = canvas.getBoundingClientRect();
  const x = Math.min(1, Math.max(0, (e.clientX - r.left) / r.width));
  paddle = Math.min(0.9, Math.max(0.2, 0.2 + 0.7 * x));
}
canvas.addEventListener("pointermove", (e) => {
  if (e.pointerType === "mouse" || e.buttons) aimFromPointer(e);
});
canvas.addEventListener("pointerdown", (e) => {
  initAudio();
  aimFromPointer(e);
  pointerFire = true;
  if (waiting) startRequested = true;
  if (canvas.setPointerCapture) canvas.setPointerCapture(e.pointerId);
  e.preventDefault();
});
canvas.addEventListener("pointerup", () => {
  pointerFire = false;
});
canvas.addEventListener("pointercancel", () => {
  pointerFire = false;
});
canvas.addEventListener("pointerleave", () => {
  pointerFire = false;
});

if (location.search.includes("debug")) {
  window.__sabotage = {
    stats: () => ({
      engine: engineKind,
      waiting,
      pc: game ? game.pc() : 0,
      cycles: game ? game.cycles() : 0,
      score: game ? game.current_score() : 0,
      highScore: game ? game.high_score() : 0,
      spkr: spkrTotal,
    }),
    audio: () =>
      audio
        ? { state: audio.ctx.state, muted: audio.muted, nextTime: audio.nextTime }
        : null,
  };
}

(async () => {
  if (!wasm) wasm = await init();
  newGame();
  requestAnimationFrame(frame);
})();
