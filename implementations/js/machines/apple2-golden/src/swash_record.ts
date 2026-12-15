// swash_record.ts — 示例：Swashbuckler（Apple II 磁盘游戏）golden 录制器
// 用法：
//   SWASHBUCKLER_DSK=/path/to/Swashbuckler_crack.dsk node build-run.js src/swash_record.ts \
//       --frames 400 --out /tmp/golden.trace.json [--tape /tmp/tape.json] [--show]
// 帧界：$0C16（每帧键轮询）。字段=语义状态，与 implementations/js/games/swashbuckler_js/js/game.js 的
// world.z 一一对应：分($09C0/C1)、命($09C2)、玩家姿态/站位($E8/$ED)、敌人姿态/站位/在场旗、击杀数。
// 盘文件不入库（版权卫生），走 env SWASHBUCKLER_DSK 或 --dsk。
import { makeSystem } from "./userver.ts";
import { recordFrames } from "./record.ts";
import fs from "node:fs";

const args = process.argv.slice(2);
function arg(name: string, def = ""): string {
  const i = args.indexOf(name); return i >= 0 && i + 1 < args.length ? args[i + 1] : def;
}
const FRAMES = parseInt(arg("--frames", "400"), 10);
const OUT = arg("--out", "/tmp/golden.trace.json");
const TAPE_FILE = arg("--tape", "");
const SHOW = args.includes("--show");
const DSK = arg("--dsk", "") || process.env.SWASHBUCKLER_DSK || "";

/** 推进机器直到确认进入实战：'N' 离开 $1B49，沿途喂键，直到在任意处观察到 DE=$FF ∧ C2=3。 */
async function waitGameplay(sys: any, maxCycles: number): Promise<boolean> {
  let injected = false;
  const start = sys.cpu.getCycles();
  let found = false;
  const onI = (c: any) => {
    const pc = c.getPC();
    if (pc === 0x1b49 && !injected) { sys.io.keyUp(); sys.io.keyDown(0xce); injected = true; return; }
    if (sys.latch(0x9de) === 0xff && sys.latch(0x9c2) === 3) { found = true; return true; }
    return false;
  };
  let g = 0;
  while (!found && (sys.cpu.getCycles() - start) < maxCycles && g++ < 200000) {
    sys.cpu.stepCyclesDebug(2_000_000, onI);
  }
  console.error("waitGameplay: found=" + found + " cyc=" + (sys.cpu.getCycles() - start) + " injected=" + injected);
  return found;
}
const PROBE_CYCLES = parseInt(arg("--probe-cycles", "0"), 10);   // 探针模式：固定 cycle 窗口统计出帧
const BOUNDARY = parseInt(arg("--boundary", "0c16"), 16);        // 帧界（$0A8F 页交换=可见帧 / $0C16 轮询）

async function main() {
  if (!DSK) { console.error("请给盘：SWASHBUCKLER_DSK=... 或 --dsk ..."); process.exit(2); }
  let tape: string[] = [];
  if (TAPE_FILE) { tape = JSON.parse(fs.readFileSync(TAPE_FILE, "utf8")); }
  if (!Array.isArray(tape)) tape = (tape as any).tape || [];
  for (let f = tape.length; f < FRAMES; f++) tape.push("");   // 默认空闲带

  const sys = await makeSystem({ disk: DSK, name: "swash" });
  // 等装载停驻（原机 PRESS ANY KEY 死等：$1B49 BIT $C000 / BPL 自旋）
  if (!sys.parkTo(0x1b49, 320_000_000)) {
    console.error("未能在 $1B49 停驻；pc=$" + sys.cpu.getPC().toString(16)); process.exit(3);
  }
  console.error("loaded -> parked $1B49 cyc=" + sys.cpu.getCycles());
  const latch = sys.latch;

  // —— 探针模式：固定 cycle 窗口统计 $0A8F(出帧)/$0C16(键轮询) 次数 + 采样 $0A8F 状态 ——
  if (PROBE_CYCLES > 0) {
    let c8f = 0, c16 = 0, firstSamples: any[] = [];
    let parked2 = false;
    const onInstr = (c: any) => {
      const pc = c.getPC();
      if (pc === 0x1b49 && !parked2) { sys.io.keyUp(); sys.io.keyDown(0xce); parked2 = true; return; }  // N 离开 title
      if (pc === 0x0a8f) { c8f++; if (firstSamples.length < 3) firstSamples.push({ a8f: true, R08: latch(0x8d0), RDE: latch(0x8de), L08: latch(0x8d1), L9: latch(0x9d1), n4: latch(0x4e), DA: latch(0x9da), ED: latch(0xed) }); }
      else if (pc === 0x0c16) c16++;
      return false;
    };
    const startC = sys.cpu.getCycles();
    let g2 = 0;
    while (sys.cpu.getCycles() - startC < PROBE_CYCLES && g2++ < 10000) sys.cpu.stepCyclesDebug(PROBE_CYCLES - (sys.cpu.getCycles() - startC), onInstr);
    console.error("PROBE cycles=" + (sys.cpu.getCycles() - startC) + " $0A8F(出帧)=" + c8f + " $0C16(轮询)=" + c16);
    for (const s1 of firstSamples) console.error("  $0A8F# " + JSON.stringify(s1));
    return;
  }

  if (!(await waitGameplay(sys, 80_000_000))) { console.error("未能进入实战"); process.exit(4); }
  const snaps = recordFrames({
    sys, frames: FRAMES, tape, boundaryPC: BOUNDARY || 0x0a8f, parkPC: 0, parkKey: "N",
    verbose: SHOW, hiresEvery: 7,
  });
  if (!snaps.length) { console.error("0 帧 —— 检查 $1B49 之后是否进入实战"); process.exit(4); }
  // 语义字段读取（与 js/game.js world.z 同名——对拍时逐字段相等）
  const trace = snaps.map((s) => {
    const z: any = {
      f: s.f, E8: latch(0xe8), ED: latch(0xed), E9: latch(0xe9),
      C0: latch(0x9c0), C1: latch(0x9c1), C2: latch(0x9c2), DE: latch(0x9de),
      RDE: latch(0x8de), R08: latch(0x8d0), L9: latch(0x9d1), L08: latch(0x8d1),
      RCE: latch(0x9ce), R09: latch(0x9d2), R08b: latch(0x8d2),
      LCF: latch(0x9cf), L09b: latch(0x9d3), L08b: latch(0x8d3),
      C5: latch(0x9c5), D5: latch(0x9d5),
      n4: latch(0x4e), DA: latch(0x9da), C4: latch(0x9c4), C7: latch(0x9c7), C8: latch(0x9c8), C9: latch(0x9c9),
    };
    if (s.h !== undefined) z.h = s.h;
    return z;
  });
  fs.writeFileSync(OUT, JSON.stringify(trace));
  console.error("golden frames=" + trace.length + " -> " + OUT);
  if (SHOW) for (let i = 0; i < trace.length; i += 10) console.log(JSON.stringify(trace[i]));
}
main().catch(e => { console.error("FATAL", e); process.exit(1); });
