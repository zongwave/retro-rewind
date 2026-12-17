"use strict";
/* P5b131 诊断件（非 golden）：modegate 尾 ph$0a0e1 的入边前驱归属。
 * 动机：六带首跑里 tail_hits 显著大于 gate_lda−jmp（play_l12 65293 vs 38737），
 *   而静态字面扫描（JMP/JSR $A0E1 式）与同页分支扫描都给不出第二条真入边——
 *   同页唯一分支命中 ph$0a0be 落在已证配置表 $A0B7-$A0C4（数据）内＝假边。
 * 结论（本件为反面件）：前驱直方图拿不到读数——包装 cpu.step 在 idiom 覆盖区**失明**，
 *   同带编译钩记千笔而本件记 0 笔。首跑那批差值最终由量具自身解释（编译表按 boot 叠层，
 *   见 p131_a1f9_gate.js inst() 头注勘正 B），不是运动层有新入边；本件因此不入库为 golden，
 *   只留作「idiom 区不能用 cpu.step 取前驱」这条口径的反面证物。
 * 手段：包装 cpu.step 记「上一条已执行指令的物理地址」→ 尾入口的前驱直方图。
 *   口径：execPh = 本步开始前 physOf(pc)；只在两步都落在 ROM（>=0）时计前驱；
 *   另记 RAM 起跳（ph<0）与中断疑似（前驱为 rti/brk/irq 向量）分类，供判读不进恒等式。
 * 射程：短窗诊断件，默认 play_l12 前 3000 帧；结论只用于给 golden 件立正确的入边口径。
 * 用法: node tools/p131_pred.js [--tape=] [--from=] [--frames=] [--target=0a0e1] [--out=]
 */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const WS=path.join(__dirname,"..");
const SS=require("./selector_static.js");
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const MODS=require(path.join(WS,"../idiom/index.js"));
const GEN=path.join(WS,"game/gen/dd2.prg.gen.js");
const readRom=require(path.join(WS,"tools/rom_image.js")).readRom;
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const POS=process.argv.slice(2).filter(a=>!a.startsWith("--"));
if(POS.length) throw new Error("未识别的位置参数（本工具只收 --k=v）："+POS.join(" "));
const h4=n=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const h5=n=>"ph$"+n.toString(16).padStart(5,"0");
const TARGET=parseInt(arg("target","0a0e1"),16);
const m=new Machine(readRom([]));
m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
const cpu=m.cpu,ram=m.bus.mem;
const PRED={};const bump=(o,k)=>{o[k]=(o[k]||0)+1;};
let prev=null,prevLog=-1,execPh=-1,tailHits=0,framesSeen=0,gateHits=0,jmpHits=0;
const LGAT={},PREDLOG={};const top=(o,n)=>Object.keys(o).sort((a,b)=>o[b]-o[a]).slice(0,n||12).reduce((mm,k)=>(mm[k]=o[k],mm),{});
const ost=cpu.step.bind(cpu);
let stopped=false;
cpu.step=function(){
  const lg=cpu.pc&0xffff;const ph=cpu.physOf(lg);
  if(!stopped){
    execPh=ph;
    if(ph===0x0a0d7)gateHits++;
    if(ph===0x0a0de)jmpHits++;
    if(ph===TARGET){
      tailHits++;
      bump(LGAT,h4(lg));
      const d=prev>=0?SS.dec(prev):null;
      const key=prev<0?(prevLog>=0?("ram$"+prevLog.toString(16)):"(前驱不可定位)"):"(窗首步无前驱)";
      const rec=PRED[key]||(PRED[key]={pred:prev>=0?h5(prev):key,
        mn:d?d.mn:null,txt:d?(d.text||""):null,rout:prev>=0?(((SS.routineAt(prev)||{}).name)||"(未在册)"):null,n:0,
        predLogFrom:prevLog>=0?h4(prevLog):null});
      rec.n++;
    }
  }
  prev=ph;prevLog=lg;
  return ost();
};
const resolveTape=t=>{for(const c of [t,path.join(WS,t),path.join(process.cwd(),t)])if(fs.existsSync(c))return c;
  throw new Error("找不到 tape："+t);};
const TAPEP=resolveTape(arg("tape","tapes/tape_play_l12.json"));
const doc=JSON.parse(fs.readFileSync(TAPEP,"utf8"));
const FR=doc.frames||[],POKES=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes])),RESETS=new Set(doc.resets||[]);
const from=parseInt(arg("from","0"),10),frames=parseInt(arg("frames","3000"),10);
for(let f=0;f<from+frames;f++){
  if(RESETS.has(f)){stopped=true;}
  m.setButtons(1,FR[f]|0);
  m.frame();
  const pk=POKES.has(f)?POKES.get(f):null;
  if(pk)for(const w of pk)ram[w[0]]=w[1];
  if(RESETS.has(f))stopped=false;
  framesSeen++;
}
const rows=Object.values(PRED).sort((a,b)=>b.n-a.n);
const OUT={schema:"dd2-p131-pred/v1",tape:path.basename(TAPEP),window:[from,from+frames],
  target:h5(TARGET),targetLog:h4(0xa000+(TARGET&0x1fff)),framesSeen,tailHits,gateHits,jmpHits,
  excess:tailHits-gateHits+jmpHits,lgAtTarget:top(LGAT),
  predRows:rows,predKinds:rows.reduce((o,r)=>{o[r.mn||"(非指令/未解析)"]=(o[r.mn||"(非指令/未解析)"]||0)+r.n;return o;},{})};
if(arg("out"))fs.writeFileSync(arg("out"),JSON.stringify(OUT,null,1));
console.log(JSON.stringify({tape:OUT.tape,window:OUT.window,target:OUT.target,framesSeen,tailHits,
  gate:OUT.gateHits,jmp:OUT.jmpHits,excess:OUT.excess,lgAt:OUT.lgAtTarget,
  kinds:OUT.predKinds,top:rows.slice(0,10).map(r=>r.pred+" n="+r.n+" "+(r.mn||"?")+" "+(r.rout||""))},null,1));
