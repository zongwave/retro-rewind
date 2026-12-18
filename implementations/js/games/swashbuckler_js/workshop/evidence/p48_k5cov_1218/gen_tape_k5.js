// P48 带生成+k≥5 事件预测（自含：从仓库 js/game.js 现做探针副本，不依赖 /tmp 存量）。
// 探针=r1A78 三段采样（入口/级联后/尾jsr钳位后）挂 w.__k5ev；只喂临时副本，仓库引擎零改动。
// 用法：node gen_tape_k5.js [tapeOut]   （cmp6 harness 语义：boot N 双拍后按 poll 帧收 botKey）
"use strict";
const fs = require("fs"), path = require("path"), os = require("os");
const ROOT = path.resolve(__dirname, "../../..");            // swashbuckler_js/
const dir = fs.mkdtempSync(path.join(os.tmpdir(), "p48instr."));
fs.mkdirSync(dir + "/js"); fs.mkdirSync(dir + "/gen");
fs.copyFileSync(ROOT + "/gen/sprites.gen.js", dir + "/gen/sprites.gen.js");
let src = fs.readFileSync(ROOT + "/js/game.js", "utf8");
const a = src.indexOf("function r1A78"); if (a < 0) throw new Error("r1A78 未找到");
src = src.replace("  const z = w.z, k = z.$09C5;",
  "  const z = w.z, k = z.$09C5; (w.__k5ev = w.__k5ev || []); if (k >= 5) w.__k5ev.push({ df: w.drawFrames, K5: k, R0: z.$08D0, L0: z.$08D1 });");
src = src.replace("  for (let i = 0; i < n; i++) { z.$08D0++; z.$08D1--; }\n  r0B43(w);",
  "  for (let i = 0; i < n; i++) { z.$08D0++; z.$08D1--; }\n  { const e = w.__k5ev[w.__k5ev.length-1]; if (e) { e.Rm = z.$08D0; e.Lm = z.$08D1; } }\n  r0B43(w);\n  { const e = w.__k5ev[w.__k5ev.length-1]; if (e) { e.R1 = z.$08D0; e.L1 = z.$08D1; } }");
fs.writeFileSync(dir + "/js/game.js", src);
const Sw = require(dir + "/js/game.js");
const OUT = process.argv[2] || "/tmp/p48_tape.json";
const MARGIN = +(process.env.MARGIN || 50);
const w = Sw.makeWorld(42);
w.input.key = "N"; Sw.tick(w); w.anyPress = true; Sw.tick(w); w.cycles = 0; w.wait = 0;
const tape = [];
for (let f = 0; f < 6000; f++) {
  const poll = w.state === "playing" && w.wait === 0;
  if (poll) { const k = Sw.botKey(w); tape.push(k); Sw.step(w, k); }
  else Sw.step(w, "");
  if (w.__k5ev && w.__k5ev.length >= 2 && (w.__k5ev[1].pd = (w.__k5ev[1].pd || 0) + 1) > MARGIN) break;  // 每帧计数（与采集所用生成器同语义）
}
fs.writeFileSync(OUT, JSON.stringify(tape));
console.log("tape=" + tape.length + " -> " + OUT);
console.log("预测事件 " + JSON.stringify((w.__k5ev || []).map(e => ({ df: e.df, K5: e.K5, R0: e.R0, Rm: e.Rm, R1: e.R1, L0: e.L0, Lm: e.Lm, L1: e.L1 }))));
console.log("判据：事件 blit 起 golden L08=1（全链）；255=无尾jsr；恒5=无级联。R08=36/L08=255 不应出现在任何 blit 字段。");
