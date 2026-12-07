"use strict";
// b170 探针：总线级 ROM 数据读直方图。
// 口径：bus.read(addr) 且 constVal===undefined 且 addr>=0x8000 = 真实数据读周期
//      （取指/助读周期由编译产物带 constVal，见 memory.js 注）。
// 与 hotmap.js(取指足迹)互补：本图=运行时被当数据读的 ROM 字节，含间接寻址。
// 用法: node tools/datamap.js <frames> <tape.json> <out.bin>
const fs=require("fs"),path=require("path");
const WS=path.join(__dirname,"..");
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const romBuf=require(path.join(WS,"tools/rom_image.js")).readRom([]);
const MODS=require(path.join(WS,"../idiom/index.js"));
const FR=parseInt(process.argv[2],10), tape=JSON.parse(fs.readFileSync(process.argv[3],"utf8"));
const OUT=process.argv[4]; if(!OUT) throw new Error("用法: datamap.js <frames> <tape> <out.bin>");
const m=new Machine(romBuf);
m.enableCompiled(require(path.join(WS,"game/gen/dd2.prg.gen.js")),{
  codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(WS,"game/gen/dd2.code.ranges.json"), erase:true, idiom:MODS});
const bus=m.bus, hist=new Float64Array(1<<17);
const orig=bus.read.bind(bus);
let dataReads=0;
bus.read=(addr,constVal)=>{
  if(constVal===undefined&&addr>=0x8000){
    const ph=m.cpu.physOf?m.cpu.physOf(addr):-1;
    if(ph>=0){hist[ph]++;dataReads++;}
  }
  return orig(addr,constVal);
};
const pokes=(tape.pokes||[]);let pi=0;
for(let f=0;f<FR;f++){
  if(tape.frames&&tape.frames[f]!=null) m.bus.setButtons(1,tape.frames[f]);
  while(pi<pokes.length&&pokes[pi].frame===f){for(const [a,v] of pokes[pi].writes) m.bus.mem[a]=v;pi++;}
  m.frame();
}
fs.writeFileSync(OUT, Buffer.from(hist.buffer.slice(hist.byteOffset,hist.byteOffset+hist.byteLength)));
let tot=0,rombytes=new Set();for(let i=0;i<hist.length;i++)if(hist[i]){tot+=hist[i];rombytes.add(i);}
console.log("frames",FR,"data-reads",Math.round(tot),"distinct ROM bytes",rombytes.size,"->",OUT);
