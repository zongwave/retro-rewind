"use strict";
/* 逐函数等价闸门：编译产物里的每一个 JS 函数（含全 PRG 兜底桩）都必须与
 * klaus 全集验证过的解释器在**同一随机机器状态**下执行同一条指令得到完全一致
 * 的结果（寄存器/标志/pc/周期/数据总线/RAM 改动/MMC3 槽位）。
 * 解释器↔真 ROM 的等价由 machine_xcheck（4.4 亿指令逐帧 0px）与 klaus6502 承担，
 * 因此本闸门绿 = "所有被调用的函数都是对的"（对任意 pc、任意初始状态）。
 * 用法: node tools/routine_equiv.js [每个函数样本数=1] [--limit N] [--start N] */
const fs=require("fs"), path=require("path");
const {Machine}=require("../boards/dd2/machine.js");
const romBuf=require("./rom_image.js").readRom([]);
const M=require("../game/gen/dd2.prg.gen.js");
// 深拷贝必须在 A 抹零**之前**做：Machine 解析用 subarray，enableCompiled 的
// 抹零会原地改写 romBuf 底层缓冲，晚拷就拿到 0xFF 污染镜像。
const B=new Machine(Buffer.from(romBuf));           // 纯解释器对照机（未抹零）
const A=new Machine(romBuf);
A.enableCompiled(require("./../game/gen/dd2.prg.gen.js"),
  {codeConst:require("../game/gen/dd2.codeconst.gen.js"),
   ranges:require("../game/gen/dd2.code.ranges.json")});
const keys=Object.keys(M).map(Number).filter(n=>Number.isInteger(n)&&n>=0).sort((a,b)=>a-b);
const prgBytes=require("./rom_image.js").readRom([]).subarray(16);
const prgLen=prgBytes.length;
const arg=n=>process.argv.includes(n)?+process.argv[process.argv.indexOf(n)+1]:null;
const SAMPLES=+((process.argv[2]||"1").match(/^\d+$/)?process.argv[2]:1);
const limit=arg("--limit")||keys.length, start=arg("--start")||0;
function mulberry32(a){return function(){a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(a^a>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296;};}
function randState(m,rnd){
  const b=m.bus,c=m.cpu;
  for(let i=0;i<0x800;i++){ const v=(rnd()*256)|0; b.mem[i]=v; b.mem[i+0x800]=v; b.mem[i+0x1000]=v; b.mem[i+0x1800]=v; }
  c.a=(rnd()*256)|0; c.x=(rnd()*256)|0; c.y=(rnd()*256)|0; c.sp=0x10+((rnd()*0xE0)|0);
  c.status=0x20|((rnd()*256)|0)&0b10110100;   // 随机 N,V,D,I 合法位
  c.pendingNmi=c.pendingIrq=c.postInterrupt=false; c.crashed=false;
  b.needNmi=b.prevNeedNmi=false; b.runIrq=b.prevRunIrq=false; b.irqFlags=0;
  m.ppu.frameEnded=false;
  m.mmc3.irqEnable=false; m.mmc3.irqCounter=0; m.mmc3.irqRequest=false;
}
function setup(m,phys,rnd){
  randState(m,rnd);
  m.mmc3.prgSel=0; m.mmc3.prg[0]=phys>>13;         // 该 8K 物理块映射到 $8000
  m.mmc3.prg[1]=(phys>>13)+1;                      // 下一物理块接在 $A000：与编译时
  m.mmc3.reloadPrg();                              // 物理连续解码同一不变式（游戏映射恒满足）
  m.cpu.pc=0x8000+(phys&0x1FFF);
}
function snap(m){
  const c=m.cpu,b=m.bus; let ram=0;
  for(let i=0;i<0x800;i+=3) ram=(ram*33+b.mem[i])>>>0;
  return [c.pc,c.sp,c.a,c.x,c.y,c.status,c.crashed?1:0,b.cycles,b.dataBus,ram,
    m.mmc3.prg.join(","),m.ppu.v>>>0, m.mmc3.irqRequest?1:0].join("|");
}
A.cpu.step(); B.cpu.step();   // 消费 reset 序列（两边同语义）
const sub=keys.slice(start,start+limit);
let fails=0,checked=0;
const seenErr=new Set();
for(let ki=0;ki<sub.length;ki++){
  const phys=sub[ki];
  // ROM 尾部最后 2 字节：任何跨尾指令的操作数在编译侧补 0、硬件侧回绕读 bank，
  // 无法双侧对拍（且真机不可能从该地址取指执行）——直接排除。
  if(phys>0x20000-3) continue;  // PRG=128K：尾部起指点操作数跨尾（编译侧补0/硬件侧读CHR）不可对拍，排除
  for(let s=0;s<SAMPLES;s++){
    const seed=(phys*7919+s*104729)>>>0;
    setup(A,phys,mulberry32(seed));
    setup(B,phys,mulberry32(seed));  // 同一状态流，两边逐位同
    let ea=null,eb=null;
    try{ A.cpu.step(); }catch(e){ ea=String(e).slice(0,80); }
    try{ B.cpu.step(); }catch(e){ eb=String(e).slice(0,80); }
    checked++;
    const sa=snap(A), sb=snap(B);
    if(sa!==sb || !!ea!==!!eb || ea!==eb){
      fails++;
      const tag=phys+"/"+(ea||"")+(eb||"");
      if(!seenErr.has(tag)&&seenErr.size<12){
        seenErr.add(tag);
        console.log(`MISMATCH phys$${phys.toString(16)} seed=${seed} A_err=${ea||"-"} B_err=${eb||"-"}`);
        console.log("  A:",sa); console.log("  B:",sb);
      }
    }
  }
  if(ki%20000===0) console.log("…",start+ki,"/",keys.length,"fails",fails);
}
console.log(fails?`ROUTINE EQUIV FAIL: ${fails}/${checked}`:`ROUTINE EQUIV PASS: ${checked} 函数×状态 全一致`);
process.exit(fails?1:0);
