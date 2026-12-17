// P47 capture —— bot 带长跑逐 $0A8F：击杀链/里程碑窗口，双页 hires(PAGE1=$2000,PAGE2=$4000) + 事件字段
// 目的：JS bot 带喂真机(apple2js)，逐帧对拍 8192B 页 + 语义字段，定位首个分歧帧。
// 用法（写域内证据脚本，apple2-golden 仅只读运行）：
//   node ../../../../../machines/apple2-golden/build-run.js capture_kill.ts --frames 240 --out /tmp/p47_kill --dsk "<abs>/Swashbuckler_crack.dsk" --tape /tmp/p47_tape.json
//       --frames 14 --out /tmp/p30_dm --dsk "</abs>/Swashbuckler_crack).dsk" --tape /tmp/swash_d_tape.json
// 输出：<out>.json（trace：每 $0A8F 帧 {f,E8,ED,R08,RDE,L08,n4,DA,h}）+ <out>.hires_fN.bin
import { makeSystem } from "../../../../../machines/apple2-golden/src/userver.ts";
import { recordFrames } from "../../../../../machines/apple2-golden/src/record.ts";
import fs from "node:fs";

const args = process.argv.slice(2);
function arg(name: string, def = ""): string {
  const i = args.indexOf(name); return i >= 0 && i + 1 < args.length ? args[i + 1] : def;
}
const FRAMES = parseInt(arg("--frames", "14"), 10);
const OUT = arg("--out", "/tmp/p30_dm");
const TAPE_FILE = arg("--tape", "");
const DSK = arg("--dsk", "") || process.env.SWASHBUCKLER_DSK || "";

async function waitGameplay(sys: any, maxCycles: number): Promise<boolean> {
  sys.io.keyDown(0xce); sys.io.keyUp();
  const start = sys.cpu.getCycles();
  let found = false;
  const onI = () => {
    const parked = sys.cpu.getPC() === 0x1b49 || sys.cpu.getPC() === 0x1b4c;
    if (parked) { sys.io.keyDown(0xce); sys.io.keyUp(); return false; }
    if (sys.latch(0x9de) === 0xff && sys.latch(0x9c2) === 3) { found = true; return true; }
    return false;
  };
  let g = 0;
  while (!found && (sys.cpu.getCycles() - start) < maxCycles && g++ < 300000) {
    sys.cpu.stepCyclesDebug(2_000_000, onI);
  }
  console.error("waitGameplay: found=" + found + " cyc=" + (sys.cpu.getCycles() - start));
  return found;
}

async function main() {
  if (!DSK) { console.error("请给盘 --dsk"); process.exit(2); }
  let tape: string[] = [];
  if (TAPE_FILE) tape = JSON.parse(fs.readFileSync(TAPE_FILE, "utf8"));
  if (!Array.isArray(tape)) tape = (tape as any).tape || [];
  for (let f = tape.length; f < FRAMES; f++) tape.push("");

  const sys = await makeSystem({ disk: DSK, name: "swash" });
  if (!sys.parkTo(0x1b49, 320_000_000)) {
    console.error("未在 $1B49 停驻 pc=$" + sys.cpu.getPC().toString(16)); process.exit(3);
  }
  console.error("parked $1B49 cyc=" + sys.cpu.getCycles());
  if (!(await waitGameplay(sys, 80_000_000))) { console.error("未能进入实战"); process.exit(4); }
  const latch = sys.latch;

  const snaps: any[] = [];
  const onFr = (f: number) => {
    const out = new Uint8Array(8192);
    for (let a = 0x2000; a < 0x4000; a++) out[a - 0x2000] = latch(a);
    fs.writeFileSync(OUT + ".hires_f" + f + ".bin", Buffer.from(out));
    const out2 = new Uint8Array(8192);
    for (let a = 0x4000; a < 0x6000; a++) out2[a - 0x4000] = latch(a);
    fs.writeFileSync(OUT + ".p2_f" + f + ".bin", Buffer.from(out2));
    snaps.push({ K5: latch(0x9c5), D5: latch(0x9d5), E9: latch(0xe9), E8: latch(0xe8), ED: latch(0xed), R08: latch(0x8d0), RDE: latch(0x8de), L08: latch(0x8d1), n4: latch(0x4e), DA: latch(0x9da), LDE: latch(0x9de) });
  };
  recordFrames({ sys, frames: FRAMES, tape, boundaryPC: 0x0a8f, parkPC: 0, hiresEvery: 0, onFrame: onFr });
  fs.writeFileSync(OUT + ".json", JSON.stringify(snaps));
  console.error("captured " + snaps.length + " frames -> " + OUT + ".json");
}
main().catch(e => { console.error("FATAL", e); process.exit(1); });
