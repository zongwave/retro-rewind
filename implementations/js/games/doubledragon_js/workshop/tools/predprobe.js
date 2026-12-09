"use strict";
/* 前驱探针：包装 cpu.step 记录 pc 转移计数，回答"这段地址到底被谁执行/怎么进来"。
 * 背景（42 批勘正）：tilescan/hotmap 以"gen 指令起点+tile 边界"计热，_S 存根热区
 * 会被切成 heat=0 的碎 tile，造成"数据区"假象（$A0B7-$A0C4 冤案）。前驱转移表
 * 不受 tile 切分影响，是划定 span/入口的运行时权威证据。
 * 用法: node tools/predprobe.js <frames> <physLoHex> <physHiHex> [tape] */
const fs=require("fs"),path=require("path");
const WS=path.join(__dirname,"..");
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const romBuf=require("./rom_image.js").readRom([]);
const ours=new Machine(romBuf);
ours.enableCompiled(path.join(WS,"game/gen/dd2.prg.gen.js"),
  {codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
   ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),
   erase:true, idiom:require(path.join(WS,"../idiom/index.js"))});
const N=parseInt(process.argv[2]||"600",10);
const LO=parseInt(process.argv[3]||"0",16), HI=parseInt(process.argv[4]||"0x1ffff",16);
const tape=JSON.parse(fs.readFileSync(path.join(WS,process.argv[5]||"tapes/tape_fuzz_long.json"),"utf8")).frames;
const trans=new Map();
const cpu=ours.cpu; const o=cpu.step.bind(cpu);
if(!cpu.physOf) throw new Error("physOf missing — enableCompiled must run first");
// 窗口按 phys 匹配（physOf 按当前 MMC3 窗口解析）——同逻辑址双 dock 由此天然区分。
cpu.step=function(){ const before=cpu.pc; const bph=cpu.physOf(before); o(); const after=cpu.pc;
  const aph=cpu.physOf(after);
  const inW=(ph,pc)=>ph>=LO&&ph<=HI?ph.toString(16):null;
  const a=inW(aph,after); if(a===null) return;
  const b=inW(bph,before);
  const k=(b===null?"("+bph.toString(16)+"@"+before.toString(16)+")":"("+bph.toString(16)+")")+"->"+"("+a+"@"+after.toString(16)+")";
  trans.set(k,(trans.get(k)||0)+1);
};
for(let f=0;f<N;f++){ ours.bus.setButtons(1,tape[f]|0); ours.frame(); }
const rows=[...trans.entries()].sort((a,b)=>b[1]-a[1]).slice(0,parseInt(process.env.TOP||"60",10));
for(const [k,v] of rows) console.log(v.toString().padStart(8), k);
console.log("transitions:",trans.size,"frames:",N);
