"use strict";
/* P5b26 第二套派发家族**分析器**（只读 fardisp.js 的 jsonl，零规则落地）。
 * [A0] 输入自检（事件计数/帧覆盖/未反解/间接寻址/无主写手）
 * [A1] 族 A 入口恒等与括号配对：E==B、D==B(tkn=0)、Σ[T]==D、G==E，G 按闸门分类，E 的第 0 层 caller
 * [A2] $0424 值域与跳表逐项一致（动态 tl vs 静态表项）＋28 项命中分布（含空动作项）
 * [A3] 写事件归因：先折叠 6502 RMW 的成对总线写，再按三条独立签名分类
 *      （族 A＝栈上假返回址 $8848／族 B＝调用链含 tick 链例程／扫描环＝jsr $80ad 的返回址），
 *      三条都不命中＝残洞，逐 ip 列出
 * [A4] 非规范基址写站裁决：X 值域／槽值域／槽号是否等于当前循环槽 $3b 与内核槽 $19／越出 0..6
 *      （恒等式 slot＝shift＋idxv 只说明落点，不构成证据）
 * [A5] $03e7 身份：执行写手 vs 静态 8 站、读点执行与读到的值、与 $0316 的同帧同槽关系
 * [A6] 影子重放：按 seq 施加写事件重放九组数组，与每个帧末快照逐槽比较＝写面完备性
 * [A7] 族 B tick 链：站点计数、$8020 的来源分布、$3b 值域、扫描门字段
 * [A8] 残洞与未检验汇总＋与已发表数对照
 * [L3] 干预对照：node tools/fardisp2.js --diff base.jsonl iv.jsonl
 * 用法: node tools/fardisp2.js /tmp/p5b26/f_play1.jsonl */
const fs=require("fs");
const SS=require("./selector_static.js"); void SS;
const FS=require("./fardisp_static.js");
const argv=process.argv.slice(2);
if(argv.includes("--diff")){ const i=argv.indexOf("--diff");
  diffMain(argv[i+1],argv[i+2]); process.exit(0); }
const FILE=argv[0]; if(!FILE){ console.error("用法: node tools/fardisp2.js <jsonl> | --diff base iv"); process.exit(1); }
const L=fs.readFileSync(FILE,"utf8").trim().split("\n").map((x)=>JSON.parse(x));
const by=(t)=>L.filter((x)=>x.t===t);
const NL=String.fromCharCode(10);   /* 换行；不要用变量 B 拼，B 在这里是 [B] 事件数组 */
const cnt=(a,k)=>a.reduce((m,x)=>{const v=typeof k==="function"?k(x):x[k];m[v]=(m[v]||0)+1;return m;},{});
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const WSETS=["P","R","U","V","W","S","X","Y","Z"];
const SNAP=[["q41",0x0041],["q43",0x0043],["q4a",0x004a],["q30f",0x030f],["q316",0x0316],
  ["q359",0x0359],["q361",0x0361],["q369",0x0369],["q3e7",0x03e7]];
const FARSIG={r:"8848",ph:"ph$18846",own:"far_dispatch_8825"};  /* far 派发压的假返回址＋体内 jsr 现场 */
const TICK_OWN=new Set(["bank4_tramp_scenegate_8003","scene_gate_a1c8","main_slot_scan_a1d3",
  "bank4_tramp_scrolltick_8000","slot_scroll_tick_8020","slot_state_tick_806e","script_cmd_8236",
  "script_state_gate_8279","script_swap_delta_82c2","script_neg_delta_82ed","slot_script_tick_80c7",
  "cam_pair_dist_846f"]);
const TRAMP=new Set(["slot_frame_step_8020","far_vector_trampoline_8081"]); /* 族 C＝bank6 的 log$8020 环＋log$8081 跳板 */
const SCAN_RET="ph$08068";                                    /* jsr $80ad@ph$08065 的返回址 */
const anyChain=(e,pred)=>[e.c0,e.c1,e.c2].some((c)=>c&&pred(c));
const sigA=(e)=>anyChain(e,(c)=>c.r===FARSIG.r||c.ph===FARSIG.ph||c.own===FARSIG.own);
const sigC=(e)=>anyChain(e,(c)=>TRAMP.has(c.own))||TRAMP.has(e.own);
const sigB=(e)=>anyChain(e,(c)=>TICK_OWN.has(c.own))||TICK_OWN.has(e.own);
const sigS=(e)=>anyChain(e,(c)=>c.ph===SCAN_RET||c.own==="slot_scan_8058");
const which=(e)=>{ const hit=[];
  if(sigA(e)) hit.push("A"); if(sigB(e)) hit.push("B"); if(sigS(e)) hit.push("S"); if(sigC(e)) hit.push("C");
  return hit.length===1?hit[0]:(hit.length?("重叠:"+hit.join("+")):"res"); };
/* 6502 的 RMW（inc/dec/asl/lsr/rol/ror）一次执行产生两条总线写；折叠判据必须用 a.v===b.vpre */
const RMN=new Set(["inc","dec","asl","lsr","rol","ror"]);
function fold(evs){ const out=[]; let i=0, folded=0;
  while(i<evs.length){ const a=evs[i], b=evs[i+1];
    if(a.rmn&&RMN.has(a.rmn)&&b&&b.addr===a.addr&&b.vpre===a.v&&b.ip===a.ip){
      out.push(Object.assign({},a,{v:b.v,rmwPair:2})); folded++; i+=2; continue; }
    out.push(a); i++; }
  return {ev:out,folded}; }
console.log("# P5b26 第二套派发家族 动态层分析  jsonl="+FILE+"  行数="+L.length);
/* ── [A0] ─────────────────────────────────────────────────────────────────── */
console.log("\n## [A0] 输入自检");
console.log("  事件计数="+JSON.stringify(cnt(L,"t")));
const fr=by("F").slice().sort((a,b)=>a.s-b.s);
const fmin=Math.min(...fr.map((x)=>x.f)), fmax=Math.max(...fr.map((x)=>x.f));
const fset=new Set(fr.map((x)=>x.f)); let gap=0; for(let f=fmin;f<=fmax;f++) if(!fset.has(f)) gap++;
console.log("  帧末快照帧域="+fmin+"-"+fmax+" 共 "+fr.length+" 条，覆盖缺口="+gap+
  "  重复="+(fr.length-fset.size)+"  lap 值域="+Math.min(...L.map((x)=>x.lap))+".."+Math.max(...L.map((x)=>x.lap)));
const allW=L.filter((x)=>WSETS.includes(x.t));
console.log("  写事件（总线级）="+allW.length+"  未反解="+allW.filter((x)=>x.txt==="(未反解)").length+
  "  间接寻址="+allW.filter((x)=>x.indirect).length+"  写手例程未归属="+allW.filter((x)=>!x.own).length);
console.log("  无主写手（ip 不在已证 spans）按 pc="+JSON.stringify(cnt(allW.filter((x)=>!x.own),"pc")));
  { const inW=(e)=>e.f>=fmin&&e.f<=fmax;
    const per=(f)=>allW.filter(f).reduce((a,x)=>{a[x.arr]=(a[x.arr]||0)+1;return a;},{});
    console.log("  写面双口径（全带＝从 frame 0 起记，影子重放必须如此；带内＝快照帧域 "+fmin+"-"+fmax+"，与 P5b25 窗口数对拍只看带内这一列）：");
    console.log("    全带="+JSON.stringify(per(()=>true)));
    console.log("    带内="+JSON.stringify(per(inW))); }
/* ── [A1] ─────────────────────────────────────────────────────────────────── */
console.log("\n## [A1] 族 A 入口恒等（事件层各记各的，谁也不给谁代证）");
const E=by("E"),B=by("B"),D=by("D"),T=by("T"),G=by("G");
const bt=cnt(B,"tkn");
console.log("  E="+E.length+"  B="+B.length+"(tkn=0 →"+(bt[0]||0)+", tkn=1 →"+(bt[1]||0)+
  ")  D="+D.length+"  ΣT="+T.length+"  G="+G.length);
console.log("  恒等：E==B? "+(E.length===B.length?"是":"否（差 "+(E.length-B.length)+"）")+
  "  D==B(tkn=0)? "+(D.length===(bt[0]||0)?"是":"否（差 "+(D.length-(bt[0]||0))+"）")+
  "  ΣT==D? "+(T.length===D.length?"是":"否（差 "+(T.length-D.length)+"）")+
  "  G==E? "+(G.length===E.length?"是":"否（差 "+(G.length-E.length)+"）"));
console.log("  [E] 第 0 层 caller（静态唯一候选＝ph$1edba@main_frame_loop_ed88）="+
  JSON.stringify(cnt(E,(x)=>x.c0?x.c0.ph+"@"+(x.c0.own||"?"):"(无)")));
console.log("  [G] 按闸门分类（gate=0 ⇒ 目标例程 RTS 弹回假返回址；gate=1 ⇒ $34&7≠0 跳过派发）="+
  JSON.stringify(cnt(G,(x)=>"gate="+(x.gate===null?"null":x.gate))));
console.log("  [G] 的第 0 层 caller="+JSON.stringify(cnt(G,(x)=>x.c0?x.c0.own:"(无)")));
  console.log("  [T] 的第 0 层 caller（应＝ph$18846@far_dispatch_8825 ⇒ 族 A 签名通道自身可用）="+
    JSON.stringify(cnt(T,(x)=>x.c0?x.c0.ph+"@"+(x.c0.own||"?"):"(无)")));
  console.log("  [M] 各成员的第 0 层 caller="+
    JSON.stringify(cnt(by("M"),(x)=>x.st+"→"+(x.c0?x.c0.ph+"@"+(x.c0.own||"?"):"(无)"))));
{ const br=[]; let open=null;
  for(const e of L){
    if(e.t==="E"){ if(open) br.push({d:-9,t:-9,m:-9,unclosed:true}); open={d:0,t:0,m:0}; }
    if(open){ if(e.t==="D") open.d++; else if(e.t==="T") open.t++; else if(e.t==="M") open.m++; }
    if(e.t==="G"&&open){ br.push(open); open=null; } }
  const badBr=br.filter((x)=>x.unclosed||x.d!==1||x.t!==1).length;
  console.log("  [E]…[G] 括号="+br.length+" 个（未闭合="+(open?1:0)+"）  D≠1 或 T≠1 的括号="+badBr+
    "  括号内 D 分布="+JSON.stringify(cnt(br,"d"))+"  T 分布="+JSON.stringify(cnt(br,"t"))+
    "  M 分布="+JSON.stringify(cnt(br,"m")));
  console.log("  每个括号恰好一次派发＝控制流闭合；括号按 seq 区间在分析器里重建，不参与写事件归因");
}
/* ── [A2] ─────────────────────────────────────────────────────────────────── */
console.log("\n## [A2] $0424 值域与跳表逐项一致（动态 vs 静态 [T1]）");
{ const idxs=D.map((x)=>x.idx);
  if(!idxs.length) console.log("  带内没有派发事件（本带不跑 far 派发）");
  else { const mn=Math.min(...idxs), mx=Math.max(...idxs);
    console.log("  $0424 实测值域="+mn+".."+mx+"（静态表长="+FS.TLEN+" ⇒ 必须 ⊆[0,"+(FS.TLEN-1)+"]）"+
      "  越界次数="+idxs.filter((i)=>i<0||i>=FS.TLEN).length+"  逐值命中="+JSON.stringify(cnt(D,"idx"))); }
  let bad=0; const rows=[];
  for(const d of D){ if(d.tl!==d.expTgt||d.own!==d.expOwn){ bad++;
      if(rows.length<8) rows.push("f"+d.f+" idx"+d.idx+" 动态 "+d.tl+"@"+(d.own||"?")+" 静态 "+d.expTgt+"@"+d.expOwn); } }
  console.log("  逐次派发目标与静态表项不符="+bad+(bad?"\n    "+rows.join("\n    "):"（带内每一次命中都对得上静态表）"));
  let badT=0; for(const t of T){ const row=FS.tableRows[t.idx]; if(!row||hex5(row.ph)!==t.ph) badT++; }
  console.log("  [T] 表项目标入口与静态表不符="+badT);
  console.log("  [T] 实际执行过的目标="+JSON.stringify(cnt(T,(x)=>"idx"+x.row+":"+x.own)));
  const hit=new Set(T.map((x)=>x.row.split("/")[0]));
  console.log("  带内命中的表项 idx="+(hit.size?[...hit].map(Number).sort((a,b)=>a-b).join(","):"(无)")+
    "（未命中 "+(FS.TLEN-hit.size)+" 项 ⇒ 静态清单不是运行清单）"); }
/* ── [A3] ─────────────────────────────────────────────────────────────────── */
console.log("\n## [A3] 写事件归因（先折叠 RMW 成对总线写，再按三条独立签名分类）");
const F=fold(allW);
console.log("  折叠="+F.folded+" 对 ⇒ 指令级写事件="+F.ev.length+"（总线级 "+allW.length+
  " 条；与 P5b25 的 434 总线写＝217 次执行同一条判据）");
/* 归因只用调用链签名：事件括号只用来核对「一次括号一次派发」，拿它给写事件排序会把
 * 同一次派发里的先后当成因果，且与 c 链通道不是同一件事。 */
{ const cls={}, perArr={}; const resid={};
  for(const e of F.ev){ const k=which(e); cls[k]=(cls[k]||0)+1;
    (perArr[e.arr]=perArr[e.arr]||{}); perArr[e.arr][k]=(perArr[e.arr][k]||0)+1;
    if(k==="res"){ const ck=(x)=>x?x.ph+"@"+(x.own||"?"):"(无)";
      const key=(e.ip||e.pc)+" "+(e.txt||"")+" ["+(e.own||"无主")+"] c0="+ck(e.c0)+" c1="+ck(e.c1)+" c2="+ck(e.c2);
      resid[key]=(resid[key]||0)+1; } }
  console.log("  （A＝族 A far 派发；B＝族 B tick 链；S＝扫描环 jsr $80ad；A+重叠＝两条签名同时命中，须单独查明；res＝残洞）");
  for(const [k,v] of Object.entries(perArr)) console.log("    $"+k+": "+JSON.stringify(v));
  const rk=Object.entries(resid).sort((a,b)=>b[1]-a[1]);
  console.log("  残洞按写手＋调用链前两层："+(rk.length?NL+"    "+rk.map((x)=>x[0]+" ×"+x[1]).join(NL+"    "):"（无）"));
  /* 交叉核对：事件括号（E…G 的 seq 区间）与 c 链族 A 签名是两条独立通道 */
  const iv=[]; let op=null;
  for(const e of L){ if(e.t==="E") op=e.s; else if(e.t==="G"&&op!==null){ iv.push([op,e.s]); op=null; } }
  let inBr=0, both=0, onlyBr=0, onlySig=0; const sig={ob:{},os:{}};
  for(const e of F.ev){ const inb=iv.some((p)=>e.s>p[0]&&e.s<p[1]);
    if(inb) inBr++; if(inb&&sigA(e)) both++;
    if(inb&&!sigA(e)){ onlyBr++; const k="链三层用尽="+(e.c2?"是":"否")+" 写手="+(e.own||"无主"); sig.ob[k]=(sig.ob[k]||0)+1; }
    if(!inb&&sigA(e)){ onlySig++;
      const inEp=e.ip?((SS.routineAt(parseInt(e.ip.slice(3),16))||{}).name==="far_dispatch_8825"):false;
      const k="写点在 far_dispatch 体内="+inEp+" c0@"+(e.c0?e.c0.ph+"@"+(e.c0.own||"?"):"(无)")+" 写手="+(e.own||"无主");
      sig.os[k]=(sig.os[k]||0)+1; } }
{ const cEv=F.ev.filter((x)=>which(x)==="C");
  const byW={},byS={};
  for(const e of cEv){ byW[(e.own||"无主")]=(byW[(e.own||"无主")]||0)+1; byS[e.arr]=(byS[e.arr]||{}); byS[e.arr][e.slot]=(byS[e.arr][e.slot]||0)+1; }
  console.log("  [A3c] 族 C（bank6 的 log$8020 环经 log$8081 跳板）写事件 "+cEv.length+" 条：按数组×槽="+JSON.stringify(byS));
  console.log("    按写手例程="+JSON.stringify(byW));
  console.log("    （与静态 [T9] 的环 1＝槽 0,1 / 环 2＝槽 4,5,6 对照：槽 2、3 应一条也没有）"); }
  console.log("  [A3b] 两条族 A 通道交叉核对：落在 E…G 括号内的写="+inBr+"  两条同时命中="+both+
    "  只在括号="+onlyBr+"  只在 c 链签名="+onlySig);
  console.log("    只在括号的按「链三层是否用尽＋写手」="+JSON.stringify(sig.ob));
  console.log("    只在 c 链签名的按「写点自身是否在 far_dispatch 体内＋c0＋写手」="+JSON.stringify(sig.os)+
    +"（两条通道不一致有两个候选，本层不裁决：①括号在 [G]＝ph$18849 之前收口，尾声 jsr $948f 的 callee 带着族 A 现场却落在括号外；②c 链只记三层，深于三层的路由采不到。写点自身全不在 far_dispatch 体内，尾声本体只有两条指令，解释不了 60 条 ⇒ 交 P5b27）"); }
/* ── [A4] ─────────────────────────────────────────────────────────────────── */
console.log("\n## [A4] 非规范基址写站裁决（静态 [T8] 与 P5b14『$45,x 是另一张表』的冲突，本层给判据）");
{ const NCAN=F.ev.filter((x)=>x.shift!==undefined&&x.shift!==0&&x.idxv!==null&&x.idxv!==undefined);
  const perIp={};
  for(const e of NCAN){ const k=(e.ip||"?")+" "+(e.txt||"")+" ["+(e.own||"无主")+"] 寻址="+e.md;
    const o=perIp[k]=perIp[k]||{n:0,xs:new Set(),ss:new Set(),eqLoop:0,eqKern:0,out:0,shift:e.shift,cls:{}};
    o.n++; o.xs.add(e.idxv); o.ss.add(e.slot);
    if(e.slot===e.v3b) o.eqLoop++; if(e.slot===e.v19) o.eqKern++;
    if(e.slot<0||e.slot>6) o.out++;
    const w=which(e); o.cls[w]=(o.cls[w]||0)+1; }
  if(!Object.keys(perIp).length) console.log("  带内没有非规范基址的索引写事件（零样本 ⇒ 静态层不裁决、动态层也无从裁决）");
  for(const [k,o] of Object.entries(perIp)){ const xs=[...o.xs].sort((a,b)=>a-b);
    console.log("  · "+k+"  偏移="+(o.shift>0?"+":"")+o.shift+"  次数="+o.n+
      "  X 值域=["+xs[0]+","+xs[xs.length-1]+"]  槽值域=["+Math.min(...o.ss)+","+Math.max(...o.ss)+"]"+
      "  越出 0..6="+o.out+"  槽==$3b："+o.eqLoop+"/"+o.n+"  槽==$19："+o.eqKern+"/"+o.n+
      "  归因="+JSON.stringify(o.cls)); }
  const ind=F.ev.filter((x)=>x.indirect);
  console.log("  间接寻址写站（静态算不出 EA，运行时算出）="+ind.length+" 按写手="+
    JSON.stringify(cnt(ind,(x)=>(x.ip||"?")+"["+(x.own||"无主")+"]"))+
    "  落点数组分布="+JSON.stringify(cnt(ind,"arr"))+"  归因="+JSON.stringify(cnt(ind,which)));
  console.log("  判据说明：slot＝shift＋idxv 是恒等式（落进监视段就成立），**不能**当证据；能证伪的是"+
    "①X 值域是否越出 0..6 ②槽号是否等于同一时刻循环槽 $3b／内核槽 $19 ③该写能否被路由解释"); }
/* ── [A5] ─────────────────────────────────────────────────────────────────── */
console.log("\n## [A5] $03e7 身份（静态 [T4]＝8 写 6 读；本层只裁带内实际执行的部分）");
{ const Z=L.filter((x)=>x.t==="Z"), Q=by("Q"); const zw=fold(Z).ev;
  console.log("  写：总线 "+Z.length+" 条 → 指令级 "+zw.length+" 条；读点执行 [Q]="+Q.length);
  console.log("  写手分布="+JSON.stringify(cnt(zw,(x)=>(x.ip||x.pc)+" "+(x.txt||"")+"["+(x.own||"无主")+"]")));
  console.log("  写槽值域="+(zw.length?"["+Math.min(...zw.map((x)=>x.slot))+","+Math.max(...zw.map((x)=>x.slot))+"]":"(无)")+
    "  归因="+JSON.stringify(cnt(zw,which)));
  console.log("  读点分布="+JSON.stringify(cnt(Q,(x)=>x.ip+"["+(x.own||"?")+"]"))+
    "  读到的值分布="+JSON.stringify(cnt(Q,"val")));
  let eq=0,ne=0,nz=0; const ex=[];
  for(const f of fr){ const a=f.q3e7,b=f.q316; for(let i=0;i<7;i++){ if(a[i]!==0) nz++;
      if(a[i]===b[i]) eq++; else { ne++; if(ex.length<6) ex.push("f"+f.f+" s"+i+" $03e7="+a[i]+" $0316="+b[i]); } } }
  console.log("  帧末逐槽比较：$03e7==$0316 共 "+eq+" 槽次，不等 "+ne+" 槽次，$03e7 非零槽次="+nz+
    "  帧域内 $03e7 全零的帧="+fr.filter((f)=>f.q3e7.every((v)=>v===0)).length+"/"+fr.length);
  if(ex.length) console.log("    抽样："+ex.join(" ; "));
  const statW=["ph$08777","ph$08a66","ph$09364","ph$093aa","ph$09530","ph$09634","ph$0ad18","ph$0ae40"];
  const done=new Set(zw.map((x)=>x.ip).filter(Boolean).map((p)=>hex5(parseInt(p.slice(3),16))));
  console.log("  静态 8 条写站带内执行 "+done.size+" 条；未执行："+statW.filter((p)=>!done.has(p)).join(" ")+
    "（未执行≠不存在，换带可能命中）"); }
/* ── [A6] ─────────────────────────────────────────────────────────────────── */
console.log("\n## [A6] 影子重放＝写面完备性（按 seq 施加全部写事件与磁带 poke，与每个帧末快照逐槽比较）");
{ const snaps=fr; const st={};
  for(const [k] of SNAP) st[k]=snaps.length?snaps[0][k].slice():[];
  let bad=0, firstBad=null, ncmp=0, expect=1;
  const RANGE=SNAP.map(([k,b])=>({k,b,e:b+(k==="q41"?1:(k==="q4a"?8:(k==="q359"||k==="q361"||k==="q369"?7:6)))}));
  for(const e of L){ if(e.s<=snaps[0].s) continue;
    if(e.t==="F"){ const Bn=snaps[expect]; if(!Bn) break;
      for(const [k] of SNAP) for(let i=0;i<Bn[k].length;i++){ ncmp++;
        if(st[k][i]!==Bn[k][i]){ bad++; if(!firstBad) firstBad="f"+Bn.f+" "+k+"["+i+"] 重放="+st[k][i]+" 实测="+Bn[k][i]; } }
      expect++; continue; }
    if(e.t==="PK"||WSETS.includes(e.t)){ const rg=RANGE.find((r)=>e.addr>=r.b&&e.addr<=r.e);
      if(rg) st[rg.k][e.addr-rg.b]=e.v; } }
  if(expect!==snaps.length) console.log("  ⚠ 重放只走到第 "+expect+"/"+snaps.length+" 个快照＝事件流尾部异常");
  console.log("  比较 "+ncmp+" 槽次  失配="+bad+(bad?"  首处："+firstBad:
    "（写面对这九组数组完备：每一次帧末变化都有写事件支撑）")); }
/* ── [A7] ─────────────────────────────────────────────────────────────────── */
console.log("\n## [A7] 族 B：bank4 的 scene_gate→两圈槽环→$8020→$806e→script 链");
{ const C=by("C");
  console.log("  站点计数="+JSON.stringify(cnt(C,"st")));
  const sc=C.filter((x)=>x.st==="scroll");
  console.log("  $8020 入口的第 0 层 caller（静态三条：ph$10000 跳板 jmp／ph$121eb 槽环 jsr／ph$1edc3 主循环 jsr）="+
    JSON.stringify(cnt(sc,(x)=>x.c0?x.c0.ph+"@"+(x.c0.own||"?"):"(无)")));
  const perFrame=Object.values(sc.reduce((a,x)=>{a[x.f]=(a[x.f]||0)+1;return a;},{}))
    .reduce((a,v)=>{a[v]=(a[v]||0)+1;return a;},{});
  console.log("  每帧 $8020 次数分布="+JSON.stringify(perFrame));
  const lj=C.filter((x)=>x.st==="loopJs");
  console.log("  槽环 jsr 处 $3b 值域="+JSON.stringify(cnt(lj,"v3b"))+"（静态判据：只服务槽 2、3 两圈）");
  console.log("  槽环扫描门现场：$3e,X bit7="+JSON.stringify(cnt(lj,(x)=>(x.v3eX>>7)&1))+
    "  $c1,X==#$1e 命中="+lj.filter((x)=>x.vc1X===0x1e).length+"/"+lj.length);
  console.log("  三连与子调用计数 "+"triple="+(C.filter((x)=>x.st==="triple").length)+
    " cmd8236="+(C.filter((x)=>x.st==="cmd8236").length)+
    " svc846f="+(C.filter((x)=>x.st==="svc846f").length)+
    " neg82ed="+(C.filter((x)=>x.st==="neg82ed").length)+"（三连是子集的父集，静态＝jsr $8236/$846F/$82ED）");
  const g=C.filter((x)=>x.st==="gate8279"), sw=C.filter((x)=>x.st==="swap82c2");
  console.log("  被分支抵达的两段：script_state_gate_8279="+g.length+"  script_swap_delta_82c2="+sw.length+
    "（静态无 JSR/JMP 调用点，只由 $8236 体内 beq 落进 ⇒ 「静态进入者＝无」不等于「不执行」）");
  if(g.length) console.log("  gate8279 决策前现场 $3c,X&3="+JSON.stringify(cnt(g,(x)=>x.v3cX&3))+
    "  $bf,X="+JSON.stringify(cnt(g,"vbfX"))+"  $03e7,槽="+JSON.stringify(cnt(g,"v3e7s"))+
    "  $0316,槽="+JSON.stringify(cnt(g,"v316s"))); }
/* ── [A8] ─────────────────────────────────────────────────────────────────── */
console.log("\n## [A8] 残洞、未检验项、与已发表数对照");
{ const K=by("K");
  console.log("  [N] 扫描环路由="+by("N").length+"（已发表 play1 2361／advL3 3203，精确对拍走同子窗口交叉表）");
  console.log("  [N] 按槽路由分布="+JSON.stringify(cnt(by("N"),"slot"))+"  b7($43,X) 值分布="+JSON.stringify(cnt(by("N"),"b7"))+
    "（正文 §6 负面证据：某些槽在带内根本没有路由样本 ⇒ 缺正反对照）");
  console.log("  [K] 运动内核="+K.length+"  d=0 早返="+K.filter((x)=>x.zero).length+
    "  d>0 有效计算="+K.filter((x)=>!x.zero).length+"（已发表 play1 1620／advL3 1955）");
  console.log("  [K] 的第 0 层 caller 分布="+JSON.stringify(cnt(K,(x)=>(x.c0?x.c0.ph+"@"+(x.c0.own||"?"):"(无)"))));
  console.log("  写手直挂 [L] 计数="+by("L").length+"  按站="+JSON.stringify(cnt(by("L"),"ip")));
  console.log("  帧末 $34 值域="+JSON.stringify(cnt(fr,"v34"))+"  帧末 $0424 值域="+JSON.stringify(cnt(fr,"idx"))+
    "  帧末 $0422 值域="+JSON.stringify(cnt(fr,"v0422")));
  void SCAN_RET; }
console.log("\n（本分析器不命名 R-MOVE-2、不连接 Game::tick()、不改 Rust、不动 golden 与 idiom）");
/* ── [L3] 干预对照 ───────────────────────────────────────────────────────── */
function diffMain(baseF,ivF){
  const A=fs.readFileSync(baseF,"utf8").trim().split("\n").map((x)=>JSON.parse(x));
  const B0=fs.readFileSync(ivF,"utf8").trim().split("\n").map((x)=>JSON.parse(x));
  const IV=B0.filter((x)=>x.t==="IV"), B=B0.filter((x)=>x.t!=="IV");
  console.log("# 干预对照 base="+baseF+"("+A.length+" 行)  iv="+ivF+"("+B0.length+" 行，IV 行 "+IV.length+" 已整行剥除)");
  console.log("  IV 行通道="+JSON.stringify(IV.reduce((a,x)=>{a[x.chan]=(a[x.chan]||0)+1;return a;},{})));
  const key=(x)=>{ const o={...x}; delete o.s; delete o.iv; return JSON.stringify(o); };
  let first=-1, diff=0; const n=Math.max(A.length,B.length);
  for(let i=0;i<n;i++){ const a=A[i]?key(A[i]):"(缺)", b=B[i]?key(B[i]):"(缺)";
    if(a!==b){ diff++; if(first<0){ first=i;
        console.log("  首个差异位次="+i+"\n    base="+String(a).slice(0,300)+"\n    iv  ="+String(b).slice(0,300)); } } }
  console.log("  剥 IV 后逐行比较：差异行="+diff+(diff===0?"  ⇒ 假手术（整带零差异，口径成立）":""));
  const ct=(a)=>a.reduce((m,x)=>{m[x.t]=(m[x.t]||0)+1;return m;},{});
  if(diff) console.log("  事件计数 base="+JSON.stringify(ct(A))+"\n             iv  ="+JSON.stringify(ct(B)));
  const fa=new Map(A.filter((x)=>x.t==="F").map((x)=>[x.f,x])), fb=new Map(B.filter((x)=>x.t==="F").map((x)=>[x.f,x]));
  const KEYS=["q41","q43","q4a","q30f","q316","q359","q361","q369","q3e7","v34","idx","v0422","v3b"];
  let firstF=null;
  for(const f of [...fa.keys()].sort((a,b)=>a-b)){ const a=fa.get(f), b=fb.get(f); if(!b) continue;
    const d=KEYS.filter((k)=>JSON.stringify(a[k])!==JSON.stringify(b[k]));
    if(d.length){ firstF={f,d,a,b}; break; } }
  if(firstF){ const slots=[]; for(const k of firstF.d) if(Array.isArray(firstF.a[k]))
      for(let i=0;i<firstF.a[k].length;i++) if(firstF.a[k][i]!==firstF.b[k][i])
        slots.push(k+"["+i+"]:"+firstF.a[k][i]+"→"+firstF.b[k][i]);
    console.log("  首个帧末分叉=f"+firstF.f+"  字段="+firstF.d.join(",")+"\n    差异单元："+slots.join(" ").slice(0,600));
    console.log("  （其后计数＝合法级联，不作因果结论；单变量口径只到本帧末分叉为止）"); }
  else console.log("  帧末快照无分叉");
}
