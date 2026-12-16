// P30 evidence —— D-move 过渡帧 : 探针每次精灵 blit 的目标页/pose/起点
// 目的：裁定 E8=09/E8=0D 过渡帧时 ROM 把 pose 9/13 blit 到 PAGE1 还是 PAGE2 ——
//       从而判定 JS renderHires 单页模型在过渡帧是"缺画"还是"画错页"。
// 口径：$0A8F 帧界注入 tape 键（同 capture_dm）；$0A15 读 $08C4（#$20 PAGE1/#$40 PAGE2）；
//      $0A57（STA $EB 之后）读 $EB=当前 pose、$F9=起点 X 列。
// 用法（apple2-golden 只读）：
//   node ../../../../../machines/apple2-golden/build-run.js probe_blit.ts \
//     --frames 14 --out /tmp/p30_blit \
//     --dsk "</abs>/Swashbuckler_crack).dsk" --tape /tmp/swash_d_tape.json
import { makeSystem } from "../../../../../machines/apple2-golden/src/userver.ts";
import { keyCode } from "../../../../../machines/apple2-golden/src/record.ts";
import fs from "node:fs";

const args = process.argv.slice(2);
function arg(name: string, def = ""): string {
  const i = args.indexOf(name); return i >= 0 && i + 1 < args.length ? args[i + 1] : def;
}
const FRAMES = parseInt(arg("--frames", "14"), 10);
const OUT = arg("--out", "/tmp/p30_blit");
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

  const blits: any[] = [];
  let curFrame = 0;
  let pageHi = 0x20;
  let curPose = 0, curF9 = 0;
  const onInstr = (c: any) => {
    const pc = c.getPC();
    if (pc === 0x0a8f) {
      const k = tape[curFrame]; if (k) { sys.io.keyUp(); sys.io.keyDown(keyCode(k)); }
      curFrame++;
      return curFrame >= FRAMES;
    }
    if (pc === 0x0a15) { pageHi = latch(0x8c4); return false; }
    if (pc === 0x0a57) { curPose = latch(0xeb); curF9 = latch(0xf9); return false; }
    if (pc === 0x0a30) {
      // 列循环入口 = 一次 blit 正式开始（*7px = f9 已在 $0A55-$0A60 算好；page 已切）
      blits.push({ f: curFrame - 1, pose: curPose, f9: curF9, pageHi, E8: latch(0xe8), ED: latch(0xed), R08: latch(0x8d0) });
    }
    return false;
  };
  let g = 0;
  while (curFrame < FRAMES && g++ < 900000) sys.cpu.stepCyclesDebug(1_500_000, onInstr);

  fs.writeFileSync(OUT + ".json", JSON.stringify(blits, null, 1));
  console.error("curFrame=" + curFrame + " blits=" + blits.length + " -> " + OUT + ".json");
  const byPage: any = { 20: 0, 40: 0 };
  for (const b of blits) {
    byPage[b.pageHi]++;
    console.error("f" + b.f + " blit pose=" + b.pose.toString(16) + " f9=" + b.f9.toString(16) +
      " pageHierarchy=" + b.pageHi.toString(16) + " E8=" + b.E8.toString(16) + " ED=" + b.ED.toString(16));
  }
  console.error("blits to PAGE1(#20)=" + byPage[0x20] + " PAGE2(#40)=" + byPage[0x40]);
}
main().catch(e => { console.error("FATAL", e); process.exit(1); });
