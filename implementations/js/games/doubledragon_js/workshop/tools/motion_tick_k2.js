"use strict";
/* P5b12 分析器：把 P5b9 的 L1 集合恒等**从帧轴迁到逻辑 tick 轴**重做，并给出 tick 单位下的派发节拍。
 * 为什么必须换轴（P5b11 已证）：一次逻辑 tick = 等两次 NMI = 2 视频帧，**帧相位还是浮动的**；
 * 按视频帧统计出来的「间隔 1/2/3 帧」混进了入口相位，不能用来描述派发节拍。
 * 输入 = tools/motion_tick_k.js 的事件流（每个运动事件自带 lap）。
 * 用法: node tools/motion_tick_k2.js /tmp/tk_full.jsonl --win 3227-6000 [--xcheck /tmp/route_x.jsonl] */
const fs=require("fs");
const a=process.argv.slice(2), arg=(n,d)=>{const i=a.indexOf(n);return i>=0?a[i+1]:d;};
const ev=fs.readFileSync(a[0],"utf8").trim().split("\n").map(l=>JSON.parse(l));
const [W0,W1]=arg("--win","3227-6000").split("-").map(v=>parseInt(v,10));
const inW=f=>f>=W0&&f<W1;
const cnt=xs=>xs.reduce((o,x)=>(o[x]=(o[x]||0)+1,o),{});
const show=o=>Object.entries(o).sort((x,y)=>x[0]-y[0]).map(([k,v])=>k+":"+v).join(" ");
const by=t=>ev.filter(e=>e.t===t);
/* 运动 handler 集合 M：由 P5b9 从 K 的 JSR 站点反查向量表 $80CA 得到（非人肉认定），
 * 这里按挂点 tag 表达：H0=$81CA H1=$81F2 H2=$825C H8=$83AD H26=$87BF H27=$8803 H56=$8E4C */
const HT={H0:0,H1:1,H2:2,H8:8,H26:26,H27:27,H56:56};
const M=new Set(Object.values(HT));
const HOF={};   // 事件 tag → $43,x 选择子（route 上的 h 应与进入的 handler 一致）
for(const [k,v] of Object.entries(HT)) HOF[v]=k;

/* ---------- 圈(tick)表 ---------- */
/* 圈状态取自 lapend 摘要（记录器在下一圈圈头落下时发出，链跨 vblank 也不丢）；
 * 窗口第一圈的头可能在窗外（f3225）⇒ 标 partial，只用于计数核对，不参与间隔统计。*/
const lap=new Map();
for(const e of by("lapend")) lap.set(e.lap,{lap:e.lap,f0:e.f0,chain:e.chain,fast:e.fast,partial:e.f0<W0});
for(const e of by("head")){ const L=lap.get(e.lap); if(L) L.a4=e.a4; }
for(const e of by("tickinc")){ const L=lap.get(e.lap); if(L) L.tick=e.a4; }
const laps=[...lap.values()].sort((x,y)=>x.lap-y.lap);
const fullLaps=laps.filter(L=>!L.partial);
/* 链圈只数**完整圈**：窗口第一圈的头在窗外时，它自己的 ring/scan/route 事件多半也在窗外
   （本带实测窗首 f3225 那一圈的链事件落在 f3225/3226，窗从 3227 起）⇒ 若把它算进链圈，
   [A] 的 scan=7×链圈 与 ring=链圈 会假失败，[D] 也会凭空多出 7 个「未扫描」样本。*/
const chainLaps=laps.filter(L=>L.chain&&!L.partial);
console.log("== 输入 "+a[0]+"  事件 "+ev.length+"  窗 "+W0+".."+(W1-1));

console.log("\n[A] 通道互校（本工具的 compiled 派发挂点 vs motion_probe route 模式**同一机制**的独立一遍跑）"
  +"\n     ⇒ 同口径复现校核：两条通道现在都是「cpu.compiled[ph] 被派发=该址指令真入口」，"
  +"差异只可能来自工具自身的取样/归属实现（本批正是靠它抓到 motion_probe 用 hand、本工具用 h 的字段名差异）");
{ const K=by("K").filter(e=>inW(e.f)), R=by("route").filter(e=>inW(e.f));
  const nIn=(t)=>by(t).filter(e=>inW(e.f)).length;
  console.log("  派发口径: 圈="+laps.length+"(完整 "+fullLaps.length+"，部分 "+laps.filter(L=>L.partial).length    +") 链圈(完整)="+chainLaps.length+"[旧口径含部分圈="+laps.filter(L=>L.chain).length+"]"
    +"  ring="+nIn("ring")+" scan="+nIn("scan")+" route="+nIn("route")+" K="+nIn("K")    +" K0(d=0早返)="+nIn("K0"));
  const hs=cnt(by("H0").concat(by("H1"),by("H2"),by("H8"),by("H26"),by("H27"),by("H56")).filter(e=>inW(e.f)).map(e=>e.t));
  const hsum=Object.values(hs).reduce((x,y)=>x+y,0);
  console.log("  handler 入口按 tag="+show(cnt(by("H0").concat(by("H1"),by("H2"),by("H8"),by("H26"),by("H27"),by("H56")).filter(e=>inW(e.f)).map(e=>e.t)))
    +"  合计="+hsum);
  const arms=cnt(by("A0").concat(by("A1"),by("A2"),by("A3")).filter(e=>inW(e.f)).map(e=>e.t));
  const asum=Object.values(arms).reduce((x,y)=>x+y,0);
  console.log("  四臂="+show(arms)+"  合计="+asum);
  console.log("  恒等式 Σhandler=K : "+(hsum===K.length?"✓ ":"✗ ")+hsum+"="+K.length
    +"    K=K0+Σ臂 : "+(K.length===by("K0").filter(e=>inW(e.f)).length+asum?"✓":"✗")
    +"  ("+K.length+"="+by("K0").filter(e=>inW(e.f)).length+"+"+asum+")");
  console.log("  恒等式 scan=7×链圈 : "+(by("scan").filter(e=>inW(e.f)).length===7*chainLaps.length?"✓":"✗")
    +"  "+by("scan").filter(e=>inW(e.f)).length+" vs "+(7*chainLaps.length)
    +"    ring=链圈 : "+(by("ring").filter(e=>inW(e.f)).length===chainLaps.length?"✓":"✗"));
  const xc=arg("--xcheck",null);
  if(xc){ const E=fs.readFileSync(xc,"utf8").trim().split("\n").map(l=>JSON.parse(l));
    const xK=E.filter(e=>e.t==="K"&&inW(e.f)), xR=E.filter(e=>e.t==="route"&&inW(e.f));
    const ms=(xs,f)=>{const o={};for(const x of xs){const k=f(x);o[k]=(o[k]||0)+1;}return o;};
    const cmp=(A,B,fa,fb,name)=>{ const oa=ms(A,fa),ob=ms(B,fb);
      let m1=0,m2=0; for(const k in oa) m1+=Math.max(0,oa[k]-(ob[k]||0));
      for(const k in ob) m2+=Math.max(0,ob[k]-(oa[k]||0));
      console.log("  "+name+": 本工具="+A.length+" probe="+B.length+"  本工具缺="+m2+" probe缺="+m1
        +(m1+m2===0?"  ⇒ 两通道多重集相等 ✓":"  ⇒ 有差异，看下面前 5 个"));
      if(m1+m2){ const ka=new Set(Object.keys(oa)),kb=new Set(Object.keys(ob));
        console.log("     仅 compiled: "+[...kb].filter(k=>!ka.has(k)).slice(0,5).join(" ")||"-")
          ;console.log("     仅 onEnd : "+[...ka].filter(k=>!kb.has(k)).slice(0,5).join(" ")||"-"); } };
    cmp(K,xK,e=>"f"+e.f+":s"+e.s+":d"+e.d,e=>"f"+e.f+":s"+e.slot+":d"+e.d,"K(f,槽,d)");
    cmp(R,xR,e=>"f"+e.f+":s"+e.s+":h"+e.h,e=>"f"+e.f+":s"+e.slot+":h"+(e.hand&0x7f),"route(f,槽,$43低7位)"); } }

console.log("\n[B] tick 轴 L1：路由∈M ⇔ 内核调用（以 (lap,槽) 为键，不再以帧为键）");
const route=by("route").filter(e=>inW(e.f)), K=by("K").filter(e=>inW(e.f));
{ const key=(f)=>f; const Rm=route.filter(e=>M.has(e.h)), Ro=route.filter(e=>!M.has(e.h));
  const kset=cnt(K.map(e=>e.lap+":"+e.s)), rset=cnt(Rm.map(e=>e.lap+":"+e.s));
  let miss=0,extra=0; for(const k in rset) miss+=Math.max(0,rset[k]-(kset[k]||0));
  for(const k in kset) extra+=Math.max(0,kset[k]-(rset[k]||0));
  console.log("  路由∈M="+Rm.length+"  路由∉M="+Ro.length+"  K="+K.length
    +"  M 内路由有 K 缺失="+miss+"  K 无对应 M 内路由="+extra+(miss+extra===0?"  ⇒ L1 在 tick 轴成立 ✓":""));
  const klap=cnt(K.map(e=>(lap.get(e.lap)||{}).chain?1:0));
  console.log("  K 落在链圈/非链圈="+show(klap)+"  ⇒ 非链圈(暂停)零内核调用="+(klap[0]===undefined||klap[0]===0?"✓":"✗"));
  console.log("  M 外路由所在圈里该槽出现 K 的次数="
    +Ro.filter(e=>K.some(k=>k.lap===e.lap&&k.s===e.s&&k.d>0)).length+"（应为 0；d=0 的 K 见下面 [D] 的早返列）");
  console.log("  K 的 caller 分布(top6)="+Object.entries(cnt(K.map(e=>e.caller))).sort((x,y)=>y[1]-x[1]).slice(0,6).map(([k,v])=>k+"×"+v).join(" ")); }

console.log("\n[C] 派发节拍（**tick 单位**）：每槽 K(d>0) 的 tick 间隔分布");
for(let s=0;s<7;s++){ const ls=K.filter(e=>e.s===s&&e.d>0).map(e=>e.lap).sort((x,y)=>x-y);
  if(!ls.length){ console.log("  s"+s+": 无"); continue; }
  const g=cnt(ls.slice(1).map((v,i)=>v-ls[i]));
  const within=chainLaps.filter(L=>true).length;
  console.log("  s"+s+": K(d>0)="+ls.length+"  间隔(tick)="+show(g)
    +"  占链圈比例="+(100*ls.length/chainLaps.length).toFixed(1)+"%"); }

console.log("\n[D] 每个 (链圈,槽) 的派发裁决表（参数有效 ⇏ 运动 的直接量化）");
{ const scan=by("scan").filter(e=>inW(e.f)), ent=by("enter").filter(e=>inW(e.f));
  const rBy=new Map(route.map(e=>[e.lap+":"+e.s,e])), kBy=new Map(K.map(e=>[e.lap+":"+e.s,e])),
        eBy=new Map(ent.map(e=>[e.lap+":"+e.s,e])), sBy=new Map(scan.map(e=>[e.lap+":"+e.s,e]));
  const rows=[]; let n=0;
  for(const L of chainLaps) for(let s=0;s<7;s++){ const k=L.lap+":"+s;
    const sc=sBy.get(k), r=rBy.get(k), e=eBy.get(k), kk=kBy.get(k); n++;
    let verdict;
    if(!sc) verdict="未扫描";
    else if(!(sc.v&0x80)) verdict="扫描门 bit7 挡";
    else if(sc.v&0x20) verdict="扫描门 bit5 挡";
    else if(!r) verdict="进了 enter 但无 route";
    else if(!M.has(r.h)) verdict="路由到非运动 handler";
    else if(!kk) verdict="路由∈M 但无 K(反例!)";
    else if(kk.d===0) verdict="调内核但 d=0 早返";
    else verdict="有效运动 K(d>0)";
    rows.push({lap:L.lap,f0:L.f0,s,d:sc?sc.d:-1,v:verdict}); }
  const vc=cnt(rows.map(r=>r.v));
  console.log("  (链圈,槽) 样本="+n+"  裁决分布="+Object.entries(vc).sort((x,y)=>y[1]-x[1]).map(([k,v])=>k+"×"+v).join("  "));
  const bad=rows.filter(r=>r.v==="路由∈M 但无 K(反例!)");
  console.log("  反例(路由∈M 却无 K)="+bad.length+(bad.length?"  前 5: "+bad.slice(0,5).map(r=>"lap"+r.lap+"f"+r.f0+"s"+r.s).join(" "):"  ⇒ 与 L1 一致"));
  /* d≠0 却没动的人：把原因拆开 */
  const stalled=rows.filter(r=>r.d>0&&r.v!=="有效运动 K(d>0)");
  console.log("  d>0 但未有效运动的 (链圈,槽)="+stalled.length+"  原因="+Object.entries(cnt(stalled.map(r=>r.v))).sort((x,y)=>y[1]-x[1]).map(([k,v])=>k+"×"+v).join("  "));
  global.__rows=rows; }

console.log("\n[E] P5b8 遗留样本逐 tick 复算：s2 f3995..4435「440 帧只派发 20 次」");
{ const rows=global.__rows.filter(r=>r.s===2&&r.f0>=3995&&r.f0<=4435);
  const seg={}; for(const r of rows) seg[r.v]=(seg[r.v]||0)+1;
  console.log("  该窗内 s2 的链圈样本="+rows.length+"  裁决="+Object.entries(seg).map(([k,v])=>k+"×"+v).join("  "));
  const k2=K.filter(e=>e.s===2&&e.d>0&&e.f>=3995&&e.f<=4435);
  console.log("  窗内 s2 的 K(d>0)="+k2.length+"（P5b8 记的是 20）  其 tick="+k2.map(e=>e.lap).join(","));
  const noK=rows.filter(r=>r.v!=="有效运动 K(d>0)").slice(0,6);
  console.log("  前 6 条非派发样本: "+noK.map(r=>"lap"+r.lap+"/f"+r.f0+"/"+r.v+"(d="+r.d+")").join("  ")); }

console.log("\n[F] 快慢道分段 × 派发率（tick 轴；P5b11 的 6 段）");
{ const segs=[]; let cur=null;
  for(const L of laps){ if(!cur||cur.k!==L.chain){ if(cur)segs.push(cur); cur={k:L.chain,a:L.f0,b:L.f0,n:1}; }
    else { cur.b=L.f0; cur.n++; } }
  if(cur) segs.push(cur);
  for(const sgm of segs){ const ls=laps.filter(L=>L.f0>=sgm.a&&L.f0<=sgm.b);
    const kk=K.filter(e=>e.d>0&&ls.some(L=>L.lap===e.lap)).length;
    console.log("  "+(sgm.k?"慢道":"快道(暂停)")+" f"+sgm.a+".."+sgm.b+"  tick="+sgm.n
      +"  链圈="+ls.filter(L=>L.chain).length+"  K(d>0)="+kk
      +"  每 tick 有效运动事件="+(sgm.n?(kk/sgm.n).toFixed(2):"-")); } }
