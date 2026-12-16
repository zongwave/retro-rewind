// p35_boot_capture.ts —— 路由 (c) golden oracle 复现器：原始/clean-rip 盘引导 + 逐 $0A8F hires 抓帧 + 对拍
//
// 结论（P35，2026-12-16）：Swashbuckler 的 (clean rip).dsk 与原始 Swashbuckler.nib 都能在本机
// apple2js 动态取证栈（apple2-golden，P8/P11 已用）引导进实战，且逐帧产出与破解盘 golden 逐字节相同
// 的真机帧（0/8192 全 12 帧）⇒ 路由 (c) 的 golden oracle 可从"原始派生态盘"独立复现，不依赖破解盘。
// 本脚本把"引导 + 抓帧 + 对拍"收敛成一条可重跑命令；apple2-golden 只读，不写其任何文件。
//
// 用法（在此目录，盘文件不入库走参数/env）：
//   node ../../../../../machines/apple2-golden/build-run.js p35_boot_capture.ts \
//       --dsk "/abs/Swashbuckler (clean rip).dsk"  --fmt do   --out /tmp/p35_clean   # clean-rip
//   node ../../../../../machines/apple2-golden/build-run.js p35_boot_capture.ts \
//       --dsk "/abs/Swashbuckler.nib"               --fmt nib  --out /tmp/p35_nib     # 原始 nibble
//   可选 --tape /tmp/swash_d_tape.json（默认全空=idle）；D-move 带 = ["D","",…]（第 0 帧 D，见 P30 口径）。
//   输出：<out>.fNN.bin（每帧 hires 页 8192B）+ 若 --verify 自动对拍 ../p25_renderhires_1215/golden/dv_hires_fNN.bin。
//
import { makeSystem } from "../../../../../machines/apple2-golden/src/userver.ts";
import { recordFrames } from "../../../../../machines/apple2-golden/src/record.ts";
import { CPU6502, FLAVOR_6502 } from "../../../../../machines/apple2-golden/vendor/cpu6502/js/index.ts";
import RAM from "../../../../../machines/apple2-golden/vendor/apple2js/js/ram.ts";
import Apple2IO from "../../../../../machines/apple2-golden/vendor/apple2js/js/apple2io.ts";
import DiskII from "../../../../../machines/apple2-golden/vendor/apple2js/js/cards/disk2.ts";
import MMU from "../../../../../machines/apple2-golden/vendor/apple2js/js/mmu.ts";
import Apple2ROM from "../../../../../machines/apple2-golden/vendor/apple2js/js/roms/system/apple2e.ts";
import fs from "node:fs";
import path from "node:path";

const args = process.argv.slice(2);
function arg(n: string, d = "") { const i = args.indexOf(n); return i >= 0 && i + 1 < args.length ? args[i + 1] : d; }
const DSK = arg("--dsk");
let FMT = arg("--fmt", "");
if (!FMT) FMT = /\.nib$/i.test(DSK) ? "nib" : "do";
const FRAMES = parseInt(arg("--frames", "14"), 10);
const OUT = arg("--out", "/tmp/p35_boot");
const TAPE_FILE = arg("--tape", "");
const VERIFY = arg("--verify", "1") === "1";

async function makeSysAny(opts: { disk: string; fmt: string }): Promise<any> {
  if (opts.fmt === "do") return await makeSystem({ disk: opts.disk, name: "swash" });
  // nib：复制 makeSystem 装配，仅 setBinary 以原始 nibble 格式（'nib'）挂载
  const w: any = (globalThis as any).window ?? {}; w.setTimeout = (() => 0) as any; (globalThis as any).window = w;
  const mockVm = () => new Proxy({} as any, { get(t: any, k: string) { if (k === "getState") return () => ({}); return k in t ? (t as any)[k] : () => false; } });
  const cpu: any = new CPU6502({ flavor: FLAVOR_6502 });
  const io: any = new Apple2IO(cpu, mockVm());
  const rom = new Apple2ROM();
  const ram = [new RAM(0x00, 0xbf)];
  const pages: any = { fillRect() {}, drawScanLine() {}, reset() {}, page() {}, getState: () => ({}), setState() {}, bank0: () => ram[0], bank1: () => ram[0] };
  const mmu: any = new MMU(cpu, mockVm(), pages, pages, pages, pages, io, ram, rom);
  cpu.addPageHandler(mmu);
  const disk2: any = new DiskII(io, { driveLight() {}, dirty() {}, label() {} });
  io.setSlot(6, disk2);
  const cardIo = disk2.ioSwitch.bind(disk2);
  disk2.ioSwitch = (off: number, val?: number) => cardIo(off >= 0xe0 && off <= 0xef ? (off & 0x0f) | 0x80 : off, val);
  const buf = fs.readFileSync(opts.disk);
  await disk2.setBinary(1, "swash", "nib", buf.buffer.slice(buf.byteOffset, buf.byteOffset + buf.byteLength));
  const latch = (a: number) => mmu.read(a >> 8, a & 0xff);
  const run = (c: number) => { let r = c; while (r > 0) { const s = Math.min(100000, r); cpu.stepCycles(s); io.tick(); r -= s; } };
  const hiresHash = () => { let h = 0; for (let a = 0x2000; a < 0x4000; a += 7) h = (h * 31 + latch(a)) >>> 0; return h; };
  mmu.reset(); cpu.reset();
  return { cpu, io, mmu, ram, disk2, latch, run, hiresHash };
}

async function waitGameplay(sys: any, maxCycles: number): Promise<boolean> {
  sys.io.keyDown(0xce); sys.io.keyUp();
  const start = sys.cpu.getCycles();
  let found = false;
  const onI = () => {
    const pc = sys.cpu.getPC();
    if (pc === 0x1b49 || pc === 0x1b4c) { sys.io.keyDown(0xce); sys.io.keyUp(); return false; }  // 等待循环双相位
    if (sys.latch(0x9de) === 0xff && sys.latch(0x9c2) === 3) { found = true; return true; }
    return false;
  };
  let g = 0;
  while (!found && (sys.cpu.getCycles() - start) < maxCycles && g++ < 300000) sys.cpu.stepCyclesDebug(2_000_000, onI);
  console.error("waitGameplay found=" + found);
  return found;
}

function sha(b: Buffer): string {
  const c = require("crypto").createHash("sha256"); c.update(b); return c.digest("hex");
}

async function main() {
  if (!DSK) { console.error("--dsk 必给（盘文件不入库）"); process.exit(2); }
  let tape: string[] = [];
  if (TAPE_FILE) { const j = JSON.parse(fs.readFileSync(TAPE_FILE, "utf8")); tape = Array.isArray(j) ? j : (j.tape || []); }
  for (let f = tape.length; f < FRAMES; f++) tape.push("");
  console.error(`mount fmt=${FMT} dsk=${DSK}`);
  const sys: any = await makeSysAny({ disk: DSK, fmt: FMT });
  let parked = false, k = 0;
  for (; k < 200 && !parked; k++) { sys.run(5_000_000); const pc = sys.cpu.getPC(); if (pc === 0x1b49 || pc === 0x1b4c) parked = true; }
  console.error(`fast-park parked=${parked} pc=$` + sys.cpu.getPC().toString(16) + " chunks=" + k);
  if (!parked) { console.error("未在 $1B49/$1B4C 停驻 → 引导失败/超时"); process.exit(3); }
  if (!(await waitGameplay(sys, 120_000_000))) { console.error("未能进入实战"); process.exit(4); }
  let hdN = 0;
  const onHires = (f: number) => {
    const out = new Uint8Array(8192);
    for (let a = 0x2000; a < 0x4000; a++) out[a - 0x2000] = sys.latch(a);
    fs.writeFileSync(OUT + ".f" + String(f).padStart(2, "0") + ".bin", Buffer.from(out));
    hdN++;
  };
  const snaps = recordFrames({ sys, frames: FRAMES, tape, boundaryPC: 0x0a8f, parkPC: 0, hiresEvery: 0, onFrame: onHires });
  console.error("frames=" + snaps.length + " dumped=" + hdN + " -> " + OUT + ".*.bin");
  if (!VERIFY) return;
  // 对拍：本目录上一级 …/p25_renderhires_1215/golden/dv_hires_fNN.bin（已入库 crack 盘 golden）
  const GOLD = path.join(__dirname, "..", "p25_renderhires_1215", "golden");
  const N = Math.min(FRAMES, 12); let bad = 0;
  for (let f = 0; f < N; f++) {
    const tag = String(f).padStart(2, "0");
    const mine = path.join(path.dirname(OUT) || ".", path.basename(OUT) + ".f" + tag + ".bin");
    const gb = path.join(GOLD, "dv_hires_f" + tag + ".bin");
    if (!fs.existsSync(gb)) continue;
    const a = fs.readFileSync(mine), b = fs.readFileSync(gb);
    const ok = a.length === b.length && sha(a) === sha(b);
    console.log(`  f${String(f).padStart(2, "0")} vs golden dv_hires_f${tag}  ${ok ? "OK 0/8192" : "DIFF " + (a.length === b.length ? diffCount(a, b) + "/8192" : "len")}`);
    if (!ok) bad++;
  }
  console.log(bad === 0 ? `PASS  ${N} 帧逐字节==crack 盘 golden（0/8192）` : `FAIL  ${bad}/${N} 帧失配`);
  if (bad) process.exit(1);
}
function diffCount(a: Buffer, b: Buffer): number {
  let n = 0; for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) n++; return n;
}
main().catch(e => { console.error("FATAL", e); process.exit(1); });
