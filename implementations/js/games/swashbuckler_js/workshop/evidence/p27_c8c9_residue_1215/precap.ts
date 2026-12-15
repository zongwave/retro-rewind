// precap.ts — 捕获"进实战前"C8/C9 步进段轨迹 + $1E80 步进表（archive crack.dsk 源盘）
import { makeSystem } from "/home/ft/wzong/workspace/retro-rewind/implementations/js/machines/apple2-golden/src/userver.ts";
import fs from "node:fs";
const DSK = process.env.SWASHBUCKLER_DSK || "/tmp/swashrun2/Swashbuckler_crack.dsk";
const OUT = process.env.PRECAP_OUT || "/tmp/swashrun2/precap";
async function main() {
  const sys = await makeSystem({ disk: DSK, name: "swash" });
  if (!sys.parkTo(0x1b49, 320_000_000)) { console.error("NO PARK pc=$" + sys.cpu.getPC().toString(16)); process.exit(3); }
  console.error("parked $1B49 cyc=" + sys.cpu.getCycles());
  const latch = sys.latch;
  // 离开 title（按 N），随后逐帧边界 $0A8F 记录 C8/C9 与关键字段，直到 DE==$FF && C2==3
  sys.io.keyDown(0xce); sys.io.keyUp();
  const log: any[] = [];
  let done = false, g = 0;
  const onI = () => {
    const pc = sys.cpu.getPC();
    if (pc === 0x0a8f) {                       // 帧边界（页交换=可见帧）
      log.push({ f: log.length, pc: pc.toString(16), C8: latch(0x9c8), C9: latch(0x9c9),
        C8b: latch(0x08c8), C9b: latch(0x08c9), DE: latch(0x9de), C2: latch(0x9c2),
        E8: latch(0xe8), ED: latch(0xed), E9: latch(0xe9), CD: latch(0x9cd),
        DE_r: latch(0x8de), D0: latch(0x8d0), D1: latch(0x8d1), D2: latch(0x8d2) });
    }
    if (latch(0x9de) === 0xff && latch(0x9c2) === 3) { done = true; return true; }
    if (log.length > 400) { done = true; return true; }
    return false;
  };
  const start = sys.cpu.getCycles();
  while (!done && (sys.cpu.getCycles() - start) < 80_000_000 && g++ < 400000) {
    sys.cpu.stepCyclesDebug(1_000_000, onI);
  }
  console.error("precap done=" + done + " frames=" + log.length + " cyc=" + (sys.cpu.getCycles() - start));
  fs.writeFileSync(OUT + "_pre.json", JSON.stringify(log, null, 0));
  // 全内存 $0000-$BFFF（含 $1E80 步进表与 $09C8/$09C9 页）
  const m = new Uint8Array(0xc000);
  for (let a = 0; a < 0xc000; a++) m[a] = latch(a);
  fs.writeFileSync(OUT + "_mem.bin", Buffer.from(m));
  // $1E00-$1FFF 步进表区间文本导出
  const seg: string[] = [];
  for (let a = 0x1d00; a < 0x2000; a++) seg.push((a).toString(16) + ":" + m[a].toString(16).padStart(2, "0"));
  fs.writeFileSync(OUT + "_step.txt", seg.join("\n"));
  console.error("mem+step written");
  // 逐帧打印前 25 帧 C8/C9 演化
  for (let i = 0; i < Math.min(25, log.length); i++) {
    const r = log[i];
    console.log(`f${String(i).padStart(2,'0')} C8=${r.C8.toString(16).padStart(2,'0')} C9=${r.C9.toString(16).padStart(2,'0')} DE=${r.DE.toString(16).padStart(2,'0')} C2=${r.C2} E8=${r.E8.toString(16).padStart(2,'0')} ED=${r.ED.toString(16).padStart(2,'0')} E9=${r.E9.toString(16).padStart(2,'0')} CD=${r.CD.toString(16).padStart(2,'0')} RDE=${r.DE_r.toString(16).padStart(2,'0')} R08=${r.D0.toString(16).padStart(2,'0')}`);
  }
}
main().catch(e => { console.error("FATAL", e); process.exit(1); });
