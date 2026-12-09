"use strict";
// 监视 RAM $2B/$2C 写入：值+写点栈归因。用法: ptrwatch.js <tape> <frames>
const fs=require("fs"),path=require("path");
const WS="/home/ft/wzong/workspace/src/games/implementations/js/games/doubledragon_js/workshop";
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const romBuf=require(path.join(WS,"tools/rom_image.js")).readRom([]);
const MODS=require(path.join(WS,"../idiom/index.js"));
const TAPE=process.argv[2],FR=parseInt(process.argv[3],10);
const tape=JSON.parse(fs.readFileSync(TAPE,"utf8"));
const m=new Machine(romBuf);
m.enableCompiled(require(path.join(WS,"game/gen/dd2.prg.gen.js")),{
  codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
const bus=m.bus,ow=bus.write.bind(bus);
const sig=new Map();
bus.write=(addr,val,constVal)=>{
  if(addr===0x2b||addr===0x2c){
    const st=new Error().stack.split("\n").slice(2,6).map(s=>s.trim().replace(/ \(.*?\/([^/()]+):\d+:\d+\)/," @$1")).join(" <- ");
    const k=`$${addr.toString(16)}<=${val.toString(16).padStart(2,'0')} | ${st}`;
    sig.set(k,(sig.get(k)||0)+1);
  }
  return ow(addr,val,constVal);
};
const pokes=tape.pokes||[];let pi=0;
for(let f=0;f<FR;f++){
  if(tape.frames&&tape.frames[f]!=null)m.bus.setButtons(1,tape.frames[f]);
  while(pi<pokes.length&&pokes[pi].frame===f){for(const[a,v]of pokes[pi].writes)m.bus.mem[a]=v;pi++;}
  m.frame();
}
const rows=[...sig.entries()].sort((a,b)=>b[1]-a[1]);
console.log("== ptrwatch",path.basename(TAPE),"writes="+rows.reduce((s,[,c])=>s+c,0),"sigs="+rows.length);
for(const[k,c]of rows.slice(0,25))console.log(String(c).padStart(7),k);
