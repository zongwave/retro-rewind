// P47b capture —— 键喂相位修正版（根因：P47a 用 boundaryPC=$0A8F 注键，真机只在 $0C16 读键，
//   一次迭代 $0A8F 命中 2~3 次 ⇒ 带子 2/3 的键被抹掉，K5 全程 0、玩家反被杀）。
// 修法：键按【JS tick 周期时钟】注入（每 CYC_PER_TICK=75000 cycles 注 tape[f]，keyUp+keyDown
//   模拟按下/松开，strobe 语义交给硬件 = JS latchKey 弹最后一个键的等价物）；
//   采样仍在 $0A8F（每次 blit 双页落盘 + 字段），与 JS onFrame(blit) 流 1:1 对拍。
// 用法：node ../../../../../machines/apple2-golden/build-run.js capture_kill2.ts \
//        --frames 240 --out /tmp/p47b_kill --dsk /tmp/swashld/Swashbuckler_crack.dsk --tape /tmp/p47_tape.json
import { makeSystem } from "../../../../../machines/apple2-golden/src/userver.ts";
import { keyCode } from "../../../../../machines/apple2-golden/src/record.ts";
import fs from "node:fs";

const args = process.argv.slice(2);
function arg(name: string, def = ""): string {
  const i = args.indexOf(name); return i >= 0 && i + 1 < args.length ? args[i + 1] : def;
}
const FRAMES = parseInt(arg("--frames", "240"), 10);          // tape 长度（JS tick 数）
const OUT = arg("--out", "/tmp/p47b_kill");
const TAPE_FILE = arg("--tape", "");
const DSK = arg("--dsk", "") || process.env.SWASHBUCKLER_DSK || "";
const PHASE = parseInt(arg("--phase", "0"), 10);               // 注入相位微调（cycles）
const CYC = 75000;                                             // ＝ js/game.js CYC_PER_TICK（$0C16 轮询实测）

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
  let tape: string[] = JSON.parse(fs.readFileSync(TAPE_FILE, "utf8"));
  if (!Array.isArray(tape)) tape = (tape as any).tape || [];
  const sys = await makeSystem({ disk: DSK, name: "swash" });
  if (!sys.parkTo(0x1b49, 320_000_000)) {
    console.error("未在 $1B49 停驻 pc=$" + sys.cpu.getPC().toString(16)); process.exit(3);
  }
  if (!(await waitGameplay(sys, 80_000_000))) { console.error("未能进入实战"); process.exit(4); }
  const latch = sys.latch;

  const snaps: any[] = [];
  const injects: any[] = [];
  const t0 = sys.cpu.getCycles() + PHASE;
  let iter = 0, blit = 0, tail = 0;
  const onI = () => {
    const el = sys.cpu.getCycles() - t0;
    while (iter < tape.length && el >= iter * CYC) {           // JS tick 周期时钟注键
      sys.io.keyUp();
      const k = tape[iter];
      if (k) sys.io.keyDown(keyCode(k));
      injects.push({ i: iter, c: el, k });
      iter++; tail = 0;
    }
    if (sys.cpu.getPC() !== 0x0a8f) return false;
    const p1 = new Uint8Array(8192); for (let a = 0x2000; a < 0x4000; a++) p1[a - 0x2000] = latch(a);
    fs.writeFileSync(OUT + ".b1_f" + blit + ".bin", Buffer.from(p1));
    const p2 = new Uint8Array(8192); for (let a = 0x4000; a < 0x6000; a++) p2[a - 0x4000] = latch(a);
    fs.writeFileSync(OUT + ".b2_f" + blit + ".bin", Buffer.from(p2));
    snaps.push({ K5: latch(0x9c5), D5: latch(0x9d5), E9: latch(0xe9), E8: latch(0xe8), ED: latch(0xed),
      R08: latch(0x8d0), RDE: latch(0x8de), L08: latch(0x8d1), LDE: latch(0x9d1), n4: latch(0x4e),
      DA: latch(0x9da), c: el });
    blit++;
    if (iter >= tape.length) tail++;
    return tail >= 12 || blit >= FRAMES * 4 + 40;
  };
  let guard = 0;
  const wall0 = Date.now();
  let done = false;
  while (guard++ < 400_000) {
    if (sys.cpu.stepCyclesDebug(2_000_000, onI)) { done = true; break; }
    if (blit % 100 === 0) fs.writeFileSync(OUT + ".json", JSON.stringify(snaps));  // 增量落盘（防中途中止丢证）
    if (Date.now() - wall0 > 540_000) { console.error("wallcap 9min"); break; }
  }
  console.error("done=" + done + " guard=" + guard + " ms=" + (Date.now() - wall0));
  fs.writeFileSync(OUT + ".json", JSON.stringify(snaps));
  fs.writeFileSync(OUT + ".injects.json", JSON.stringify(injects));
  console.error("captured blits=" + snaps.length + " injects=" + injects.length + " -> " + OUT + ".json");
}
main().catch(e => { console.error("FATAL", e); process.exit(1); });
