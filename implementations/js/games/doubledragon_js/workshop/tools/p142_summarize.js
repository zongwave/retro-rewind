"use strict";
/* P5b142 —— stage_gate 输入侧分析器（读 p142_gate_inputs.js 的 jsonl，离线，不执行机器）。
 * 产出（stdout markdown＋可选 --json 全量）：
 *  A. 计数账：gate/gate2/ring/g8048/g802f/g803c/chain；gate−gate2＝BMI $8062 取支数。
 *  B. 深度直方（在 gate2 行＝判定时刻本体上算）：
 *     d1 c1!=#$11 ｜d2 c1==11∧$3e bit7=0｜d3 前两合∧($4c&$c0)!=$c0｜d4 前三合∧$0420!=0
 *     ｜d5 全合∧$0643<$0F（置 e8bit0→inc→rts 不扫）｜d6 全合∧$0643>=$0F（清 bit0→条件道）
 *     ＋每带最深样本 ≤5 行全文。
 *  C. $a073 盲区腿：同(f,lap)的 gate2↔ring 判据四格逐值核对（不等＝$a073 动了判据格＝读数，非错误）。
 *  D. W3e/W4c/W0420/W0643 事件账：站(ph)直方、值迁移(pre→post)集合、★观测写站 ⊆ 静态候选 postPh ∪
 *     已册间接站（boot memset ph$1fd7d/ph$1fd7b 系）核对，越集者点名。
 *  E. frame 行列值域（逐带）＋$E0 bit4 在 gate2 序列上的翻转次数＋$04a5 逐圈差分直方。
 * --expect 文件＝钉死的 BASE 读数；任何漂移⇒退出码 1（电池牙）。
 * 用法: node tools/p142_summarize.js --in tag=jsonl[...] [--expect e.json] [--json out.json] [--mutate 名] */
const fs=require("fs");
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const inList=arg("--in","").split(",").filter(Boolean);
const MUTES=new Set((arg("--mutate","")||"").split(",").filter(Boolean));
/* 突变开关只作用于分析器输入侧（读后、算前），机器与量具字节不动：
   drop_gate2＝删全部 gate2 行；c1_plain＝把每带首条 gate2 的 gc1 改成 $02；
   ring_skew＝把与首条 gate2 同(f,lap)的 ring 行 gc1 改动；w_ph_unlisted＝把首个 W3e 的 ph 挪出候选集；
   绿控 g_a04a5/g_scan_d0＝只动不被任何检查消费的字段（见下），BASE 应照旧绿。*/
const STC=JSON.parse(fs.readFileSync(arg("--static","evidence/p5b142_static_wshapes.json"),"utf8"));
const POST=new Set();for(const k of Object.keys(STC.exact))for(const r of STC.exact[k])POST.add(r.postPh);
for(const k of Object.keys(STC.indexed))for(const r of STC.indexed[k])POST.add(r.postPh);
for(const k of Object.keys(STC.indexedWrapOnly))for(const r of STC.indexedWrapOnly[k])POST.add(r.postPh);
/* 已册间接写站：七站全为 `91 04`＝STA ($04),Y＝2 字节（现算复核）⇒ bus.write 口径 ph＝站址+2。
   勘正：p141 前稿按 +3 记账系 3 字节惯性；观测带内仅 ph$1fd7d（boot memset）出现，+3 值从未命中任何观测。*/
const INDIRECT_BOOKED=new Set([0x1fd7b,0x18e7c,0x19523,0x1d745,0x1e24b,0x1e25d,0x1ee91].map(x=>x+2));
const bands=[];
for(const spec of inList){ const i=spec.indexOf("="); bands.push({tag:spec.slice(0,i),file:spec.slice(i+1)}); }
function depth(g){ if(g.gc1!==0x11)return 1; if(!(g.g3e&0x80))return 2;
  if((g.g4c&0xc0)!==0xc0)return 3; if(g.g0420!==0)return 4; return g.g0643<0x0f?5:6; }
const rep={bands:[],viol:[]};
for(const b of bands){
  const rows=[];for(const line of fs.readFileSync(b.file,"utf8").split("\n")){ if(!line)continue;
    let o;try{o=JSON.parse(line);}catch(e){rep.viol.push(b.tag+":unparsable");continue;}
    if(MUTES.has("drop_gate2")&&o.t==="gate2")continue; rows.push(o);}
  if(MUTES.has("c1_plain")){const g=rows.find(r=>r.t==="gate2"); if(g)g.gc1=0x02;}
  if(MUTES.has("ring_skew")){const g=rows.find(r=>r.t==="gate2"); if(g){const k=rows.find(r=>r.t==="ring"&&r.f===g.f&&r.lap===g.lap); if(k)k.gc1=(g.gc1+1)&0xff;}}
  if(MUTES.has("w_ph_unlisted")){const w=rows.find(r=>r.t==="W3e"); if(w)w.ph=0x2ffff;}
  /* 绿控突变＝只动分析器不消费的字段，BASE 必须照旧绿（证明红格不是空转）：
     g_a04a5＝首条 gate2 行 g04a5+1（深度/a073 四格/计数均不读该字段）；
     g_scan_d0＝首条 ring 行 g0643+1（ring 行只有 gc1/g3e/g4c/g0420 进 a073 核对，g0643 不被消费）。*/
  if(MUTES.has("g_a04a5")){const g=rows.find(r=>r.t==="gate2"); if(g)g.g04a5=(g.g04a5+1)&0xffff;}
  if(MUTES.has("g_scan_d0")){const g=rows.find(r=>r.t==="ring"); if(g)g.g0643=(g.g0643+1)&0xff;}
  const R={tag:b.tag};
  const C=t=>rows.filter(r=>r.t===t);
  R.counts={};for(const t of ["chain","gate","gate2","ring","g8048","g802f","g803c","Wc1","W3e","W4c","W0420","W0643"])
    R.counts[t]=rows.reduce((a,r)=>a+(r.t===t?1:0),0);
  R.gate_bmi_taken=R.counts.gate-R.counts.gate2;
  /* B 深度 */
  const hist={};const deepest=[];
  for(const g of C("gate2")){const d=depth(g);hist[d]=(hist[d]||0)+1;}
  const maxd=Math.max(...Object.keys(hist).map(Number),0);
  R.depthHist=hist;R.maxDepth=maxd;
  for(const g of C("gate2")) if(depth(g)===maxd&&deepest.length<5)
    deepest.push({f:g.f,lap:g.lap,gc1:g.gc1,g3e:g.g3e,g4c:g.g4c,g0420:g.g0420,g0643:g.g0643,gE8:g.gE8,gE0:g.gE0,boot:g.boot});
  R.deepest=deepest;
  /* C $a073 腿：gate2↔ring 同(f,lap) 四格核对 */
  const rimap=new Map();for(const r of C("ring"))rimap.set(r.f+":"+r.lap,r);
  let mm=0,cmp=0;const mmEx=[];
  for(const g of C("gate2")){const r=rimap.get(g.f+":"+g.lap); if(!r)continue; cmp++;
    for(const k of ["gc1","g3e","g4c","g0420"]) if(r[k]!==g[k]){mm++; if(mmEx.length<4)mmEx.push({f:g.f,lap:g.lap,k,gate2:g[k],ring:r[k]}); break;}}
  R.a073={compared:cmp,mismatch:mm,mismatchEx:mmEx};
  /* D W* 账 */
  R.w={};
  for(const t of ["Wc1","W3e","W4c","W0420","W0643"]){
    const ws=C(t);const st={};const mig=new Set();const unlisted={};
    for(const w of ws){const ph=typeof w.ph==="string"?parseInt(w.ph,16):w.ph;
      st[ph]=(st[ph]||0)+1;mig.add(w.pre+"→"+w.post);
      if(!POST.has(ph)&&!INDIRECT_BOOKED.has(ph)){
        const kk="ph$"+ph.toString(16);unlisted[kk]=(unlisted[kk]||0)+1;}}
    R.w[t]={n:ws.length,sites:st,migrations:[...mig].sort(),unlisted};
  }
  /* E frame 值域 + E0 bit4 + 04a5 */
  const fr=C("frame");
  const dom=k=>[...new Set(fr.map(r=>r[k]))].sort((a,b)=>a-b);
  R.frameDom={c1:dom("c1"),e3:dom("e3"),c4:dom("c4"),g20:dom("g20"),g43:dom("g43")};
  const g2=C("gate2");let flips=0;for(let i=1;i<g2.length;i++)if((g2[i].gE0&0x10)!==(g2[i-1].gE0&0x10))flips++;
  R.e0bit4={values:[...new Set(g2.map(g=>g.gE0&0x10))],flips};
  const dh={};for(let i=1;i<g2.length;i++){const d=(g2[i].g04a5-g2[i-1].g04a5)&0xffff;dh[d]=(dh[d]||0)+1;}
  R.a04a5diff=dh;
  rep.bands.push(R);
}
const JOUT=arg("--json","");if(JOUT)fs.writeFileSync(JOUT,JSON.stringify(rep,null,1));
if(arg("--expect","")){
  const E=JSON.parse(fs.readFileSync(arg("--expect"),"utf8"));
  for(const eb of E.bands){const rb=rep.bands.find(x=>x.tag===eb.tag); if(!rb){rep.viol.push(eb.tag+":band_missing");continue;}
    for(const [k,v] of Object.entries(eb.counts||{})) if(rb.counts[k]!==v)rep.viol.push(`${eb.tag}:count ${k} ${rb.counts[k]}!=${v}`);
    if(rb.maxDepth!==eb.maxDepth)rep.viol.push(`${eb.tag}:maxDepth ${rb.maxDepth}!=${eb.maxDepth}`);
    for(const [k,v] of Object.entries(eb.depthHist||{})) if((rb.depthHist[k]||0)!==v)rep.viol.push(`${eb.tag}:depth ${k} ${rb.depthHist[k]||0}!=${v}`);
    if(rb.a073.mismatch!==eb.a073_mismatch)rep.viol.push(`${eb.tag}:a073_mismatch ${rb.a073.mismatch}!=${eb.a073_mismatch}`);
    if(eb.require_depth2){const has=rb.depthHist[2]||rb.depthHist[3]||rb.depthHist[4]||rb.depthHist[5]||rb.depthHist[6];
      if(!has)rep.viol.push(`${eb.tag}:require_depth>=2_witness_missing`);}
    if(eb.w_unlisted_zero!==false)for(const t of Object.keys(rb.w)) if(Object.keys(rb.w[t].unlisted).length)
      rep.viol.push(`${eb.tag}:W ${t} unlisted sites ${Object.keys(rb.w[t].unlisted).join(",")}`);}
}
console.log(JSON.stringify(rep));
if(rep.viol.length){console.error("VIOL:\n  "+rep.viol.join("\n  "));process.exit(1);}
