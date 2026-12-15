/* Golden oracle for Sabotage: apple2js (MIT) CPU + RAM + Apple2IO, driven
 * headlessly. We do not use apple2js's video renderer; the "framebuffer" is
 * the raw hi-res page 1 ($2000-$3FFF) in RAM, so the golden stays byte-level.
 *
 * Usage:
 *   SABOTAGE_BIN=/path/to/Sabotage npx tsx tools/a2_golden.ts [--frames N] [--key Y] [--json]
 *
 * The binary is NOT part of this repo (copyright). Provide your own copy.
 */
import { CPU6502, FLAVOR_6502 } from '@whscullin/cpu6502';
import RAM from '../vendor/apple2js/js/ram';
import Apple2IO from '../vendor/apple2js/js/apple2io';
import fs from 'node:fs';
import { loadTape } from '../../../../machines/apple2-golden/tape.js';

const args = process.argv.slice(2);
function arg(name: string, def: string): string {
  const i = args.indexOf(name);
  return i >= 0 && i + 1 < args.length ? args[i + 1] : def;
}
const FRAMES = parseInt(arg('--frames', '120'), 10);
const KEY = arg('--key', 'Y').charCodeAt(0);
const JSON_ONLY = args.includes('--json');
const COMPILED = args.includes('--compiled');
const TAPE = arg('--tape', '');
const tape = TAPE ? loadTape(TAPE) : null;
const INJECT = arg('--inject', '');
const inject = INJECT ? JSON.parse(fs.readFileSync(INJECT, 'utf8')) : null;
const injectByFrame = new Map<number, any[]>();
const injectByPc = new Map<number, any[]>();
if (inject) for (const e of inject.events) {
  if (e.pc !== undefined) injectByPc.set(e.pc, e.writes);
  else injectByFrame.set(e.frame, e.writes);
}
const BIN = process.env.SABOTAGE_BIN || '/tmp/sabotage_zip/Sabotage';

function log(...a: unknown[]) { if (!JSON_ONLY) console.error(...a); }

const img = fs.readFileSync(BIN);
const layout = COMPILED ? JSON.parse(fs.readFileSync(new URL('../translated/layout.json', import.meta.url), 'utf8')) : null;
let codeErased = false;
if (img.length !== 0x3700) throw new Error('expected 14080-byte image, got ' + img.length);

const cpu = new CPU6502({ flavor: FLAVOR_6502 });
// Minimal VideoModes stub: Apple2IO only calls these five methods.
const vm: any = {
  textMode: true, mixedMode: false, hiresMode: false, pageMode: 1,
  text(on: boolean) { this.textMode = on; },
  mixed(on: boolean) { this.mixedMode = on; },
  hires(on: boolean) { this.hiresMode = on; },
  page(p: number) { this.pageMode = p; },
  reset() { this.textMode = true; this.mixedMode = false; this.hiresMode = false; this.pageMode = 1; },
};
const io: any = new Apple2IO(cpu, vm);
const ram = new RAM(0x00, 0xbf);
cpu.addPageHandler(ram);
cpu.addPageHandler(io);

for (let a = 0; a < 0xc000; a++) ram.write(a >> 8, a & 0xff, 0);
function poke(addr: number, bytes: Uint8Array) {
  for (let i = 0; i < bytes.length; i++) {
    const a = (addr + i) & 0xffff;
    ram.write(a >> 8, a & 0xff, bytes[i]);
  }
}
poke(0x1d00, img.subarray(0x000, 0x300));
poke(0x2000, img.subarray(0x300));
cpu.setState({ a: 0, x: 0, y: 0, s: 0x24, pc: 0x1d00, sp: 0xfd, cycles: 0 });

// Speaker toggle counter.
let spkr = 0;
const origRead = io.read.bind(io);
const origWrite = io.write.bind(io);
io.read = (page: number, off: number) => {
  if (page === 0xc0 && (off & 0xf0) === 0x30) spkr++;
  return origRead(page, off);
};
io.write = (page: number, off: number, val: number) => {
  if (page === 0xc0 && (off & 0xf0) === 0x30) spkr++;
  return origWrite(page, off, val);
};

function fnv1a(bytes: Uint8Array, seed = 0x811c9dc5): number {
  let h = seed >>> 0;
  for (let i = 0; i < bytes.length; i++) {
    h ^= bytes[i];
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return h >>> 0;
}
const codeMask = new Uint8Array(0xc000);
if (COMPILED) for (const [a, b] of layout.codeRanges) codeMask.fill(1, a, b);
function hash(lo: number, hi: number) {
  const out = new Uint8Array(hi - lo);
  let n = 0;
  for (let a = lo; a < hi; a++) if (!codeMask[a]) out[n++] = ram.read(a >> 8, a & 0xff);
  return fnv1a(out.subarray(0, n));
}

const MAIN = 0x40b4;
const KEYLOOP = 0x4044;
let keyInjected = false;
let restartKey = false;
let frames = 0;
const snaps: any[] = [];
let steps = 0;
try {
  while (steps < 1_000_000_000) {
    const st = cpu.getState();
    const pcWrites = injectByPc.get(st.pc);
    if (pcWrites) for (const w of pcWrites) ram.write(w.addr >> 8, w.addr & 0xff, w.value);
    if (st.pc === KEYLOOP && !keyInjected) {
      io.keyDown(KEY);
      keyInjected = true;
      log('inject key at cycles', st.cycles);
    } else if (st.pc === KEYLOOP && tape && !restartKey) {
      io.keyDown(0xd9);
      restartKey = true;
    }
    if (st.pc === MAIN) {
      if (restartKey) { io.keyUp(); restartKey = false; }
      const ev: any = tape && tape.byFrame.get(frames);
      if (ev) {
        if (ev.key !== undefined) io.keyDown(ev.key);
        if (ev.keyUp) io.keyUp();
        if (ev.paddle0 !== undefined) io.paddle(0, ev.paddle0);
        if (ev.paddle1 !== undefined) io.paddle(1, ev.paddle1);
        if (ev.btn0 !== undefined) io.buttonDown(0, ev.btn0);
        if (ev.btn1 !== undefined) io.buttonDown(1, ev.btn1);
      }
      const writes = injectByFrame.get(frames);
      if (writes) for (const w of writes) ram.write(w.addr >> 8, w.addr & 0xff, w.value);
      if (frames > 0) {
        snaps.push({
          frame: frames,
          pc: st.pc, a: st.a, x: st.x, y: st.y, sp: st.sp, s: st.s & ~0x10,
          cycles: st.cycles,
          hires: hash(0x2000, 0x4000),
          text: hash(0x0400, 0x0800),
          ram: hash(0x0000, 0xc000),
          spkr,
          video: {
            text: vm.textMode, mixed: vm.mixedMode, hires: vm.hiresMode, page: vm.pageMode,
          },
        });
      }
      frames++;
      if (frames > FRAMES) break;
    }
    cpu.step();
    steps++;
  }
} catch (e) {
  log('EXC at step', steps, (e as Error).message);
}
const out = {
  meta: { romBytes: img.length, frames: snaps.length, keyInjected, steps, cycles: cpu.getState().cycles },
  frames: snaps,
};
if (JSON_ONLY) process.stdout.write(JSON.stringify(out));
else {
  const p = arg('--out', '');
  if (p) fs.writeFileSync(p, JSON.stringify(out));
  log('frames', snaps.length, 'steps', steps, 'final pc=$' + cpu.getState().pc.toString(16));
}
