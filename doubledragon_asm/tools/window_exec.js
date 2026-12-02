"use strict";
/* PRG 执行/映射观测器：回答"某个物理 bank 到底有没有被 CPU 执行过"。
 * 输出三件事，逐条区分开（这是覆盖率结论的证据来源）：
 *   1) mapped  —— 该 8K bank 是否被 MMC3 选入过 $8000..$FFFF（记录最早帧号）
 *   2) exec    —— 该 8K bank 是否真的执行过指令（逐指令统计，含解释器路径）
 *   3) 16K 视角汇总，可直接和 LEDGER.md 的 bank 行对照
 * 用法: node tools/window_exec.js [frames] [--tape tapes/tape_long.json]
 */
const fs=require("fs"), path=require("path");
const {Machine}=require("../boards/dd2/machine.js");
const argv=process.argv.slice(2);
let frames=20000, tapePath=null, trMode=false, rendered=false, reads=false;
for(let i=0;i<argv.length;i++){ if(argv[i]==="--tape") tapePath=argv[++i];
  else if(argv[i]==="--translated") trMode=true;
  else if(argv[i]==="--rendered") rendered=true;
  else if(argv[i]==="--reads") reads=true;
  else frames=+argv[i]; }
const rom=require("./rom_image.js").readRom(process.argv.slice(2)); // gen 重建(默认) / --rom 文件 / --allow-bootstrap 引导(默认关)
const tape=tapePath?JSON.parse(fs.readFileSync(tapePath,"utf8")).frames:null;
const m=new Machine(rom);
if(trMode) m.enableTranslated(path.join(__dirname,"../translated/blocks.json"),
  rendered?{rendered:path.join(__dirname,"../translated/js/banks.gen.js")}:null);
const mmc3=m.mmc3, cpu=m.cpu, bus=m.bus;
if(rendered&&!trMode) throw new Error("--rendered 需要 --translated");
const n8=mmc3.mm.prg8k.length;
const mapFirst=new Array(n8).fill(null);   // 8K bank -> 首次被选入的帧
const execInstr=new Array(n8).fill(0);     // 8K bank -> 实际执行指令数
let frame=0;
function noteMap(){ for(let s=0;s<4;s++){ const b=mmc3.prg[s]%n8;
  if(mapFirst[b]===null) mapFirst[b]=frame; } }
// 记录每一次 bank 选择命令（含只映射未执行的窗口）
const oExec=mmc3.exec.bind(mmc3);
mmc3.exec=(cmd,arg)=>{ oExec(cmd,arg); noteMap(); };
const oReset=mmc3.reset.bind(mmc3);
mmc3.reset=()=>{ oReset(); noteMap(); };
noteMap();                                  // reset 初值 [0,1,last-1,last]
// 逐指令统计：step()/tr() 入口的 pc 就是取指地址。
// 翻译模式下块内每条指令走 cpu.tr()，解释器路径才走 step() 的单指令分支，
// 两者相加正好是不重不漏的一次取指。
function tally(pc){ if(pc>=0x8000) execInstr[mmc3.prg[(pc-0x8000)>>13]%n8]++; }
if(trMode){
  const oTr=cpu.tr.bind(cpu);
  cpu.tr=function(op){ tally(this.pc); return oTr(op); };
}
const oStep=cpu.step.bind(cpu);
cpu.step=function(){
  if(!(this.crashed||this.resetPending||this.pendingNmi||this.pendingIrq)){
    const pc=this.pc;
    let handled=false;
    if(trMode&&this.blocks&&pc>=0x8000){
      const ph=this.physOf(pc);
      handled=ph>=0&&!!this.blocks[ph];   // 块会执行这条，tr() 里已经记过
    }
    if(!handled) tally(pc);
  }
  return oStep();
};
// 可选：统计 $8000+ 每个物理字节是否被读/取过（证明"未执行的 bank 其实在当数据读"）
let touched=null;
if(reads){
  touched=[]; for(let b=0;b<n8;b++) touched.push(new Uint8Array(0x2000));
  const ob=bus.read.bind(bus);
  bus.read=function(a){ a&=0xFFFF;
    if(a>=0x8000){ const ph=mmc3.prg[(a-0x8000)>>13]%n8; touched[ph][a&0x1FFF]=1; }
    return ob(a); };
}
for(;frame<frames;frame++){
  if(tape) bus.setButtons(1,(tape[frame]||0)|0);
  m.frame();
  noteMap();
}
const pad=(s,n)=>String(s).padStart(n);
console.log(`frames=${frame} tape=${tapePath||"(idle)"} mode=${rendered?"rendered":trMode?"translated":"interpreter"} crash=${cpu.crashed?"YES":"no"}`);
console.log("8Kbank | mapped@frame |   exec instr | 被读字节 | 16K unit (LEDGER bank)");
for(let b=0;b<n8;b++){
  const u=b>>1;
  const t=touched?touched[b].reduce((x,y)=>x+y,0):null;
  console.log(`  ${pad(b,2)}   |  ${pad(mapFirst[b]===null?"never":mapFirst[b],7)}  | ${pad(execInstr[b],12)} | ${t===null?"":pad(t,5)+"/8192 被读 "} | phys 0x${(u*0x4000).toString(16)} = LEDGER bank${u}`);
}
console.log("\n16K 汇总:");
for(let u=0;u<n8/2;u++){
  const ei=execInstr[2*u]+execInstr[2*u+1];
  const mf=[mapFirst[2*u],mapFirst[2*u+1]].filter(x=>x!==null);
  console.log(`  LEDGER bank${u}: mapped=${mf.length?mf.map(x=>"f"+x).join(","):"never"}  exec=${ei}`);
}
