// P49 带生成：n=4/3/2 级联档覆盖（等值 poke 法，自含：从仓库 js/game.js 现做探针副本）。
// 方法：js[0] 记录推送后同刻 poke $09C5=0x0C（两侧注入点由 gd[i]↔js[i-1] 全等时刻定义，非手绘轨迹）；
// 之后 bot 键驱动，靠原生击杀链 $1120 INC 自然升档 C..F→n=4、10..13→n=3、≥14→n=2。
// 用法：node gen_tape_p49.js [tapeOut] [len]
"use strict";
const fs = require("fs"), path = require("path"), os = require("os");
const ROOT = path.resolve(__dirname, "../../..");
const dir = fs.mkdtempSync(path.join(os.tmpdir(), "p49instr."));
fs.mkdirSync(dir + "/js"); fs.mkdirSync(dir + "/gen");
for (const g of fs.readdirSync(ROOT + '/gen')) fs.copyFileSync(ROOT + '/gen/' + g, dir + '/gen/' + g);
let src = fs.readFileSync(ROOT + "/js/game.js", "utf8");
src = src.replace("  const z = w.z, k = z.$09C5;",
  "  const z = w.z, k = z.$09C5; (w.__ev = w.__ev || []); if (k >= 5) w.__ev.push({ poll: w.__poll, K5: k, n: k < 8 ? 6 : k < 0x0c ? 5 : k < 0x10 ? 4 : k < 0x14 ? 3 : 2, R0: z.$08D0, L0: z.$08D1 });");
if (!src.includes("w.__poll")) { console.error("INSTR FAIL"); process.exit(1); }
fs.writeFileSync(dir + "/js/game.js", src);
const Sw = require(dir + "/js/game.js");
const OUT = process.argv[2] || "/tmp/p49_tape.json";
const LEN = +(process.argv[3] || 470);
const POKEV = +(process.env.POKEV || "0x0c");
const w = Sw.makeWorld(42); w.input.key = "N"; Sw.tick(w); w.anyPress = true; Sw.tick(w); w.cycles = 0; w.wait = 0;
const tape = [];
for (let f = 0; f < 40000 && tape.length < LEN; f++) {
  w.__poll = tape.length;
  const poll = w.state === "playing" && w.wait === 0;
  if (poll) { const k = Sw.botKey(w); tape.push(k); Sw.step(w, k); if (tape.length === 1) w.z.$09C5 = POKEV; }
  else Sw.step(w, "");
}
fs.writeFileSync(OUT, JSON.stringify(tape));
console.log("tape=" + tape.length + " -> " + OUT + "  pokeV=0x" + POKEV.toString(16) + "@jsRec=1");
const byN = {}; for (const e of (w.__ev || [])) (byN[e.n] = byN[e.n] || []).push(e.poll + ":" + e.K5);
console.log("预测事件按档 " + JSON.stringify(byN));
