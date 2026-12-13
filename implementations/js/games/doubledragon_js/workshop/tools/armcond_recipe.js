"use strict";
/* P5b60 共用件：旗标配方的求值与分支走向判定（静态层与动态分析层 require 同一份，不许各写一份）。
 * 语义：obs("ph$…")＝那条指令自己的现场 {a,x,y,mem}；入口 A 走 entryA。
 * 任何一处读数缺失 ⇒ bad=true（宁可报"没证人"，不许蒙一个走向）。*/
function evalRecipe(ops,obs,entryA){ let A=(entryA===undefined?null:entryA),N=null,Z=null,C=null;
  const bad=()=>({A,N,Z,C,bad:true});
  for(const o of ops){
    if(o.entry){ if(entryA===undefined||entryA===null) return bad(); A=entryA; N=(A>>7)&1; Z=A?0:1; continue; }
    if(o.op==="a_load"){ const r0=obs("ph$"+o.ph.toString(16)); if(!r0||r0.mem===null) return bad();
      A=r0.mem; N=(A>>7)&1; Z=A?0:1; }
    else if(o.op==="a_imm"){ A=o.v; N=(o.v>>7)&1; Z=o.v?0:1; }
    else if(o.op==="ld_imm"){ N=(o.v>>7)&1; Z=o.v?0:1; }
    else if(o.op==="ld_mem"){ const r0=obs("ph$"+o.ph.toString(16)); if(!r0||r0.mem===null) return bad();
      N=(r0.mem>>7)&1; Z=r0.mem?0:1; }
    else if(o.op==="a_and"||o.op==="a_or"||o.op==="a_eor"){ if(A===null) return bad();
      A=o.op==="a_and"?(A&o.v):(o.op==="a_or"?(A|o.v):(A^o.v)); N=(A>>7)&1; Z=A?0:1; }
    else if(o.op==="a_asl"){ if(A===null) return bad(); C=(A>>7)&1; A=(A<<1)&0xff; N=(A>>7)&1; Z=A?0:1; }
    else if(o.op==="a_lsr"){ if(A===null) return bad(); C=A&1; A=A>>1; N=0; Z=A?0:1; }
    else if(o.op==="cmp_imm"||o.op==="cmp_mem"){
      const r0=obs("ph$"+o.ph.toString(16)); if(!r0) return bad();
      const lhs=o.reg?(o.reg==="x"?r0.x:r0.y):A; if(lhs===null||lhs===undefined) return bad();
      const rhs=o.op==="cmp_imm"?o.v:r0.mem; if(rhs===null||rhs===undefined) return bad();
      N=((lhs-rhs)&0xff)>>7; Z=(lhs===rhs)?1:0; C=(lhs>=rhs)?1:0; }
    else return bad(); }
  return {A,N,Z,C,bad:false}; }
function takenOf(mn,r){ if(!r||r.bad) return null;
  switch(mn){ case "bpl":return r.N===0; case "bmi":return r.N===1;
    case "beq":return r.Z===1; case "bne":return r.Z===0;
    case "bcc":return r.C===0; case "bcs":return r.C===1;
    case "bvc":return r.V===0; case "bvs":return r.V===1; }
  return null; }
module.exports={evalRecipe,takenOf};
