#!/usr/bin/env node
// ours_trace.js — Swashbuckler JS 引擎侧逐帧语义 trace（与 machines/apple2-golden 的 golden 对拍）
// 字段名与 src/swash_record.ts 对齐；xcheck.js 可直接拿两份 trace 逐字段比对。
// 用法: node ours_trace.js <frames> <tape.json> <out.json>
//      tape.json 缺省=空闲带；元素为每帧按键字符串（''=无键），与 golden 侧一致。
"use strict";
const fs = require("fs");
const Swash = require("../../js/game.js");
const [_, __, FRAMES, TAPE_FILE, OUT] = process.argv;
const frames = parseInt(FRAMES || "300", 10);
const out = OUT || "/tmp/ours.trace.json";
let tape = [];
if (TAPE_FILE && fs.existsSync(TAPE_FILE)) { const t = JSON.parse(fs.readFileSync(TAPE_FILE, "utf8")); if (Array.isArray(t)) tape = t; }
const w = Swash.makeWorld(7);
let g = 0; while (w.state !== "playing" && g++ < 30) Swash.step(w, "");
const trace = [];
for (let f = 0; f < frames; f++) {
  Swash.step(w, tape[f] || "");
  const z = w.z;
  trace.push({ f,
    E8: z.$E8, ED: z.$ED, E9: z.$00E9, C0: z.$09C0, C1: z.$09C1, C2: z.$09C2, DE: z.$09DE,
    RDE: z.$08DE, R08: z.$08D0, L9: z.$09D1, L08: z.$08D1,
    RCE: z.$09CE, R09: z.$09D2, R08b: z.$08D2, LCF: z.$09CF, L09b: z.$09D3, L08b: z.$08D3,
    C5: z.$09C5, D5: z.$09D5, n4: z.$4E, DA: z.$09DA, C4: z.$09C4 });
}
fs.writeFileSync(out, JSON.stringify(trace));
console.error("ours frames=" + trace.length + " state=" + w.state + " (reached playing in " + g + " steps) -> " + out);
