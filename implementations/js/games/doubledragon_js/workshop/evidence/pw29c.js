"use strict";
// 目标写($29<=db/$2A<=9a)时的执行点 phys + 周边 ROM 字节(找表载入操作数 $994x)
const fs=require("fs"),path=require("path");
const WS="/home/ft/wzong/workspace/src/games/implementations/js/games/doubledragon_js/workshop";
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const R=require(path.join(WS,"tools/rom_image.js"));
const romBuf=R.readRom([]);
const MODS=require(path.join(WS,"../idiom/index.js"));
const tape=JSON.parse(fs.readFileSync(process.argv[2],"utf8"));
const FR=parseInt(process.argv[3],10);
const m=new Machine(romBuf);
m.enableCompiled(require(path.join(WS,"game/gen/dd2.prg.gen.js")),{
  codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
const bus=m.bus,ow=bus.write.bind(bus);
const PRG=null; // ROM 上下文经 bus.read constVal 不可得；用 physOf+再生 ROM buffer
const rom=require("/tmp/v60/b164work/lib_b159.js").prg;
const sig=new Map();
bus.write=(addr,val,constVal)=>{
  if((addr===0x29&&val===0xdb)||(addr===0x2a&&val===0x9a)){
    const pc=m.cpu.pc, ph=m.cpu.physOf?m.cpu.physOf(pc):-1;
    let ctx="";
    if(rom&&ph>=0&&ph<rom.length){for(let j=-6;j<=2;j++)ctx+=(rom[ph+j]||0).toString(16).padStart(2,"0")+" ";}
    const k=`pc$${pc.toString(16)} phys$${(ph>>>0).toString(16)} [${ctx.trim()}]`;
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
console.log("== pw29c",process.argv[2],"frames=",FR);
for(const[k,c]of [...sig.entries()].sort((a,b)=>b[1]-a[1]).slice(0,20))console.log(String(c).padStart(7),k);
