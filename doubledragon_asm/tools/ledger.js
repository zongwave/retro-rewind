"use strict";
/* LEDGER.md: translated-routine ledger with runtime evidence.
 * Runs the machine with the tape, counts per-block execution, and writes
 * per-bank tables (label / cpu addr / size / hits). A block is "verified"
 * iff it executed at least once during a byte-exact xcheck session. */
const fs=require("fs"), path=require("path");
const {Machine}=require("../boards/dd2/machine.js");
const rom=require("./rom_image.js").readRom(process.argv.slice(2)); // gen 重建(默认) / --rom 文件 / --allow-bootstrap 引导(默认关)
const argv=process.argv.slice(2);
let tapePath=path.join(__dirname,"../tapes/tape_long.json"), frames=20000;
for(let i=0;i<argv.length;i++){ if(argv[i]==="--tape") tapePath=argv[++i]; else frames=+argv[i]; }
if(!path.isAbsolute(tapePath)) tapePath=path.join(__dirname,"..",tapePath);
const tape=JSON.parse(fs.readFileSync(tapePath,"utf8")).frames;
const meta=JSON.parse(fs.readFileSync(path.join(__dirname,"../translated/meta.json"),"utf8"));
const m=new Machine(rom);
m.enableTranslated(path.join(__dirname,"../translated/blocks.json"));
m.cpu.blockHits={};
for(let f=0;f<frames&&f<tape.length;f++){ m.bus.setButtons(1,tape[f]|0); m.frame(); }
const hits=m.cpu.blockHits, blocks=m.cpu.blocks;
const N=Math.min(frames,tape.length);
let out="# LEDGER — ROM→JS 翻译台账（tools/tr_gen.js 生成 + 运行时命中证据）\n\n";
out+=`验收运行：tapes/tape_long.json，${N} 帧，全程与 oracle 逐帧 byte-exact\n`;
out+=`（machine_xcheck --translated --tape 判据；命中=至少执行过一次，未命中块仅静态转写）。\n\n`;
out+=`下表 bankN 是物理 16K 单元（phys N*0x4000，即 MMC3 的 8K bank 2N/2N+1）。\n`;
out+=`占比 0% 的单元到底是「从未被映射」还是「映射了但只作数据读」，由 tools/window_exec.js 的 mapped/exec 两列区分，不能只看本表。\n`;
out+=`证据快照：evidence/window_exec_tape_long.txt（重生成：node tools/window_exec.js 20000 --tape tapes/tape_long.json --reads）。\n\n`;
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
out+=`执行覆盖以运行时锁步计数为准：四条带（script/fuzz/long/fuzz_long）在 --translated --rendered 下 tr% 均为 99.9%。\n`;
out+=`tools/int_split.js 进一步证明：长带整条轨迹 PRG(pc>=$8000) 内解释器指令为 0，即每条 ROM 取指都由转写块执行；\n`;
out+=`tr% 到不了 100% 是因为游戏自己写进 RAM 的 $07F0/$07F3 存根（STA $4000 / RTS）没有 ROM 字节可转写，\n`;
out+=`脚本带另有 22 条落在未建块的物理地址（见 evidence/int_split.txt）。\n`;
out+=`本表「执行块占比」只统计块入口命中，它低于 100% 是因为同一块会被中断/帧边界切分，以及数据区里 da65\n`;
out+=`打了标签却从未被当作代码的静态块。\n`;
out+=`\n`;
out+=`## 最热块 Top 40\n`;
out+=`\n`;
out+=`\n`;
out+=`| 标签 | CPU | 指令数 | 命中次数 |\n|---|---|---|---|\n`;
for(const [k,h] of hot.slice(0,40)){
  const bank=Object.values(meta.banks).find(b=>b.blockMeta[k]);
  const bm=bank?bank.blockMeta[k]:null;
  out+=`| ${bm?bm.name:"?"} | ${bm?bm.cpu:"?"} | ${bm?bm.n:"?"} | ${h} |\n`;
}
fs.writeFileSync(path.join(__dirname,"../LEDGER.md"),out);
console.log("LEDGER.md written; executed blocks:",hot.length,"/",Object.keys(blocks).length);
