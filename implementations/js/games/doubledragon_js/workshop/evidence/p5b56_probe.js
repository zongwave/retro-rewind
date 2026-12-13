/* P5b56 跨带探针（只读 v6 golden）：把「跨带才暴露」的四类样本逐条列出来。
 *   A 派发晚于本帧同槽全部改写（带 0/1 为 0，带 2/3 各 3）
 *   B 夹中间派发的下一笔改写不是 0→1 置位（带 2 有 3 例 ph$08a5a 25>00）
 *   C 夹中间派发的下一笔改写越出 P5b52 三站集合
 *   D 内核调用的邻帧对照（派发在上一帧桶）
 * 用法: node evidence/p5b56_probe.js <v6 jsonl> [--from 帧] [--max N] */
"use strict";
const fs=require("fs");
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const file=argv.filter((x,i)=>!x.startsWith("--")&&(i===0||argv[i-1]!=="--from"&&argv[i-1]!=="--max"))[0];
const FROM=+arg("--from","3227"), MAX=+arg("--max","12");
const SETS=new Set(["ph$0a02a","ph$081d7","ph$08d99"]); const bit=(h)=>(parseInt(h,16)>>7)&1;
const RE={rd:/^R([0-6]):([0-9a-f]{2})@([0-9]+)$/,
  rw:/^I([0-6]):(ph\$[0-9a-f]+|na):([0-9a-f]{2})>([0-9a-f]{2})@([0-9]+)$/,
  K:/^K([0-6]):([0-9a-f]{4})@([0-9]+)$/};
const raw={rd:[],rw:[],K:[]};
for(const line of fs.readFileSync(file,"utf8").trim().split("\n")){
  const r=JSON.parse(line); if(r.f<FROM) continue;
  for(const t of String(r.rd||"").split(";").filter(x=>x)){ const m=RE.rd.exec(t); if(m) raw.rd.push({f:r.f,slot:+m[1],b:m[2],ord:+m[3]}); }
  for(const t of String(r.rw||"").split(";").filter(x=>x)){ const m=RE.rw.exec(t); if(m) raw.rw.push({f:r.f,slot:+m[1],site:m[2],pre:m[3],post:m[4],ord:+m[5]}); }
  for(const t of String(r.mev||"").split(";").filter(x=>x)){ const m=RE.K.exec(t); if(m) raw.K.push({f:r.f,slot:+m[1],thd:m[2],ord:+m[3]}); } }
const grp=(list)=>{const m=new Map();for(const e of list){const k=e.f+"|"+e.slot;const a=m.get(k)||[];a.push(e);m.set(k,a);}return m;};
const bRw=grp(raw.rw), bRd=grp(raw.rd);
const fmt=(o)=>o.map(x=>`${x.site}:${x.pre}>${x.post}@${x.ord}`).join(" ");
function head(t,arr){ console.log(`== ${t} 合计=${arr.length}（列前 ${Math.min(MAX,arr.length)}）`); }
const A=[],B=[],C=[],D=[];
for(const e of raw.rd){ const o=(bRw.get(e.f+"|"+e.slot)||[]).slice().sort((a,b)=>a.ord-b.ord);
  if(!o.length) continue;
  if(e.ord>o[o.length-1].ord) A.push(`f${e.f}s${e.slot} rd=${e.b}@${e.ord} 写序列 ${fmt(o)}`);
  const nx=o.filter(x=>x.ord>e.ord)[0], pv=o.filter(x=>x.ord<e.ord).pop();
  if(nx&&pv){ if(!(bit(pv.post)===0&&bit(nx.post)===1)) B.push(`f${e.f}s${e.slot} rd=${e.b}@${e.ord} 上一笔 ${pv.site}:${pv.pre}>${pv.post} 下一笔 ${nx.site}:${nx.pre}>${nx.post}`);
    if(!SETS.has(nx.site)) C.push(`f${e.f}s${e.slot} 下一笔 ${nx.site}:${nx.pre}>${nx.post}`); } }
for(const e of raw.K){ if((bRd.get(e.f+"|"+e.slot)||[]).length) continue;
  const nb=bRd.get((e.f-1)+"|"+e.slot)||[];
  D.push(`f${e.f}s${e.slot} K(${e.thd})@${e.ord} 上一帧同槽派发 ${nb.length?fmtRd(nb):"无"}（本帧同槽派发 0 笔）`); }
function fmtRd(a){ return a.map(x=>`R${x.slot}:${x.b}@${x.ord}`).join(" "); }
for(const [t,arr] of [["A 派发晚于本帧同槽全部改写",A],["B 夹中间派发的下一笔不是 0→1 置位",B],
                      ["C 夹中间派发的下一笔越出三站集合",C],["D 内核调用的邻帧对照",D]]){
  head(t,arr); arr.slice(0,MAX).forEach((x,i)=>console.log(`  #${i+1} ${x}`)); }
