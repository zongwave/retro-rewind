"use strict";
/* idiom span 互撞审计（b126b 立）：六路终审 lane C（idiom span 零撞）常驻化。
 * 硬闸（exit 1）：跨域 span 重叠。软报（不判负）：同域重叠=门/体对先例、
 * 入口重合=共享尾（他例程 entry 恰为 span 起点，落穿语义）。
 * 用法: node tools/span_audit.js */
const path=require("path");
const WS=path.join(__dirname,"..");
const MODS=require(path.join(WS,"../idiom/index.js"));
const spans=[];
for(const m of MODS)for(const rt of m.routines)for(const [a,b] of rt.spans)
  spans.push({a,b,dom:m.domain,name:rt.name,entry:rt.entryPhys});
spans.sort((x,y)=>x.a-y.a||x.b-y.b);
let hard=0,softSame=0,softEntry=0;
for(let i=0;i<spans.length;i++)for(let j=i+1;j<spans.length;j++){
  if(spans[j].a>=spans[i].b)break;
  const p=spans[i],q=spans[j];
  const o=Math.min(p.b,q.b)-Math.max(p.a,q.a);
  if(p.dom!==q.dom){
    if(q.a===p.entry||p.a===q.entry){softEntry++;continue;}
    hard++;console.log("CROSS-DOMAIN",p.dom+"."+p.name,["$"+p.a.toString(16),"$"+(p.b-1).toString(16)],
      "<->",q.dom+"."+q.name,["$"+q.a.toString(16),"$"+(q.b-1).toString(16)],o+"B");
  } else {softSame++;}
}
let dup=0;{const byEntry=new Map();for(const s of spans){
  const k=s.dom+"."+s.name;let m=byEntry.get(s.entry);if(!m)byEntry.set(s.entry,m=new Set());m.add(k);}
for(const [e,mset] of byEntry)if(mset.size>1){dup++;
  console.log("DUP-ENTRY(先例软报) $"+e.toString(16), [...mset].join(" vs "));}}
console.log("# span_audit: 例程="+spans.length,"跨域互撞="+hard,"同域重叠(门/体先例)="+softSame,"入口共点(共享尾)="+softEntry,"dup-entry(先例)="+dup);
process.exit(hard?1:0);
