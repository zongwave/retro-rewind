/* P5b55 逐条样本探针（只读 v6 golden）：C23 无对照的 K／C21 夹中间的 rd／C24a 夹中间的 K。
 * 用法: node evidence/p5b55_probe.js tapes/trace_play1_v6.jsonl > evidence/p5b55_ordinal_probes.txt */
"use strict";
const fs=require("fs");
const file=process.argv[2];
const KEYF=["mev","rd","we","rw"];
const RE={rd:/^R([0-6]):([0-9a-f]{2})@([0-9]+)$/,
  we:/^W([0-6]):(ph\$[0-9a-f]+|na):([0-9a-f]{2})>([0-9a-f]{2})@([0-9]+)$/,
  rw:/^I([0-6]):(ph\$[0-9a-f]+|na):([0-9a-f]{2})>([0-9a-f]{2})@([0-9]+)$/,
  K:/^K([0-6]):([0-9a-f]{4})@([0-9]+)$/, T:/^T([0-6]):([XY][+-]):([0-9a-f]{4}):(-?[0-9]+)@([0-9]+)$/};
const raw={rd:[],we:[],rw:[],K:[]};
const rows=fs.readFileSync(file,"utf8").trim().split("\n").map(l=>JSON.parse(l));
for(const r of rows) for(const k of KEYF) for(const t of String(r[k]||"").split(";").filter(x=>x)){
  let kind=k,m=null;
  if(k==="mev"){ m=RE.K.exec(t); if(m) kind="K"; else { m=RE.T.exec(t); if(m) kind="T"; } }
  else m=RE[k].exec(t);
  if(!m) continue;
  if(kind==="rd") raw.rd.push({f:r.f,slot:+m[1],b:m[2],ord:+m[3]});
  else if(kind==="we") raw.we.push({f:r.f,slot:+m[1],site:m[2],pre:m[3],post:m[4],ord:+m[5]});
  else if(kind==="rw") raw.rw.push({f:r.f,slot:+m[1],site:m[2],pre:m[3],post:m[4],ord:+m[5]});
  else if(kind==="K") raw.K.push({f:r.f,slot:+m[1],thd:m[2],ord:+m[3]}); }
const rdPerFrame=new Map(), kPerFrame=new Map();
for(const e of raw.rd) rdPerFrame.set(e.f,(rdPerFrame.get(e.f)||0)+1);
for(const e of raw.K) kPerFrame.set(e.f,(kPerFrame.get(e.f)||0)+1);
const B=(k,list)=>{const m=new Map();for(const e of list){const key=e.f+"|"+e.slot;const a=m.get(key)||[];a.push(e);m.set(key,a);}return m;};
const bRd=B("rd",raw.rd), bRw=B("rw",raw.rw);
console.log("== C23 无对照的 K（同帧同槽无 rd）==");
let n=0;
for(const e of raw.K){ const k=e.f+"|"+e.slot;
  if((bRd.get(k)||[]).length) continue; n++;
  const prev=(bRd.get((e.f-1)+"|"+e.slot)||[]).length, next=(bRd.get((e.f+1)+"|"+e.slot)||[]).length;
  const kRw=(bRw.get(k)||[]);
  console.log(`  #${n} f${e.f} s${e.slot} K@${e.ord} thd=${e.thd} rd(f-1)=${prev} rd(f+1)=${next} rw(同帧同槽)=${kRw.length}${kRw.length?" ords="+kRw.map(x=>x.ord).join(","):""} rd帧内总笔=${rdPerFrame.get(e.f)||0} K帧内总笔=${kPerFrame.get(e.f)||0}`);
}
console.log("  合计",n);
console.log("== C21 夹中间的 rd（同帧同槽 rw 有的早于它有的晚于它）==");
let m2=0;
for(const e of raw.rd){ const k=e.f+"|"+e.slot; const o=(bRw.get(k)||[]);
  if(!o.length) continue; const lo=Math.min(...o.map(x=>x.ord)), hi=Math.max(...o.map(x=>x.ord));
  if(e.ord>=lo&&e.ord<=hi){ m2++;
    console.log(`  #${m2} f${e.f} s${e.slot} rd=${e.b}@${e.ord} rw: `+o.map(x=>`${x.site}:${x.pre}>${x.post}@${x.ord}`).join(" ")); } }
console.log("  合计",m2);
console.log("== K vs rw 夹中间 6 例 ==");
let m3=0;
for(const e of raw.K){ const k=e.f+"|"+e.slot; const o=(bRw.get(k)||[]);
  if(!o.length) continue; const lo=Math.min(...o.map(x=>x.ord)), hi=Math.max(...o.map(x=>x.ord));
  if(e.ord>=lo&&e.ord<=hi){ m3++;
    console.log(`  #${m3} f${e.f} s${e.slot} K(${e.thd})@${e.ord} rw: `+o.map(x=>`${x.site}:${x.pre}>${x.post}@${x.ord}`).join(" ")); } }
console.log("  合计",m3);
