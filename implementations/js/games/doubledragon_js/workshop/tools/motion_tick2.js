"use strict";
/* P5b11 离带分析器：把 motion_tick.js 的事件流折成「逻辑 tick(主循环圈)」表，并做恒等式核对。
 * 回答四个问题（顺序即输出顺序）：
 *   A 通道互校：NMI↔视频帧、tickinc↔圈、$F1/$04A5 写入 PC 与静态指令是否对得上
 *   B 每圈表  ：起始帧 / 走没走快道 / 有没有调运动链 / 等待环自旋数 / 出环支 / 圈跨度(帧)
 *   C 间隔分布：圈跨度分布、链入口间隔分布、与 P5b10 读数的对账
 *   D 环外归属：连续没有 head 的帧段（调度链停摆区），以及 NMI 变体在这些区的分布
 * 用法: node tools/motion_tick2.js /tmp/tick_full.jsonl [--win 3227-6000] [--laps 20] */
const fs=require("fs");
const a=process.argv.slice(2), arg=(n,d)=>{const i=a.indexOf(n);return i>=0?a[i+1]:d;};
const ev=fs.readFileSync(a[0],"utf8").trim().split("\n").map(l=>JSON.parse(l));
const [W0,W1]=(arg("--win","0-6000").split("-")).map(v=>parseInt(v,10));
const inW=(f)=>f>=W0&&f<W1;
const by=(t)=>ev.filter(e=>e.t===t);
const cnt=(xs)=>xs.reduce((o,x)=>(o[x]=(o[x]||0)+1,o),{});
const show=(o)=>Object.entries(o).sort((x,y)=>x[0]<y[0]?-1:1).map(([k,v])=>k+":"+v).join(" ");
const N=(x)=>String(x).padStart(6);

console.log("== 输入 "+a[0]+"  事件 "+ev.length+"  分析帧窗 "+W0+".."+(W1-1));

/* ---------- A 通道互校 ---------- */
const frames=by("frame"), heads=by("head"), ticks=by("tickinc");
const NMIS=["nmi_inc_eb5e","nmi_inc_eb92","nmi_inc_ebf7"];   // 三个 NMI 变体各自的 INC $F1 站
const nmiInc=NMIS.flatMap(t=>by(t));
console.log("\n[A] 通道互校");
console.log("  视频帧="+frames.length+"  NMI(三个 INC 站合计)="+nmiInc.length+"  按站 "+show(cnt(nmiInc.map(e=>e.t)))
  +"  ⇒ 每帧 NMI 数="+(nmiInc.length/frames.length).toFixed(3));
{ const c={}; for(const e of nmiInc) c[e.f]=(c[e.f]||0)+1;
  const o={}; for(const f in c) o[c[f]]=(o[c[f]]||0)+1;
  console.log("  NMI 每帧分布="+show(o)+"  (键=该帧 NMI 次数, 值=帧数; 未列出的帧 = 0 次)") ; }
console.log("  主循环 head="+heads.length+"  tickinc=$04A5++="+ticks.length+"  ⇒ 差="+(heads.length-ticks.length)
  +"(末圈未走到 $EDE9 即收尾，属预期)");
console.log("  head 每帧最多="+Math.max(...Object.values(cnt(heads.map(e=>e.f))))+" 圈/帧");
{ const w=(t)=>by(t);
  for(const [t,stat] of [["Wf1","$F1"],["W4a5","$04A5"]]){
    const e=w(t); console.log("  写入通道 "+stat+"：事件="+e.length+"  按 PC "+show(cnt(e.map(x=>x.pc)))); } }
/* $04A5 是否单调 +1（按写入值序列检查回绕外的跳变） */
{ const v=by("W4a5").filter((e,i,arr)=>i===0||arr[i-1].pc!==e.pc||arr[i-1].v!==e.v-1); // RMW 双写：只留「非 +1 续写」
  console.log("  $04A5 单调性：INC 型写入(old,new 成对)之外的事件 "+v.length+" 条 ⇒ "+show(cnt(v.map(x=>x.pc)))); }

/* ---------- B 每圈表 ---------- */
const evs=ev.filter(e=>inW(e.f));
const laps=[]; let cur=null;
for(const e of evs){
  if(e.t==="head"){ if(cur) laps.push(cur); cur={f0:e.f,lap:e.lap,a4:e.a4,fast:null,chain:0,chainAt:null,spins:null,
      f1wait:null,eq2:null,cold:0,exit:null,framesInLap:1,s34:e.s34,s35:e.s35}; }
  if(!cur) continue;
  if(e.t==="br_fast") cur.fast=e.taken;
  else if(e.t==="jsr_fc43"){ cur.chain=1; cur.chainAt=e.f-cur.f0; }
  else if(e.t==="wait0") cur.f1wait=e.f1;
  else if(e.t==="waitx") cur.spins=e.spins;
  else if(e.t==="br_eq2") cur.eq2=e.taken;
  else if(e.t==="wait_cold") cur.cold=1;
  else if(/^jmp_/.test(e.t)) cur.exit=e.t;
  else if(e.t==="frame") cur.framesInLap=e.f-cur.f0+1;
}
if(cur) laps.push(cur);
console.log("\n[B] 每圈(逻辑 tick)统计  圈数="+laps.length);
console.log("  快道 br_fast(=$35 负 ⇒ BMI $EDD6 跳过整段 tick) taken 分布="+show(cnt(laps.map(l=>l.fast))));
console.log("  是否调运动链 jsr_fc43 分布="+show(cnt(laps.map(l=>l.chain))));
console.log("  快道×调链 交叉="+show(cnt(laps.map(l=>"fast"+l.fast+"/chain"+l.chain))));
console.log("  等待环出环 $EDDF BEQ 分布="+show(cnt(laps.map(l=>l.eq2)))+"(1=$F1==2 正常 0=进 $EDE1 冷支 $F1>2)"
  +"  实际走到冷支体="+laps.reduce((s,l)=>s+l.cold,0));
console.log("  等待环自旋次数分布(top)="+show(cnt(laps.map(l=>l.spins))).slice(0,200));
console.log("  出环支分布="+show(cnt(laps.map(l=>l.exit))));
console.log("  圈跨度(帧)分布="+show(cnt(laps.map(l=>l.framesInLap))));
console.log("  $F1@进入等待环分布="+show(cnt(laps.map(l=>l.f1wait))));
if(parseInt(arg("--laps","0"),10)>0){
  console.log("  前 "+arg("--laps")+" 圈明细: f0 快道 调链 自旋 F1@wait BEQ 冷 出环 跨度");
  for(const l of laps.slice(0,parseInt(arg("--laps"),10)))
    console.log("   "+[N(l.f0),N(l.fast),N(l.chain),N(l.spins),N(l.f1wait),N(l.eq2),N(l.cold),(l.exit||"-").padEnd(10),N(l.framesInLap)].join(" ")); }

/* ---------- C 间隔分布 ---------- */
const he=evs.filter(e=>e.t==="head").map(e=>e.f);
const ce=evs.filter(e=>e.t==="jsr_fc43");
const gaps=(xs)=>xs.slice(1).map((x,i)=>x-xs[i]);
console.log("\n[C] 间隔");
console.log("  head(圈)间隔="+show(cnt(gaps(he))));
console.log("  链入口 jsr_fc43 间隔="+show(cnt(gaps(ce.map(e=>e.f))))+"  入口数="+ce.length);
{ const d=ce.slice(1).map((e,i)=>e.a4-ce[i].a4);
  console.log("  相邻链入口之间 $04A5 增量="+show(cnt(d.map(x=>((x%256)+256)%256)))); }
console.log("  链入口占圈比例="+ce.length+"/"+laps.length);

/* ---------- D 环外归属 ---------- */
{ const set=new Set(he); const runs=[]; let s=null;
  for(const fr of frames){ const f=fr.f;
    if(!set.has(f)){ if(!s) s={a:f,b:f}; else s.b=f; }
    else if(s){ runs.push(s); s=null; } }
  if(s) runs.push(runs.length? {a:s.a,b:s.b}:s);
  const tot=runs.reduce((x,r)=>x+(r.b-r.a+1),0);
  console.log("\n[D] 无 head 的连续帧段："+runs.length+" 段，合计 "+tot+" 帧（占窗内 "+(100*tot/frames.length).toFixed(1)+"%）");
  const nmv=(t)=>{const s=new Set(by(t).filter(e=>inW(e.f)).map(e=>e.f));return s;};
  const va=nmv("nmi_inc_eb5e"),vb=nmv("nmi_inc_ebf7"),vc=nmv("nmi_inc_eb92");
  const inRun=(S,r)=>{let n=0;for(let f=r.a;f<=r.b;f++) if(S.has(f))n++;return n;};
  const top=runs.slice().sort((x,y)=>(y.b-y.a)-(x.b-x.a)).slice(0,parseInt(arg("--runs","8"),10));
  console.log("  最长的 "+top.length+" 段：区间 长度 段内NMI(A/B/C) 段末 $04A5 $34 $35");
  for(const r of top){ const end=frames.find(e=>e.f===r.b)||{};
    console.log("   f"+r.a+".."+r.b+"  "+N(r.b-r.a+1)+"  incEB5E="+inRun(va,r)+" incEBF7="+inRun(vb,r)+" incEB92="+inRun(vc,r)
      +"  a4="+end.a4+" s34="+(end.s34||0).toString(16)+" s35="+(end.s35||0).toString(16)); }
  console.log("  各 NMI 变体使用的帧数：$EB5E="+va.size+" $EBF7="+vb.size+" $EB92="+vc.size+"（三者互斥与否见下）");
  let both=0; for(const f of va) if(vb.has(f)||vc.has(f)) both++; for(const f of vb) if(vc.has(f)) both++;
  console.log("  同帧出现两种变体的帧数="+both); }

/* ---------- E 快道/慢道成段结构 ---------- */
console.log("\n[E] 快道($35 bit7)/慢道成段结构");
{ const runs=[]; let r=null;
  const push=()=>{ if(r) runs.push(r); r=null; };
  for(const l of laps){ const k=l.fast;
    if(!r||r.k!==k){ push(); r={k,a:l.f0,b:l.f0,n:1,a4a:l.a4,a4b:l.a4}; }
    else { r.b=l.f0;r.n++;r.a4b=l.a4; } }
  push();
  const tot=(k)=>laps.filter(l=>l.fast===k).length;
  console.log("  快道圈="+tot(1)+"  慢道圈="+tot(0)+"  段数="+runs.length);
  const hist={}; for(const r of runs) hist[r.n]=(hist[r.n]||0)+1;
  console.log("  段长(圈数)分布="+show(hist));
  const top=runs.slice().sort((x,y)=>y.n-x.n).slice(0,parseInt(arg("--runs","8"),10));
  console.log("  最长的 "+top.length+" 段：k(1=快道) 起帧..止帧 圈数 Δ$04A5(按字节回绕) 期望=(n-1) mod 256");
  // $04A5 是 8 位计数器，段内跨 256 会回绕：直接相减会印出 -126/-57 这类假负数。
  // 按字节回绕后应等于 (n-1) mod 256（每圈恰好 +1；圈数 n ⇒ 首末差 n-1）。
  const wrap8=(d)=>((d%256)+256)%256;
  for(const r of top){ const got=wrap8(r.a4b-r.a4a); const exp=wrap8(r.n-1);
    console.log("   k="+r.k+"  f"+r.a+".."+r.b+"  n="+r.n+"  Δa4="+got+"  exp="+exp+(got===exp?"  ✓":"  ✗")); }
  console.log("  圈读到的 $34 取值分布="+show(cnt(laps.map(l=>l.s34)))+"（三道键位门与 $34&8 门的输入；全 0 ⇒ 带内不出环）");
  /* $35 用**判定时刻**读数（br_fast 事件），不是圈头读数——圈头与 $ED92 之间隔着 JSR $E7A2/JSR $EEE4，
   * 实测有圈在这两段里改过 $35，用圈头值会出现「$35=128 但 br_fast 未跳转」的假矛盾。*/
  const bf=evs.filter(e=>e.t==="br_fast");
  console.log("  判定时刻(br_fast $ED94)的 $35 分布="+show(cnt(bf.map(e=>e.s35))));
  console.log("  快道圈 br_fast.s35="+show(cnt(bf.filter(e=>e.taken===1).map(e=>e.s35)))
    +"  慢道圈 br_fast.s35="+show(cnt(bf.filter(e=>e.taken===0).map(e=>e.s35))));
  console.log("  头注：快/慢道只由 $35 bit7 决定；低 6 位在本带恒 0。"); }

/* ---------- F 写入归属：谁在动 $F1/$04A5/$34/$35 ---------- */
console.log("\n[F] 写入归属（本机 RMW 每次执行发两条：旧值+新值 ⇒ 执行数≈事件数/2）");
for(const t of ["Wf1","W4a5","W34","W35"]){ const e=ev.filter(x=>x.t===t); if(!e.length) continue;
  const g={}; for(const x of e){ const k=x.pc; (g[k]=g[k]||{n:0,f0:x.f,f1:x.f}).n++; if(x.f<g[k].f0)g[k].f0=x.f; if(x.f>g[k].f1)g[k].f1=x.f; }
  console.log("  "+t+" 事件="+e.length);
  for(const k of Object.keys(g).sort((x,y)=>g[y].n-g[x].n))
    console.log("    "+k+"  事件="+String(g[k].n).padStart(6)+"  帧域 f"+g[k].f0+".."+g[k].f1); }

/* ---------- G 链入口间隔的分解：圈数 + 边界相位 ---------- */
console.log("\n[G] 链入口间隔分解（入口相对圈头的帧偏移 = 入口是否跨过帧边界）");
{ const ce2=evs.filter(e=>e.t==="jsr_fc43");
  const lapOf=new Map(laps.map(l=>[l.lap,l]));
  const off=(e)=>{ const l=lapOf.get(e.lap); return l?e.f-l.f0:null; };
  console.log("  入口在圈内第几帧分布="+show(cnt(ce2.map(off).filter(x=>x!==null)))+"(0=与圈头同一视频帧)");
  const dl=[],ph=[];
  for(let i=1;i<ce2.length;i++){ const A=ce2[i-1],B=ce2[i];
    const la=lapOf.get(A.lap),lb=lapOf.get(B.lap);
    if(!la||!lb||off(A)===null||off(B)===null) continue;
    dl.push(lb.lap-la.lap); ph.push(off(B)-off(A)); }
  console.log("  相邻入口相隔圈数分布="+show(cnt(dl)));
  console.log("  相邻入口相位差分布="+show(cnt(ph)));
  console.log("  ⇒ 入口帧间隔 = 2×相隔圈数 + 相位差（圈跨度实测见 [B] 圈跨度分布）"); }

/* ---------- H $35 bit7 模式翻转闸门 ---------- */
{ const flips=ev.filter(e=>e.t==="W35"&&e.pc==="ph$1eefa"&&inW(e.f));
  console.log("\n[H] $35 bit7 翻转闸门（$EEE4 圈头服务：LDA $E0/AND #$10 → LDA $063F/BMI → EOR #$80/STA $35）");
  if(!flips.length){ console.log("  窗内无翻转事件"); }
  else{
    console.log("  翻转帧(W35@ph$1eefa=STA $35@log$EEF8 的写后 PC)："+flips.map(e=>e.f+"→"+e.v).join("  "));
    const fr=new Map(frames.map(e=>[e.f,e]));
    console.log("  每次翻转前后各 1 帧的闸门输入读数($E0/$063F)：");
    for(const x of flips) for(const d of [-1,0,1]){ const e=fr.get(x.f+d); if(!e) continue;
      console.log("    f"+e.f+"  $E0="+e.e0.toString(16).padStart(2,"0")+"(bit4="+((e.e0>>4)&1)
        +")  $063F="+e.t63f.toString(16).padStart(2,"0")+"(bit7="+((e.t63f>>7)&1)+")  $35="+e.s35.toString(16)); }
    const inb=frames.filter(e=>inW(e.f));
    console.log("  窗内 $E0 bit4 置位的帧数="+inb.filter(e=>(e.e0>>4)&1).length+"/"+inb.length
      +"   $063F bit7 置位的帧数="+inb.filter(e=>(e.t63f>>7)&1).length+"/"+inb.length);
    const w63=ev.filter(e=>e.t==="W63f"&&inW(e.f)); const g={};
    for(const e of w63){ const k=e.pc; const o=g[k]=g[k]||{n:0,vals:new Set(),f0:e.f,f1:e.f};
      o.n++; o.vals.add(e.v); if(e.f<o.f0)o.f0=e.f; if(e.f>o.f1)o.f1=e.f; }
    console.log("  $063F 写入归属(写后 PC)："); for(const k in g)
      console.log("    "+k+"  事件="+g[k].n+"  值集合="+[...g[k].vals].map(v=>"$"+v.toString(16)).slice(0,10).join(","));
    let prev=null,sg=[]; for(const e of inb){ const s=(e.t63f>>7)&1; if(prev!==null&&s!==prev) sg.push(e.f); prev=s; }
    console.log("  $063F bit7 在帧末读数上翻转的帧："+(sg.length?sg.join(" "):"(无)")+"（对照上面的翻转帧清单）"); } }
