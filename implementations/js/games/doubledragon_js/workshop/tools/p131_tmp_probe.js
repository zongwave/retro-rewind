"use strict";
/* 临时诊断件（不入库）：尾 ph$0a0e1 的每条执行给出前驱环，回答「谁把控制流放进尾」。
 * 手段：全表包裹 cpu.compiled 的每个编译函数＋所有 idiom mod.gen 入口，维护最近 N 条
 *   (ph,逻辑 pc) 环；命中目标站点时若前驱不是预期站点，落一条现场。
 * 用法: node tools/p131_tmp_probe.js --tape= --from= --frames= [--heavyfrom=] [--heavyframes=] [--want=0a0dc]
 */
const path=require("path"),fs=require("fs");
const WS=path.join(__dirname,"..");
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const MODS=require(path.join(WS,"../idiom/index.js"));
const GEN=path.join(WS,"game/gen/dd2.prg.gen.js");
const readRom=require(path.join(WS,"tools/rom_image.js")).readRom;
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const TAPE=path.join(WS,arg("tape","tapes/tape_L06.json"));
const doc=JSON.parse(fs.readFileSync(TAPE,"utf8"));
const FR=doc.frames||[],RESETS=new Set(doc.resets||[]);
const from=parseInt(arg("from","0"),10),frames=parseInt(arg("frames","3000"),10);
const heavyfrom=parseInt(arg("heavyfrom",String(from)),10);
const heavyframes=parseInt(arg("heavyframes","300"),10);
const TARGET=parseInt(arg("target","0a0e1"),16),WANT=parseInt(arg("want","0a0dc"),16);
const h5=n=>"ph$"+n.toString(16).padStart(5,"0");
const RINGN=parseInt(arg("ring","10"),10);
let PRIST_T=null,TH=null;
let m,cpu,ring=[],ri=0,tail=0,ok=0,bad=0,cur=0,CUR=0,dumps=[],heavy=false;
function push(ph,pc){if(!heavy)return;if(ring.length<RINGN)ring.push(null);ring[ri]={ph,pc};ri=(ri+1)%RINGN;}
function wrapAll(){
  const M=m.cpu.compiled;let n=0;
  for(const k of Object.keys(M)){const ph=Number(k);if(!Number.isFinite(ph))continue;
    const o=M[ph];if(typeof o!=="function"||o.__probe)continue;
    const w=(c)=>{push(ph,c.pc&0xffff);return o(c);};w.__probe=1;M[ph]=w;n++;}
  for(const mod of MODS){if(!mod||!mod.gen)continue;
    for(const k of Object.keys(mod.gen)){const ph=Number(k);const o=mod.gen[ph];
      if(typeof o!=="function"||o.__probe)continue;
      const w=(c)=>{push(ph,c.pc&0xffff);return o(c);};w.__probe=1;mod.gen[ph]=w;n++;}}
  return n;
}
function boot(){
  m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  cpu=m.cpu;ring=[];ri=0;
  if(heavy)wrapAll();
  const M=m.cpu.compiled;
  if(!PRIST_T)PRIST_T=M[TARGET];        // 共享编译表：登记只活一份，跨 boot 不重包
  M[TARGET]=PRIST_T;
  if(!TH){const o=PRIST_T;const THh=(c)=>{if(cur>=from){tail++;push(TARGET,c.pc&0xffff);
      const prev=ring[(ri-2+RINGN*2)%RINGN];
      if(prev&&prev.ph===WANT)ok++;else{bad++;if(dumps.length<12)dumps.push({f:CUR,prev:prev?h5(prev.ph)+"$"+prev.pc.toString(16):"none",
        ring:ring.concat().map(x=>x?h5(x.ph)+"$"+x.pc.toString(16):"-")});}}
    return o(c);};THh.__probe=1;TH=THh;}
  M[TARGET]=TH;
}
boot();
for(let f=0;f<from+frames;f++){CUR=f;
  if(RESETS.has(f))boot();
  if(f===heavyfrom&&!heavy){heavy=true;wrapAll();}
  if(f===heavyfrom+heavyframes&&heavy){heavy=false;}
  cur=f;m.setButtons(1,FR[f]|0);m.frame();}
console.log(JSON.stringify({tape:path.basename(TAPE),window:[from,from+frames],heavy:[heavyfrom,heavyfrom+heavyframes],
  tail,ok,bad,dumps},null,1));
