"use strict";
// 第八通道：指针值反查。对 17 HOLD 块，枚举其逻辑窗目标(8 槽别名)，
// 全 PRG 扫 LE 16 位字命中；命中点若在已证窗(bmpWho) ⇒ 候选成员证人。
const fs=require("fs");
const L=require("/tmp/v60/b164work/lib_b159.js");
const prg=L.prg;
const cold=fs.readFileSync("/tmp/final_debt_cold.txt","utf8").trim().split(/\s+/).map(s=>parseInt(s,16));
for(const v of cold){
  const off=v&0x1FFF;
  const targets=[];for(let base=0x8000;base<=0xE000;base+=0x2000)targets.push(base|off);
  const lo=off&0xFF, hi=(0x8000|off)>>8;
  const hits=[];
  for(let i=0;i<prg.length-1;i++){
    if(prg[i]===lo&&prg[i+1]===hi){
      // 该 LE 字的逻辑目标低13位==off 恒成立；槽位由 hi 给
      const slot=hi; // 0x8x..0xFx
      const who=L.bmpWho[i]||L.bmpWho[i+1]||"";
      hits.push({i:0x0+i,phys:(i>>13)*0x2000+(i&0x1FFF)+(((i>>13))===0?0:0),slot,who:String(who).slice(0,30)});
    }
  }
  const inProv=hits.filter(h=>h.who.trim());
  console.log(`cold ${v.toString(16)} targets=${targets.map(t=>"$"+t.toString(16)).join(" ")} LE-hits=${hits.length} inProvenWindow=${inProv.length}`);
  for(const h of inProv.slice(0,8))console.log(`   hit@prg+${h.i.toString(16)} →$${(h.slot<<8|h.i&0?0:0)}${''} who: ${h.who}`);
}
