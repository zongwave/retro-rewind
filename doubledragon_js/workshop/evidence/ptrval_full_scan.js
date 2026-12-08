"use strict";
// 第八通道勘正版：LE+BE × 4 槽别名全扫。命中附上下文与载体归属。
const fs=require("fs");
const L=require("/tmp/v60/b164work/lib_b159.js");
const prg=L.prg, bmpWho=L.bmpWho;
const cold=fs.readFileSync("/tmp/final_debt_cold.txt","utf8").trim().split(/\s+/).map(s=>parseInt(s,16));
const hex=v=>v.toString(16);
let all="";
for(const v of cold){
  const off=v&0x1FFF;
  const out=[];
  for(let base=0x8000;base<=0xE000;base+=0x2000){
    const t=base|off, lo=t&0xFF, hi=t>>8;
    for(let i=0;i<prg.length-1;i++){
      let endian=null;
      if(prg[i]===lo&&prg[i+1]===hi)endian="LE";
      else if(prg[i]===hi&&prg[i+1]===lo)endian="BE";
      if(!endian)continue;
      const who=String(bmpWho[i]||bmpWho[i+1]||"").trim();
      out.push(`${endian} $${hex(t)} @prg+${hex(i)} who:${who||"—"}`);
    }
  }
  const inProv=out.filter(s=>!s.includes("who:—"));
  console.log(`== cold ${hex(v)} hits=${out.length} inProven=${inProv.length}`);
  for(const s of inProv.slice(0,12))console.log("   "+s);
  all+=`cold ${hex(v)}\n`+out.map(s=>"   "+s).join("\n")+"\n";
}
fs.writeFileSync("/tmp/v60/b170/ptrval_full_all.txt",all);
