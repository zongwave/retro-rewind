/**
 * P8 动态取证 harness（apple2js jest spec 配方）。
 *
 * 用途：把母盘在 apple2js（https://github.com/whscullin/apple2js）里跑起来，
 * 采样装载过程 / 进入游戏 / 喂键 / 抓 hires 帧 / PC 覆盖 / 写监视。
 *
 * 放置与运行（apple2js 仓库不在本仓库内，路径用环境变量给）：
 *   copy a2js_session.spec.ts <apple2js>/test/a2js_session.spec.ts
 *   cd <apple2js>
 *   SET A2JS_DSK=C:/path/to/Swashbuckler.dsk
 *   SET A2JS_OUT=C:/tmp/a2sim/
 *   npx jest test/a2js_session.spec.ts --testTimeout=3000000
 *
 * 三条血泪铁律（详见 docs/P8_DYNAMIC.md §1）：
 *   1) 不要自写 nibblizer：DiskII.setBinary(n, name, "do", buf) 就是标准 DOS 3.3。
 *   2) cpu.reset() **之前** 把 window.setTimeout 变成 no-op，否则 DiskII 的 1 秒
 *      drive-off 真定时器会让 jsdom 卡住。
 *   3) 长时段用 cpu.stepCycles(n)；stepCyclesDebug 只做短窗口事件采样。
 */
/** @jest-environment jsdom */
import fs from "fs";
import path from "path";
import { CPU6502, FLAVOR_6502 } from "@whscullin/cpu6502";
import Apple2IO from "js/apple2io";
import DiskII from "js/cards/disk2";
import RAM from "js/ram";
import MMU from "js/mmu";
import Apple2ROM from "js/roms/system/apple2e";

const DSK = process.env.A2JS_DSK as string;
const OUT = (process.env.A2JS_OUT || "./") .replace(/\/?$/, "/");
jest.setTimeout(3000000);

/** 只用到 getState 的假 vm。 */
function mockVm() {
  return new Proxy({} as any, {
    get(t, k) { if (k === "getState") return () => ({}); return k in t ? (t as any)[k] : () => false; },
  });
}

interface Rig { cpu: any; io: any; mmu: any; disk2: any; latch: (a: number) => number; run: (c: number) => void; }

async function bootRig(): Promise<Rig> {
  const cpu: any = new CPU6502({ flavor: FLAVOR_6502 });
  const io: any = new Apple2IO(cpu, mockVm() as any);
  const rom = new Apple2ROM();
  const ram = [new RAM(0x00, 0xbf)];
  const pages: any = {
    fillRect() {}, drawScanLine() {}, reset() {}, page() {},
    getState: () => ({}), setState() {}, bank0: () => ram[0], bank1: () => ram[0],
  };
  const mmu: any = new MMU(cpu, mockVm() as any, pages, pages, pages, pages, io, ram as any, rom);
  cpu.addPageHandler(mmu);
  const disk2: any = new DiskII(io, { driveLight() {}, dirty() {}, label() {} } as any);
  io.setSlot(6, disk2 as any);
  // 必打补丁：apple2js 期望 slot ROM 把 $C0n0-$C0nF 映射成 $C08n-$C08F。
  const cardIo = disk2.ioSwitch.bind(disk2);
  disk2.ioSwitch = (off: number, val?: number) =>
    cardIo(off >= 0xe0 && off <= 0xef ? (off & 0x0f) | 0x80 : off, val);
  const buf = fs.readFileSync(DSK);
  await disk2.setBinary(1, "swash", "do", buf.buffer.slice(buf.byteOffset, buf.byteOffset + buf.byteLength) as ArrayBuffer);
  const latch = (a: number) => mmu.read(a >> 8, a & 0xff);
  const run = (cycles: number) => { let r = cycles; while (r > 0) { const s = Math.min(16660, r); cpu.stepCycles(s); io.tick(); r -= s; } };
  return { cpu, io, mmu, disk2, latch, run };
}

/** 一直跑到"装载器不再往 $A1xx-$BFFF 写"为止（约 28-30M cycles）。 */
function runUntilLoaded(rig: Rig): number {
  let wr = 0;
  const orig = rig.mmu.write.bind(rig.mmu);
  rig.mmu.write = (page: number, off: number, val: number) => { if (page >= 0xa1 && page <= 0xbf) wr++; orig(page, off, val); };
  rig.cpu.reset();
  let total = 0, prev = 0, idle = 0;
  for (let i = 0; i < 200; i++) {
    rig.run(500000); total += 500000;
    const d = wr - prev; prev = wr;
    if (wr > 20000 && d === 0) { if (++idle >= 3) break; } else if (d !== 0) idle = 0;
  }
  console.log("LOADED @" + total / 1e6 + "M pc=$" + rig.cpu.getPC().toString(16));
  return total;
}

const KEYWORDS = [0xc1, 0xc4, 0xc9, 0xca, 0xcb, 0xcc, 0xd3, 0xc3, 0xcd]; // A D I J K L S C M（须带高位）

test("p8: load, then capture settled frames + state trace", async () => {
  const rig = await bootRig();
  fs.mkdirSync(OUT, { recursive: true });
  runUntilLoaded(rig);
  const seen = new Map<string, number>();
  let saved = 0, ki = 0, held = -1, keyUntil = 0, cyc = 0;
  const trace: string[] = [];
  for (let i = 0; i < 2400; i++) {
    rig.run(25000); cyc += 25000;
    if (cyc >= keyUntil) {
      if (held >= 0) rig.io.keyUp();
      held = KEYWORDS[ki++ % KEYWORDS.length];
      rig.io.keyDown(held); keyUntil = cyc + 400000;
    }
    const b = Buffer.alloc(8192);
    for (let a = 0; a < 8192; a++) b[a] = rig.latch(0x2000 + a);
    let h = 0; for (let a = 0; a < 8192; a += 3) h = (h * 31 + b[a]) >>> 0;
    const key = "p1_" + h.toString(16);
    const n = (seen.get(key) || 0) + 1; seen.set(key, n);
    if (n === 2 && saved < 20) { fs.writeFileSync(OUT + "cap_" + String(saved++).padStart(2, "0") + "_" + key + ".bin", b); }
    if (i % 8 === 0) {
      trace.push([`c=${cyc}`, `ED=${rig.latch(0xed)}`, `E8=${rig.latch(0xe8)}`, `E3=${rig.latch(0xe3)}`,
        `E9=${rig.latch(0xe9)}`, `hires=${key}`,
        "08D0=" + Array.from({ length: 16 }, (_, k) => rig.latch(0x8d0 + k)).join(","),
        "09C0=" + Array.from({ length: 16 }, (_, k) => rig.latch(0x9c0 + k)).join(","),
        "09D0=" + Array.from({ length: 16 }, (_, k) => rig.latch(0x9d0 + k)).join(",")].join(" "));
    }
  }
  if (held >= 0) rig.io.keyUp();
  const mem = Buffer.alloc(0xc000);
  for (let a = 0; a < 0xc000; a++) mem[a] = rig.latch(a);
  fs.writeFileSync(OUT + "cap_mem.bin", mem);            // 驱动态内存镜像（勿入库）
  fs.writeFileSync(OUT + "cap_trace.txt", trace.join("\n"));
  console.log("saved=" + saved + " distinct=" + seen.size);
});
