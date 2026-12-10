/** @jest-environment jsdom */
// P14 实验：实机上"刺出 L 一把后全部松手"，敌人是否会在若干帧后突然倒地（$00E9 bit6 / $09C5++）。
// 对照组：进入游戏后完全不按键。两组各跑 1500 个主循环帧，逐帧记录 $E8/$08D7/$00E9/$09C5。
import fs from "fs";
import { CPU6502, FLAVOR_6502 } from "@whscullin/cpu6502";
import Apple2IO from "js/apple2io";
import DiskII from "js/cards/disk2";
import RAM from "js/ram";
import MMU from "js/mmu";
import Apple2ROM from "js/roms/system/apple2e";
const DSK = "C:/Zong/Code/retro-rewind/implementations/js/games/swashbuckler_js/workshop/_unzip_probe/Swashbuckler (19xx)(-).dsk";
const OUT = "C:/Zong/q/a2sim/thrust_/";
jest.setTimeout(3000000);
function mockVm() { return new Proxy({} as any, { get(t, k) { if (k === "getState") return () => ({}); return k in t ? (t as any)[k] : () => false; } }); }
async function boot() {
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
  return { cpu, io, latch, run };
}
const poke = (io: any, run: any, k: number) => { io.keyDown(k); run(20000); io.keyUp(); run(20000); };
async function playSession(tag: string, thrustOnce: boolean) {
  fs.mkdirSync(OUT, { recursive: true });
  const { cpu, io, latch, run } = await boot();
  // 阶段1：按键把游戏送进主循环（出现 $0c16 帧节拍为准）
  let frames = 0, inGame = false, last = -1;
  const POKES = [0xc9, 0x20, 0x0d, 0xc9];
  let pi = 0;
  for (let chunk = 0; chunk < 60 && !inGame; chunk++) {
    cpu.stepCyclesDebug(900000, (c: any) => { if (c.getPC() === 0x0c16) { frames++; inGame = true; return true; } return false; });
    io.keyUp();
    if (!inGame) { run(200000); if (frames === last) { poke(io, run, POKES[pi++ % POKES.length]); } last = frames; }
  }
  if (!inGame) throw new Error(tag + ": never reached gameplay");
  const log: string[] = [tag + " entered gameplay at totalFrames=" + frames];
  // 阶段2：可选刺一把（等右侧人形在场且 d∈[8,12] 时按 L），随后 1500 帧完全不按键
  let stabbed = -1, events = 0;
  for (let seg = 0; seg < 200 && frames < inGame! + 1500; seg++) {
    cpu.stepCyclesDebug(900000, (c: any) => {
      if (c.getPC() !== 0x0c16) return false;
      frames++;
      const e8 = latch(0xe8), d = latch(0x8d7), e9 = latch(0x00e9), kills = latch(0x09c5), c3 = latch(0x09c3);
      if (thrustOnce && stabbed < 0 && (e9 & 0x80) && !(e9 & 0x40) && d >= 8 && d <= 12 && c3 !== 0) {
        io.keyUp(); io.keyDown(0xcc); stabbed = frames;
        log.push(`f=${frames} PRESS-L d=${d} E8=${e8} E9=${e9}`);
        return true;
      }
      io.keyUp();
      const line = `f=${frames} E8=${e8} d=${d} E9=${e9} kills=${kills}`;
      if (events === 0 || (e9 & 0x40)) { log.push(line); events++; }
      if ((e9 & 0x40) && events === 1) { log.push(`f=${frames} >>> ENEMY DEAD spontaneously, E8=${e8} d=${d}`); events = 2; return true; }
      if (frames > 1600) return true;
      return false;
    });
    if (stabbed >= 0 && stabbed < frames && io.keyIsDown && io.keyIsDown()) io.keyUp();
    if (events >= 2) break;
    run(40000);
    if (stabbed >= 0) io.keyUp();
  }
  log.push(tag + " done frames=" + frames + " stabbed@" + stabbed + " deadSeen=" + (events >= 2));
  fs.writeFileSync(OUT + tag + ".log.txt", log.join("\n"));
  console.log(tag + " done frames=" + frames + " stabbed@" + stabbed + " deadSeen=" + (events >= 2));
}
test("P14 control: pure idle, no kills expected", async () => { await playSession("ctrl_idle", false); });
test("P14 probe: thrust L once then idle", async () => { await playSession("thrust_idle", true); });
