"use strict";
/* P5b123b 静态层：目标能落到 $0359..$035F（X/Y≤7 槽）或 $03AD/$03AE 的存储/RMW 站。
 * 只读文件序线性扫 ⇒ 候选站点（数据巧合不排除，动态归属以 p123 通道为准）。零规则。
 * 间址族（如 ph$1fd7b sta ($4),Y）静态扫不到——由 p123 动态补（P5b121 同款口径）。
 * 用法: node tools/p123b_st59_static.js   （表打到 stdout，末行 TOTAL）
 */
const SS=require("./selector_static.js"); const P=SS.P;
const h5=n=>"ph$"+n.toString(16).padStart(5,"0");
const ST=new Set(["sta","stx","sty"]),RMW=new Set(["inc","dec","asl","lsr","rol","ror"]);
const BLO=0x0359,BHI=0x035F,ADLO=0x03AD,ADHI=0x03AE,SLOT=7;
const out=[];
for(let ip=0;ip<P.length-3;ip++){ const d=SS.dec(ip); if(!d||d.len>3) continue;
  if(!ST.has(d.mn)&&!RMW.has(d.mn)) continue;
  let note=null;
  if(d.md==="a"){ if((d.abs>=BLO&&d.abs<=BHI)||(d.abs>=ADLO&&d.abs<=ADHI)) note="direct"; }
  else if(d.md==="A"){ const lo=d.abs,hi=d.abs+SLOT;
    if(hi>=BLO&&lo<=BHI) note="Xidx_slot(lo="+Math.max(0,BLO-lo)+".."+Math.min(SLOT,BHI-lo)+")";
    else if(hi>=ADLO&&lo<=ADHI) note="Xidx_ad(lo="+Math.max(0,ADLO-lo)+".."+Math.min(SLOT,ADHI-lo)+")"; }
  else if(d.md==="B"){ const lo=d.abs,hi=d.abs+SLOT;
    if(hi>=BLO&&lo<=BHI) note="Yidx_slot"; else if(hi>=ADLO&&lo<=ADHI) note="Yidx_ad"; }
  if(!note) continue;
  const r=SS.routineAt(ip)||{};
  out.push(h5(ip)+"  "+d.text.padEnd(18)+"  "+note.padEnd(24)+"  ["+(r.name||"(未在册)")+"]");
}
console.log(out.join("\n")); console.log("TOTAL",out.length);
