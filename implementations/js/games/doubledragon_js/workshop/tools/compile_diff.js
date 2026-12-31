"use strict";
/* 编译产物 vs 解释器 逐指令差分定位器。
 * 同一台机器模型跑两遍：A=解释器（已对 oracle byte-exact 的那条路径），
 * B=编译产物（生成的 JS）。按指令对齐，打印第一条分歧。
 * 用法: node tools/compile_diff.js [frames] [--tape t] [--limit n]
 */
const fs=require("fs"), path=require("path");
const {Machine}=require("../boards/dd2/machine.js");
const argv=process.argv.slice(2);
let frames=600, tapePath=null, limit=12;
for(let i=0;i<argv.length;i++){ if(argv[i]==="--tape") tapePath=argv[++i]; else if(argv[i]==="--limit") limit=+argv[++i]; else if(argv[i].startsWith("--")) continue; else frames=+argv[i]; }
if(!Number.isInteger(frames)||frames<=0){ console.error("用法: compile_diff.js [frames] [--tape t] [--limit n] [--no-erase]"); process.exit(2); }
if(tapePath&&!path.isAbsolute(tapePath)) tapePath=path.join(__dirname,"..",tapePath);
const tape=tapePath?JSON.parse(fs.readFileSync(tapePath,"utf8")).frames:null;
const rom=require("./rom_image.js").readRom(process.argv.slice(2)); // gen 重建(默认) / --rom 文件(开发期显式)
function snap(c){ return [c.pc,c.a,c.x,c.y,c.sp,c.status,c.accesses,c.dataBus].join(" "); }
function mk(compiled){
  const rom2=new Uint8Array(rom);                       // 各自一份 ROM 拷贝
  const m=new Machine(rom2);
  if(compiled) m.enableCompiled(path.join(__dirname,"../game/gen/dd2.prg.gen.js"),
    {codeConst:path.join(__dirname,"../game/gen/dd2.codeconst.gen.js"),
     ranges:path.join(__dirname,"../game/gen/dd2.code.ranges.json"), erase:!process.argv.includes("--no-erase")});
  // A=裸解释器：step 与指令 1:1，才能与编译产物的 c.edge() 逐指令对齐
  return m;
}
const A=mk(false), B=mk(true);
// 每条“指令结束”的观测点
A.cpu.onEndAll=null;
function traceOf(m, compiled){
  const out=[]; const c=m.cpu;
  if(compiled){
    for(const k of ["edge"]){ const o=c[k].bind(c);
      c[k]=function(a){ const r=o(a); out.push(snap(this)); return r; }; }
    // pc<0x8000 的 RAM 存根按设计走解释器：那条指令也要 1:1 记一条，否则错位
    const os=c.step.bind(c);
    c.step=function(){ const e0=this.cmpEdges; const skip=this.crashed||this.resetPending||
        this.pendingNmi||this.pendingIrq||this.pc>=0x8000;
      const r=os(); if(!skip&&this.cmpEdges===e0) out.push(snap(this)); return r; };
  } else {
    const o=c.step.bind(c);
    c.step=function(){ const skip=this.crashed||this.resetPending||this.pendingNmi||this.pendingIrq;
      const r=o(); if(!skip) out.push(snap(this)); return r; };
  }
  return out;
}
const TA=traceOf(A,false), TB=traceOf(B,true);
for(let f=0;f<frames;f++){
  if(tape){ A.setButtons(1,(tape[f]||0)|0); B.setButtons(1,(tape[f]||0)|0); }
  try{ A.frame(); }catch(e){ console.log("A frame"+f+" 抛错:",e.message);
    process.exitCode=1; return; }
  try{ B.frame(); }catch(e){ console.log("B frame"+f+" 抛错:",e.message);
    process.exitCode=1; return; }
  const n=Math.min(TA.length,TB.length);
  let bad=-1;
  for(let i=0;i<n;i++) if(TA[i]!==TB[i]){ bad=i; break; }
  if(bad>=0 || TA.length!==TB.length){
    /* 12-31 判据修正：旧版只打印分歧行然后 return ⇒ 进程仍退 0，按 rc 判的闸门全是假绿。*/
    process.exitCode=1;
    const s=Math.max(0,bad-6);
    console.log(`frame ${f}: 第 ${bad} 条指令起分歧（A 累计 ${TA.length} 条 / B 累计 ${TB.length} 条）`);
    console.log("列: pc a x y sp status accesses");
    for(let i=s;i<Math.min(n,bad+4);i++) console.log((i===bad?"  >> ":"  ok ")+i+" A: "+TA[i]+(TB[i]?"  |  B: "+TB[i]:"  |  B: -"));
    for(let i=s;i<Math.min(TB.length,bad+4);i++) if(TB[i]===undefined) console.log("  B 少了一条 @"+i);
    return;
  }
  TA.length=0; TB.length=0;
}
console.log(`frames=${frames} 无分歧（对齐指令数一致）`);
