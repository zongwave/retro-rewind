"use strict";
/* P5b19 · handler 选择子的**带作用域**分析（取证，零规则落地）。
 * 要回答的是 P5b18 留下的头号问题：「含运动尾的 handler 索引集合 M 到底随什么变化」。
 *   P5b18 的发现是「M=[0,1,2,8,26,27,56]（play1）换到 advL3 就少了 4 个」——那是**带观测集合**，
 *   写成规则就等于把一条带当常量。本工具换一个问法：
 *     ① ROM 里**静态含运动尾**的索引到底有多少个？（向量表 ph$80CA 128 项全扫，跟 JSR/JMP、
 *        相对分支目标、span 末尾直落三类边，见 selector_static.motionTailOf）
 *     ② 某条带上「路由过的索引 R」「产生内核调用的索引 P」与那个静态集合 T 是什么关系？
 *        （四条检查，任何一条有反例就说明「含尾⇔调用内核」不成立）
 *     ③ 带与带的差异由什么造成？——由**装载站**：谁把哪个值写进 $43,x（selector_life.js 的
 *        写手归属），于是「M 随什么变化」变成可列出的事实，而不是猜测。
 * 口径不新造：静态侧只用 selector_static（P5b14/P5b18 同一份），写手侧读 selector_life.js 的
 * 事件流，路由/内核侧读 state_stream_rk.js 的派发层事件（P5b9/P5b10 口径）。
 * ── 本工具把「谁装载了这个索引」拆成两类写入（口径纯观测，不建模型）───────────
 *   产生型＝(post&$7F)!=(pre&$7F)：低 7 位（＝handler 索引）真的被换掉了；
 *   保持型＝(post&$7F)==(pre&$7F)：只动 bit7（如 ph$a028 「ora #$80」族），没换索引。
 *   不这样分，每个索引都会显示「两个写站各写一半次数」，看着像两个装载者，其实其中
 *   一个只是停用闸门在给旧索引盖 bit7。
 * ── 值来源有**两层**，各有自己的盲区（[S3] 逐条量化，别让一层替另一层背书）────────
 *   feeder 层＝采集器事件里的 fk/ok（按静态反汇编找装载指令）；
 *   装载站层＝dph/dt/dp/dpok（按「最近一次真正执行过的赋值指令」＋该指令自身操作数预测）。
 * 用法: node tools/selector_band.js /tmp/p5b19/sl_play1.jsonl /tmp/p5b18/base.json \
 *          --label play1 [--focus 101,106,107,108] */
const fs=require("fs"), path=require("path");
const SS=require("./selector_static.js");
const argv=process.argv.slice(2), arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const LIFE=argv[0], RK=argv[1];
if(!LIFE||!RK) throw new Error("用法: node tools/selector_band.js <selector_life.jsonl> <rk.json> [--label NAME] [--focus 101,106]");
const LABEL=arg("--label",path.basename(LIFE));
const FOCUS=(arg("--focus","")).split(",").filter(s=>s!=="").map(Number);
const ph$=(n)=>"ph$"+Number(n).toString(16);
const pad=(s,n)=>String(s).padEnd(n);
const L=fs.readFileSync(LIFE,"utf8").trim().split("\n").map(JSON.parse);
const d=JSON.parse(fs.readFileSync(RK,"utf8"));
/* ── [S0] 静态含尾集合 T（与带无关，是 ROM 的性质）──────────────────────────────── */
const tails=[], kinds={kernel:0,tail9:0,none:0,unattributed:0};
for(let i=0;i<128;i++){ const t=SS.motionTailOf(i); kinds[t.kind]++;
  if(t.kind==="kernel"||t.kind==="tail9") tails.push({i,t}); }
const T=new Set(tails.map(x=>x.i));
console.log("# P5b19 选择子的带作用域分析　带="+LABEL+"　写手源="+LIFE+"　派发源="+RK);
console.log("## [S0] 静态闭合：handler 向量表 ph$80CA 全 128 项扫完（与带无关）");
console.log("  含运动尾="+T.size+" 项　无尾="+(128-T.size)+" 项　按通路类型="+JSON.stringify(kinds)
  +"（kernel=例程可达链上有 JSR/JMP $9E38；tail9=可达 ph$9fbf 直线三连；unattributed=向量未归属）");
console.log("  含尾索引: "+tails.map(x=>x.i+(x.t.kind==="tail9"?"*":"")).join(","));
console.log("  （*＝经 ph$9fbf 那条公共尾巴；通路链见附录，不在此重复）");
/* ── [S1] 本带的 R / P 与 T 的关系 ─────────────────────────────────────────────── */
const routed=new Map(), rSlots=new Map();
for(const x of d.route2){ routed.set(x[3],(routed.get(x[3])||0)+1);
  if(!rSlots.has(x[3])) rSlots.set(x[3],new Set()); rSlots.get(x[3]).add(x[2]); }
const kp=new Map(), kSlots=new Map();
for(const x of d.K){ kp.set(x[5],(kp.get(x[5])||0)+1);
  if(!kSlots.has(x[5])) kSlots.set(x[5],new Set()); kSlots.get(x[5]).add(x[2]); }
const R=new Set(routed.keys()), P=new Set(kp.keys());
const c1=[...P].filter(i=>!T.has(i));
const c2=[...R].filter(i=>T.has(i)&&!P.has(i));
const negR=[...R].filter(i=>!T.has(i));
const negK=negR.reduce((t,i)=>t+(kp.get(i)||0),0);
console.log("## [S1] 本带三个集合的关系（R=路由过的索引 P=产生内核调用的索引 T=静态含尾）");
console.log("  |R|="+R.size+"　|R∩T|="+[...R].filter(i=>T.has(i)).length+"　|R\\T|="+negR.length
  +"（这些索引路由 "+negR.reduce((t,i)=>t+routed.get(i),0)+" 次）　|P|="+P.size
  +"　|T\\R|="+[...T].filter(i=>!R.has(i)).length+"（本带没路由到的含尾索引）");
console.log("  ① P 里有静态无尾的索引（＝存在未登记的第三条通道）="+c1.length+(c1.length?" "+c1.join(","):"（必须 0）"));
console.log("  ② 路由到含尾索引却没产生任何内核调用（＝尾巴不必达）="+c2.length
  +(c2.length?" "+c2.map(i=>i+"(路由"+routed.get(i)+"次)").join(" "):"（必须 0）"));
console.log("  ③ 静态无尾索引产生的内核调用数（负对照）="+negK+"（必须 0）");
console.log("  ④ 每个含尾索引的路由次数与内核调用次数是否逐项相等: "
  +([...R].filter(i=>T.has(i)).every(i=>routed.get(i)===kp.get(i))?"**是**":"**否**（见下表）"));
console.log("  本带路由事件触及的槽="+[...new Set(d.route2.map(x=>x[2]))].sort().join(",")
  +"　产生内核调用的槽="+[...new Set(d.K.map(x=>x[2]))].sort().join(",")
  +"　（「M 随什么变化」的第一层候选：带内被扫描放行的槽集合）");
console.log("  逐项（索引 静态通路 / 路由槽 / 路由次数 / 内核次数）：");
for(const i of [...R].sort((a,b)=>a-b)) console.log("    idx "+String(i).padStart(3)+"  "
  +(T.has(i)?("含尾 "+tails.find(x=>x.i===i).t.hops.join(" | ")):"**无尾**")
  +"　槽 "+[...rSlots.get(i)].sort().join("")+"　路由 "+routed.get(i)+"　K "+(kp.get(i)||0));
/* ── [S2] 装载解释：逐取值 → 逐写站 → 装载站＋低 7 位转移 ─────────────────────── */
const W=L.filter(e=>e.t==="W"&&e.selSlot!==null&&e.selSlot!==undefined);
const ord=new Map(W.map((e,i)=>[e,i]));            /* 文件序＝发射序，用作同帧内的先后 */
const low7=(v)=>v&0x7f, b7=(v)=>(v&0x80)?1:0;
const byVal=new Map();
for(const e of W){ const v=low7(e.post);
  if(!byVal.has(v)) byVal.set(v,{n:0,prod:0,keep:0,slots:new Set(),f0:e.f,f1:e.f,b7:0,rmw:0,sites:new Map()});
  const b=byVal.get(v); b.n++; b.slots.add(e.selSlot); b.f1=e.f;
  const produce=low7(e.post)!==low7(e.pre); if(produce)b.prod++; else b.keep++;
  if(b7(e.post))b.b7++; if(e.rmw)b.rmw++;
  const sk=e.ip+"|"+e.txt+"|"+(e.own||"UNPROVEN");
  if(!b.sites.has(sk)) b.sites.set(sk,{n:0,prod:0,keep:0,slots:new Set(),load:new Map(),tr:new Map(),
      caller:new Map(),feeder:new Map(),f0:e.f,f1:e.f});
  const s=b.sites.get(sk); s.n++; if(produce)s.prod++; else s.keep++; s.slots.add(e.selSlot); s.f1=e.f;
  const lk=e.dph?(e.dph+"|"+e.dt+"|"+(e.dpsrc||"?")):"(装载站缺失)";
  s.load.set(lk,(s.load.get(lk)||0)+1);
  const tk=low7(e.pre)+"→"+low7(e.post); s.tr.set(tk,(s.tr.get(tk)||0)+1);
  const ck=(e.c0&&e.c0.own)?e.c0.own:"(栈上无已证例程)"; s.caller.set(ck,(s.caller.get(ck)||0)+1);
  if(e.fk) s.feeder.set(e.fk+(e.arm==="(未定臂)"?"/未定臂":""),(s.feeder.get(e.fk+(e.arm==="(未定臂)"?"/未定臂":""))||0)+1); }
const dumpSite=(sk,s,indent)=>{ const [ip,txt,own]=sk.split("|");
  console.log(indent+pad(ph$(ip)+" "+txt,26)+"@"+pad(own,32)+" n="+pad(s.n,4)
    +" 产生型"+s.prod+"/保持型"+s.keep+" 槽"+[...s.slots].sort().join("")+" f"+s.f0+".."+s.f1);
  console.log(indent+"    装载站(逐站): "+[...s.load.entries()].sort((a,b)=>b[1]-a[1]||a[0].localeCompare(b[0]))
    .map(([k,n])=>{const [p,t,src]=k.split("|");return (p==="(装载站缺失)"?p:ph$(p)+" ")+t+"["+src+"]×"+n;}).join("  "));
  console.log(indent+"    低7位转移: "+[...s.tr.entries()].sort((a,b)=>b[1]-a[1]||a[0].localeCompare(b[0]))
    .map(([k,n])=>k+"×"+n).join(" "));
  console.log(indent+"    调用者: "+[...s.caller.entries()].sort((a,b)=>b[1]-a[1]||a[0].localeCompare(b[0]))
    .map(([k,n])=>k+"×"+n).join(" ")+"　feeder分类: "+[...s.feeder.entries()].sort((a,b)=>b[1]-a[1])
    .map(([k,n])=>k+"×"+n).join(" ")); };
console.log("## [S2] 装载解释（写手/装载站归属来自 selector_life.js；产生型＝低 7 位被换掉，保持型＝只动 bit7）");
console.log("  带内选择子写入事件="+W.length+"　不同取值="+byVal.size
  +"　产生型="+W.filter(e=>low7(e.post)!==low7(e.pre)).length+"　保持型="+W.filter(e=>low7(e.post)===low7(e.pre)).length);
const mark=(v)=>P.has(v)?"[产生K]":(R.has(v)?"[路由过]":(T.has(v)?"[含尾未路由]":"[无尾]"));
const inUse=(v)=>P.has(v)||R.has(v)||FOCUS.includes(v);
for(const v of [...byVal.keys()].sort((a,b)=>(inUse(b)-inUse(a))||(T.has(b)-T.has(a))||a-b)){
  const b=byVal.get(v);
  if(!inUse(v)){ continue; }
  console.log("  idx "+pad(v,4)+mark(v)+" 写 "+b.n+"（产生 "+b.prod+"／保持 "+b.keep+"）槽 "
    +[...b.slots].sort().join("/")+" f"+b.f0+".."+b.f1+" bit7 置位 "+b.b7+" 次 RMW "+b.rmw+" 次"
    +(FOCUS.includes(v)?"  **focus**":""));
  for(const [sk,s] of [...b.sites.entries()].sort((a,b)=>b[1].n-a[1].n||a[0].localeCompare(b[0]))) dumpSite(sk,s,"      ");
}
if(FOCUS.length){ const miss=FOCUS.filter(v=>!byVal.has(v));
  for(const v of miss) console.log("  focus idx "+v+"：本带**没有任何** $43,x 写入记录"
    +(R.has(v)?"，但该索引本带路由过 "+routed.get(v)+" 次 ⇒ **装载归属缺口**（值在窗口前已写入或写在窗口外），须单独取证"
             :"，且本带路由 0 次 ⇒ 与「本带没激活该索引」自洽，不属归属缺口")); }
/* ── [S3] 值来源两层审计：feeder 层 vs 装载站层，各自盲区量化 ─────────────────── */
const cls=(e)=>{ const bank=e.ip>=0x10000?"bank>=8":"bank0-7";
  return e.txt+"["+bank+(e.rmw?"+RMW":"")+"]"; };
const tally=(arr,f)=>{ const m=new Map(); for(const e of arr){const k=f(e);m.set(k,(m.get(k)||0)+1);}
  return [...m.entries()].sort((a,b)=>b[1]-a[1]||a[0].localeCompare(b[0])).map(([k,n])=>k+"×"+n).join(" "); };
console.log("## [S3] 值来源两层审计（同一批选择子写入，两层各算一次命中/反例/不可判）");
{ const okf=W.filter(e=>e.ok===1).length, badf=W.filter(e=>e.ok===0), nulf=W.filter(e=>e.ok==null);
  const okd=W.filter(e=>e.dpok===1).length, badd=W.filter(e=>e.dpok===0), nuld=W.filter(e=>e.dpok==null);
  console.log("  feeder 层（事件字段 fk/ok，静态反汇编找装载指令）命中="+okf+" 反例="+badf.length+" 不可判="+nulf.length);
  console.log("    反例归类="+tally(badf,cls));
  console.log("    不可判归类="+tally(nulf,(e)=>e.fk+(e.arm==="(未定臂)"?"/未定臂":"")+"["+ (e.ip>=0x10000?"bank>=8":"bank0-7")+"]"));
  console.log("  装载站层（dph/dt/dp/dpok，最近一次执行的赋值指令＋其自身操作数）命中="+okd+" 反例="+badd.length+" 不可判="+nuld.length);
  console.log("    反例归类="+tally(badd,(e)=>ph$(e.ip)+" "+e.txt+"←装载站 ph$"+(e.dph||0).toString(16)+" "+e.dt)); }
{ /* taken 判定口径自检：bank>=8 的分支记录 taken 是否可能为 1 */
  const lo=[],hi=[]; for(const e of W) for(const [b,t] of e.br) (b>=0x10000?hi:lo).push(t);
  const sum=(a)=>a.reduce((x,y)=>x+y,0);
  console.log("  分支环 taken 记录自检（写手事件携带的最近 16 条分支）：bank0-7 条数="+lo.length
    +" taken=1 计数="+sum(lo)+"　bank>=8 条数="+hi.length+" taken=1 计数="+sum(hi));
  console.log("    ⇒ 判定式是「c.pc===info.target」，而 c.pc 是**逻辑** PC、info.target 是**物理**址："
    +"物理 bank>=8 映射进 $8000/$A000 窗口后两者数值不等 ⇒ 这类分支永远记成 not taken。");
  console.log("    影响面＝采集器 [K] 段的「多臂常数定臂」（L.arm）；装载站层不用 taken ⇒ 本批装载归属不依赖这条口径。"); }
/* ── [S4] 反证与盲区 ───────────────────────────────────────────────────────────── */
const writtenButNotRouted=[...byVal.keys()].filter(v=>!R.has(v)).sort((a,b)=>a-b);
const routedButNotWritten=[...R.keys()].filter(v=>!byVal.has(v)).sort((a,b)=>a-b);
console.log("## [S4] 反证与盲区");
console.log("  写过但本窗口从未路由的取值="+writtenButNotRouted.length+" 个: "
  +writtenButNotRouted.map(v=>v+"×"+byVal.get(v).n).join(" "));
for(const v of writtenButNotRouted){ const evs=W.filter(e=>low7(e.post)===v);
  let sameFrame=0,other=0; const det=[];
  for(const e of evs){ const i=ord.get(e); let nx=null;
    for(let k=i+1;k<W.length;k++){ if(W[k].selSlot!==e.selSlot) continue; nx=W[k]; break; }
    if(nx&&nx.f===e.f){ sameFrame++; det.push("f"+e.f+"槽"+e.selSlot+"→下一次写该槽 f"+nx.f+" "+ph$(nx.ip)+" 值"+low7(nx.post)); }
    else other++; }
  console.log("    idx "+v+"：同帧内同槽紧接着又被改写 "+sameFrame+"/"+evs.length+" 例"
    +(sameFrame?"（⇒「写完立刻被别处改写」这条解释在这些例子上是**直证**，不是假设）":"")
    +"；其余 "+other+" 例未见同帧改写（可能是被 bit7 门挡住／写在路由窗口外，本批不裁决）");
  for(const x of det.slice(0,4)) console.log("      "+x); }
console.log("  （以上说明「写入」≠「路由」：装载次数不能当派发次数用）");
console.log("  路由过但本窗口没有写入记录的索引="+routedButNotWritten.length+" 个: "
  +(routedButNotWritten.length?routedButNotWritten.join(" "):"无"));
console.log("    （若有，说明该值在窗口开始前就已在 $43,x 里，装载归属必然缺一头）");
console.log("  含尾但本带从未路由="+[...T].filter(i=>!R.has(i)).sort((a,b)=>a-b).join(",")
  +"　（这些索引在别的带／别的关卡里可能激活 ⇒ 任何「M 等于某七个索引」的表述都是带观测集合）");
