"use strict";
const fs=require("fs");
const W=require("path").join(__dirname,"../");
const B=require(W+"tools/paramlife_static.js").prg;
const SPEC=fs.readFileSync(W+"core/cpu/mos6502.js","utf8").match(/const SPEC=`([\s\S]*?)`/)[1];
const T=SPEC.split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
const MODE={m:[0],c:[0],I:[1,"#$%02X"],i:[1,"#$%02X"],J:[1,"($%02X),Y"],X:[1,"$%02X,X"],Y:[1,"$%02X,Y"],a:[2,"$%04X"],A:[2,"$%04X,X"],B:[2,"$%04X,Y"],r:[1,"rel"],z:[1,"$%02X"]};
function dis(ph){
  const e=T[B[ph]];const mn=e.slice(0,e.indexOf(",")),md=e.slice(e.indexOf(",")+1); const m=MODE[md];
  if(!m)throw new Error("mode? "+md+" @ph$"+ph.toString(16)+" "+e);
  let arg="",len=1+m[0];
  if(m[0]===1){const v=B[ph+1];arg=md==="r"?("$"+(((ph+2+(v<128?v:v-256))&0xffff)|0x10000).toString(16).slice(1)):m[1].replace("%02X",v.toString(16).padStart(2,"0"));}
  else if(m[0]===2){const v=B[ph+1]|(B[ph+2]<<8);arg=m[1].replace("%04X",v.toString(16).padStart(4,"0"));}
  return{len,text:(mn+" "+arg).trim()};
}
if(process.argv[2]==="--scan"){
  const pat=Buffer.from(process.argv[3],"hex");
  for(let i=0;i<B.length-pat.length+1;i++){if(B[i]===pat[0]&&B.slice(i,i+pat.length).equals(pat))console.log("ph$"+(i>>>0).toString(16).padStart(5,"0")+" log$"+(((i-0x10000)>>>0).toString(16)));}
  process.exit(0);
}
const start=parseInt(process.argv[2],16),end=parseInt(process.argv[3],16);
for(let ph=start;ph<end;){const d=dis(ph);const log=(ph-0x10000)>>>0;
  console.log(`ph$${(ph>>>0).toString(16).padStart(5,"0")} log$${log.toString(16).padStart(4,"0")}:  ${B.slice(ph,ph+d.len).toString("hex").padEnd(6)} ${d.text}`);
  ph+=d.len;}
