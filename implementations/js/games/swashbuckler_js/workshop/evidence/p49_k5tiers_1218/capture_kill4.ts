// P49 capture —— capture_kill3(P48b 定版) + 等值 poke：--poke iter:addr=hexval[,...]，
// 在 $0C16 命中、ticks.push 之后注入（= gd[i]↔js[i-1] 全等时刻，JS 侧同刻注 w.z），
// 用于把 $1A78 级联逼进 n=4/3/2 深档（golden 仍由原盘原生 6502 代码逐字节跑出）。
// 探针 probe_cadence.ts 实证：idle 下 $0C16==$0A8F==$4E+1=79K cycles；走格子迭代跨 3~4 blit。
// 正确语义：每命中 $0C16 注一个 tape 键（=JS tick 的 r0C16 执行一次；$0303 阻塞期两侧都不消费带子）。
// 采样双域：$0C16 处=tick 域字段（=上一迭代末态）；$0A8F 处=blit 域双页+字段（=JS onFrame 流）。
// 用法：node ../../../../../machines/apple2-golden/build-run.js capture_kill3.ts \
//        --frames 240 --out /tmp/p47e_kill --dsk /tmp/swashld/Swashbuckler_crack.dsk --tape /tmp/p47_tape.json
import { makeSystem } from "../../../../../machines/apple2-golden/src/userver.ts";
import { keyCode } from "../../../../../machines/apple2-golden/src/record.ts";
import fs from "node:fs";

const args = process.argv.slice(2);
function arg(name: string, def = ""): string {
  const i = args.indexOf(name); return i >= 0 && i + 1 < args.length ? args[i + 1] : def;
}
const FRAMES = parseInt(arg("--frames", "240"), 10);   // tape 长
const OUT = arg("--out", "/tmp/p47e_kill");
const TAPE_FILE = arg("--tape", "");
const DSK = arg("--dsk", "") || process.env.SWASHBUCKLER_DSK || "";
const TAIL = parseInt(arg("--tail", "40"), 10);        // 带尾后再跑 N 个迭代
const WALL = parseInt(arg("--wall", "840"), 10);       // 秒级保险丝
const POKES = arg("--poke", "").split(",").filter(Boolean).map(s => {
  const m = s.match(/^(\d+):([0-9a-fA-F]+)=([0-9a-fA-F]+)$/); if (!m) { console.error("--poke 格式 iter:addr=val " + s); process.exit(2); }
  return { iter: +m[1], addr: parseInt(m[2], 16), val: parseInt(m[3], 16), done: false };
});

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
    console.error("未在 $1B49 停驻"); process.exit(3);
  }
  if (!(await waitGameplay(sys, 80_000_000))) { console.error("未能进入实战"); process.exit(4); }
  const latch = sys.latch;
  const fld = () => ({ K5: latch(0x9c5), D5: latch(0x9d5), E9: latch(0xe9), E8: latch(0xe8), ED: latch(0xed),
    R08: latch(0x8d0), RDE: latch(0x8de), L08: latch(0x8d1), LDE: latch(0x9d1), n4: latch(0x4e),
    DA: latch(0x9da) });

  const ticks: any[] = [];   // $0C16 域（迭代）
  const blits: any[] = [];   // $0A8F 域（blit）
  let iter = 0, blit = 0, c1b = 0;
  const onI = (c: any) => {
    const pc = c.getPC();
    if (pc === 0x0c16) {
      // (P48 修) 游戏结束会 park 在 $1B49/$1B4C，$0C16 永不再命中，下方 iter 停止条件失效只能靠 --wall 兜底。
      // 带子已尽且 park ⇒ 视为自然收尾（p48_k5 实战教训：数据早已齐，进程空转到墙钟）。
      sys.io.keyUp();
      const k = iter < tape.length ? tape[iter] : "";
      if (k) sys.io.keyDown(keyCode(k));
      ticks.push(Object.assign({ i: iter, c: c.getCycles() }, fld()));
      for (const pk of POKES) if (!pk.done && pk.iter === iter) { sys.mmu.write(pk.addr >> 8, pk.addr & 0xff, pk.val); pk.done = true; console.error("poke iter=" + iter + " $" + pk.addr.toString(16) + "=0x" + pk.val.toString(16)); }
      iter++;
      if (iter % 40 === 0) { fs.writeFileSync(OUT + ".ticks.json", JSON.stringify(ticks)); fs.writeFileSync(OUT + ".json", JSON.stringify(blits)); }
      if (iter >= tape.length + TAIL) stopReq = true;
      return false;
    }
    if (iter >= tape.length && (pc === 0x1b49 || pc === 0x1b4c)) {
      console.error("park 检测：带尽且停驻 $1B49/$1B4C（游戏结束/标题驻停），自然收尾");
      stopReq = true;
    }
    if (pc === 0x0c1b) { c1b++; return false; }
    if (pc !== 0x0a8f) return false;
    const p1 = new Uint8Array(8192); for (let a = 0x2000; a < 0x4000; a++) p1[a - 0x2000] = latch(a);
    fs.writeFileSync(OUT + ".b1_f" + blit + ".bin", Buffer.from(p1));
    const p2 = new Uint8Array(8192); for (let a = 0x4000; a < 0x6000; a++) p2[a - 0x4000] = latch(a);
    fs.writeFileSync(OUT + ".b2_f" + blit + ".bin", Buffer.from(p2));
    blits.push(Object.assign({ i: blit, c: c.getCycles() }, fld()));
    blit++;
    return false;
  };
  // P48b 勘正：onI 的 return true 并不会让 stepCyclesDebug 中断（实证：p47e 跑到 1041=墙钟收尾，
  // 远超 tape240+TAIL40；本次 mini 复跑 ticks 915 次不停）。停止一律走 stopReq 标志 + 外层 break。
  let stopReq = false;
  const wall0 = Date.now();
  let guard = 0, done = false;
  while (guard++ < 900_000) {
    sys.cpu.stepCyclesDebug(2_000_000, onI);
    if (stopReq) { done = true; break; }
    if (Date.now() - wall0 > WALL * 1000) { console.error("wallcap " + WALL + "s"); break; }
  }
  fs.writeFileSync(OUT + ".ticks.json", JSON.stringify(ticks));
  fs.writeFileSync(OUT + ".json", JSON.stringify(blits));
  console.error("done=" + done + " ticks=" + ticks.length + " blits=" + blits.length + " c1b=" + c1b +
    " ms=" + (Date.now() - wall0));
}
main().catch(e => { console.error("FATAL", e); process.exit(1); });
