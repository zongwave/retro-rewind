import init, { SabotageWasm } from "./pkg/sabotage_wasm.js";

const CPU_HZ = 1023000;
const MAX_FRAME_MS = 100;
const MAX_LAG_CYCLES = 120000;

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
const fileEl = document.getElementById("rom");

let wasm = null;
let game = null;
let romBytes = null;
let paddle = 0.5;
let fire = false;
let waiting = true;
let startRequested = false;
let clockCycles = 0;
let lastTs = 0;
const keys = new Set();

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
}

function newGame() {
  if (game) game.free();
  game = romBytes ? new SabotageWasm(romBytes) : SabotageWasm.semantic();
  const pc = game.boot_to_title(loadHighScore());
  waiting = pc === KEYLOOP;
  paddle = 0.5;
  fire = false;
  startRequested = false;
  clockCycles = game.cycles();
  lastTs = 0;
  statusEl.textContent = waiting
    ? (romBytes ? "ROM core · press any key to start" : "zero-ROM semantic core · press any key to start")
    : "D/F or arrows: aim · Space: fire · R: reset";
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
    }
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
    game.set_fire(fire);
    const pc = game.run_frame(400000);
    if (pc === KEYLOOP) {
      waiting = true;
      saveHighScore(game.high_score());
      clockCycles = game.cycles();
      statusEl.textContent = "game over — press any key / R to play again";
      break;
    }
  }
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
  const k = e.key.toLowerCase();
  if (k === " " || k === "arrowleft" || k === "arrowright" || k === "d" || k === "f") {
    e.preventDefault();
  }
  keys.add(k);
  if (k === " ") fire = true;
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
});

(async () => {
  if (!wasm) wasm = await init();
  newGame();
  requestAnimationFrame(frame);
})();
