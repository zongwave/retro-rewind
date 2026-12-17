// P47d 节拍探针：实战空跑 8M cycles，统计 $0C16/$0A8F/$0303 入口命中与 $4E/$09DA 演化（无键输入）。
import { makeSystem } from "../../../../../machines/apple2-golden/src/userver.ts";
async function main() {
  const sys = await makeSystem({ disk: "/tmp/swashld/Swashbuckler_crack.dsk", name: "swash" });
  if (!sys.parkTo(0x1b49, 320_000_000)) { console.error("no park"); process.exit(3); }
  sys.io.keyDown(0xce); sys.io.keyUp();
  const s0 = sys.cpu.getCycles();
  let found = false;
  const wI = () => {
    const parked = sys.cpu.getPC() === 0x1b49 || sys.cpu.getPC() === 0x1b4c;
    if (parked) { sys.io.keyDown(0xce); sys.io.keyUp(); return false; }
    if (sys.latch(0x9de) === 0xff && sys.latch(0x9c2) === 3) { found = true; return true; }
    return false;
  };
  let g = 0;
  while (!found && g++ < 300000) sys.cpu.stepCyclesDebug(2_000_000, wI);
  const t0 = sys.cpu.getCycles();
  let c16 = 0, a8f = 0, c1b = 0, e = 0;
  let n4at: string[] = [], lastN4 = sys.latch(0x4e), lastC = t0;
  const onI = () => {
    const pc = sys.cpu.getPC();
    if (pc === 0x0c16) { c16++; e++; }
    else if (pc === 0x0a8f) a8f++;
    else if (pc === 0x0c1b) c1b++;
    const n4 = sys.latch(0x4e);
    if (n4 !== lastN4) { n4at.push(`+${n4 - lastN4}@${sys.cpu.getCycles() - t0}`); lastN4 = n4; }
    return e >= 40 || sys.cpu.getCycles() - t0 > 12_000_000;
  };
  let h = 0;
  while (h++ < 400000) if (sys.cpu.stepCyclesDebug(2_000_000, onI)) break;
  const el = sys.cpu.getCycles() - t0;
  console.log(`c16=${c16} a8f=${a8f} c1b=${c1b} n4now=${lastN4} elapsed=${el} ms=${"?"}`);
  console.log(`cyc/c16=${(el / Math.max(1, c16)).toFixed(0)} cyc/a8f=${(el / Math.max(1, a8f)).toFixed(0)}`);
  console.log("n4 inc times:", n4at.slice(0, 30).join(" "));
  console.log("E9=" + sys.latch(0xe9) + " E8=" + sys.latch(0xe8) + " DA=" + sys.latch(0x9da) + " 9c2=" + sys.latch(0x9c2));
}
main().catch(e => { console.error("FATAL", e); process.exit(1); });
