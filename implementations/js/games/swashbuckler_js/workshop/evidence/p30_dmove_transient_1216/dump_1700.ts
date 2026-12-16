// P30 evidence —— D-move 过渡帧 : dump $1700 精灵指针表 + 指针目标头/字节 + 双页 hires
// 目的：裁定 E8=09 过渡帧真机为何显示 idle 内容 —— ① pointer[9]==pointer[8]（指针别名）
//       vs ② 页交换时序（该瞬态精灵从未落可见页）。
// 用法（apple2-golden 只读）：
//   node ../../../../../machines/apple2-golden/build-run.js dump_1700.ts \
//     --frames 14 --out /tmp/p30_1700 \
//     --dsk "</abs>/Swashbuckler_crack).dsk" --tape /tmp/swash_d_tape.json
import { makeSystem } from "../../../../../machines/apple2-golden/src/userver.ts";
import { recordFrames } from "../../../../../machines/apple2-golden/src/record.ts";
import fs from "node:fs";

const args = process.argv.slice(2);
function arg(name: string, def = ""): string {
  const i = args.indexOf(name); return i >= 0 && i + 1 < args.length ? args[i + 1] : def;
}
const FRAMES = parseInt(arg("--frames", "14"), 10);
const OUT = arg("--out", "/tmp/p30_1700");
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
  if (!(await waitGameplay(sys, 80_000_000))) { console.error("未能进入实战"); process.exit(4); }
  const latch = sys.latch;

  const snaps: any[] = [];
  const onFr = (f: number) => {
    const ptr: any = {};
    for (let p = 0; p < 36; p++) ptr[p] = latch(0x1700 + p * 2) | (latch(0x1700 + p * 2 + 1) << 8);
    // 只对 0..15 玩家区间 + 关注的 8/9/0D 周围提取头 4 字节（源字节本属于内存 dump，这里仅取头）
    const head = (p: number) => {
      const a = ptr[p];
      return [latch(a), latch(a + 1), latch(a + 2), latch(a + 3)];
    };
    const p1 = new Uint8Array(8192), p2 = new Uint8Array(8192);
    for (let a = 0x2000; a < 0x4000; a++) p1[a - 0x2000] = latch(a);
    for (let a = 0x4000; a < 0x6000; a++) p2[a - 0x4000] = latch(a);
    fs.writeFileSync(OUT + ".p1_f" + f + ".bin", Buffer.from(p1));
    fs.writeFileSync(OUT + ".p2_f" + f + ".bin", Buffer.from(p2));
    snaps.push({
      f, E8: latch(0xe8), ED: latch(0xed), R08: latch(0x8d0), RDE: latch(0x8de), L08: latch(0x8d1),
      n4: latch(0x4e), DA: latch(0x9da),
      ptr8: ptr[8], ptr9: ptr[9], ptr13: ptr[13],
      h8: head(8), h9: head(9), h13: head(13),
      p1sha: sha(p1), p2sha: sha(p2),
    });
  };
  recordFrames({ sys, frames: FRAMES, tape, boundaryPC: 0x0a8f, parkPC: 0, hiresEvery: 0, onFrame: onFr });
  fs.writeFileSync(OUT + ".json", JSON.stringify(snaps, null, 1));
  console.error("dumped " + snaps.length + " frames -> " + OUT + ".json");
}

function sha(b: Uint8Array): string {
  // FNV-1a 32bit —— 只为去重比较，不必 crypto
  let h = 0x811c9dc5;
  for (const x of b) { h ^= x; h = (h * 0x01000193) >>> 0; }
  return h.toString(16).padStart(8, "0");
}
main().catch(e => { console.error("FATAL", e); process.exit(1); });
