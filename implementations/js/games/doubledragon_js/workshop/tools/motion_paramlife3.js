"use strict";
/* P5b137 分析器 = motion_paramlife2.js 的多 boot 版（p2 旧件一字不动），只吃 p137_paramlife_boot.js 事件流。
 * 与 v2 的差量（其余逐字相同）：
 *   · boot 事件闭合当前段（跨 boot 不串段；boot 帧到下一 scan 之间的写＝boot 初始化区，不归属任何旧段）；
 *   · 头部打印 boot 事件（帧/lap/第几次 boot）；[B] 的 "?" 站（boot 初始化写入）单列不进执行站数；
 *   · [G] 增打 boots 与 scan−7×ring 相位差（多 boot 带跨 boot 时该差值只作相位读数，不作恒等判词）。
 * 回答三个分开的问题，各自一张表，不合并成"运动状态机"：
 *   [A] 量具自证：每条参数写入的值来源预测是否逐例命中（不命中就是静态归属错的反证）。
 *   [B] 静态 57 站 vs 带内执行站：谁在执行、谁从没执行（幸存者偏差记账）。
 *   [C] 每 handler 的参数生命周期：装载支路(bit7=0)/维持支路(bit7=1)、体内写了什么、
 *       入口 d → 出口 d → 下一 tick 的 d、是否调内核、内核早返还是真算。
 *   [D] 参数流向：每个"内核消费"的 d 是**哪一个站的哪一次写**给的（装载者≠消费者就是跨 handler 传递）。
 *   [E] 非运动 handler 携带 d>0 的归属（P5b12 遗留的 158 例）。
 *   [F] $43,x bit7 生命周期：谁置位、谁清零、清零时低 7 位选择子是否同时改变。
 * 用法: node tools/motion_paramlife2.js /tmp/pl.jsonl [--win 3227-6000] */
const fs=require("fs"),path=require("path");
const ST=require("./paramlife_static.js");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const L=fs.readFileSync(argv[0],"utf8").trim().split("\n").map(JSON.parse);
const hx=v=>(v===undefined||v===null)?"-":("0x"+v.toString(16));
/* ── 事件流切段：以 scan 事件为界，一个 (lap,槽) 段 = 该槽从被扫描到下一槽被扫描 ───── */
const segs=[]; let cur=null; const BOOTS=[];
const openSeg=(f,lap,s)=>{ cur={f,lap,s,w:[],H:[],K:[],K0:0,arms:[],W43:[]}; segs.push(cur); };
const byLapSlot=new Map();
for(const e of L){
  if(e.t==="boot"){ BOOTS.push(e); cur=null; continue; }
  if(e.t==="scan"){ openSeg(e.f,e.lap,e.s); byLapSlot.set(e.lap+","+e.s,cur); cur.scanV=e.v; cur.dScan=e.d; continue; }
  if(!cur) continue;
  if(/^H\d+$/.test(e.t)){ cur.h=e.h; cur.b7=e.b7; cur.dIn=e.d; cur.stIn=e.st; cur.bf=e.bf; cur.H.push(e); }
  else if(e.t==="route"){ cur.dRoute=e.d; cur.hRoute=e.h; cur.b7Route=e.b7; }
  else if(e.t==="K"){ cur.K.push(e); }
  else if(e.t==="K0"){ cur.K0++; }
  else if(e.t[0]==="A"&&e.t.length===2){ cur.arms.push(e.t); }
  else if(e.t==="W"&&e.slot===cur.s){ cur.w.push(e); }
  else if(e.t==="W"&&e.slot!==cur.s){ (cur.xw=cur.xw||[]).push(e); }
  else if(e.t==="W43"&&e.slot===cur.s){ cur.W43.push(e); }
  else if(e.t==="chain"){ cur=null; }
}
for(const s of segs){ const nx=segs.find(t=>t.s===s.s&&t.lap>s.lap); s.dNext=nx?nx.dScan:null; }
/* ── [A] 量具自证 ──────────────────────────────────────────────────────────── */
const W=L.filter(e=>e.t==="W"), W43=L.filter(e=>e.t==="W43");
const byKind={}; for(const w of W){ const k=w.kind+"/"+(w.expr||"");
  (byKind[k]=byKind[k]||{n:0,ok:0,bad:0,aNePost:0,unknown:0}); const b=byKind[k];
  b.n++; if(w.ok===1)b.ok++; else if(w.ok===0)b.bad++; else b.unknown++; if(w.aNePost)b.aNePost++; }
if(BOOTS.length) console.log("★boot 事件（多 boot 带）："+BOOTS.map(b=>"f"+b.f+"/lap"+b.lap+"/boot#"+(b.b||"?")).join(" "));
console.log("[A] 量具自证：$0316,x 写入 "+W.length+" 条，按静态来源类分组（ok=预测值==实写值）");
for(const k in byKind) console.log("   "+k.padEnd(28)+" n="+String(byKind[k].n).padStart(4)
  +" ok="+byKind[k].ok+" 反例="+byKind[k].bad+" 不可预测="+byKind[k].unknown+" A≠写入值="+byKind[k].aNePost);
console.log("   写站归属率="+(W.filter(w=>w.site!=="?").length)+"/"+W.length
  +"  $43,x 写入="+W43.length+"  跨槽写入(写入槽≠当前扫描槽)="+(segs.reduce((a,s)=>a+((s.xw||[]).length),0)));
/* ── [B] 静态 vs 带内 ──────────────────────────────────────────────────────── */
const execSite=new Map(); for(const w of W) execSite.set(w.site,(execSite.get(w.site)||0)+1);
const never=ST.sites.filter(s=>!execSite.has("ph$"+s.ph.toString(16)));
const qn=execSite.has("?")?execSite.get("?"):0; if(execSite.has("?")) execSite.delete("?");
console.log("\n[B] 静态 $0316,X 写手指令="+ST.sites.length+" 站，带内执行="+execSite.size
  +" 站，带内从未执行="+never.length+" 站"+(qn?"（另有站未归属写入 "+qn+" 笔＝问号站，boot 初始化区单列，见 NEG/头部）":""));
console.log("   静态 callsK 的 handler="+Object.values(ST.handlerCallsK).filter(k=>k!=="none").length
  +"/128；带内出现过的 handler 入口="+new Set(segs.filter(s=>s.h!==undefined).map(s=>s.h)).size+" 个");
/* ── [C] 每 handler 生命周期表 ─────────────────────────────────────────────── */
const HH={};
for(const s of segs){ if(s.h===undefined) continue; const h=s.h;
  (HH[h]=HH[h]||{n:0,load:0,hold:0,K:0,K0:0,arms:0,dInPos:0,dOutPos:0,dNextKeep:0,dNextZero:0,
    w:{},dIn2out:{},zeroNextNoK:0,carriedK:0});
  const b=HH[h]; b.n++; b[s.b7?"hold":"load"]++;
  if(s.dIn>0)b.dInPos++;
  const lastW=s.w[s.w.length-1]; const dOut=lastW?lastW.post:s.dIn;
  if(dOut>0)b.dOutPos++;
  if(s.K.length)b.K++; if(s.K0)b.K0++; b.arms+=(s.arms||[]).length;
  if(s.dNext!==null){ if(s.dNext===0&&dOut>0)b.zeroNextNoK++; else if(s.dNext===dOut)b.dNextKeep++; }
  for(const w of s.w){ const k=w.site+" "+(w.expr||w.kind)+(w.ok?"":"!反例"); b.w[k]=(b.w[k]||0)+1; }
  const dk=(s.dIn===undefined?"-":s.dIn)+"→"+dOut; b.dIn2out[dk]=(b.dIn2out[dk]||0)+1;
}
const MOT=new Set(segs.filter(s=>s.K.length).map(s=>s.h));
console.log("\n[C] 每 handler 参数生命周期（带内出现的 handler；M=会调内核的 handler）");
console.log("   h   入口     M  次数  装载支路 维持支路  体内写参数(站/来源)                  入口d>0 出口d>0 d原样进下一tick d出口>0但下tick=0  d→出口变化样例");
for(const h of Object.keys(HH).sort((a,b)=>HH[b].n-HH[a].n)){ const b=HH[h];
  console.log("  "+String(h).padStart(3)+" $"+ST.handlers[h].toString(16).padEnd(6)+(MOT.has(+h)?"✓":" ")
    +String(b.n).padStart(6)+String(b.load).padStart(9)+String(b.hold).padStart(9)+"   "
    +Object.entries(b.w).map(([k,v])=>k+"×"+v).join(", ").padEnd(38).slice(0,38)
    +String(b.dInPos).padStart(7)+String(b.dOutPos).padStart(8)+String(b.dNextKeep).padStart(14)
    +String(b.zeroNextNoK).padStart(20)+"   "
    +Object.entries(b.dIn2out).sort((x,y)=>y[1]-x[1]).slice(0,4).map(([k,v])=>k+"×"+v).join(" ")); }
/* ── [D] 谁装载 → 谁消费 ───────────────────────────────────────────────────── */
const flow={};
for(const s of segs){ if(!s.K.length||!s.K[0].d) continue;
  const lastW=[...s.w].reverse().find(w=>w.post===s.K[0].d)||s.w[s.w.length-1];
  const src=lastW?("本 handler 站内 ph$"+lastW.site.replace("ph$","")+"("+lastW.kind+")")
    :("沿用：本段无写入，装载者在上游(lap"+(s.lap-1)+" 或更早)");
  const k="h"+s.h+" 消费 d=0x"+s.K[0].d.toString(16)+" ← "+src;
  flow[k]=(flow[k]||0)+1; }
console.log("\n[D] 内核消费的 d 由谁给出（装载者→消费者；\"沿用\"=装载发生在更早的 tick）");
for(const [k,v] of Object.entries(flow).sort((a,b)=>b[1]-a[1]).slice(0,14)) console.log("   "+String(v).padStart(4)+"×  "+k);
let selfLoad=0,carry=0; for(const [k,v] of Object.entries(flow)){ if(k.includes("站内"))selfLoad+=v; else carry+=v; }
console.log("   合计：本 handler 体内刚装载就消费="+selfLoad+"  沿用更早装载(跨 tick 或跨 handler 携带)="+carry);
/* ── [E] 非运动 handler 携带 d>0 ───────────────────────────────────────────── */
const carryPos={};
for(const s of segs){ if(s.h===undefined||MOT.has(s.h)) continue;
  const lastW=s.w[s.w.length-1]; const dOut=lastW?lastW.post:s.dIn;
  if((s.hRoute!==undefined? s.dRoute>0 : dOut>0)){ const k="h"+s.h+" 出口d=0x"+dOut.toString(16)+(s.dRoute>0?"(route 时 d>0)":"(route 时 d=0，体内装载)")+(s.w.length?"（本 handler 自己写的）":"（原样携带）");
    carryPos[k]=(carryPos[k]||0)+1; } }
const totCarry=Object.values(carryPos).reduce((a,b)=>a+b,0);
console.log("\n[E] 路由到非运动 handler 且出口 d>0（P5b12 的 186 例里扣掉 d=0 早返后剩下的 158 例归属）：合计 "+totCarry+" 例");
for(const [k,v] of Object.entries(carryPos).sort((a,b)=>b[1]-a[1])) console.log("   "+String(v).padStart(4)+"×  "+k);
/* ── [F] bit7 生命周期 ─────────────────────────────────────────────────────── */
const STORE={0x85:2,0x95:2,0x94:2,0x84:2,0x8c:3,0x8e:3,0x86:2,0x96:2,0x8d:3,0x9d:3,0x99:3,0x81:2,0x91:2};
const siteOfStore=(ph)=>{ for(const len of [3,2,1]) if(STORE[ST.prg[ph-len]]===len) return ph-len; return null; };
const st43={};
for(const e of W43){ const sp=siteOfStore(e.ph); const phx=sp===null?"?":"ph$"+sp.toString(16)+(ST.prg[sp]===0x95?"(sta $43,X)":ST.prg[sp]===0x9d?"(sta $0343,X)":""); const dir=(e.b7pre===e.b7post)?(e.b7pre?"恒1":"恒0"):(e.b7post?"0→1 置位":"1→0 清零");
  const idxChg=((e.pre&0x7f)!==(e.post&0x7f))?"且选择子变":"选择子不变";
  const k=dir+"/"+idxChg+" @"+phx; st43[k]=(st43[k]||0)+1; }
console.log("\n[F] $43,x 写入 "+W43.length+" 条：方向/是否同时改选择子/写手站");
for(const [k,v] of Object.entries(st43).sort((a,b)=>b[1]-a[1])) console.log("   "+String(v).padStart(4)+"×  "+k);

/* ── [C2] 逐站闸门核对（可证伪：静态说在 bit7 闸门后的站，带内是否真的只出现在装载支路）── */
const gateChk={};
for(const seg of segs){ if(seg.h===undefined) continue;
  for(const w of seg.w){ const k=w.site+" "+(w.expr||w.kind);
    (gateChk[k]=gateChk[k]||{b7_0:0,b7_1:0,gated:(ST.siteByPh.get(parseInt(String(w.site).slice(3),16))||{}).gated});
    gateChk[k][seg.b7?"b7_1":"b7_0"]++; } }
console.log("\n[C2] 逐站闸门核对（静态 gated=1 的站理应只在入口 bit7=0 的支路出现）");
let viol=0;
for(const k in gateChk){ const g=gateChk[k]; if(g.gated&&g.b7_1)viol++;
  console.log("   "+k.padEnd(30)+" 装载支路(bit7=0)="+String(g.b7_0).padStart(4)+" 维持支路(bit7=1)="+String(g.b7_1).padStart(4)
    +"  静态闸门="+(g.gated===true?"有":g.gated===false?"无":g.gated===null?"体内无闸门结构":"未检出")+(g.gated&&g.b7_1?"  ★违例":"")); }
console.log("   闸门违例站数="+viol);
/* ── [H] d 段生命周期：一个槽从 d 被装成非零到被清 0 的完整一段 ─────────────── */
const perSlot=[...Array(7)].map(()=>[]);
for(const seg of segs) if(seg.h!==undefined) perSlot[seg.s].push(seg);
const runs=[];
for(let s0=0;s0<7;s0++){ let open=null;
  for(const seg of perSlot[s0]){
    const lastW=seg.w[seg.w.length-1], dOut=lastW?lastW.post:seg.dIn;
    if(!open&&dOut>0){ open={slot:s0,f0:seg.f,lap0:seg.lap,loader:lastW?(lastW.site+" "+(lastW.expr||lastW.kind)):"(带内开始前已是非零)",
      loadH:lastW?undefined:seg.h,v:dOut,ticks:0,K:0,K0:0,hs:new Set(),xfer:[]}; }
    else if(open&&seg.s===open.slot){ open.ticks++; open.hs.add(seg.h);
      if(seg.K.length){ if(seg.K[0].d>0)open.K++; else open.K0++; } }
    if(open&&dOut===0){ open.endF=seg.f; open.endBy=lastW?(lastW.site+" "+(lastW.expr||lastW.kind)):"(非本槽段内写入)";
      open.endH=seg.h; open.hs=[...open.hs].sort((a,b)=>a-b).join("/"); runs.push(open); open=null; } }
  if(open){ open.endF=null; open.endBy="(带结束时仍非零)"; open.hs=[...open.hs].sort((a,b)=>a-b).join("/"); runs.push(open); } }
const lenHist={}; for(const r of runs) lenHist[r.ticks]=(lenHist[r.ticks]||0)+1;
const byLoader={}; for(const r of runs){ const k=r.loader+(r.loadH!==undefined?" (装载者在更早的 tick，段首 handler=h"+r.loadH+")":"");
  (byLoader[k]=byLoader[k]||{n:0,ticks:0,K:0,K0:0,hs:{}}); const b=byLoader[k];
  b.n++; b.ticks+=r.ticks; b.K+=r.K; b.K0+=r.K0; for(const h of String(r.hs).split("/")) b.hs[h]=(b.hs[h]||0)+1; }
console.log("\n[H] d 段生命周期：带内共 "+runs.length+" 段（非零 d 从装载到清零）；段长(tick)分布="
  +Object.entries(lenHist).sort((a,b)=>a[0]-b[0]).map(([k,v])=>k+"tick×"+v).join(" "));
for(const [k,b] of Object.entries(byLoader).sort((a,b)=>b[1].n-a[1].n))
  console.log("   装载来源 "+k.padEnd(46)+" 段数="+String(b.n).padStart(3)+" 平均段长="+(b.ticks/b.n).toFixed(1)
    +" 段内核消费(有效)="+b.K+" 段内核消费(早返)="+b.K0+" 途经 handler="+Object.entries(b.hs).sort((x,y)=>y[1]-x[1]).map(([h,v])=>"h"+h+"×"+v).join(" "));
/* ── [I] 第二套运动原语：没调极坐标内核时，坐标到底有没有被别的路径改 ─────────── */
const prim={};
for(const e of L){ if(!["Xadd","Xsub","Yadd","Ysub","M2"].includes(e.t)) continue;
  const seg=byLapSlot.get(e.lap+","+e.s); const k=e.t+" (handler h"+(seg?seg.h:"?")+")"; prim[k]=(prim[k]||0)+1; }
console.log("\n[I] 坐标写原语调用按 handler 归属：内核四臂之外的路径");
for(const [k,v] of Object.entries(prim).sort((a,b)=>b[1]-a[1])) console.log("   "+String(v).padStart(5)+"×  "+k);
const M2=L.filter(e=>e.t==="M2");
console.log("   M2(\$9FD9: X+=\$29 带符号修正、Y 原样复制、\$ad:\$b6+=\$2a) 共 "+M2.length
  +" 次；dx 取值="+[...new Set(M2.map(e=>e.dx))].map(x=>x.toString(16)).join(",")
  +" ；xreg==yreg(自身位移) 的比例="+M2.filter(e=>e.xreg===e.yreg).length+"/"+M2.length);

/* ── [G] 恒等式回归 ────────────────────────────────────────────────────────── */
const ring=L.filter(e=>e.t==="ring").length, chain=L.filter(e=>e.t==="chain").length;
const scan=L.filter(e=>e.t==="scan").length, route=L.filter(e=>e.t==="route").length;
const Hc=L.filter(e=>e.t.startsWith("H")&&e.h!==undefined).length, Kc=L.filter(e=>e.t==="K").length;
const inM=segs.filter(s=>s.K.length).length, outM=segs.filter(s=>s.h!==undefined&&!s.K.length).length;
console.log("\n[G] 恒等式：scan="+scan+" vs 7×ring="+(7*ring)+"（相位差="+(scan-7*ring)+"） | route="+route+" vs Σhandler入口="+Hc
  +" | K="+Kc+" vs 有 K 的(圈,槽)段="+inM+" | 无 K 的 handler 段="+outM
  +" | K0(早返)="+L.filter(e=>e.t==="K0").length+" vs K 中 d=0="+(L.filter(e=>e.t==="K"&&!e.d).length));
if(BOOTS.length) console.log("   ★本带含 boot 事件 "+BOOTS.length+" 个（跨 boot 的 scan−7×ring 差值＝窗/复位相位读数，不判恒等违例）");
/* boot 前后窗口分段小计：boot 帧之前 vs 之后 */
if(BOOTS.length){ const b0=BOOTS[0].f;
  const sub=(lo,hi)=>{ const E=L.filter(e=>e.f>=lo&&e.f<hi); const c=(t)=>E.filter(e=>e.t===t).length;
    return "f["+lo+","+hi+") ring="+c("ring")+" scan="+c("scan")+" route="+c("route")+" K="+c("K")+" W="+c("W")+" W43="+c("W43"); };
  console.log("   "+sub(L.filter(e=>e.t==="frame")[0].f,b0));
  console.log("   "+sub(b0,Math.max(...L.filter(e=>e.t==="frame").map(e=>e.f))+1)); }
