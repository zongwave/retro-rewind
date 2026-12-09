"use strict";
// G2 地道层选区工具①：在编译+地道层下跑一条带，把"每个 phys 地址被执行指令条数"
// 直方图 dump 成 Float64Array 二进制（供 tools/hotreg.js 离线合并/排序）。
// 用法: node tools/hotmap.js <frames> <tape.json> <out.bin>
// 实现：包装 cpu.physOf——编译派发每条指令恰好调一次，故计数=已执行指令数；
// 不改核心、不加属性到 cpu 对象（性能血泪见 HANDOFF）。
const fs=require("fs"),path=require("path");
const WS=path.join(__dirname,"..");
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const romBuf=require(path.join(WS,"tools/rom_image.js")).readRom([]);
const MODS=require(path.join(WS,"../idiom/index.js"));
const FR=parseInt(process.argv[2],10), tape=JSON.parse(fs.readFileSync(process.argv[3],"utf8")).frames;
const OUT=process.argv[4]; if(!OUT) throw new Error("用法: hotmap.js <frames> <tape> <out.bin>");
const m=new Machine(romBuf);
m.enableCompiled(require(path.join(WS,"game/gen/dd2.prg.gen.js")),{
  codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(WS,"game/gen/dd2.code.ranges.json"), erase:true, idiom:MODS});
const ID=new Uint8Array(1<<17);
for(const mod of MODS) for(const rt of mod.routines) for(const [a,b] of rt.spans) ID.fill(1,a,Math.min(b,ID.length));
const cpu=m.cpu, hist=new Float64Array(1<<17);
const orig=cpu.physOf.bind(cpu);
cpu.physOf=(a)=>{ const ph=orig(a); if(ph>=0) hist[ph]++; return ph; };
for(let f=0;f<FR;f++){ if(tape&&tape[f]!=null) m.bus.setButtons(1,tape[f]); m.frame(); }
fs.writeFileSync(OUT, Buffer.from(hist.buffer.slice(hist.byteOffset,hist.byteOffset+hist.byteLength)));
let total=0,prov=0; for(let i=0;i<hist.length;i++){ if(hist[i]){ total+=hist[i]; if(ID[i]) prov+=hist[i]; } }
console.log("frames",FR,"instr",Math.round(total),"idiom_coverage",
  (100*prov/total).toFixed(2)+"%","routines",m.idiomInfo.routines,"->",OUT);
