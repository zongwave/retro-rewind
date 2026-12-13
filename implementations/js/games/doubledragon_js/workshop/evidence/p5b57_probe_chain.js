"use strict";
/* P5b57 链探针：追「spawn 站把 $43,x 写成某个索引 → 该索引被派发 → handler 自己把索引改写 → 下一次派发」这条链。
 * 只读 v6 golden，不跑机器。用法: node evidence/p5b57_probe_chain.js <v6 golden> --frames 7467-7470 --slot 0
 *                              [--wsite ph$1d1a1 --wsites ph$08a5a] */
const fs=require("fs");
const argv=process.argv.slice(2), arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const VOPT=new Set(["--frames","--slot"]); let file=null;
for(let i=0;i<argv.length;i++){ if(argv[i].startsWith("--")){ if(VOPT.has(argv[i]))i++; continue; } file=argv[i]; break; }
if(!file||!fs.existsSync(file)) throw new Error("用法: probe_chain.js <v6 golden> --frames a-b --slot n");
const SLOT=+arg("--slot","0");
const [F0,F1]=arg("--frames","7467-7470").split("-").map(Number);
const SS=require("../tools/selector_static.js");
const RE={rd:/^R([0-6]):([0-9a-f]{2})@([0-9]+)$/, rw:/^I([0-6]):(ph\$[0-9a-f]+|na):([0-9a-f]{2})>([0-9a-f]{2})@([0-9]+)$/,
  K:/^K([0-6]):([0-9a-f]{4})@([0-9]+)$/, T:/^T([0-6]):([XY][+-]):([0-9a-f]{4}):(-?[0-9]+)@([0-9]+)$/};
const nm=(i7)=>{const mt=SS.motionTailOf(i7),r=SS.routineAt(SS.handlerEntry(i7));
  return "idx"+i7+"["+(r?r.name:"?")+"@"+"$"+SS.handlerEntry(i7).toString(16)+(mt?"/含尾:"+mt.kind:"/无尾")+"]";};
const ev=[];
for(const line of fs.readFileSync(file,"utf8").trim().split("\n")){ const r=JSON.parse(line);
  if(r.f<F0||r.f>F1) continue;
  for(const t of String(r.rd||"").split(";").filter(x=>x)){const m=RE.rd.exec(t); if(m&&+m[1]===SLOT) ev.push({f:r.f,n:+m[3],k:"派发",txt:nm(parseInt(m[2],16)&0x7f)+" 原字节="+m[2]});}
  for(const t of String(r.rw||"").split(";").filter(x=>x)){const m=RE.rw.exec(t); if(m&&+m[1]===SLOT) ev.push({f:r.f,n:+m[5],k:"改写",txt:m[2]+" "+m[3]+">"+m[4]});}
  for(const t of String(r.mev||"").split(";").filter(x=>x)){let m=RE.K.exec(t);
    if(m&&+m[1]===SLOT){ev.push({f:r.f,n:+m[3],k:"内核",txt:"thd="+m[2]});continue;}
    m=RE.T.exec(t); if(m&&+m[1]===SLOT) ev.push({f:r.f,n:+m[3],k:"写回",txt:m[2]+" thd="+m[3]+" Δ"+m[4]});}}
ev.sort((a,b)=>a.n-b.n);
for(const e of ev) console.log(`@${String(e.n).padStart(6)} f${e.f} ${e.k}  ${e.txt}`);
console.log(`合计 派发=${ev.filter(e=>e.k==="派发").length} 改写=${ev.filter(e=>e.k==="改写").length} 内核=${ev.filter(e=>e.k==="内核").length} 写回=${ev.filter(e=>e.k==="写回").length}`);
