// userver.ts — 共享 Apple II 机工厂（apple2-golden）
// 装配 apple2js(MIT) 的 CPU+IO+MMU+ROM+DiskII，挂载一张磁盘镜像，返回可驱动/可读的主机。
// 磁盘镜像不在仓库内（版权卫生），由调用方给绝对路径或环境变量。
//
// ★装配顺序坑（已封内）：apple2js 的 MMU 必须 `mmu.reset()` 先于 `cpu.reset()` ——
// cpu.reset() 会先读复位向量($FFFC) 才回调 mmu.reset()，首次读时 _readPages[$C0-$FF] 尚未建立。
import { CPU6502, FLAVOR_6502 } from "@whscullin/cpu6502";
import RAM from "../vendor/apple2js/js/ram.ts";
import Apple2IO from "../vendor/apple2js/js/apple2io.ts";
import DiskII from "../vendor/apple2js/js/cards/disk2.ts";
import MMU from "../vendor/apple2js/js/mmu.ts";
import Apple2ROM from "../vendor/apple2js/js/roms/system/apple2e.ts";
import fs from "node:fs";

export interface Apple2Sys {
  cpu: any; io: any; mmu: any; ram: any[]; disk2: any;
  latch: (a: number) => number;      // 读 16 位地址（经 MMU）
  run: (cycles: number) => void;     // 快进（不逐指令回调）
  hiresHash: () => number;           // $2000-$3FFF FNV-ish 哈希
  parkTo: (addr: number, maxCycles: number) => boolean;  // 快进直到 PC==addr（或超时）
}

/** 建立主机并挂载 DOS 3.3 镜像。opts.disk 必给；opts.name 默认 'game'。 */
export async function makeSystem(opts: { disk: string; name?: string }): Promise<Apple2Sys> {
  // apple2js 的 DiskII 依赖 window.setTimeout（驱动 off 定时）；Node 下置空。
  const w: any = ((globalThis as any).window ?? {});
  w.setTimeout = (() => 0) as any;
  (globalThis as any).window = w;

  const mockVm = () => new Proxy({} as any, {
    get(t: any, k: string) { if (k === "getState") return () => ({}); return k in t ? (t as any)[k] : () => false; },
  });

  const cpu: any = new CPU6502({ flavor: FLAVOR_6502 });
  const io: any = new Apple2IO(cpu, mockVm() as any);
  const rom = new Apple2ROM();
  const ram = [new RAM(0x00, 0xbf)];
  const pages: any = {
    fillRect() {}, drawScanLine() {}, reset() {}, page() {}, getState: () => ({}), setState() {},
    bank0: () => ram[0], bank1: () => ram[0],
  };
  const mmu: any = new MMU(cpu, mockVm() as any, pages, pages, pages, pages, io, ram as any, rom);
  // 只让 MMU 接管整个地址空间（I/O/ROM/软开关都经它）。
  cpu.addPageHandler(mmu);

  const disk2: any = new DiskII(io, { driveLight() {}, dirty() {}, label() {} } as any);
  io.setSlot(6, disk2 as any);
  const cardIo = disk2.ioSwitch.bind(disk2);
  disk2.ioSwitch = (off: number, val?: number) =>
    cardIo(off >= 0xe0 && off <= 0xef ? (off & 0x0f) | 0x80 : off, val);

  const buf = fs.readFileSync(opts.disk);
  await disk2.setBinary(1, opts.name || "game", "do",
    buf.buffer.slice(buf.byteOffset, buf.byteOffset + buf.byteLength) as ArrayBuffer);

  const latch = (a: number) => mmu.read(a >> 8, a & 0xff);
  const run = (c: number) => { let r = c; while (r > 0) { const s = Math.min(100000, r); cpu.stepCycles(s); io.tick(); r -= s; } };
  const hiresHash = () => { let h = 0; for (let a = 0x2000; a < 0x4000; a += 7) h = (h * 31 + latch(a)) >>> 0; return h; };
  const parkTo = (addr: number, maxCycles: number) => {
    for (let i = 0; i < Math.ceil(maxCycles / 5_000_000); i++) { run(5_000_000); if (cpu.getPC() === addr) return true; }
    return cpu.getPC() === addr;
  };

  mmu.reset();      // ★装配顺序：先建 _readPages 再 cpu.reset
  cpu.reset();
  return { cpu, io, mmu, ram, disk2, latch, run, hiresHash, parkTo };
}
