"use strict";
// 谁在读表字 0x19950/0x19951：bus.read 数据读 + pc phys + ROM 上下文
const fs=require("fs"),path=require("path");
const WS="/home/ft/wzong/workspace/src/games/implementations/js/games/doubledragon_js/workshop";
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const romBuf=require(path.join(WS,"tools/rom_image.js")).readRom([]);
const MODS=require(path.join(WS,"../idiom/index.js"));
const rom=require("/tmp/v60/b164work/lib_b159.js").prg;
const tape=JSON.parse(fs.readFileSync(process.argv[2],"utf8"));
const FR=parseInt(process.argv[3],10);
const m=new Machine(romBuf);
m.enableCompiled(require(path.join(WS,"game/gen/dd2.prg.gen.js")),{
  codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
const bus=m.bus,orig=bus.read.bind(bus);
const sig=new Map();
bus.read=(addr,constVal)=>{
  if(constVal===undefined&&addr>=0x8000){
    const ph=m.cpu.physOf?m.cpu.physOf(addr):-1;
    if(ph===0x19950||ph===0x19951){
      const pc=m.cpu.pc,pph=m.cpu.physOf(pc);
      let ctx="";if(pph>=0)for(let j=-4;j<=3;j++){const q=rom[(pph+j+0x20000)%0x20000];ctx+=(q===undefined?0:q).toString(16).padStart(2,"0")+" ";}
      const k=`rd$${ph.toString(16)} pc$${pc.toString(16)} phys$${(pph>>>0).toString(16)} [${ctx.trim()}]`;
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
console.log("== pw29d",process.argv[2],"frames=",FR);
for(const[k,c]of [...sig.entries()].sort((a,b)=>b[1]-a[1]).slice(0,15))console.log(String(c).padStart(7),k);
