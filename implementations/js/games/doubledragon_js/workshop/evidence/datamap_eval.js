"use strict";
// b170 评审：合并总线级数据读直方图，对 17 个 HOLD 冷块检查
// 块体字节 + 左右边界带 是否被运行时当作数据读过。
const fs=require("fs"),path=require("path");
const L=require("/tmp/v60/b164work/lib_b159.js");
const N=1<<17, hist=new Float64Array(N);
const dir="/tmp/v60/sweep";
const bins=fs.readdirSync(dir).filter(f=>/^dm_.*\.bin$/.test(f)).sort();
let nbin=0;
for(const f of bins){
  const b=fs.readFileSync(path.join(dir,f));
  const g=new Float64Array(b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength));
  for(let i=0;i<N&&i<g.length;i++)hist[i]+=g[i];
  nbin++;
}
let tot=0,dist=0,rom=0,romDist=new Set();
for(let i=0;i<N;i++)if(hist[i]){tot+=hist[i];dist++;if(i>=0x8000){rom+=hist[i];romDist.add(i);}}
console.log("bins",nbin,"total-reads",Math.round(tot),"distinct-all",dist,"distinct-ROM",romDist.size);
// sanity：已知热数据窗应有读——TBL-1120 phys$1120 (b158 先例窗)
console.log("sanity TBL-1120[1120,1148) reads:",(()=>{let s=0;for(let i=0x1120;i<0x1148;i++)s+=hist[i];return Math.round(s);})());
const cold=fs.readFileSync("/tmp/final_debt_cold.txt","utf8").trim().split(/\s+/).map(s=>parseInt(s,16)).sort((a,b)=>a-b);
const bs=L.blockStarts; // sorted
function nextStart(v){let lo=0,hi=bs.length;while(lo<hi){const mid=(lo+hi)>>1;if(bs[mid]<=v)lo=mid+1;else hi=mid;}return bs[lo];}
let anyHit=false;
for(const v of cold){
  const end=Math.min(nextStart(v),v+256);
  const lo=Math.max(0,v-8),hi=Math.min(N,end+8);
  const hits=[];
  for(let i=lo;i<hi;i++)if(hist[i]>0)hits.push(`${i.toString(16)}:${Math.round(hist[i])}${i>=v&&i<end?"[BODY]":i<v?"[L-marg]":"[R-marg]"}`);
  let body=0;for(let i=v;i<end;i++)body+=hist[i];
  console.log(`cold ${v.toString(16)} win[${v.toString(16)},${end.toString(16)}) bodyreads=${Math.round(body)} ${hits.length?"HITS "+hits.join(" "):"clean(±8)"}`);
  if(hits.length)anyHit=true;
}
console.log(anyHit?"==> 有运行时数据读命中，需逐块评审":"==> 17 块块体+边界 ±8B 全部零数据读命中");
