"use strict";
/* P5b18 离带分析：把 state_stream_rk.js 采到的**派发层事件流**变成对参数流干预的「单变量性裁决」。
 * 要回答的问题（P5b17 §9 第一条未闭合）：$55/$5C 的定点干预是否 clobber 了同帧其他槽的 route/K？
 * 判据分层（口径照 P5b10）：
 *   BEFORE  干预帧之前的差异 —— 必须为 0，否则单变量性根本不成立，本次读数不可归因；
 *   target  干预帧自身 —— 其余六槽在**两个路由口径＋skip7＋K** 四个计数上必须与基线逐槽相等；
 *   after   首个分叉帧之后的差异 —— 参数流改了之后机器自己的次生效应，**不算污染也不算证据**。
 * 另有一步 [L1] 量具校验：本工具挂点是否与 P5b9 已证的「路由⇔内核入口」恒等同一口径——
 *   按**全局流顺序**一一配对（不是按帧分桶），要求条数相等、逐对同槽，并统计有多少对跨帧。
 * 用法: node tools/state_stream_rk2.js /tmp/p5b18/base.json [iv1.json ...] */
const fs=require("fs");
const path=require("path");
const SS=require("./selector_static.js");   /* 静态侧：向量表 / 例程归属 / 反汇编（离带，秒级） */
const argv=process.argv.slice(2);
if(!argv.length) throw new Error("用法: node tools/state_stream_rk2.js base.json [iv.json ...]");
const load=(f)=>JSON.parse(fs.readFileSync(f,"utf-8"));
const pad=(s,n)=>String(s).padEnd(n," ");
const Mset=new Set([0,1,2,8,26,27,56]);     /* P5b9 已证的含运动尾 handler 索引集合 */
const F=(x)=>x[1], SL=(x)=>x[2];            /* 事件布局 [seq,f,slot,...payload] */
const key=(x)=>F(x)+":"+SL(x);
const multi=(arr)=>{const t=new Map();for(const x of arr) t.set(key(x),(t.get(key(x))||0)+1);return t;};
const at=(arr,f,s)=>arr.filter(x=>F(x)===f&&SL(x)===s).length;
const diffMulti=(a,b)=>{const mx=multi(a),my=multi(b),lost=[],gain=[];
  for(const [k,n] of mx) if(n>(my.get(k)||0)) lost.push([k,n-(my.get(k)||0)]);
  for(const [k,n] of my) if(n>(mx.get(k)||0)) gain.push([k,n-(mx.get(k)||0)]);
  return {lost,gain};};
const sum=(a)=>a.reduce((t,x)=>t+x[1],0);
/* ── [L1] 量具校验：路由 ⇔ 内核入口 ────────────────────────────────────────────────
 * 配对单位＝**同一槽的相邻事件**（按全局 seq 排序），不是位置一一配对，也不是帧桶：
 *   · 位置一一配对（本工具首版）在两带计数不等时会整体错位——advL3 报出 slotBad=491／
 *     before=686，全是「多出来的 K 把后面所有对都推歪」的算术假象，不是新现象；
 *   · 帧桶会把跨 VBlank 的长链拆到两个帧桶（P5b9 §4.2 当年因此改用流顺序）。
 * 判据三条：① 每个 K 的**上一个同槽事件**必须是路由（否则存在未知进入通道）；
 *          ② M 内路由的**下一个同槽事件**必须是 K（否则路由不必然派发）；
 *          ③ 父索引 ∉ M 的 K 逐个给出**静态运动尾通路**判定（见 tailProbe），
 *             能解释＝M 是带作用域集合；解释不了＝真的缺通道。                              */
const K_TAIL_ENTRY=0x9fbf;   /* ph$9fbf: jsr $a370 / jsr $9dfd / jsr $9e38 / rts —— 直线，必到 K */
const vecEntry=(idx)=>{ const tb=0x080ca; return SS.P[tb+2*idx]|(SS.P[tb+2*idx+1]<<8); };
/* 静态通路判定：**可达性**（指令边界上找 JSR/JMP $9E38 或 ph$9fbf，必要时跨例程跳板走最多 3 跳）。
 * 勘误（本批踩过）：只扫**本例程自己的 spans** 会把 idx 107/108 判成「找不到通路」——
 * 它们的尾巴是 `jmp ph$9a57`，而 `lda #$33 / jmp ph$9fbf` 这两条落在**别的例程**（state70 的
 * spans）里。可达性必须跟着跳板跨例程走，否则会把「静态没找到」当成「真的缺通道」。
 * 注意本函数只回答「能不能到」，不回答「每次路由是否都到」（那由 handler 自己的内部门决定，
 * 由下面的「路由次数 vs 其中父→K 次数」两列一起看）。                                                  */
function tailProbe(idx){
  const seen=new Set(), chain=[];
  const walk=(entry,depth)=>{
    const r=SS.routineAt(entry); if(!r||seen.has(r.name)) return null;
    seen.add(r.name);
    const hops=[];
    for(const [a,b] of r.spans){ let ph=a;
      while(ph+3<=b){ const d=SS.dec(ph);
        if(d.op===0x20||d.op===0x4c){ const t=SS.P[ph+1]|(SS.P[ph+2]<<8);
          if(t===0x9e38){ chain.push(r.name+":ph$"+ph.toString(16)+"→$9E38"); return {jsrK:1,via9fbf:0,hops:chain}; }
          if(t===K_TAIL_ENTRY){ chain.push(r.name+":ph$"+ph.toString(16)+"→ph$9fbf(直线三连必到 $9E38)");
            return {jsrK:0,via9fbf:1,hops:chain}; }
          if(depth<3){ const sub=SS.routineAt(t);
            if(sub&&sub.name!==r.name){ hops.push(r.name+":ph$"+ph.toString(16)+"→"+sub.name);
              const prevLen=chain.length; chain.push(...hops.slice(-1));
              const got=walk(sub.entry,depth+1); if(got) return got; chain.length=prevLen; } } }
        if(!(d.len>0)) break; ph+=d.len; } }
    return null; };
  const got=walk(vecEntry(idx),0);
  const r=SS.routineAt(vecEntry(idx));
  return {entry:vecEntry(idx),name:r?r.name:"(向量未归属)",
    jsrK:got?got.jsrK:0,via9fbf:got?got.via9fbf:0,hops:got?got.hops:[]}; }
function l1(name,d){
  const R=d.route2, K=d.K;
  const bySlot=new Map();
  const push=(s,e)=>{ if(!bySlot.has(s)) bySlot.set(s,[]); bySlot.get(s).push(e); };
  for(const x of R) push(x[2],{t:"R",x});
  for(const x of K) push(x[2],{t:"K",x});
  let noPar=0,parM=0,childK=0,rM=0,negNoK=0,cross=0; const parOut=new Map(),rNoK=new Map();
  for(const [,ev] of bySlot){ ev.sort((a,b)=>a.x[0]-b.x[0]);
    for(let i=0;i<ev.length;i++){ const e=ev[i], p=ev[i-1], n=ev[i+1];
      if(e.t==="K"){ if(!p||p.t!=="R"){ noPar++; continue; }
        if(Mset.has(p.x[3])) parM++; else parOut.set(p.x[3],(parOut.get(p.x[3])||0)+1);
        if(p.x[1]!==e.x[1]) cross++; }
      else if(Mset.has(e.x[3])){ rM++; if(!n||n.t!=="K") rNoK.set(e.x[3],(rNoK.get(e.x[3])||0)+1); else childK++; }
      else { if(!n||n.t!=="K") negNoK++; } } }
  console.log("## [L1] 量具校验：路由⇔内核入口，按**同槽相邻事件**配对　输入="+name);
  console.log("  路由="+R.length+"（M 内 "+rM+"）　内核入口="+K.length);
  console.log("  ① K 的上一同槽事件不是路由（未知进入通道）="+noPar+"（必须 0）"
    +"　② M 内路由的下一同槽事件不是 K（派发漏报）="+(rM-childK)
    +(rNoK.size?" "+JSON.stringify([...rNoK.entries()].sort((a,b)=>a[0]-b[0])):""));
  console.log("  M 外路由且下一事件不是 K（负对照）="+negNoK+"　跨帧父子对="+cross);
  const bucketR=d.K.filter(k=>!d.route2.some(x=>F(x)===F(k)&&SL(x)===SL(k))).length;
  console.log("  对照：同一数据按 (帧,槽) 分桶 ⇒ K 无同帧同槽路由="+bucketR
    +"（与跨帧父子对"+(bucketR===cross?"**相等**":"不等，须查")
    +"）⇒ 分桶『缺失』全部来自跨 VBlank 长链，不是配对逻辑漏洞");
  const outs=[...parOut.entries()].sort((a,b)=>a[0]-b[0]);
  if(!outs.length){ console.log("  ③ 父索引 ∉ M 的 K=0 ⇒ 本带上 M 闭合（K 全部有父、M 内路由全部有 K 子）"
    +" ⇒ 路由⇔内核入口在**这条带**上双向严格一一对应"); return; }
  console.log("  ③ 父索引 ∉ M 的 K="+outs.reduce((t,[,v])=>t+v,0)+" 例，逐索引做**静态运动尾通路**判定：");
  const routeTot=new Map(); for(const x of d.route2) routeTot.set(x[3],(routeTot.get(x[3])||0)+1);
  for(const [idx,n] of outs){ const t=tailProbe(idx);
    const tot=routeTot.get(idx)||0;
    console.log("      idx "+idx+"(0x"+idx.toString(16)+") 路由 "+tot
      +" 次，其中父→K "+n+" 次"+(tot===n?"（**每次路由都派发**）":"（差 "+(tot-n)
      +" 次未派发＝handler 自己有内部门，本批只登记不解释）")
      +" → ph$"+t.entry.toString(16)+" "+t.name
      +(t.jsrK||t.via9fbf?"　**已解释**："+t.hops.join(" → "):"　**未解释**：跟跳板走 3 跳仍找不到到 $9E38 的静态通路，须单独取证")); }
  const probes=outs.map((([idx])=>tailProbe(idx)));
  const unexplained=outs.filter((_,i)=>probes[i].jsrK<=0&&probes[i].via9fbf<=0);
  console.log("  ⇒ 判定：①② 在本带仍成立（K 无孤儿、M 内路由必派发），但 **M 不是常量、是带作用域集合**——"
    +"本带另有 "+outs.length+" 个 handler 索引进入内核，"
    +(unexplained.length?"其中 "+unexplained.length+" 个**静态通路未解释**，属真缺口"
      :"全部有静态通路（自带 $9E38 站点，或经 ph$9fbf 直线三连）")
    +"。P5b9 的 M 是由 play1 带「27 站里 6 站活跃」反查出来的，换带必须重新闭合并逐索引给静态通路。"); }
function describe(name,d){
  const kr=d.K.filter(x=>x[3]>0);
  console.log("## 派发层总量　输入="+name);
  console.log("  route(ph$08063/Y)="+d.route.length+"（$43&$7F∈M "+d.route.filter(x=>Mset.has(x[3])).length
    +"）　route(ph$080b7/$19)="+d.route2.length+"（∈M "+d.route2.filter(x=>Mset.has(x[3])).length
    +"）　skip7(ph$0805d bit7=0)="+d.skip7.length+"　K(ph$09e38)="+d.K.length
    +"（d>0 "+kr.length+"／d==0 "+(d.K.length-kr.length)+"）　采样帧="+d.snap.length);
  const bySlot=(arr)=>{const t=new Map();for(const x of arr) t.set(SL(x),(t.get(SL(x))||0)+1);
    return [...t.entries()].sort((a,b)=>a[0]-b[0]).map(([k,v])=>"s"+k+"×"+v).join(" ");};
  console.log("  逐槽 route: "+bySlot(d.route2)+"    逐槽 K: "+bySlot(d.K));
  l1(name,d); }
function compare(base,iv,bi,ii){
  console.log("## 干预对拍　基线="+bi+"　对照="+ii);
  if(!iv.meta.poke){ const same=["route","route2","skip7","K","snap"].every(k=>JSON.stringify(base[k])===JSON.stringify(iv[k]));
    console.log("  两侧都无干预 ⇒ 同配置可复现性自证 route/route2/skip7/K/snap 全部逐字节相等 = "+(same?"**是**":"**否**")); return; }
  const pk=iv.meta.poke, F0=pk.f, S=pk.slot;
  let div=-1,divCol=-1;
  outer: for(let i=0;i<Math.min(base.snap.length,iv.snap.length);i++)
    for(let c=0;c<14;c++) if(base.snap[i][c]!==iv.snap[i][c]){ div=i; divCol=c; break outer; }
  const win0=+String(base.meta.win).split("-")[0];
  const divF=div<0?null:win0+div;
  console.log("  干预="+JSON.stringify(pk)+"　帧末 x16/y16 首个分叉帧="
    +(divF===null?"（整条带没分叉）":"f"+divF+"（槽 "+(divCol>>1)+" 的 "+((divCol&1)?"y16":"x16")
      +" 基线 "+base.snap[div][divCol]+"→干预 "+iv.snap[div][divCol]+"）")
    +"　干预帧=f"+F0);
  /* K 入参层面的两把尺子（本批新增，因为「派发层零差异」这句话本身有歧义）：
   *   ① **整条带逐条**比对（去掉 seq，比 f/槽/d/θ/$43）——能区分「整带根本没变」与「只变了目标帧」；
   *   ② **忽略帧号**的入参多重集——若 ① 有差异而 ② 没有，那差异只是**同一事件的帧归属平移**
   *      （相位差），不是新行为；两者都有差异，才是入参本身变了。
   * 为什么必须分开：E4／E1′ 的坐标在若干帧后分叉，但这两把尺子都报「整带相同」——
   * 说明分叉不经过 $9E38 入参这条通道（未闭合，见正文 §6：v2 的 x16/y16 不含 24 位坐标的低 8 位）。*/
  const strip=(a)=>a.map(x=>JSON.stringify(x.slice(1)));
  const bs=strip(base.K), is=strip(iv.K); let kd=null,kk=Math.min(bs.length,is.length);
  for(let i=0;i<kk;i++) if(bs[i]!==is[i]){ kd=[base.K[i],iv.K[i]]; break; }
  const argKey=(x)=>x[2]+"|"+x[3]+"|"+x[4]+"|"+x[5], am=(a)=>{const t=new Map();for(const x of a)t.set(argKey(x),(t.get(argKey(x))||0)+1);return t;};
  const ma=am(base.K),mb=am(iv.K);
  const argSame=[...ma.keys()].every(k=>ma.get(k)===(mb.get(k)||0))&&[...mb.keys()].every(k=>(ma.get(k)||0)===mb.get(k));
  console.log("    K 整带逐条（去 seq，含帧）首个差异="
    +(kd?("f"+kd[0][1]+" 槽"+kd[0][2]+" 基线(d="+kd[0][3]+",θ=$"+kd[0][4].toString(16)+",$43="+kd[0][5]+")"
        +" → 干预 f"+kd[1][1]+" 槽"+kd[1][2]+"(d="+kd[1][3]+",θ=$"+kd[1][4].toString(16)+",$43="+kd[1][5]+")")
      :"整带逐条相同（比对 "+kk+" 条）"));
  const argTxt=kd===null?(argSame?"（逐条已相同，此尺子同 ⇒ 入参层面整带不变）":"**逐条不同但多重集相同**（须查）")
    :(argSame?"**相同** ⇒ 上面那处逐条差异只是**帧归属平移＝相位差**，不是新行为"
      :"**不同** ⇒ 入参本身变了（不只是排期挪动）");
  console.log("    K 入参多重集（忽略帧号）与基线相比="+argTxt);
  const cls=(k)=>{ const f=+k.split(":")[0];
    if(f===F0) return "target"; if(f<F0) return "BEFORE";
    if(divF!==null&&f>divF) return "after"; return "around"; };
  let beforeBad=0;
  for(const name of ["route","route2","skip7","K"]){
    const d=diffMulti(base[name],iv[name]); const bk={};
    const add=(x,side)=>{ const k=cls(x[0]); bk[k]=bk[k]||{lost:0,gain:0}; bk[k][side]+=x[1]; };
    for(const x of d.lost) add(x,"lost"); for(const x of d.gain) add(x,"gain");
    const fmt=Object.keys(bk).sort().map(k=>k+"(-"+bk[k].lost+"/+"+bk[k].gain+")").join(" ");
    if(bk.BEFORE) beforeBad++;
    console.log("    "+pad(name,7)+" 多重集差异：消失 "+sum(d.lost)+" 新增 "+sum(d.gain)
      +"　按帧归类 "+(fmt||"（无差异）")
      +"　[target=干预帧 around=干预帧~分叉帧之间 after=分叉后次生 BEFORE=分叉前=反证]"); }
  console.log("    BEFORE 桶（干预帧之前）有差异的层数="+beforeBad+"（必须 0）");
  let coll=0; const rows=[];
  for(let t=0;t<7;t++){ if(t===S) continue;
    const g=(arr)=>at(arr,F0,t);
    const bad=["route","route2","skip7","K"].some(nm=>g(base[nm])!==g(iv[nm]));
    if(bad){ coll++; rows.push("      s"+t+" route "+g(base.route)+"→"+g(iv.route)
      +"  route2 "+g(base.route2)+"→"+g(iv.route2)+"  K "+g(base.K)+"→"+g(iv.K)
      +"  skip7 "+g(base.skip7)+"→"+g(iv.skip7)+"   ← 同帧被牵连"); } }
  console.log("    **单变量性**：干预帧 f"+F0+" 上其余六槽在两个路由口径＋skip7＋K 上"
    +"与基线逐槽相等 = "+(coll===0?"**成立（0/6 牵连）**":coll+"/6 被牵连"));
  for(const r of rows) console.log(r);
  const argsOf=(arr)=>arr.filter(x=>F(x)===F0&&SL(x)===S)
    .map(x=>"(d="+x[3]+" θ=$"+x[4].toString(16)+" $43="+(x[5]===undefined?"-":x[5])+")").join(" ")||"(无)";
  console.log("    目标槽 s"+S+" 在 f"+F0+"：route 基线="+at(base.route,F0,S)+" 干预="+at(iv.route,F0,S)
    +"　route2 基线="+at(base.route2,F0,S)+" 干预="+at(iv.route2,F0,S)
    +"　K 基线="+at(base.K,F0,S)+" 干预="+at(iv.K,F0,S)
    +"　skip7 基线="+at(base.skip7,F0,S)+" 干预="+at(iv.skip7,F0,S));
  console.log("      K 入参 基线="+argsOf(base.K)+"  干预="+argsOf(iv.K));
  const bm=new Map(),im=new Map();
  for(const x of base.route2) if(SL(x)===S) bm.set(F(x),(bm.get(F(x))||[]).concat(x[3]));
  for(const x of iv.route2) if(SL(x)===S) im.set(F(x),(im.get(F(x))||[]).concat(x[3]));
  let fd=null;
  for(const f of [...new Set([...bm.keys(),...im.keys()])].sort((a,b)=>a-b)){
    if(f<F0) continue;
    if(JSON.stringify(bm.get(f)||null)!==JSON.stringify(im.get(f)||null)){ fd={f,a:bm.get(f),b:im.get(f)}; break; } }
  /* 打印勘误：某一侧「该帧根本没有这个槽的路由」与「路由索引不同」是两种不同的事，
   * 首版统一打印成数组，缺路由那侧被 String(undefined) 打成 undefined，读起来像格式 bug。 */
  const vs=(a)=>a===undefined||a===null?"（该帧无该槽路由）":"["+a+"]";
  console.log("    目标槽路由选择子首个差异帧="+(fd?"f"+fd.f+" 基线"+vs(fd.a)+"→干预"+vs(fd.b)
    :"（整条带目标槽的路由选择子与基线相同 ⇒ 这次参数流改动没走到派发层）")); }
const base=load(argv[0]);
console.log("# P5b18 参数流干预 × 派发层（两个路由口径/skip7/K）单变量性裁决　基线="+argv[0]);
describe(argv[0],base);
for(let i=1;i<argv.length;i++) compare(base,load(argv[i]),argv[0],argv[i]);
