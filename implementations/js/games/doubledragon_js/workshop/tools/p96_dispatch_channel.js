"use strict";
/* P5b96 派发决策通道件裁剪器：把 P5b96 现产流裁成「一拍一槽一行」的决策表
 * （纯裁剪＋联结＋ROM 现算，不做任何推断；纯取证·零规则落地：
 *  不命名 R-MOVE-2／R-MOVE-3、候选派发模型措辞不动、不接 Game::tick()、
 *  implementations/rust/** 零改动、golden／idiom／契约／已发表 tools／evidence 一字未动）
 *
 * 一行＝一次扫描门决策（`$805A LDA $003C,Y`），并把这一次决策之后同一拍同一槽上
 * 实际发生的下游事件联结到同一行：路由标签读 → 向量落点 → 运动内核 → 象限臂 → 坐标写回件数。
 * 闸门 V1..V7，任何一条不过即非零退出、不落件（件里不许混进没对齐的行）。
 *
 * ★帧口径（本批量出来的，不是假设）：一行有五个帧号——`f` 门读（决策帧）／`df` 派发站／`rf` 路由标签读／
 *  `jf` 间接跳／`kf` 运动内核。机器是协作式的：`frame()` 跑到 VBlank 就返回，剩下的指令在下一次调用里
 *  续跑⇒同一条派发链可以在任意两个挂点之间被帧边界切开（本批三带量到的每段差都 ≤1，见 V7）。
 *  所以跨工具对拍（与 P5b95 的现产流比内核）必须用 `kf`；拿 `f` 比会整批偏 1 帧。
 * 用法: node tools/p96_dispatch_channel.js --from /tmp/p96/A_tape_play1_f6000.jsonl \
 *                                          --out evidence/p96_dispatch_channel_tape_play1.jsonl
 */
const path=require("path"),fs=require("fs");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const FROM=arg("--from",""), OUT=arg("--out","");
if(!FROM||!OUT) throw new Error("用法: --from <现产流 jsonl> --out <通道件 jsonl>");
const SS=require("./selector_static.js"), P=SS.P;
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
/* 向量表（ROM 现算；表基址与项数由采集器 meta 给定，逐行核对）*/
const SRC=fs.readFileSync(FROM,"utf8").split("\n").filter(Boolean).map(JSON.parse);
const meta=SRC[0], sum=SRC[SRC.length-1], EV=SRC.slice(1,-1);
if(!meta||meta.t!=="meta"||meta.schema!=="dd2-dispatch-stream/v1") throw new Error("现产流 meta 不对");
const VTB=parseInt(String(meta.vecTable).replace(/^\$/,""),16), VTN=meta.vecN|0;
if(VTB!==0x80ca||VTN!==128) throw new Error("向量表基址/项数与口径不符："+meta.vecTable+"/"+VTN);
const VEC=[]; for(let i=0;i<VTN;i++) VEC.push(P[VTB+2*i]|(P[VTB+2*i+1]<<8));
if(VEC.some((t)=>t<0x8000||t>0x9fff)) throw new Error("向量表有项落在 $8000-$9FFF 之外");
const ARMPAT={arm0:"x+,y+",arm1:"x+,y-",arm2:"x-,y-",arm3:"x-,y+"};
const BAD=[];
/* ★V 助手＝(编号,原因)：原因非空即记一条。本批第一版把它写成了 (n,cond,msg)，而全部 19 处调用
 *   都是 V(n,"原因")＝cond 恒为真字符串⇒ V1..V6 一条都记不上（电池第一次实跑即抓出，见文档 §8）。*/
const V=(n,msg)=>{ if(msg) BAD.push("V"+n+" "+msg); };
/* ── 拆流 ─────────────────────────────────────────────────────────────────── */
const G=EV.filter((e)=>e.t==="g"), D=EV.filter((e)=>e.t==="d"), R=EV.filter((e)=>e.t==="r"),
      J=EV.filter((e)=>e.t==="j"), K=EV.filter((e)=>e.t==="k"), A=EV.filter((e)=>e.t==="a"),
      T=EV.filter((e)=>e.t==="T");
/* V1 槽序：门读必须是 0..6 循环，且每拍恰 7 行；门读是流的骨架（tk 由 Y==0 递增）*/
{ let exp=0, prevTk=-1;
  for(const e of G){ if(e.slot!==exp) { V(1,"拍 "+e.tk+" 槽序断裂：期望 "+exp+" 实为 "+e.slot+"（i="+e.i+"）"); exp=e.slot; }
    if(e.tk<prevTk) V(1,"门读 tk 倒退：i="+e.i); prevTk=e.tk; exp=(exp+1)%7; }
  if(exp!==0) V(1,"末拍门读不足 7 行（停在槽 "+(exp+6)%7+"）"); }
/* V2 门通⇄派发：静态唯一 caller `ph$08065` ⇒ 逐拍逐槽必须一一对应 */
{ const gp=new Map(), dp=new Map();
  for(const e of G) if(e.pass) gp.set(e.tk+":"+e.slot,(gp.get(e.tk+":"+e.slot)||0)+1);
  for(const e of D) dp.set(e.tk+":"+e.slot,(dp.get(e.tk+":"+e.slot)||0)+1);
  for(const k of new Set([...gp.keys(),...dp.keys()]))
    if((gp.get(k)||0)!==(dp.get(k)||0)) V(2,"拍槽 "+k+" 门通="+(gp.get(k)||0)+" 派发="+(dp.get(k)||0));
  if([...dp.values()].some((v)=>v>1)) V(2,"同一拍同槽派发多于一次（一行一决策的前提破了）");
  if(G.filter((e)=>e.pass).length!==D.length) V(2,"Σ门通≠Σ派发"); }
/* V3 决策三件套条数：派发 → 路由标签读 → 间接跳（同一次 `$80AD` 调用内部，逐条配对在下面分组里做）*/
{ const n=D.length;
  if(R.length!==n||J.length!==n) V(3,"派发/路由读/间接跳条数不等："+n+"/"+R.length+"/"+J.length); }
/* 组：一次决策 = 一条派发 ＋ 紧随的路由读/间接跳 ＋ 该槽内核（逐槽括号）*/
const groups=[]; const openBySlot=new Map();
{ let i=0;
  for(const e of EV){
    if(e.t==="d"){ groups.push({d:e}); openBySlot.set(e.slot,groups.length-1); i++; }
    else if(e.t==="r"||e.t==="j"){ const g=groups[groups.length-1];
      if(!g) { V(3,"路由事件没有所属派发 i="+e.i); continue; }
      if(e.t==="r"){ if(g.r) V(3,"一次派发出现两条路由读 i="+e.i); g.r=e; }
      else { if(g.j) V(3,"一次派发出现两条间接跳 i="+e.i); g.j=e; }
      if(g.d.slot!==e.slot) V(3,"路由事件槽号与派发不等 i="+e.i);
      if(g.d.tk!==e.tk) V(3,"路由事件与派发的拍不等 i="+e.i+"（"+g.d.tk+"→"+e.tk+"）");
      /* 帧允许比派发站晚一帧：协作式机器在两个挂点之间用完一帧预算⇒同一条链后半截在下一帧续跑 */
      if(e.f<g.d.f||e.f>g.d.f+1) V(3,"路由事件帧 "+e.f+" 不在派发站帧 ["+g.d.f+","+String(g.d.f+1)+"] 内 i="+e.i); }
    else if(e.t==="k"){ const gi=openBySlot.get(e.s);
      if(gi===undefined){ V(4,"内核 i="+e.i+" 前面没有同槽派发（未知通道）"); continue; }
      const g=groups[gi];
      if(g.k) V(4,"派发 i="+g.d.i+" 收到第二条内核 i="+e.i+"（括号破了）");
      else { g.k=e; openBySlot.delete(e.s); } }
  }
  /* 臂／写回件归属：落在"本组内核 → 下一组内核"之间（单线程执行流，窗口唯一）*/
  const kIdx=[]; groups.forEach((g,i)=>{ if(g.k) kIdx.push({i,k:g.k}); });
  for(let q=0;q<kIdx.length;q++){
    const lo=kIdx[q].k.i, hi=q+1<kIdx.length?groups[kIdx[q+1].i].k.i:Infinity;
    const g=groups[kIdx[q].i];
    g.arms=A.filter((e)=>e.i>lo&&e.i<hi);
    g.Ts=T.filter((e)=>e.i>lo&&e.i<hi); }
  for(const g of groups){ if(g.k){ g.arms=g.arms||[]; g.Ts=g.Ts||[]; } } }
/* V4 内核归属：内核条数＝被归属组数；未闭合的组只允许"没有内核"（M 外 handler）*/
{ const withK=groups.filter((g)=>g.k).length;
  if(withK!==K.length) V(4,"内核 "+K.length+" 条只归属了 "+withK+" 组");
  for(const g of groups) if(g.k&&g.k.s!==g.d.slot) V(4,"派发槽 "+g.d.slot+" 内核读到的槽 "+g.k.s+"（i="+g.k.i+"）"); }
/* V5 向量落点＝ROM 表项；索引＝raw&$7F；bit7 与索引正交声明只登记不复算 */
for(const g of groups){ const j=g.j; if(!j) { V(3,"组缺间接跳（派发 i="+g.d.i+"）"); continue; }
  if(j.tgt!==VEC[j.idx]) V(5,"idx "+j.idx+" 实际落点 "+hex4(j.tgt)+" ≠ ROM "+hex4(VEC[j.idx]));
  if(j.idx!==(j.raw&0x7f)) V(5,"idx≠raw&$7F（i="+j.i+"）");
  if(g.r&&g.r.raw!==j.raw) V(5,"路由读 raw 与间接跳记录不等 i="+j.i); }
/* V6 内核内部：d==0 ⇔ 没有臂也没有坐标写回；d>0 ⇒ 恰一条臂＋恰两笔写回＋符号对跟臂 */
for(const g of groups){ if(!g.k) continue;
  const nA=(g.arms||[]).length, nT=(g.Ts||[]).length;
  if(g.k.d===0){ if(nA||nT) V(6,"d=0 的内核 i="+g.k.i+" 出现臂 "+nA+"／写回 "+nT); }
  else { if(nA!==1) V(6,"d>0 的内核 i="+g.k.i+" 臂数="+nA+"（应为 1）");
    if(nT!==2) V(6,"d>0 的内核 i="+g.k.i+" 写回数="+nT+"（应为 2）");
    if(nA===1&&nT===2){ const pat=ARMPAT[g.arms[0].arm], got=g.Ts.map((e)=>e.ax+e.sg).join(",");
      if(pat!==got) V(6,"内核 i="+g.k.i+" 臂 "+g.arms[0].arm+" 期望 "+pat+" 实为 "+got); } } }
if(BAD.length){ console.error("[V] 闸门不过 "+BAD.length+" 条：\n  "+BAD.slice(0,20).join("\n  ")); process.exit(2); }
/* ── 出件 ─────────────────────────────────────────────────────────────────── */
const Mset=[...new Set(groups.filter((g)=>g.k).map((g)=>g.j.idx))].sort((a,b)=>a-b);
/* 出件骨架＝门读（一拍七行），把同拍同槽的派发组联结上去：
 * 这样"没进扫描"的决策也在件里，行＝一次扫描门决策，而不是只登记成功的那一遍。*/
const groupAt=new Map();
for(const g of groups){ if(groupAt.has(g.d.tk+":"+g.d.slot))
    BAD.push("V2 拍 "+g.d.tk+" 槽 "+g.d.slot+" 有两条派发（一行一决策的前提破了）");
  else groupAt.set(g.d.tk+":"+g.d.slot,g); }
const rows=G.map((ge)=>{ const g=groupAt.get(ge.tk+":"+ge.slot)||null;
  const j=g?g.j:null, k=g?g.k:null, a=(k&&(g.arms[0]))||null;
  /* b7/b5＝扫描门字节的两位；rb7＝路由标签 `$43,x` 的 bit7（两者正交，件里分开记）*/
  const r={t:"s",tk:ge.tk,f:ge.f,sl:ge.slot,g:ge.gate,b7:(ge.gate>>7)&1,b5:(ge.gate>>5)&1,p:ge.pass,
    df:g?g.d.f:null,rf:g&&g.r?g.r.f:null,jf:g&&g.j?g.j.f:null,
    raw:j?j.raw:null,ix:j?j.idx:null,rb7:j?(j.raw>>7)&1:null,h:j?hex4(j.tgt):null,
    hn:j?((SS.routineAt(j.tgt)||{}).name||"(未证)"):null,
    k:k?k.i:null,kf:k?k.f:null,kd:k?k.d:null,kt:k?k.theta:null,
    ka:a?a.arm:null,kn:k?(g.Ts||[]).length:null,
    ts:k?(g.Ts||[]).map((e)=>e.ax+e.sg).join(","):null};
  if(j&&(r.hn==="(未证)"||!/^[a-z0-9_]+$/.test(r.hn))) BAD.push("名册给不出 handler "+r.h+" 的例程名");
  /* V7 帧格闸门：一次决策内 门读→派发→路由读→间接跳→内核 的帧号必须不减、且每段差 ≤1。
   * 差 1＝这一帧的 CPU 预算正好在两个挂点之间用尽（机器是协作式的：frame() 跑到 VBlank 即返回，
   * 剩下的指令在下一次 frame() 调用里续跑）；差 ≥2 或倒退＝形状变了，本批读数作废。*/
  { const fs=[["门读",ge.f]];
    if(g){ fs.push(["派发",g.d.f]); if(g.r) fs.push(["路由读",g.r.f]); if(g.j) fs.push(["间接跳",g.j.f]); }
    if(k) fs.push(["内核",k.f]);
    for(let q=1;q<fs.length;q++){ const a=fs[q-1],b=fs[q];
      if(b[1]<a[1]) BAD.push("V7 tk="+ge.tk+" slot="+ge.slot+" 帧倒退："+a[0]+" "+a[1]+" → "+b[0]+" "+b[1]);
      else if(b[1]-a[1]>1) BAD.push("V7 tk="+ge.tk+" slot="+ge.slot+" 帧差>1："+a[0]+" "+a[1]+" → "+b[0]+" "+b[1]); } }
  return r; });
if(BAD.length){ console.error("[V] 出件前名册闸门不过：\n  "+BAD.slice(0,10).join("\n  ")); process.exit(2); }
const outMeta={t:"meta",schema:"dd2-dispatch-decision/v1",tape:meta.tape,srcSha:meta.srcSha,
  budget:meta.budget,ticks:sum.ticks,ticksWindow:sum.ticks,
  vecTable:meta.vecTable,vecN:meta.vecN,mSet:Mset,
  counts:{gateReads:G.length,gatePass:G.filter((e)=>e.pass).length,decisions:rows.length,rows:rows.length,
    kernels:K.length,kD0:K.filter((e)=>e.d===0).length,T:T.length,arms:A.length,
    handlers:[...new Set(groups.map((g)=>g.h||hex4(g.j.tgt)))].length,
    frameStraddle:rows.filter((r)=>r.h!==null
      &&[r.df,r.rf,r.jf,r.k!==null?r.kf:r.f].some((x)=>x!==r.f)).length},
  fields:"s{t,tk,f(门读帧=决策帧),df(派发站帧),rf(路由标签读帧),jf(间接跳帧),kf(内核入口帧),sl,g,b7,"
    +"b5,p,raw,ix,rb7,h,hn,k(内核序号),kd,kt,ka,kn,ts}；五个帧号各自独立：一条链可以在任意两个挂点"
    +"之间被帧边界切开（V7 只允许帧号不减且每段差 ≤1）"};
fs.writeFileSync(OUT,[JSON.stringify(outMeta),...rows.map((r)=>JSON.stringify(r))].join("\n")+"\n");
console.log("wrote "+OUT+"  决策行="+rows.length+" 内核="+K.length+"(d0="+K.filter((e)=>e.d===0).length
  +" 门读="+G.length+" 门通="+G.filter((e)=>e.pass).length+" M=["+Mset.join(",")+"]"
  +" handler 数="+outMeta.counts.handlers+" 跨帧决策="+outMeta.counts.frameStraddle);
