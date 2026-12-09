"use strict";
const fs=require("fs"),path=require("path");
const WS="/home/ft/wzong/workspace/src/games/implementations/js/games/doubledragon_js/workshop";
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const romBuf=require(path.join(WS,"tools/rom_image.js")).readRom([]);
const MODS=require(path.join(WS,"../idiom/index.js"));
const tape=JSON.parse(fs.readFileSync(process.argv[2],"utf8"));
const FR=parseInt(process.argv[3],10);
const m=new Machine(romBuf);
m.enableCompiled(require(path.join(WS,"game/gen/dd2.prg.gen.js")),{
  codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
const bus=m.bus,ow=bus.write.bind(bus);
const sig=new Map();const h29=new Map(),h2a=new Map();
bus.write=(addr,val,constVal)=>{
  if(addr===0x29)h29.set(val,(h29.get(val)||0)+1);
  if(addr===0x2a)h2a.set(val,(h2a.get(val)||0)+1);
  if((addr===0x29&&val===0xdb)||(addr===0x2a&&val===0x9a)){
    const st=new Error().stack.split("\n").slice(2,6).map(s=>s.trim().replace(/ \(.*?\/([^/()]+):\d+:\d+\)/," @$1")).join(" <- ");
    const k=`$${addr.toString(16)}<=${val.toString(16)} | ${st}`;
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
const top=(mp,n)=>[...mp.entries()].sort((a,b)=>b[1]-a[1]).slice(0,n);
console.log("== pw29b",process.argv[2],"frames=",FR);
console.log("-- $29 valtop12:",top(h29,12).map(([v,c])=>v.toString(16)+":"+c).join(" "));
console.log("-- $2A valtop12:",top(h2a,12).map(([v,c])=>v.toString(16)+":"+c).join(" "));
console.log("-- target writes ($29<=$db / $2A<=$9a):");
for(const[k,c] of top(sig,20))console.log(String(c).padStart(7),k);
