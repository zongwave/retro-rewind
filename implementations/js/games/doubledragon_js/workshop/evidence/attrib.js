"use strict";
// 对指定 phys 窗口的 ROM 数据读做调用栈归因。用法: attrib.js <tape> <frames> <lo:hex> <hi:hex>
const fs=require("fs"),path=require("path");
const WS="/home/ft/wzong/workspace/src/games/implementations/js/games/doubledragon_js/workshop";
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const romBuf=require(path.join(WS,"tools/rom_image.js")).readRom([]);
const MODS=require(path.join(WS,"../idiom/index.js"));
const TAPE=process.argv[2],FR=parseInt(process.argv[3],10),LO=parseInt(process.argv[4],16),HI=parseInt(process.argv[5],16);
const tape=JSON.parse(fs.readFileSync(TAPE,"utf8"));
const m=new Machine(romBuf);
m.enableCompiled(require(path.join(WS,"game/gen/dd2.prg.gen.js")),{
  codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
const bus=m.bus,orig=bus.read.bind(bus);
const sig=new Map();
bus.read=(addr,constVal)=>{
  if(constVal===undefined&&addr>=0x8000){
    const ph=m.cpu.physOf(addr);
    if(ph>=LO&&ph<HI){
      const st=new Error().stack.split("\n").slice(2,8).map(s=>s.trim().replace(/ \(.*?\/([^/()]+):\d+:\d+\)/," @$1")).join(" <- ");
      const k=`ph${ph.toString(16)} win$${addr.toString(16)} | ${st}`;
      sig.set(k,(sig.get(k)||0)+1);
    }
  }
  return orig(addr,constVal);
};
const pokes=tape.pokes||[];let pi=0;
for(let f=0;f<FR;f++){
  if(tape.frames&&tape.frames[f]!=null)m.bus.setButtons(1,tape.frames[f]);
  while(pi<pokes.length&&pokes[pi].frame===f){for(const[a,v]of pokes[pi].writes)m.bus.mem[a]=v;pi++;}
  m.frame();
}
const rows=[...sig.entries()].sort((a,b)=>b[1]-a[1]);
let tot=0;for(const[,c]of rows)tot+=c;
console.log("== attrib",path.basename(TAPE),`phys[${LO.toString(16)},${HI.toString(16)}) total=${tot} sigs=${rows.length}`);
for(const[k,c]of rows.slice(0,20))console.log(String(c).padStart(7),k);
