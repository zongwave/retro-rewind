const SS=require("../tools/selector_static.js");
const P=SS.P;
const h4=n=>n.toString(16).padStart(4,"0");
console.log("TABLE=0x"+SS.HANDLER_TABLE.toString(16)+"  idx127 slot=0x"+(SS.HANDLER_TABLE+254).toString(16)+"  表跨度=0x"+SS.HANDLER_TABLE.toString(16)+"..0x"+(SS.HANDLER_TABLE+255).toString(16));
const out=[];
for(const idx of [0,1,39,40,63,64,96,101,120,125,126,127]){
  const e=SS.handlerEntry(idx); const mt=SS.motionTailOf(idx);
  const kind=mt?mt.kind:"无尾";
  const chain=mt&&mt.chain?mt.chain.join(" | "):"";
  out.push("idx "+idx+" (0x"+idx.toString(16)+") -> "+h4(e)+"  尾="+kind+"  "+chain);
}
console.log(out.join("\n"));
let s="";for(let a=0x81ba;a<=0x81c9;a++) s+=P[a].toString(16).padStart(2,"0")+" ";
console.log("表尾 16B (0x81ba..0x81c9): "+s);
s="";for(let a=0x81ca;a<=0x81e1;a++) s+=P[a].toString(16).padStart(2,"0")+" ";
console.log("0x81ca..0x81e1        : "+s);
const e127=SS.handlerEntry(127);
console.log("handlerEntry(127)=0x"+h4(e127));
let r=SS.routineAt(e127);
console.log("routineAt(logical 0x"+h4(e127)+") = "+(r? r.name+" entry=ph$"+h4(r.entry)+" domain="+r.domain : "未归属"));
const lg=SS.p2log(e127);
r=SS.routineAt(lg);
console.log("routineAt(p2log 0x"+h4(lg)+") = "+(r? r.name+" entry=ph$"+h4(r.entry)+" domain="+r.domain : "未归属"));
