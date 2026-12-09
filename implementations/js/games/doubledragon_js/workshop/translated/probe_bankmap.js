"use strict";
// b119：全带 MMC3 槽映射普查——bank6 是否曾入 $8000 槽 / bank7 是否曾入 $A000 槽。
const fs=require("fs"),path=require("path");
const WS="/home/ft/wzong/workspace/src/games/implementations/js/games/doubledragon_js/workshop";
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const romBuf=require(path.join(WS,"tools/rom_image.js")).readRom([]);
const MODS=require(path.join(WS,"../idiom/index.js"));
const seen=[new Set(),new Set(),new Set(),new Set()];
for(const tapeP of process.argv.slice(2)){
  const tape=JSON.parse(fs.readFileSync(tapeP,"utf8")).frames;
  const m=new Machine(romBuf);
  m.enableCompiled(require(path.join(WS,"game/gen/dd2.prg.gen.js")),{
    codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"), erase:true, idiom:MODS});
  const mmc=m.mmc3, orig=mmc.reloadPrg.bind(mmc);
  const snap=()=>{for(let i=0;i<4;i++) seen[i].add(mmc.prg[i]);};
  mmc.reloadPrg=function(){snap();return orig.apply(mmc,arguments);};
  snap();
  for(let f=0;f<tape.length;f++){ if(tape[f]!=null) m.bus.setButtons(1,tape[f]); m.frame(); }
  console.log("tape",path.basename(tapeP),"done");
}
for(let i=0;i<4;i++) console.log("slot",0x8000+i*0x2000,"banks",[...seen[i]].sort((a,b)=>a-b).join(","));
