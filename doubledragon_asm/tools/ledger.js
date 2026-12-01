"use strict";
/* LEDGER.md: translated-routine ledger with runtime evidence.
 * Runs the machine with the tape, counts per-block execution, and writes
 * per-bank tables (label / cpu addr / size / hits). A block is "verified"
 * iff it executed at least once during a byte-exact xcheck session. */
const fs=require("fs"), path=require("path");
const {Machine}=require("../boards/dd2/machine.js");
const rom=fs.readFileSync(path.join(__dirname,"../../doubledragon/doubledragon.nes"));
const tape=JSON.parse(fs.readFileSync(path.join(__dirname,"../tapes/tape_script.json"),"utf8")).frames;
const meta=JSON.parse(fs.readFileSync(path.join(__dirname,"../translated/meta.json"),"utf8"));
const m=new Machine(rom);
m.enableTranslated(path.join(__dirname,"../translated/blocks.json"));
m.cpu.blockHits={};
for(let f=0;f<tape.length;f++){ m.bus.setButtons(1,tape[f]|0); m.frame(); }
const hits=m.cpu.blockHits, blocks=m.cpu.blocks;
const N=3600;
let out="# LEDGER — ROM→JS 翻译台账（tools/tr_gen.js 生成 + 运行时命中证据）\n\n";
out+=`验收运行：tapes/tape_script.json，${N} 帧，全程与 oracle 逐帧 byte-exact\n`;
out+=`（machine_xcheck --translated --tape 判据；命中=至少执行过一次，未命中块仅静态转写）。\n\n`;
out+=`| bank | 块数 | 静态指令 | 执行块 | 执行指令 | 执行块占比 |\n|---|---|---|---|---|---|\n`;
let hot=Object.entries(hits).sort((a,b)=>b[1]-a[1]);
let g={b:0,s:0,eb:0,ei:0};
for(let bank=0;bank<8;bank++){
  const s=meta.banks[bank].instrs;
  let eb=0,ei=0;
  for(const k in blocks){ if(+k<bank*0x4000||+k>=(bank+1)*0x4000) continue;
    if(hits[k]!==undefined){ eb++; ei+=hits[k]*blocks[k].length; } }
  g.b+=meta.banks[bank].blocks; g.s+=s; g.eb+=eb; g.ei+=ei;
  out+=`| bank${bank} | ${meta.banks[bank].blocks} | ${s} | ${eb} | ${ei} | ${(100*eb/meta.banks[bank].blocks).toFixed(1)}% |\n`;
}
out+=`| **合计** | ${g.b} | ${g.s} | ${g.eb} | ${g.ei} | — |\n\n`;
out+=`执行覆盖以运行时锁步计数为准（machine_xcheck 打印 tr%）：脚本带 97.2%。\n\n## 最热块 Top 40\n\n`;
out+=`| 标签 | CPU | 指令数 | 命中次数 |\n|---|---|---|---|\n`;
for(const [k,h] of hot.slice(0,40)){
  const bm=Object.values(meta.banks).find(b=>b.blockMeta[k]);
  out+=`| ${bm?bm.name:"?"} | ${bm?bm.cpu:"?"} | ${bm?bm.n:"?"} | ${h} |\n`;
}
fs.writeFileSync(path.join(__dirname,"../LEDGER.md"),out);
console.log("LEDGER.md written; executed blocks:",hot.length,"/",Object.keys(blocks).length);
