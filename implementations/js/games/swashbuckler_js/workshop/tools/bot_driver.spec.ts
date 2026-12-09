/** @jest-environment jsdom */
import fs from "fs";
import { CPU6502, FLAVOR_6502 } from "@whscullin/cpu6502";
import Apple2IO from "js/apple2io";
import DiskII from "js/cards/disk2";
import RAM from "js/ram";
import MMU from "js/mmu";
import Apple2ROM from "js/roms/system/apple2e";
const DSK = "C:/Zong/Code/retro-rewind/implementations/js/games/swashbuckler_js/workshop/_unzip_probe/Swashbuckler (19xx)(-).dsk";
const OUT = "C:/Zong/q/a2sim/bot_";
jest.setTimeout(3000000);
function mockVm() { return new Proxy({} as any, { get(t, k) { if (k === "getState") return () => ({}); return k in t ? (t as any)[k] : () => false; } }); }
test("bot v2", async () => {
  const cpu: any = new CPU6502({ flavor: FLAVOR_6502 });
  const io: any = new Apple2IO(cpu, mockVm() as any);
  const rom = new Apple2ROM();
  const ram = [new RAM(0x00, 0xbf)];
  const pages: any = { fillRect() {}, drawScanLine() {}, reset() {}, page() {}, getState: () => ({}), setState() {}, bank0: () => ram[0], bank1: () => ram[0] };
  const mmu: any = new MMU(cpu, mockVm() as any, pages, pages, pages, pages, io, ram as any, rom);
  cpu.addPageHandler(mmu);
  const disk2: any = new DiskII(io, { driveLight() {}, dirty() {}, label() {} } as any);
  io.setSlot(6, disk2 as any);
  const cardIo = disk2.ioSwitch.bind(disk2);
  disk2.ioSwitch = (off: number, val?: number) => cardIo(off >= 0xe0 && off <= 0xef ? (off & 0x0f) | 0x80 : off, val);
  const buf = fs.readFileSync(DSK);
  await disk2.setBinary(1, "swash", "do", buf.buffer.slice(buf.byteOffset, buf.byteOffset + buf.byteLength) as ArrayBuffer);
  const latch = (a: number) => mmu.read(a >> 8, a & 0xff);
  const run = (c: number) => { let r = c; while (r > 0) { const s = Math.min(16660, r); cpu.stepCycles(s); io.tick(); r -= s; } };
  (window as any).setTimeout = (() => 0) as any;
  let wr = 0; const orig = mmu.write.bind(mmu);
  mmu.write = (p: number, o: number, v: number) => { if (p >= 0xa1 && p <= 0xbf) wr++; orig(p, o, v); };
  cpu.reset();
  let prev = 0, idle = 0, total = 0;
  for (let i = 0; i < 200; i++) { run(500000); total += 500000; const d = wr - prev; prev = wr; if (wr > 20000 && d === 0) { if (++idle >= 3) break; } else if (d !== 0) idle = 0; }
  fs.mkdirSync(OUT, { recursive: true });
  console.log("LOADED @" + total / 1e6 + " pc=$" + cpu.getPC().toString(16) + " cyc=" + cpu.getCycles());
  const poke = (k: number) => { io.keyDown(k); run(20000); io.keyUp(); run(20000); };
  let lastFrames = -1;
  const ATTACKS = [0xcc, 0xca, 0xc9, 0xcb];
  const log: string[] = [];
  let ai = 0, frames = 0, keyUntil = 0, lastBand = "", shots = 0, saved = 0, calls = 0;
  const bandHash = () => { let h = 0; for (let a = 0x3d00; a < 0x4000; a += 5) h = (h * 31 + latch(a)) >>> 0; return h.toString(16); };
  const wholeHash = () => { let h = 0; for (let a = 0x2000; a < 0x4000; a += 7) h = (h * 31 + latch(a)) >>> 0; return h.toString(16); };
  for (let chunk = 0; chunk < 40 && frames < 600; chunk++) {
    cpu.stepCyclesDebug(900000, (c: any) => {
      calls++;
      if (c.getPC() === 0x0c16) {
        frames++;
        const ed = latch(0xed);
        const lanes = [latch(0x8d0), latch(0x8d1), latch(0x8d2), latch(0x8d3)];
        let best = 99, bi = -1;
        lanes.forEach((v: number, i: number) => { const d = Math.abs(v - ed); if (d < best) { best = d; bi = i; } });
        let act = "wait";
        if (best <= 3) { const k = ATTACKS[ai++ % ATTACKS.length]; io.keyUp(); io.keyDown(k); keyUntil = frames + 1; act = "atk:" + String.fromCharCode(k & 0x7f); shots++; }
        else if (frames > keyUntil) { const target = lanes[bi]; const k = target > ed ? 0xc4 : 0xc1; io.keyUp(); io.keyDown(k); keyUntil = frames + 1; act = "move:" + String.fromCharCode(k & 0x7f) + "->" + target; }
        const bh = bandHash();
        if (bh !== lastBand) {
          log.push(`f=${frames} ED=${ed} lanes=${lanes.join(",")} d=${best} E8=${latch(0xe8)} 09C4=${latch(0x9c4)} 09C7=${latch(0x9c7)} 09C8=${latch(0x9c8)} 09C9=${latch(0x9c9)} 09DA=${latch(0x9da)} act=${act} band=${bh} whole=${wholeHash()}`);
          if (saved < 24) { const b = Buffer.alloc(8192); for (let a = 0; a < 8192; a++) b[a] = latch(0x2000 + a); fs.writeFileSync(OUT + "f" + String(saved).padStart(2, "0") + "_" + bh + ".bin", b); saved++; }
          lastBand = bh;
        }
      }
      return frames >= 600;
    });
    io.keyUp();
    run(200000);
    if (frames === lastFrames) { console.log("  no progress -> poke space/return/I"); poke(0x20); poke(0x0d); poke(0xc9); }
    lastFrames = frames;
    console.log("chunk" + chunk + " frames=" + frames + " calls=" + calls + " pc=$" + cpu.getPC().toString(16));
  }
  fs.writeFileSync(OUT + "log.txt", log.join("\n"));
  const m = Buffer.alloc(0xc000); for (let a = 0; a < 0xc000; a++) m[a] = latch(a);
  fs.writeFileSync(OUT + "mem.bin", m);
  console.log("DONE frames=" + frames + " shots=" + shots + " bands=" + log.length + " saved=" + saved);
});
