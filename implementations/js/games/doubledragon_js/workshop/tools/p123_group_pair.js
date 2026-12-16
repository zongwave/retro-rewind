"use strict";
/* P5b123 离线配对器：从 p123 的逐笔事件流（row.i＝全局序号）量
 *   A) $03AD/$03AE 写手的邻接结构（站点配对／间隔）；
 *   B) 「同 resolve 成组写」判据：含 $03AD/$03AE 的 episode（同帧＋序号间隔≤GAP）
 *      里是否出现 $0359..$035F 步号格的写入、其站点是谁 —— 领域线 P5b117① 之争的逐笔读数；
 *   C) 反向：步号格写入的邻域里 AD 出现的频率（按站点）。
 * 零规则：只读数。用法: node tools/p123_group_pair.js --in=<events.jsonl> [--gap=8] [--out=]
 */
const fs=require("fs");
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const GAP=parseInt(arg("gap","8"),10);
const rows=fs.readFileSync(arg("in"), "utf8").split("\n").filter(Boolean).map(l=>JSON.parse(l));
const isAD=(r)=>r.addr==="$03ad"||r.addr==="$03ae";
const isStep=(r)=>r.addr>="$0359"&&r.addr<="$035f";
const OUT={schema:"dd2-p5b123-group-pair/v1",gap:GAP,rows:rows.length};
/* A：AD 邻接 */
const adIdx=rows.map((r,i)=>isAD(r)?i:-1).filter(i=>i>=0);
const adj={},gaps={};
for(let k=1;k<adIdx.length;k++){ const a=rows[adIdx[k-1]],b=rows[adIdx[k]];
  if(a.f===b.f&&b.i-a.i<=GAP){ const key=a.ip+"→"+b.ip; adj[key]=(adj[key]||0)+1; const g=b.i-a.i; gaps[g]=(gaps[g]||0)+1; } }
OUT.ad_pairs_same_frame_within_gap=Object.entries(adj).sort((a,b)=>b[1]-a[1]).slice(0,12);
OUT.ad_seq_gap_hist=gaps;
/* B：episode＝以每笔 AD 写为种子，向两侧扩展到序号间隔>GAP 或跨帧为止 */
function episode(seedIdx){ let a=seedIdx,b=seedIdx;
  while(a>0&&rows[a-1].f===rows[a].f&&rows[a].i-rows[a-1].i<=GAP)a--;
  while(b<rows.length-1&&rows[b+1].f===rows[b].f&&rows[b+1].i-rows[b].i<=GAP)b++;
  return [a,b]; }
const seen=new Set(); let eps=0, epsWithStep=0; const stepSites={}, adSites={};
const samples=[];
for(const si of adIdx){ const [a,b]=episode(si); const key=a+":"+b; if(seen.has(key))continue; seen.add(key); eps++;
  const seg=rows.slice(a,b+1);
  const st=seg.filter(isStep);
  for(const r of seg.filter(isAD)) adSites[r.ip+" "+r.txt]=(adSites[r.ip+" "+r.txt]||0)+1;
  if(st.length){ epsWithStep++;
    for(const r of st) stepSites[r.ip+" "+r.txt+" ["+r.rout+"]"]=(stepSites[r.ip+" "+r.txt+" ["+r.rout+"]"]||0)+1;
    if(samples.length<12) samples.push({f:rows[a].f,len:seg.length,ad:seg.filter(isAD).map(r=>r.ip+":"+r.pre+"->"+r.post),step:st.map(r=>r.cell+"@"+r.ip+":"+r.pre+"->"+r.post)});
  } }
OUT.episodes=eps; OUT.episodes_with_step_writes=epsWithStep;
OUT.ad_sites_in_episodes=adSites; OUT.step_sites_inside_ad_episodes=stepSites; OUT.episode_samples=samples;
/* C：反向——每笔步号写的 ±GAP 序号邻域里有无 AD */
const rev={},revAdj={};
for(let i=0;i<rows.length;i++){ if(!isStep(rows[i]))continue;
  const key=rows[i].ip+" "+rows[i].txt+" ["+rows[i].rout+"]";
  rev[key]=rev[key]||{n:0,withAD:0,adIps:{}}; rev[key].n++;
  let has=false;
  for(let j=i-1;j>=0&&rows[i].i-rows[j].i<=GAP;j--) if(isAD(rows[j])){has=true; rev[key].adIps[rows[j].ip]=(rev[key].adIps[rows[j].ip]||0)+1;}
  for(let j=i+1;j<rows.length&&rows[j].i-rows[i].i<=GAP;j++) if(isAD(rows[j])){has=true; rev[key].adIps[rows[j].ip]=(rev[key].adIps[rows[j].ip]||0)+1;}
  if(has)rev[key].withAD++; }
OUT.step_write_neighbourhood=rev;
/* D：引擎剔除后的严格邻接（回应"episode 被引擎高频写糊掉"的读法陷阱）
 *    引擎站＝本带 AD 写笔数最大的 2 个站；对其余写手量"到最近 AD 写（任意站）的序号距离"。 */
const EN=new Map(); for(const r of rows) if(isAD(r)) EN.set(r.ip,(EN.get(r.ip)||0)+1);
const engine=new Set([...EN.entries()].sort((a,b)=>b[1]-a[1]).slice(0,2).map(e=>e[0]));
const adI=rows.map((r,i)=>isAD(r)?i:-1).filter(i=>i>=0).filter(i=>!engine.has(rows[i].ip));
const engineI=rows.map((r,i)=>isAD(r)?i:-1).filter(i=>i>=0).filter(i=>engine.has(rows[i].ip));
function nearestDist(i,pool){ let lo=0,hi=pool.length;
  while(lo<hi){ const mid=(lo+hi)>>1; if(pool[mid]<i)lo=mid+1; else hi=mid; }
  let best=Infinity;
  if(lo<pool.length)best=Math.min(best,Math.abs(rows[pool[lo]].i-rows[i].i));
  if(lo>0)best=Math.min(best,Math.abs(rows[pool[lo-1]].i-rows[i].i));
  return best; }
const dist={},distHist={};
for(let i=0;i<rows.length;i++){ const r=rows[i];
  if(!(isStep(r)||(isAD(r)&&!engine.has(r.ip)))) continue;
  const k=r.ip+" "+r.txt+" ["+r.rout+"]"+(isAD(r)?"":(" cell="+r.cell));
  const d=nearestDist(i,engineI);
  dist[k]=dist[k]||{n:0,min:Infinity,hist:{}}; dist[k].n++; dist[k].min=Math.min(dist[k].min,d);
  const bkt=d<=1?"<=1":d<=4?"2-4":d<=16?"5-16":d<=64?"17-64":"65+";
  dist[k].hist[bkt]=(dist[k].hist[bkt]||0)+1; distHist[bkt]=(distHist[bkt]||0)+1; }
/* 非引擎 AD 站互相的邻接（跨站成对证据） */
const crossAdj={};
for(let k=1;k<adI.length;k++){ const a=rows[adI[k-1]],b=rows[adI[k]];
  if(a.ip===b.ip)continue; const d=b.i-a.i;
  if(d<=64){ const key=a.ip+" ↔ "+b.ip; crossAdj[key]=(crossAdj[key]||0)+1; } }
OUT.engine_sites=[...engine].map(ip=>ip+" n="+(EN.get(ip)||0));
OUT.non_engine_writer_nearest_engine_dist=dist; OUT.nearest_dist_hist_all=distHist;
OUT.non_engine_ad_cross_adjacency_64=crossAdj;
fs.writeFileSync(arg("out","/tmp/p123_pair.json"),JSON.stringify(OUT,null,1));
console.log(JSON.stringify({rows:rows.length,episodes:eps,episodes_with_step_writes:epsWithStep,
  ad_pairs:Object.keys(adj).length,gap_hist:gaps,step_sites_in_eps:Object.keys(stepSites).length},null,1));
