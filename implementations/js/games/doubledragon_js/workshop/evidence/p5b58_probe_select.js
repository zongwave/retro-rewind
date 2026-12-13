"use strict";
/* P5b58 探索探针：$43,x 索引选择的正反样本账（只读 v6 golden＋ROM，不跑机器）
 * 用法: node evidence/p5b58_probe_select.js <v6 golden> [--label 名] */
const fs=require("fs");
const SS=require("../tools/selector_static.js");
const argv=process.argv.slice(2);
const file=argv.find(a=>!a.startsWith("--")&&fs.existsSync(a));
if(!file) throw new Error("缺 golden 文件");
const LABEL=argv.includes("--label")?argv[argv.indexOf("--label")+1]:file;
const KEYF=["mev","rd","we","rw"];
let rows=fs.readFileSync(file,"utf8").trim().split("\n").map(l=>JSON.parse(l));
for(const r of rows) for(const k of KEYF) if(r[k]===undefined) throw new Error("不是 v6 golden：f"+r.f+" 缺 "+k);
const RErw=/^I([0-6]):(ph\$[0-9a-f]{5}|na):([0-9a-f]{2})>([0-9a-f]{2})@([0-9]+)$/;
const RErd=/^R([0-6]):([0-9a-f]{2})@([0-9]+)$/;
const rw=[],rd=[];
for(const r of rows){
  for(const t of String(r.rw||"").split(";").filter(x=>x)){ const m=RErw.exec(t); if(!m) throw new Error("rw 解析失败 "+t);
    rw.push({f:r.f,slot:+m[1],w:m[2],pre:parseInt(m[3],16),post:parseInt(m[4],16),ord:+m[5]}); }
  for(const t of String(r.rd||"").split(";").filter(x=>x)){ const m=RErd.exec(t); if(!m) throw new Error("rd 解析失败 "+t);
    rd.push({f:r.f,slot:+m[1],v:parseInt(m[2],16),ord:+m[3]}); } }
const tail=(idx)=>{ const mt=SS.motionTailOf(idx&0x7f); return mt?("尾:"+mt.kind):"无尾"; };
const host=(w)=>{ if(w==="na")return "na"; const ph=parseInt(w.slice(3),16); const r=SS.routineAt(ph);
  return r?r.name:"未归属"; };
console.log("["+LABEL+"] 帧 "+rows.length+"  rw="+rw.length+"  rd="+rd.length);
/* 1) 写手账：每站计数 × post 尾类 */
const byW=new Map();
for(const e of rw){ const k=e.w; if(!byW.has(k))byW.set(k,{n:0,posts:new Map(),hosts:new Set()});
  const o=byW.get(k); o.n++; const pk=e.post.toString(16).padStart(2,"0")+"|"+tail(e.post);
  o.posts.set(pk,(o.posts.get(pk)||0)+1); o.hosts.add(host(e.w)); }
const wl=[...byW.entries()].sort((a,b)=>b[1].n-a[1].n);
console.log("写手站数 "+wl.length+"（含 na "+(byW.has("na")?byW.get("na").n:0)+"）");
for(const [w,o] of wl) console.log("  "+w+"  n="+String(o.n).padStart(5)+"  host="+[...o.hosts].join(",")+"  post: "+
  [...o.posts.entries()].sort((a,b)=>b[1]-a[1]).slice(0,6).map(([k,v])=>k+"×"+v).join(" ")+(o.posts.size>6?" …共"+o.posts.size+"种":""));
/* 2) 写而不派：同槽下一笔 rw 之前没有任何 rd */
const bySlot=new Map();
for(const e of rw){ const a=bySlot.get(e.slot)||[]; a.push(e); bySlot.get(e.slot)||bySlot.set(e.slot,a); }
for(const e of rd){ const a=bySlot.get(e.slot)||[]; a.push(e); bySlot.get(e.slot)||bySlot.set(e.slot,a); }
let dead=0, deadBy=new Map(), dispatched=0, firstMismatch=0;
for(const [s,arr] of bySlot){ arr.sort((x,y)=>x.ord-y.ord);
  for(let i=0;i<arr.length;i++){ const e=arr[i]; if(e.v!==undefined)continue;
    let seen=null;
    for(let j=i+1;j<arr.length;j++){ const n=arr[j];
      if(n.v!==undefined){ seen=n; break; }        // 下一笔 rw 先到＝写而不派
      }
    if(seen===null){ dead++; deadBy.set(e.w,(deadBy.get(e.w)||0)+1); }
    else if(seen.ord>e.ord && arr.slice(i,arr.indexOf(seen)).some(x=>x.v!==undefined)){
      const first=arr.slice(i,arr.indexOf(seen)).find(x=>x.v!==undefined);
      dispatched++;
      if((first.v&0x7f)!==(e.post&0x7f)) firstMismatch++;
    } else { dispatched++;
      const nxt=arr.slice(i+1).find(x=>x.v!==undefined);
      if(!nxt||(nxt.v&0x7f)!==(e.post&0x7f)) firstMismatch++; } } }
console.log("rw 之后先遇到 rd 的 "+dispatched+" 笔里首个 rd 的低 7 位≠写入低 7 位："+firstMismatch);
console.log("写而不派（同槽下一笔 rw 先于任何 rd）："+dead+"  按站： "+
  [...deadBy.entries()].sort((a,b)=>b[1]-a[1]).map(([k,v])=>k+"×"+v).join(" "));
/* 3) idx37 复位链：每笔 idx37 派发之后的第一笔同槽 rw */
const rd37=rd.filter(e=>(e.v&0x7f)===37);
console.log("idx37 派发 "+rd37.length+" 笔");
const follow=new Map();
for(const e of rd37){ const a=(bySlot.get(e.slot)||[]).filter(x=>x.v===undefined&&x.ord>e.ord).sort((x,y)=>x.ord-y.ord)[0];
  const k=(a?a.w:"无后续rw")+"→"+(a?a.post.toString(16).padStart(2,"0"):"-")+"["+host(a?a.w:"")+"]";
  follow.set(k,(follow.get(k)||0)+1); }
for(const [k,v] of [...follow.entries()].sort((a,b)=>b[1]-a[1])) console.log("   后续第一笔 rw: "+k+" ×"+v);
/* 4) $7f 写手 + 它们之后是否恒派发 idx127 */
const w7f=rw.filter(e=>e.post===0x7f);
console.log("写 $7f 的 rw "+w7f.length+" 笔  站： "+[...w7f.reduce((m,e)=>m.set(e.w,(m.get(e.w)||0)+1),new Map()).entries()].sort((a,b)=>b[1]-a[1]).map(([k,v])=>k+"×"+v).join(" "));
/* 5) 每个含尾索引由哪些站写入（选择账主体） */
const byIdx=new Map();
for(const e of rw){ const i=e.post&0x7f; if(!SS.motionTailOf(i))continue; const k=i+"["+tail(e.post)+"]";
  const a=byIdx.get(k)||new Map(); a.set(e.w,(a.get(e.w)||0)+1); byIdx.set(k,a); }
console.log("含尾索引的写手集合（索引←站）：");
for(const [k,m] of [...byIdx.entries()].sort((a,b)=>(+a[0])- (+b[0])))
  console.log("  "+k+" ← "+[...m.entries()].sort((x,y)=>y[1]-x[1]).map(([w,v])=>w+"/"+host(w)+"×"+v).join(" "));
