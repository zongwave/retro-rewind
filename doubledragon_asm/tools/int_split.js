"use strict";
/* 剩余解释器指令归因：证明"tr% 没到 100%"与 ROM 转写无关。
 * 打开翻译层(默认 rendered)跑一条带，把走解释器的指令按 pc 区间归类：
 *   pc < 0x8000  —— RAM 里的代码（无 ROM 可转写，天生只能走解释器）
 *   pc >= 0x8000 —— PRG 内没建块的地址（这才是转写覆盖的真实缺口）
 * 用法: node tools/int_split.js [frames] [--tape t] [--plain]
 */
const fs=require("fs"), path=require("path");
const {Machine}=require("../boards/dd2/machine.js");
const argv=process.argv.slice(2);
let frames=3000, tapePath=path.join(__dirname,"../tapes/tape_long.json"), rendered=true;
for(let i=0;i<argv.length;i++){ if(argv[i]==="--tape") tapePath=argv[++i];
  else if(argv[i]==="--plain") rendered=false; else frames=+argv[i]; }
if(!path.isAbsolute(tapePath)) tapePath=path.join(__dirname,"..",tapePath);
const rom=require("./rom_image.js").readRom(process.argv.slice(2)); // gen 重建(默认) / --rom 文件 / --allow-bootstrap 引导(默认关)
const tape=JSON.parse(fs.readFileSync(tapePath,"utf8")).frames;
const m=new Machine(rom);
m.enableTranslated(path.join(__dirname,"../translated/blocks.json"),
  rendered?{rendered:path.join(__dirname,"../translated/js/banks.gen.js")}:null);
const cpu=m.cpu, below={}, inPrg={};
const oStep=cpu.step.bind(cpu);
cpu.step=function(){
  const skip=this.crashed||this.resetPending||this.pendingNmi||this.pendingIrq;
  const pc=this.pc, before=this.intInstr;
  const r=oStep();
  if(!skip&&this.intInstr>before)(pc<0x8000?below:inPrg)[pc]=( (pc<0x8000?below:inPrg)[pc]||0)+1;
  return r;
};
const top=(o,n)=>Object.entries(o).sort((a,b)=>b[1]-a[1]).slice(0,n)
  .map(([k,v])=>"$"+(+k).toString(16).toUpperCase().padStart(4,"0")+"x"+v).join(" ");
const sum=o=>Object.values(o).reduce((a,b)=>a+b,0);
for(let f=0;f<frames&&f<tape.length;f++){ m.bus.setButtons(1,(tape[f]||0)|0); m.frame(); }
console.log(`tape=${path.basename(tapePath)} frames=${frames} mode=${rendered?"rendered":"translated-array"}`);
console.log(`translated 执行 ${cpu.trInstr} / 总指令 ${cpu.trInstr+cpu.intInstr} (${(100*cpu.trInstr/(cpu.trInstr+cpu.intInstr)).toFixed(2)}%)`);
console.log(`解释器指令 RAM(pc<0x8000): ${sum(below)}  ${top(below,8)}`);
console.log(`解释器指令 PRG(pc>=0x8000): ${sum(inPrg)} 地址数 ${Object.keys(inPrg).length}  ${top(inPrg,8)}`);
