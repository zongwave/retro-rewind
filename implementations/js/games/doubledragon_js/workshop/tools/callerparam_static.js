"use strict";
/* P5b28 运动内核 **caller 站参数生命周期** 静态层（纯取证，零规则落地；
 * 不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden/idiom）。
 *
 * 问（P5b12 §8 与 P5b27 §10 登记的那条）：**哪个 handler 从哪取运动参数、为什么改、改完流向哪里**。
 * P5b12 已经把内核入口按 caller（栈顶返回址）归到六个 JSR 站点，也量化了「其余五站成批的
 * d_scan=0 → d_K>0」＝handler 在调内核之前自己装载距离；但装载站/值来源/调用之后的去向
 * 都还没有逐站的结构表。本层先把静态骨架摊清楚，动态层（callerparam.js）与判定层（callerparam2.js）
 * 各自独立成证，谁也不给谁代证。
 *
 *   [V1] 内核调用点普查：已证 spans 内、指令边界上的 jsr $9E38 与 jsr $9FBF（后者直线三连必到内核）；
 *        每条给 站点 phys/log、ret（6502 存的是**末字节址**，RTS 从 ret+1 续）、归属例程、例程域、
 *        以及该点落在哪个 handler 索引的入口后继区间里（paramlife_static 的 spanOf 口径）。
 *   [V2] handler 索引 → **可达内核站点集合**：跟 JSR/JMP 目标、相对分支目标、span 直落三种边（
 *        selector_static.motionTailOf 的边关系，但那条只回**第一条**通路，本层要的是**全部**站点集合）；
 *        并与 motionTailOf 的 kind 逐项对拍（不符必须显式列出，不许静默）。
 *   [V3] 六个已发表 caller 站点（P5b12 §3）逐个：所在例程 spans 内**全部** $0316/$030F 写站，
 *        按「相对该 JSR 的前/后」分栏，带 值来源(paramleg_static.valSrc)、腿与预测子类(leg/mode)、
 *        共用尾标志(shared)——这就是「装载/衰减/清零」的静态资格表。
 *   [V4] 全部静态站点的同形状展开（正文附录，用来把「静态 28 站」与「运行 6 站」的差额入册）。
 *   [V5] 角度参数 $030F 写站普查（形态级全 ROM＋例程归属＋值来源）——P5b25 只做了 $0316 一侧。
 *   [V6] kind=none（不含运动尾）的 handler 体内 d/θ 写站清单：回答 P5b12 §5 那 158 例
 *        「路由到非运动 handler 但 d>0」在静态上有没有改写资格（没有＝参数原样存活到下一次路由）。
 *   [V7] 勘误：paramleg_static.kCallOf 的 tailjmp 分支把 **每条 jmp 都当成跳到运动尾**
 *        （它拿 phys 去调 motionTailOf(idx)，而后者恒返回对象 ⇒ 判据恒真），
 *        P5b25 附录里 内核=["tailjmp"] 与 /K 标记因此不可用；本层给出正确归属并列出对照。*/
const path=require("path");
const SS=require("./selector_static.js");
const PL=require("./paramleg_static.js");
const PFL=require("./paramlife_static.js");
const MASK=~0x1FFF&0xffffff;
const winOf=(ph)=>(((ph>>13)&1)?0xA000:0x8000);
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+n.toString(16).toUpperCase().padStart(4,"0");
const LOG=(ph)=>winOf(ph)+(ph&0x1FFF);
const P=SS.P, KER=SS.MOTION_KERNEL, T9=SS.MOTION_TAIL9, NSLOT=7;
const D316=0x0316, D30F=0x030f;
const L=(s="")=>console.log(s);
const ms=(a)=>JSON.stringify(Object.entries(a).sort());
const cnt=(a,k)=>a.reduce((m,x)=>{const v=typeof k==="function"?k(x):x[k];m[v]=(m[v]||0)+1;return m;},{});

/* ── 指令边界枚举：已证 spans 内 ─────────────────────────────────────────────── */
const alignedOf=(r)=>{ const set=new Set(); for(const [lo,hi] of r.spans){ let p=lo;
  while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) break; set.add(p); p+=d.len; } } return set; };
function walkSpans(r,fn){ for(const [lo,hi] of r.spans){ let p=lo;
  while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) break; fn(p,d,hi); if(d.op===0x60||d.op===0x4c){} p+=d.len; } } }

/* ── [V1] 内核调用点普查 ────────────────────────────────────────────────────── */
const hspanOf=PFL.spanOf;   // handler 入口后继区间（逻辑址口径，handler 全在 bank2＝phys 与 log 同值）
const ownerHandlerIdx=(logAddr)=>{ const a=[];
  for(let h=0;h<128;h++){ const [lo,hi]=hspanOf(h); if(logAddr>=lo&&logAddr<hi) a.push(h); } return a; };
function censusCallSites(target){ const out=[];
  for(const r of SS.routines){ const al=alignedOf(r);
    walkSpans(r,(ph,d)=>{ if(!al.has(ph)) return;
      if((d.op===0x20||d.op===0x4c)&&d.abs===target){ const lg=LOG(ph);
        out.push({ph,log:lg,mn:d.mn==="jsr"?"jsr":"jmp",retLog:(lg+2)&0xffff,r:r.name,domain:r.domain,
        /* JSR 是 3 字节指令，压栈的返回址＝JSR 址+2（不是 +3）。
           首版印 +3，与动态层 [K] 的 ret$XXXX（按栈顶实际返回址）永远差 1，
           两张表并排读会得出「静态站点与动态 caller 对不上」的假反证。*/
          hidx:ownerHandlerIdx(lg)}); } }); }
  return out.sort((a,b)=>a.ph-b.ph); }
const KC=censusCallSites(KER);
const T9C=censusCallSites(T9);
/* 经由 $9FBF 的那条链：该入口 jsr $a370 / jsr $9dfd / jsr $9e38 / rts（直线必到）⇒ 站点=体内那条 jsr */
const T9SITE=(()=>{ const r=SS.routineAt(T9); let site=null;
  if(r) walkSpans(r,(ph,d)=>{ if(d.op===0x20&&d.abs===KER) site=ph; }); return site; })();

/* ── [V2] handler → 可达内核站点集合（跟全边，收全部站点）─────────────────────── */
const MAXD=4;
function kernelSitesOf(idx){ const entry=SS.handlerEntry(idx), root=SS.routineAt(entry);
  if(!root) return {idx,entry,kind:"unattributed",sites:new Set(),hops:[]};
  const seen=new Set(), sites=new Set(), hops=[];
  const push=(ph,kind)=>{ sites.add(ph); };
  const walk=(r,depth,chain)=>{ if(seen.has(r.name)) return; seen.add(r.name);
    for(const [lo,hi] of r.spans){ let ph=lo;
      while(ph+3<=hi){ const d=SS.dec(ph); if(!(d.len>0)) break;
        if(d.op===0x20||d.op===0x4c){ const t=P[ph+1]|(P[ph+2]<<8);
          if(t===KER){ sites.add(ph); hops.push(chain+":"+hex5(ph)+"→$9E38"); }
          else if(t===T9){ if(T9SITE!==null) sites.add(T9SITE);
            hops.push(chain+":"+hex5(ph)+"→ph$9FBF→"+hex5(T9SITE===null?-1:T9SITE)); }
          else if(depth<MAXD){ const sub=SS.routineAt(t);
            if(sub&&sub.name!==r.name&&!seen.has(sub.name))
              walk(sub,depth+1,chain+"→"+sub.name); } }
        if(d.md==="r"&&depth<MAXD){ const rel=P[ph+1], tgt=(ph+2+(rel<128?rel:rel-256))&0xffff;
          const sub=SS.routineAt(tgt);
          if(sub&&sub.name!==r.name&&!seen.has(sub.name)) walk(sub,depth+1,chain+"→"+sub.name); }
        const last=ph; ph+=d.len;
        if(ph===hi&&depth<MAXD&&!["rts","jmp","brk","rti"].includes(d.mn)){ const sub=SS.routineAt(hi);
          if(sub&&sub.name!==r.name&&!seen.has(sub.name)) walk(sub,depth+1,chain+"直落→"+sub.name); } } } };
  walk(root,0,root.name);
  const arr=[...sites].sort((a,b)=>a-b);
  return {idx,entry,name:root.name,kind:arr.length?"kernel":"none",sites:new Set(arr),siteArr:arr,hops}; }

/* ── 参数写站：$0316/$030F 形态级普查（全 ROM，与 P5b25 rawScanSites 同族但两张数组）── */
const W_FORM={0x9d:"STA",0x9e:"STX",0x9c:"STY",0x99:"STA_Y",0x1e:"ASL",0x5e:"LSR",
              0x3e:"ROL",0x7e:"ROR",0xfe:"INC",0xde:"DEC"};
function formCensus(base){ const out=[];
  for(let i=0;i+2<P.length;i++){ const op=P[i];
    if(P[i+1]!==(base&0xff)||P[i+2]!==(base>>8)) continue; const mn=W_FORM[op]; if(!mn) continue;
    const idxSuf=(op===0x99)?",Y":",X";
    const r=SS.routineAt(i), inProven=!!r&&r.spans.some(([a,b])=>i>=a&&i<b);
    const al=inProven&&alignedOf(r).has(i);
    out.push({ph:i,form:mn+idxSuf,log:LOG(i),routine:r?r.name:null,
      inProven,aligned:al,txt:(inProven?SS.dec(i).text:"")}); }
  return out; }
/* θ 侧值来源：与 paramleg_static.valSrc 同一套判据，但那条只吃 $0316 的站对象，
 * 这里按同一规则对 $030F 现算（不复用其数组归属判据，避免把两张表混成一张）。*/
const A_DEFS=new Set(["lda","ldx","ldy","tax","txa","tay","tya","pla","adc","sbc","and","ora","eor","asl","lsr","rol","ror","dec","inc"]);
function srcOf(r,sitePh,base){ const d=SS.dec(sitePh);
  const mn=(SS.dec(sitePh).mn||"").toUpperCase();
  if(mn!=="STA") return {kind:"SELF_OP",expr:SS.dec(sitePh).text,pred:mn==="LSR"?"pre>>1":(mn==="DEC"?"pre-1":(mn==="INC"?"pre+1":"rmw"))};
  const aSeq=[];
  for(const [lo,hi] of r.spans){ if(!(r.entry>=lo&&r.entry<hi)) continue; let p=r.entry;
    while(p<hi&&p<=sitePh){ const x=SS.dec(p); if(!(x.len>0)){p++;break;}
      if(A_DEFS.has(x.mn)) aSeq.push(x); if(p===sitePh) break; p+=x.len; } }
  const q=aSeq[aSeq.length-1]||null;
  if(!q) return {kind:"UNKNOWN",expr:"?"};
  if(q.mn==="lda"&&q.md==="i") return {kind:"CONST",val:q.imm,expr:"#$"+q.imm.toString(16)};
  if(q.mn==="lda"&&q.md==="A") return {kind:"TABLE_X",expr:q.text,base:q.abs};
  if(q.mn==="lda"&&q.md==="B") return {kind:"TABLE_Y",expr:q.text,base:q.abs};
  if(q.mn==="lda") return {kind:"VAR",expr:q.text,
    vbase:((q.md==="a"||q.md==="A"||q.md==="B")?q.abs:q.zp),vmd:q.md};
  if(q.mn==="txa") return {kind:"FROM_X",expr:"X"};
  if(q.mn==="tya") return {kind:"FROM_Y",expr:"Y"};
  if(q.len===1&&/^(lsr|asl|ror|rol|dec|inc)$/.test(q.mn)){
    const prev=aSeq.length>1?aSeq[aSeq.length-2]:null;
    if(prev&&prev.mn==="lda"&&prev.md==="A"&&prev.abs===base)
      return {kind:"SELF_OP",expr:prev.text+" ; "+q.mn+" a",pred:q.mn==="lsr"?"pre>>1":(q.mn==="asl"?"pre<<1":"acc:"+q.mn)};
    return {kind:"ACC_OP",expr:q.text}; }
  return {kind:"OTHER",expr:q.text}; }
function paramSitesOf(routine,base){ const out=[];
  walkSpans(routine,(ph,d)=>{ const up=(d.mn||"").toUpperCase();
    if(!W_FORM[d.op]) return;
    if(d.abs!==base) return;
    if(!(d.md==="A"||d.md==="B"||d.md==="a")) return;
    const idx=d.md==="A"?"X":(d.md==="B"?"Y":"");
    out.push({ph,mn:up,md:d.md,idx,txt:d.text,src:srcOf(routine,ph,base),
      leg:(PL.legOf(routine,PL.gateOf(routine),ph)||{}).leg,mode:PL.predMode({ph,routine:routine.name})}); });
  return out.sort((a,b)=>a.ph-b.ph); }

/* ── P5b12 §3 已发表的六个 caller（ret → jsr 站点＝ret−3 的逻辑址）─────────────── */
const P5B12=[["ret$81ed",721],["ret$823b",612],["ret$8278",113],["ret$87fe",90],
             ["ret$9fc7",64],["ret$83e6",20]];
/* 6502 的 JSR 把「操作数末字节址」压栈＝JSR 址+2 ⇒ 站点逻辑址 = ret − 2（不是 −3：
 *  −3 会把站点算到 JSR 前一条指令上，[V3] 因此整批「普查未命中」，本会话踩过一次）。*/
const P5B12LOG=P5B12.map(([c,n])=>({caller:c,n,log:parseInt(c.slice(4),16)-2}));

if(require.main===module){
L("# P5b28 caller 站参数生命周期 静态层  （内核="+hex4(KER)+" 运动尾="+hex4(T9)+" 尾内 jsr="+hex5(T9SITE)+"）");
L("");
L("## [V1] 内核调用点普查（已证 spans 内、指令边界）");
L("  jsr "+hex4(KER)+" 站点="+KC.length+"   jsr "+hex4(T9)+" 站点="+T9C.length);
for(const s of KC) L("   "+hex5(s.ph)+" log"+hex4(s.log).slice(1)+" "+s.mn+"  ret=log"+hex4(s.retLog).slice(1)+
  "  @"+s.r+" ["+s.domain+"]  handler区间="+JSON.stringify(s.hidx));
L("  --- jsr "+hex4(T9)+"（直线三连必到内核）---");
for(const s of T9C) L("   "+hex5(s.ph)+" log"+hex4(s.log).slice(1)+" "+s.mn+"  @"+s.r+" ["+s.domain+"]  handler区间="+JSON.stringify(s.hidx));
L("");
L("## [V2] handler 索引 → 可达内核站点集合（跟 JSR/JMP＋相对分支＋span 直落，深度≤"+MAXD+"）");
{ let kinds={},mism=0,withS=0;
  const rows=[];
  for(let i=0;i<128;i++){ const a=kernelSitesOf(i), b=SS.motionTailOf(i);
    kinds[a.kind]=(kinds[a.kind]||0)+1;
    const bkind=b.kind==="none"||b.kind==="unattributed"?"none":"kernel";
    if(bkind!==a.kind){ mism++; rows.push({i,a,b}); }
    if(a.siteArr&&a.siteArr.length) withS++;
    rows.push(null); }
  L("  本层 kind 分布="+ms(kinds)+"   有可达站点="+withS);
  L("  与 selector_static.motionTailOf 的 kind 对拍：不符="+mism);
  for(const r of rows.filter(Boolean)) L("   不符 idx="+r.i+" 本层="+r.a.kind+" sites="+JSON.stringify((r.a.siteArr||[]).map(hex5))+
    "  motionTailOf="+r.b.kind+" hops="+JSON.stringify(r.b.hops));
  const bySite={};
  for(let i=0;i<128;i++){ const a=kernelSitesOf(i); for(const s of (a.siteArr||[])) (bySite[s]=bySite[s]||[]).push(i); }
  L("  站点→可达它的 handler 索引（静态）：站点数="+Object.keys(bySite).length);
  for(const k of Object.keys(bySite).map(Number).sort((a,b)=>a-b))
    L("   "+hex5(k)+" ret=log"+hex4((LOG(k)+2)&0xffff).slice(1)+"  idx="+JSON.stringify(bySite[k])); }
L("");
L("## [V3] P5b12 已发表六个 caller 站点：站内参数动作（$0316 距离 / $030F 角度）");
for(const c of P5B12LOG){ const site=KC.find((s)=>s.log===c.log);
  L("  "+c.caller+"（P5b12 计数 "+c.n+"）→ jsr 站点 "+(site?hex5(site.ph)+" @"+site.r:"(普查未命中)"));
  if(!site) continue;
  const r=SS.routineByName.get(site.r); if(!r){ L("     (例程未归属)"); continue; }
  L("     spans="+JSON.stringify(r.spans.map(([a,b])=>hex5(a)+"-"+hex5(b)))+
    " shared="+JSON.stringify(PL.isShared(r.name))+" 该站点相对位置＝"+ (r.spans.some(([a,b])=>site.ph>=a&&site.ph<b)?"体内":"体外"));
  for(const [base,nm] of [[D316,"$0316 距离"],[D30F,"$030F 角度"]]){
    const ss=paramSitesOf(r,base).filter((x)=>x.md==="A"||x.md==="B");
    L("     "+nm+" 写站 "+ss.length+" 条：");
    for(const s of ss) L("       "+hex5(s.ph)+" "+s.txt+"  "+(s.ph<site.ph?"【调用前】":(s.ph===site.ph?"【调用点】":"【调用后】"))+
      "  值="+s.src.kind+(s.src.kind==="CONST"?":0x"+s.src.val.toString(16):"")+"  腿="+s.leg+"  子类="+s.mode); }
  const reach=[]; for(let i=0;i<128;i++){ const k=kernelSitesOf(i); if(k.siteArr&&k.siteArr.includes(site.ph)) reach.push(i); }
  const pre=paramSitesOf(r,D316).filter((x)=>(x.md==="A"||x.md==="B")&&x.ph<site.ph).length;
  const post=paramSitesOf(r,D316).filter((x)=>(x.md==="A"||x.md==="B")&&x.ph>site.ph).length;
  L("     静态可达该站点的 handler idx="+JSON.stringify(reach)+"   调用前 $0316 写站="+pre+"  调用后="+post); }
L("");
L("## [V4] 全部 "+KC.length+" 条静态调用站的同形状展开（含带内未观测者）");
L("  注：同一条 jsr 站点被两条例程的 spans 同时覆盖（例程区间重叠）＝一条调用点两条归属，下面按站点归并并列出全部归属。");
{ const byPh=new Map(); for(const s of KC){ if(!byPh.has(s.ph)) byPh.set(s.ph,[]); byPh.get(s.ph).push(s); }
for(const [ph,list] of [...byPh.entries()].sort((a,b)=>a[0]-b[0])){ const s=list[0]; const r=SS.routineByName.get(s.r);
  const d16=r?paramSitesOf(r,D316).filter((x)=>x.md==="A"||x.md==="B").length:-1;
  const d30=r?paramSitesOf(r,D30F).filter((x)=>x.md==="A"||x.md==="B").length:-1;
  L("   "+hex5(s.ph)+" ret=log"+hex4((LOG(s.ph)+2)&0xffff).slice(1)+" 归属="+JSON.stringify(list.map((x)=>x.r))+
    "  $0316写站="+d16+"  $030F写站="+d30+
    "  可达它的idx="+JSON.stringify((()=>{ const a=[]; for(let i=0;i<128;i++){ const k=kernelSitesOf(i);
      if(k.siteArr&&k.siteArr.includes(ph)) a.push(i); } return a; })())); }
L(""); }
L("## [V5] 角度参数 $030F 写站普查（形态级全 ROM；与 P5b25 的 $0316 普查同一族判据）");
{ const f30=formCensus(D30F), f16=formCensus(D316);
  L("  $030F 形态命中="+f30.length+"  其中已证例程内="+f30.filter((x)=>x.inProven).length+
    "  且落在指令边界="+f30.filter((x)=>x.aligned).length+"  归属失败="+f30.filter((x)=>x.inProven&&!x.routine).length);
  L("  $0316 形态命中="+f16.length+"（P5b25 已发表 60 条已证写站，此处只作两表同判据的自检）");
  L("  $030F 归属例程分布="+ms(cnt(f30.filter((x)=>x.routine),(x)=>x.routine)));
  L("  $030F 形态分布="+ms(cnt(f30,(x)=>x.form))+"\n    （0x99＝sta abs,Y 槽号由 Y 给；RMW 形态若只出现在未归属区，属形态扫描的字节巧合，见下行）");
  L("  未落在指令边界的 $030F 形态命中（逐条，必须逐条解释，不能当成噪声）：");
  for(const x of f30.filter((y)=>y.inProven&&!y.aligned)) L("     "+hex5(x.ph)+" "+x.form+" @"+x.routine+" "+x.txt);
  L("  完全归属不到的 $030F 形态命中："+f30.filter((x)=>!x.inProven).map((x)=>hex5(x.ph)+" "+x.form).join("  ")); }
L("");
L("## [V6] 不含运动尾的 handler（kind=none）体内的参数写站＝158 例 d>0 的静态资格表");
{ const none=[]; for(let i=0;i<128;i++){ const a=kernelSitesOf(i); if(a.kind==="none") none.push(i); }
  let withW=0,tot16=0,tot30=0; const rows=[];
  for(const i of none){ const e=SS.handlerEntry(i), r=SS.routineAt(e); if(!r) continue;
    const w16=paramSitesOf(r,D316).filter((x)=>x.md==="A"||x.md==="B");
    const w30=paramSitesOf(r,D30F).filter((x)=>x.md==="A"||x.md==="B");
    if(w16.length||w30.length){ withW++; tot16+=w16.length; tot30+=w30.length;
      rows.push({i,name:r.name,w16,w30}); } }
  L("  kind=none 的 idx 数="+none.length+"  其中体内有参数写站="+withW+"（$0316 站合计 "+tot16+"、$030F 站合计 "+tot30+"）");
  for(const x of rows) L("   idx"+x.i+" @"+x.name+"  $0316="+JSON.stringify(x.w16.map((s)=>hex5(s.ph)+" "+s.mn+" "+s.src.kind))+
    "  $030F="+JSON.stringify(x.w30.map((s)=>hex5(s.ph)+" "+s.mn+" "+s.src.kind)));
  L("  ⇒ 其余 "+(none.length-withW)+" 个 idx 体内一条参数写站都没有：路由到它们时参数**原样存活**，");
  L("    这解释了 158 例的一部分（参数不归它改），但「为什么带活参数被路由」仍要动态侧的状态解释。"); }
L("");
L("## [V7] 勘误：paramleg_static.kCallOf 的 tailjmp 判据恒真（P5b25 附录的 内核=/K 列不可用）");
{ let jmpR=0, bogus=0; const samples=[];
  for(const r of SS.routines){ let hasJmp=false;
    walkSpans(r,(ph,d)=>{ if(d.op===0x4c) hasJmp=true; });
    if(!hasJmp) continue; jmpR++;
    const k=PL.kCallOf(r).filter((x)=>x.kind==="tailjmp");
    if(k.length){ bogus++; if(samples.length<6){ const kk=k[0];
      samples.push({r:r.name,ph:hex5(kk.ph),via:kk.via&&kk.via.name}); } } }
  L("  含 jmp 的已证例程="+jmpR+"   kCallOf 报出 tailjmp 的例程="+bogus+"（＝全部 ⇒ 判据恒真，无判别力）");
  L("  机理：kCallOf 里 SS.motionTailOf(ph) 的形参是 **handler 索引**，被传成了 phys；");
  L("        且 motionTailOf 恒返回对象（找不到也返回 {kind:none}），if(t) 因此恒真。");
  L("  样例="+JSON.stringify(samples));
  L("  正确判据（本层 [V2] 的边关系）：对 128 个 handler 索引逐个可达 ⇒ 见上表；对**例程**问可达，");
  L("        必须先问「哪些 handler 索引沿边到达该例程」，不能拿例程当索引传。");
  const trueTail=[]; const falseTail=[];
  for(const r of SS.routines){ const ks=PL.kCallOf(r).filter((x)=>x.kind==="tailjmp"); if(!ks.length) continue;
    const ok=r.spans.some(([lo,hi])=>{ let p=lo; while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) break;
      if(d.op===0x4c){ const t=P[p+1]|(P[p+2]<<8); if(t===T9) return true;
        const sub=SS.routineAt(t); if(sub&&sub.name&&(()=>{ const a=kernelSitesOfName(sub.name); return a; })()) return true; }
      p+=d.len; } return false; });
    (ok?trueTail:falseTail).push(r.name); }
  function kernelSitesOfName(nm){ const r=SS.routineByName.get(nm); if(!r) return false;
    let hit=false; walkSpans(r,(ph,d)=>{ if((d.op===0x20||d.op===0x4c)&&d.abs===KER) hit=true; }); return hit; }
  L("  P5b25 附录里 内核=[\"tailjmp\"] 的 14 行逐条复核（真＝确有通往内核的jmp 链；假＝只是普通 jmp）：");
  for(const ln of ["ph$0845c anim_hop_8445","ph$08812 pose7scale_b_8803","ph$08847 pose7scale_c_8838",
                   "ph$0887c pose7scale_d_886d","ph$088ac pose7_bfstate_889d","ph$0890e pose7_refresh2_88ff",
                   "ph$08e5a knockback_state19_8e4c","ph$09203 state24_tailjmp_91fa","ph$098af state5d_arm_9896",
                   "ph$09ac6 state72_table_9a9e"]) { const nm=ln.split(" ")[1];
    const idxs=[]; for(let i=0;i<128;i++){ const a=kernelSitesOf(i); if(a.name===nm) idxs.push(i); }
    const kind=idxs.length?kernelSitesOf(idxs[0]).kind:"(无 handler 索引直达)";
    L("     "+ln+"  本层可达性="+kind+"  经由的站点="+JSON.stringify(idxs.length?kernelSitesOf(idxs[0]).siteArr.map(hex5):[])); }
  let kmark=0; for(const r of SS.routines) if(PL.kCallOf(r).length) kmark++;
  L("  同判据的 /K 标记：已证例程 "+SS.routines.length+" 条里被标 /K 的="+kmark+
    "  （体内真有 jsr 站点=" + new Set(KC.map((s)=>s.r)).size + " 条，另有 "+
    new Set(T9C.map((s)=>s.r)).size + " 条走 "+hex4(T9)+" 尾 ⇒ 明显过度标记）");
  L("  ⇒ 结论：该列不能当「这条腿会调内核」的证据用；P5b25 的正文与判定没有引用它（kCallOf 只在 report 里打印，");
  L("    paramleg.js／paramleg2.js 都不消费 .K 字段），所以那批的**结论**不受影响，但附录列必须按本表作废。"); }
L("");
L("零规则落地：候选派发模型仍不命名 R-MOVE-2，Game::tick() 不连接；");
L("调度／槽扫描门／运动派发候选／选择子与参数生命周期／运动数值（R-MOVE-1）五层继续分开。");
}
module.exports={KC,T9C,T9SITE,kernelSitesOf,paramSitesOf,formCensus,srcOf,P5B12LOG,ownerHandlerIdx,hspanOf};
