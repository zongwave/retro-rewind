"use strict";
/* Sabotage (Apple II, 1981) — minimal Apple II+ machine.
 *
 * Reuses the Klaus-verified NMOS 6502 core shared by both games
 * (core/cpu/mos6502.js is a symlink to implementations/js/machines/shared/core/cpu/mos6502.js).
 * The bus below models only what
 * Sabotage touches: 48K RAM, the 11 soft switches listed in docs/LAYOUT.md,
 * a keyboard latch, a cycle-count paddle timer, and the speaker toggle.
 *
 * Boot image layout (confirmed byte-for-byte against the annotated listing):
 *   file[0x000..0x2ff] -> $1D00  (boot stub: fill screen holes, erase self,
 *                                 relocate $2000-$5FFF -> $4000-$7FFF, set
 *                                 vectors, jump $42BC EraseAndStart)
 *   file[0x300..end]   -> $2000  (program image; the stub relocates it to
 *                                 $4000-$73FF and frees $2000-$3FFF for the
 *                                 hi-res page 1 display)
 *
 * The IO model mirrors apple2js (workshop/vendor/apple2js/js/apple2io.ts):
 *   KBD $C000 read returns the latched key (bit 7 set while a key is down);
 *   KBDSTRB $C010 read/write clears bit 7;
 *   PADDL0-3 $C064-$C067 return bit 7 while cycles-trigger < paddle*2756;
 *   PTRIG $C070 resets the timer; SPKR $C030 toggles the speaker.
 */
const { Cpu } = require("../../core/cpu/mos6502.js");

const PADDLE_SCALE = 2756; // apple2js: delta < paddle * 2756

function fnv1a(bytes, seed = 0x811c9dc5) {
  let h = seed >>> 0;
  for (let i = 0; i < bytes.length; i++) {
    h ^= bytes[i];
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return h >>> 0;
}

class SabotageMachine {
  constructor(rom) {
    this.ram = new Uint8Array(0xc000);
    this.key = 0;
    this.keyLatched = false;
    this.trigger = 0;
    this.spkr = 0;
    this.spkrToggles = null; // opt-in cycle-stamped log for the web audio sink
    this.paddle = [0, 0, 0, 0];
    this.button = [false, false, true];
    this.video = { text: true, mixed: false, hires: false, page: 1 };
    this.cpu = new Cpu(this);
    if (rom) this.load(rom);
  }

  /** Load the 14,080-byte merged image and reset the CPU to the boot stub. */
  load(rom) {
    if (rom.length !== 0x3700) {
      throw new Error("expected 14080-byte image, got " + rom.length);
    }
    this.ram.fill(0);
    this.ram.set(rom.subarray(0x000, 0x300), 0x1d00);
    this.ram.set(rom.subarray(0x300), 0x2000);
    this.key = 0;
    this.keyLatched = false;
    this.trigger = 0;
    this.spkr = 0;
    if (this.spkrToggles) this.spkrToggles.length = 0;
    this.paddle = [0, 0, 0, 0];
    this.button = [false, false, true];
    this.video = { text: true, mixed: false, hires: false, page: 1 };
    const c = this.cpu;
    c.a = 0; c.x = 0; c.y = 0; c.sp = 0xfd; c.pc = 0x1d00;
    c.c = 0; c.z = 1; c.i = 1; c.d = 0; c.v = 0; c.n = 0;
    c.accesses = 0; c.crashed = false;
  }

  /** Initialize from the extracted post-boot data map (no ROM image). */
  loadData(data) {
    this.ram.fill(0);
    for (const [a, v] of data.ram) this.ram[a] = v;
    this.key = 0;
    this.keyLatched = false;
    this.trigger = 0;
    this.spkr = 0;
    if (this.spkrToggles) this.spkrToggles.length = 0;
    this.paddle = [0, 0, 0, 0];
    this.button = [false, false, true];
    this.video = { text: true, mixed: false, hires: false, page: 1 };
    const c = this.cpu;
    c.a = data.a; c.x = data.x; c.y = data.y; c.sp = data.sp; c.pc = data.entry;
    c.status = data.status;
    c.accesses = data.cycles; c.crashed = false;
  }

  // ---- bus ---------------------------------------------------------------
  read(a, constVal) {
    // Compiled-code instruction fetches carry the build-time byte as constVal;
    // they still consume a bus cycle (cpu.readConst counts it) but never read
    // the erased image.
    if (constVal !== undefined) return constVal & 0xff;
    if (a < 0xc000) return this.ram[a];
    if (a >= 0xc100) return 0;
    const off = a & 0xff;
    if (off >= 0x80) return 0; // slot ROM: unused
    switch (off) {
      case 0x00: return this.key;
      case 0x10: {
        this.key &= 0x7f;
        let r = this.key & 0x7f;
        if (this.keyLatched) r |= 0x80;
        return r;
      }
      case 0x30: this.clickSpkr(); return 0;
      case 0x50: this.video.text = false; return 0;
      case 0x51: this.video.text = true; return 0;
      case 0x52: this.video.mixed = false; return 0;
      case 0x53: this.video.mixed = true; return 0;
      case 0x54: this.video.page = 1; return 0;
      case 0x55: this.video.page = 2; return 0;
      case 0x56: this.video.hires = false; return 0;
      case 0x57: this.video.hires = true; return 0;
      case 0x61: return this.button[0] ? 0x80 : 0;
      case 0x62: return this.button[1] ? 0x80 : 0;
      case 0x63: return this.button[2] ? 0x80 : 0;
      case 0x64: case 0x65: case 0x66: case 0x67: {
        const d = this.cpu.accesses - this.trigger;
        return d < this.paddle[off - 0x64] * PADDLE_SCALE ? 0x80 : 0;
      }
      case 0x70: this.trigger = this.cpu.accesses; return 0;
      default: return 0;
    }
  }

  write(a, v) {
    if (a < 0xc000) { this.ram[a] = v; return; }
    if (a >= 0xc100) return;
    const off = a & 0xff;
    if (off >= 0x80) return;
    switch (off) {
      case 0x10: this.key &= 0x7f; return;
      case 0x30: this.clickSpkr(); return;
      case 0x50: this.video.text = false; return;
      case 0x51: this.video.text = true; return;
      case 0x52: this.video.mixed = false; return;
      case 0x53: this.video.mixed = true; return;
      case 0x54: this.video.page = 1; return;
      case 0x55: this.video.page = 2; return;
      case 0x56: this.video.hires = false; return;
      case 0x57: this.video.hires = true; return;
      case 0x70: this.trigger = this.cpu.accesses; return;
      default: return;
    }
  }

  /** Toggle the 1-bit speaker and, when capturing, stamp the CPU cycle. */
  clickSpkr() {
    this.spkr++;
    if (this.spkrToggles) this.spkrToggles.push(this.cpu.accesses);
  }

  // ---- input -------------------------------------------------------------
  keyDown(ascii) { this.key = (ascii | 0x80) & 0xff; this.keyLatched = true; }
  keyUp() { this.keyLatched = false; }
  setPaddle(i, v) { this.paddle[i] = v; }
  buttonDown(i, state = true) { this.button[i] = state; }

  // ---- compiled execution ------------------------------------------------
  /** Switch to the generated JS translation and erase the original code bytes. */
  enableCompiled(M, opts = {}) {
    this.compiled = M;
    this.cpu.compiled = M;
    this.compiledProven = new Set();
    for (const [a, b] of M.__proven || []) for (let x = a; x < b; x++) this.compiledProven.add(x);
    this.codeRanges = opts.ranges || (M.__proven || []);
    this.codeMask = new Uint8Array(0xc000);
    for (const [a, b] of this.codeRanges) this.codeMask.fill(1, a, b);
    this.erasedCodeBytes = 0;
    this.zeroed = false;
    return this;
  }

  /** Replace named routine entries with semantic shells. */
  applyIdioms(mods) {
    const M = this.compiled;
    if (!M) throw new Error("applyIdioms requires enableCompiled first");
    let n = 0;
    const list = [];
    for (const mod of mods) {
      for (const rt of mod.routines) {
        const fn = mod.functions && mod.functions[rt.entry];
        if (!fn) throw new Error("idiom missing entry $" + rt.entry.toString(16));
        if (mod.gen) mod.gen[rt.entry] = M[rt.entry];
        M[rt.entry] = fn;
        for (const [a, b] of rt.spans) for (let x = a; x < b; x++) this.compiledProven.add(x);
        list.push(rt.name + "@$" + rt.entry.toString(16));
        n++;
      }
    }
    return { routines: n, list };
  }

  eraseCode() {
    if (this.zeroed) return this.erasedCodeBytes;
    for (const [a, b] of this.codeRanges) {
      this.ram.fill(0xff, a, b);
      this.erasedCodeBytes += b - a;
    }
    this.zeroed = true;
    return this.erasedCodeBytes;
  }

  // ---- execution ---------------------------------------------------------
  step() {
    if (this.compiled) {
      const fn = this.compiled[this.cpu.pc];
      if (fn) {
        if (!this.zeroed && this.cpu.pc >= 0x4000) this.eraseCode();
        fn(this.cpu);
        return;
      }
    }
    this.cpu.step();
  }

  runTo(pc, maxSteps = 50_000_000) {
    let n = 0;
    while (n < maxSteps) {
      if (this.cpu.pc === pc) return n;
      this.step();
      n++;
    }
    throw new Error("runTo $" + pc.toString(16) + " exceeded " + maxSteps + " steps");
  }

  /** FNV-1a over a RAM window; compiled mode skips erased code ranges. */
  hash(lo, hi) {
    if (!this.codeMask) return fnv1a(this.ram.subarray(lo, hi));
    const outBEGIN = new Uint8Array(hi - lo);
    let n = 0;
    for (let a = lo; a < hi; a++) if (!this.codeMask[a]) outBEGIN[n++] = this.ram[a];
    return fnv1a(outBEGIN.subarray(0, n));
  }

  snapshot() {
    const c = this.cpu;
    return {
      pc: c.pc,
      a: c.a, x: c.x, y: c.y, sp: c.sp,
      s: c.status & ~0x10, // mask the non-semantic B shadow bit
      cycles: c.accesses,
      hires: this.hash(0x2000, 0x4000),
      text: this.hash(0x0400, 0x0800),
      ram: this.hash(0x0000, 0xc000),
      spkr: this.spkr,
      video: { ...this.video },
    };
  }
}

module.exports = { SabotageMachine, fnv1a, PADDLE_SCALE };
