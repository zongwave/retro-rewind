"use strict";
// b119 预研：5 挂起项风险落点站点执行时刻的 $8000/$A000 槽映射快照。
// 判据：站点执行时目标槽映射 != 挂起窗所在 bank ⇒ 落点不打入挂起窗。
const fs=require("fs"),path=require("path");
const WS="/home/ft/wzong/workspace/src/games/implementations/js/games/doubledragon_js/workshop";
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const romBuf=require(path.join(WS,"tools/rom_image.js")).readRom([]);
const MODS=require(path.join(WS,"../idiom/index.js"));
// site phys -> {name, slot, pendingBank}
const SITES={
 0x12883:{n:"e8ff",slot:1,pb:7},  // JMP $a926, 窗=bank7($A8FF)
 0x13006:{n:"f008",slot:1,pb:7},  // JMP $b00c
 0x1eda8:{n:"f1b0",slot:1,pb:7},  // JSR $b1b0
 0x09fae:{n:"df9f",slot:0,pb:6},  // JMP $9fb6, 窗=bank6($9F9F)
 0x0a094:{n:"20a4",slot:1,pb:1},  // JMP $a0b6, 窗=bank1($A0A4)
 0x0a0a0:{n:"20a4",slot:1,pb:1}};
const res={}; for(const k in SITES) res[k]={hits:0,bad:0,map:new Set()};
for(const tapeP of process.argv.slice(2)){
  const tape=JSON.parse(fs.readFileSync(tapeP,"utf8")).frames;
  const m=new Machine(romBuf);
  m.enableCompiled(require(path.join(WS,"game/gen/dd2.prg.gen.js")),{
    codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"), erase:true, idiom:MODS});
  const cpu=m.cpu, mmc=m.mmc3, orig=cpu.physOf.bind(cpu);
  cpu.physOf=(a)=>{ const ph=orig(a); const s=SITES[ph];
    if(s){ const r=res[ph]; r.hits++; const bank=mmc.prg[s.slot];
      r.map.add(bank); if(bank===s.pb) r.bad++; }
    return ph; };
  for(let f=0;f<tape.length;f++){ if(tape[f]!=null) m.bus.setButtons(1,tape[f]); m.frame(); }
  console.log("tape",path.basename(tapeP),tape.length,"frames done");
}
for(const k in SITES){ const r=res[k], s=SITES[k];
  console.log(s.n,"phys$"+(+k).toString(16),"hits",r.hits,"bad(=pendingBank)",r.bad,
    "maps",[...r.map].sort((a,b)=>a-b).join(",")); }
