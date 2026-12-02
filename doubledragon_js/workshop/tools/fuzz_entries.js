"use strict";
/* 入口采集 fuzz：解释器全机（可执行任意 ROM 路径）+ 随机输入 + 记录执行到的
 * 所有 $8000+ 入口（phys 偏移），用于回灌 dyn_entries.json 扩编译覆盖。
 * 用法: node tools/fuzz_entries.js <frames> [seed] [out.json] */
const fs=require("fs"), path=require("path");
const {Machine}=require("../boards/dd2/machine.js");
const romBuf=require("./rom_image.js").readRom([]);
const N=parseInt(process.argv[2]||"20000",10);
const seed=+process.argv[3]||0xC0FFEE;
const out=process.argv[4]||"/tmp/fuzz_entries.json";
function mulberry32(a){return function(){a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(a^a>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296;};}
const rnd=mulberry32(seed);
const m=new Machine(romBuf);
const cOn=process.argv.includes("--compiled");
if(cOn) console.log("compiled:",JSON.stringify(m.enableCompiled(require("path").join(__dirname,"../game/gen/dd2.prg.gen.js"),
  {codeConst:require("path").join(__dirname,"../game/gen/dd2.codeconst.gen.js"),
   ranges:require("path").join(__dirname,"../game/gen/dd2.code.ranges.json")})));
if(!cOn){m.cpu.traceEntries={}; m.cpu.blocks={};}  // 空块表：所有 pc>=$8000 的起始址都记为入口候选
if(!cOn){const mmc3=m.mmc3;m.cpu.physOf=(a)=>{ if(a<0x8000) return -1; return mmc3.prg[(a-0x8000)>>13]*0x2000+(a&0x1FFF); };}
let f=0,cur=0;
try{
  for(;f<N;f++){
    if(f%8===0){const r=rnd(); cur=r<0.35?0:1+Math.floor(rnd()*255);}
    // 偶尔长方向串与成段 Start，模拟玩家进菜单/选关
    if(f%997<40) cur=16|(rnd()<0.5?4:0);           // 方向+Select 段
    if(f%1301<4) cur|=8;                            // Start 脉冲
    m.setButtons(1,cur);
    m.frame();
  }
}catch(e){ console.log("crash at frame",f,String(e).slice(0,120)); }
const ents=Object.keys(m.cpu.traceEntries||{}).map(Number);
fs.writeFileSync(out,JSON.stringify({entries:ents,frames:f,seed}));
console.log("frames",f,"entries",ents.length,"→",out);
