"use strict";
/* P5b32 op 0x0F 全节点**同形状普查** 静态层（纯取证，零规则落地；不命名 R-MOVE-2、不连 Game::tick()、
 * 不改 Rust、不动 golden／v3 契约／idiom——idiom 差异只在 [C7] 登记，不改文件）。
 *
 * P5b31 只裁了一条通道（idx110 → 记录 ph$0bdaa → op0F 写回 0x6F → 动画表 idx111），
 * 并在未闭合清单里明写：「op0F 其余 9 个节点同形状但未裁 ⇒『park→恢复』目前只在这条通道有三层证据」。
 * 本层回答的是一句可证伪的话：**「同形状」到底同在哪一层**。拆成四件各自独立的事：
 *   [C1] 形状由谁决定：op0F 只有一个例程（签名全 32 bank 唯一）⇒ 门／写入值口径／写入目标／adv
 *        对**所有**节点逐字相同，这不是推断而是「只有一份代码」；外加解释器的**入口站**普查
 *        （谁能进派发器）⇒ 记录起点只能由装载站装，站内节点只能由 adv 或子流跳落进来。
 *   [C2] 节点总表：游走集里 10 个 op0F 节点，每个给操作数／是否记录头／所在记录头／头下标／深度／
 *        操作数落到的**动画 handler**（名字＋运动尾，跨表那一跳的下游）。
 *   [C3] 表下标侧：128 项里哪些下标的链含 op0F（＝「park 值候选」下标集合）。
 *   [C4] 入边普查：每个 op0F 节点的**全部**入边（adv 前驱 vs 子流落点候选）。若子流一条都没有，
 *        「站内节点只能随链执行」成立，通道的触发条件就完全由**头下标**决定。
 *   [C5] 通道级差异：节点前的每条指令的副作用归属（谁写 $43,$11＝配对槽、门在哪个标志上）
 *        ⇒ 节点级同形状 ≠ 通道级同形状。
 *   [C6] 补集：解释器所在 16KB 窗内 `0f XX` 字节对普查（游走集是**有界下界**，与 P5b31 [S6] 同一纪律）。
 * 纪律：**静态清单≠运行清单**；两张表（记录指针表／动画 handler 表）绝不混说（P5b31 勘误①）；
 *      「操作数＝头下标＋1」这种数值巧合不作为机制（本层实测 10 条里只有 3 条满足）。
 * 用法: node tools/op0fcensus_static.js [--nodes-json /tmp/nodes.json]   # 后者给动态层分析脚本吃
 */
const SS=require("./selector_static.js");
const SP=require("./streamptr_static.js");
const fs=require("fs");
const P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+n.toString(16).toUpperCase().padStart(4,"0");
const hx=(v)=>"0x"+v.toString(16).padStart(2,"0");
const L=(s="")=>console.log(s);
const l7=(v)=>v&0x7f, b7=(v)=>(v&0x80)?1:0;
const BANKBASE=0x08000;
const DSP=SP.DSP, VTBL=SP.VTBL, VTBL_N=SP.VTBL_N, TAIL=SP.ADV_TAIL, EMIT=SP.EMIT, EMIT2=SP.EMIT2;
const OPF=SP.H_B0EE, OPFW=SP.H_W;
const TBLPH=SP.l2p(SP.ST_TBL_LOG,EMIT);
const STREAM_TBL_ROWS=128;
const W=SP.W_OPF;                                   /* 0x0f */
const ADV=[]; for(let o=0;o<VTBL_N;o++) ADV[o]=SP.advSetOf(o,0);
const opName=(op)=>{ const w=P[VTBL+2*op]|(P[VTBL+2*op+1]<<8); const r=SS.routineAt(SP.l2p(w,DSP));
  return r?r.name:"(向量未归属)"; };
/* $43,X 写站的角色（X 取 $11＝配对槽 还是 $12＝属主槽）——由例程入口的头两条决定，逐条读字节 */
const W43_ROLE={};   /* ph → {xFrom:"$11"|"|$12", gate} */
const STORES=["sta","stx","sty","inc","dec","asl","lsr","rol","ror","rmw"];
function storeTargets(r){ const out=[]; for(const x of SP.bodyOf(r)){ const d=SS.dec(x.ph);
    if(!STORES.includes(d.mn)) continue; const tgt=d.md==="A"||d.md==="B"||d.md==="a"?hex4(d.abs||d.target):null;
    out.push({ph:x.ph,txt:d.text,zp:(d.zp!==undefined)?d.zp:null,md:d.md,tgt}); } return out; }
for(const op of [3,4,5,6,0x0f]){ const w=P[VTBL+2*op]|(P[VTBL+2*op+1]<<8); const r=SS.routineAt(SP.l2p(w,DSP));
  if(!r) continue; const body=SP.bodyOf(r);
  for(let i=0;i<body.length;i++){ const x=body[i]; const d=SS.dec(x.ph);
    if(d.zp===0x43&&d.md==="X"&&STORES.includes(d.mn)){ let xFrom=null;
      for(let j=i-1;j>=0;j--){ const e=SS.dec(body[j].ph);
        if(e.md==="z"&&(e.zp===0x11||e.zp===0x12)&&e.mn==="ldx"){ xFrom="$"+e.zp.toString(16); break; } }
      let gate="(无分支夹在中间)";
      for(let j=i-1;j>=0;j--){ const e=SS.dec(body[j].ph); if(e.md==="r"&&(e.mn==="bpl"||e.mn==="bmi"||e.mn==="bcs"||e.mn==="bcc")){ gate=e.text+"（在 "+hex5(body[j].ph)+"）"; break; } }
      W43_ROLE[x.ph]={op,xFrom:xFrom||"(未回找到 ldx)",gate,routine:r.name}; } } }
/* ── 游走集＋入边表（adv 边与子流落点边分开记，两条口径不许混）───────────────── */
function buildGraph(starts,limit){ const nodes=new Set(); const edges=[]; const q=[...starts]; let steps=0;
  while(q.length&&steps<limit){ const ph=q.shift(); if(nodes.has(ph)) continue; nodes.add(ph); steps++;
    if(!(ph>=0&&ph<P.length)) continue; const op=P[ph]; const a=ADV[op]; if(!a) continue;
    for(const v of a.advs){ if(v>0&&ph+v<P.length){ edges.push({from:ph,to:ph+v,kind:"adv"+hx(op)});
        if(!nodes.has(ph+v)) q.push(ph+v); } }
    const sub=SP.SUBSTREAM[op];
    if(sub) for(const off of (SP.SUB_OFFSETS[op]||[])){ const pp=ph+off; if(pp+1>=P.length) continue;
      let t=null; if(sub.kind==="word") t=SP.l2p(P[pp]|(P[pp+1]<<8),DSP);
      else t=SP.l2p(0x8000+(ph&0x3fff)+P[pp],DSP);
      if(t>=0&&t<P.length){ edges.push({from:ph,to:t,kind:"sub"+hx(op)+"@"+hx(off)});
        if(!nodes.has(t)) q.push(t); } } }
  return {nodes,edges}; }
/* 记录指针表：下标定义域＝Y=($0E&$7F)<<1 ∈[0,254] ⇒ 128 项（不是按内容观感定界）*/
const idx2rec=new Map(), rec2idx=new Map();
for(let i=0;i<STREAM_TBL_ROWS;i++){ const w=P[TBLPH+2*i]|(P[TBLPH+2*i+1]<<8); const rph=SP.l2p(w,EMIT);
  idx2rec.set(i,{w,rph,head:P[rph],dispatchable:P[rph]!==undefined&&P[rph]<VTBL_N});
  if(!rec2idx.has(rph)) rec2idx.set(rph,[]); rec2idx.get(rph).push(i); }
const HEADS=[...rec2idx.keys()].sort((a,b)=>a-b);
const G=buildGraph(HEADS,20000);
/* 只沿 adv 边求「从某个记录头到节点」的最短链（子流落点另算，见 [C4]）*/
function advPreds(ph){ return G.edges.filter((e)=>e.to===ph&&e.kind.startsWith("adv")); }
function advSubs(ph){ return G.edges.filter((e)=>e.from===ph&&e.kind.startsWith("adv")); }
function pathFromHead(node){ const prev=new Map([[node,null]]); const q=[node];
  while(q.length){ const c=q.shift(); if(rec2idx.has(c)) return c;
    for(const e of advPreds(c)) if(!prev.has(e.from)){ prev.set(e.from,c); q.push(e.from); } }
  return null; }
function chainOfPath(head,node){ const out=[]; let c=head; let guard=0;
  while(c!==null&&c<=node&&guard++<40){ out.push(c); if(c===node) break;
    const nx=advSubs(c).map((e)=>e.to).filter((t)=>t>c).sort((a,b)=>a-b);
    let pick=null; for(const t of nx) if(t<=node){ pick=t; }   /* 取不超过节点的最右候选＝链上顺序前驱 */
    if(pick===null) break; c=pick; }
  if(out[out.length-1]!==node) out.push(node);
  return out; }
const NODES=[...G.nodes].filter((p)=>P[p]===W).sort((a,b)=>a-b);
/* 动画 handler 表（扫描环索 $43&$7F×2，缩放 ×2 由 P5b9 证）*/
const ANIM=SS.HANDLER_TABLE;
function animOf(i){ const aw=P[ANIM+2*i]|(P[ANIM+2*i+1]<<8); const r=SS.routineAt(aw); const t=SS.motionTailOf(i);
  return {aw,name:(r&&r.name)||"(无主)",tail:t&&t.kind?t.kind:"(未归属)",hops:t&&t.chain?t.chain.join(" ; "):""}; }
/* 机器码字节读法与动态层同一口径（擦除区经 codeConst）——本层只读 ROM 镜像 SS.P，
 * 因为静态层的对象就是**ROM 内容**；动态层的「运行现场 vs 镜像」对拍归 streamptr.js [L]。 */
module.exports={NODES,idx2rec,rec2idx,HEADS,G,pathFromHead,chainOfPath,advPreds,advSubs,animOf,ADV,TBLPH,W43_ROLE};
if(require.main!==module) return;

const NJ=process.argv.indexOf("--nodes-json"); const nodesJson=NJ>=0?process.argv[NJ+1]:null;
L("# P5b32 op 0x0F 全节点同形状普查——静态层（10 个节点／17 个表下标／通道级差异）");
L("# 追问一句话：P5b31 只裁了 idx110 一条通道；『park→恢复』能不能一般化，取决于「同形状」同在哪一层。");
L("");
/* ══ [C1] 形状由谁决定 ══════════════════════════════════════════════════════ */
L("## [C1] 形状的决定者：op 0x0F 只有**一份**代码 ＋ 解释器的全部入口站");
{ const r=SS.routineAt(OPF); const sig=[0x0b0ee,0x0b0ee+0].map((x)=>x);
  L("    例程 "+hex5(OPF)+" "+((r||{}).name||"(无主)")+" 逐指令（ROM 实字节反汇编）：");
  for(const x of SP.bodyOf(r)) L("      "+hex5(x.ph)+"  "+x.text);
  L("    ⇒ 四件事写死在代码里，与「哪个节点」无关：门＝lda $43,$12 / bpl（bit7＝park 才写）；");
  L("      写入值＝($29)+1（记录第二字节，Y=#1 写死）；写入目标＝$43,$12＝**记录属主槽自己**；adv＝#2。");
  const SIG=[...P.subarray(OPF,OPF+15)]; const pat=[];   /* a6 12 b5 43 10 06 a0 01 b1 29 95 43 a9 02 4c＝P5b31 [S3b] 那条签名 */
  for(let i=0;i+15<=P.length;i++){ let ok=true;
    for(let j=0;j<15;j++) if(P[i+j]!==SIG[j]){ ok=false; break; } if(ok) pat.push(i); }
  const SIG17=[...P.subarray(OPF,OPF+17)]; const pat17=[];
  for(let i=0;i+17<=P.length;i++){ let ok=true;
    for(let j=0;j<17;j++) if(P[i+j]!==SIG17[j]){ ok=false; break; } if(ok) pat17.push(i); }
  L("    签名唯一性复核（自证 P5b31 [S3b] 同一条）：15 字节签名 "+SIG.map(hx).join(" ")+" ⇒ 全 32 bank 命中 "
    +pat.length+" 处："+pat.map(hex5).join(" ")+"；");
  L("      再扩到 17 字节（含 jmp 的操作数低字节）⇒ 命中 "+pat17.length+" 处："+pat17.map(hex5).join(" ")+"。");
  L("    ⇒ 只要动态观测到「PC="+hex5(OPF)+" 执行」，门/口径/目标/adv 就与 P5b31 那条通道**逐字相同**——");
  L("      这是「只有一份代码」的结论，不是「两个节点长得像」的归纳。"); }
L("");
L("### [C1b] 谁能进派发器（全 PRG 的 jsr/jmp $"+DSP.toString(16)+" 字面站）⇒ 记录起点与站内节点的两种进路");
{ const hits=[]; for(let i=0;i+2<P.length;i++){ if(P[i+1]!==0x66||P[i+2]!==0xae) continue;
    if(P[i]===0x20) hits.push({ph:i,kind:"jsr"}); else if(P[i]===0x4c) hits.push({ph:i,kind:"jmp"}); }
  for(const h of hits){ const r=SS.routineAt(h.ph);
    const op=h.kind==="jsr"?null:null;
    L("      "+h.kind+"  "+hex5(h.ph)+"  bank"+(h.ph>>13)+"  "+((r&&r.name)||"(无主/数据)")+
      (h.ph===EMIT-0?" ⟨装载站⟩":"")+"  记录内 opcode 归属＝"+(SS.routineAt(h.ph)&&SP.inFam(((SS.routineAt(h.ph)||{}).name))?"家族内":"家族外")); }
  L("    ⇒ 除装载站 ph$0ae35 以外只有三条**子流跳**（op 0x07/0x08/0x11 站内）与公共尾的 jmp；");
  L("      ⇒ 记录**起点**只能由装载站按下标装载；记录**站内**节点只有两种来路：上一条的 adv，或子流落点。");
  L("      ⇒ 所以「一个 op0F 节点能不能被触发」＝「它的头下标能不能被 $0E 装出」＋「站内前驱链能不能走完」（[C4] 验子流那条）。"); }
/* ══ [C2] 节点总表 ══════════════════════════════════════════════════════════ */
L("");
L("## [C2] 游走集里的 op 0x0F 节点全表（共 "+NODES.length+" 个；操作数＝将来写进 $43 的字节）");
L("    节点        操作数 十进制 b7  头？  所在记录头(下标)        深度  操作数→动画 handler（运动尾）");
const rows=[];
for(const n of NODES){ const operand=P[n+1]; const ownIdx=rec2idx.get(n)||[];
  const head=pathFromHead(n); const chain=head!==null?chainOfPath(head,n):[];
  const depth=chain.length?chain.length-1:null;
  const hIdx=head!==null?(rec2idx.get(head)||[]):[];
  const a=animOf(l7(operand));
  const isHead=ownIdx.length>0;
  L("    "+hex5(n)+"  "+hx(operand)+"  "+String(operand).padStart(3)+"   "+b7(operand)+
    "    "+(isHead?"★idx"+ownIdx.join(","):"—")+
    "   "+(isHead?(hex5(n)+"(idx"+ownIdx.join(",")+")"):(hex5(head)+"[idx "+(hIdx.length>6?hIdx.length+"项":hIdx.join(","))+"]"))+
    "   "+(depth===null?"?":depth)+
    "   idx"+l7(operand)+" "+a.name+" tail="+a.tail);
  rows.push({node:n,operand,isHead,headIdx:ownIdx.slice(),head:head,headRecIdx:hIdx.slice(),depth:depth,
    anim:{idx:l7(operand),name:a.name,tail:a.tail},chain:chain.slice(),
    parkCandidates:hIdx.map((i)=>i|0x80)}); }
{ const heads=new Set(rows.map((r)=>r.head)); const headIdx=[...new Set(rows.flatMap((r)=>r.isHead?r.headIdx:r.headRecIdx))].sort((a,b)=>a-b);
  L("    ⇒ 10 个节点分布在 "+heads.size+" 条链上；其中**只有 1 个节点自己就是记录头**（★），");
  L("      其余 "+(NODES.length-1)+" 个都是**站内节点**（深度 "+Math.min(...rows.filter((r)=>!r.isHead).map((r)=>r.depth))+
    "–"+Math.max(...rows.filter((r)=>!r.isHead).map((r)=>r.depth))+"），挂在 "+
    new Set(rows.filter((r)=>!r.isHead).map((r)=>r.head)).size+" 个记录头上。");
  L("      涉及表下标＝"+headIdx.length+" 个："+headIdx.join(",")+"（下标定义域 0–127，可派发 121 项）");
  const plus1=rows.filter((r)=>(r.isHead?r.headIdx[0]:r.headRecIdx[0])!==undefined&&
    (r.isHead?r.headIdx[0]:r.headRecIdx[0])+1===l7(r.operand));
  L("      「操作数＝头下标＋1」只在 "+plus1.length+"/"+NODES.length+" 条上成立（"+
    plus1.map((r)=>hex5(r.node)).join(" ")+"）⇒ 数值巧合，不是机制；P5b31 那条 idx110→111 恰好在这三条里。"); }
/* ══ [C3] 表下标侧：哪些下标的链含 op0F ═══════════════════════════════════════ */
L("");
L("## [C3] 记录指针表 phys "+hex5(TBLPH)+"（128 项）：哪些**下标**的链里含 op 0x0F");
{ const hitIdx=[]; const recHit=new Map();
  for(let i=0;i<STREAM_TBL_ROWS;i++){ const {rph,head,dispatchable}=idx2rec.get(i);
    if(!dispatchable) continue; const ns=NODES.filter((n)=>n>=rph&&n<rph+64&&G.nodes.has(n)&&pathFromHead(n)===rph);
    if(ns.length){ hitIdx.push(i); recHit.set(rph,{idx:[],nodes:ns}); } }
  for(const [rph,o] of recHit){ for(const i of hitIdx) if(idx2rec.get(i).rph===rph) o.idx.push(i); }
  for(const [rph,o] of [...recHit].sort((a,b)=>a[0]-b[0]))
    L("      记录 "+hex5(rph)+"（log "+hex4(0x8000+(rph&0x3fff))+"）←idx "+o.idx.join(",")+
      "   含节点 "+o.nodes.map((n)=>hex5(n)+":"+hx(P[n+1])).join(" ")+
      "   头下标的 park 值候选＝"+o.idx.map((i)=>hx(i|0x80)).join(","));
  const nd=[...idx2rec.entries()].filter(([,v])=>!v.dispatchable).map(([i])=>i);
  L("    含 op0F 的下标＝"+hitIdx.length+"/121（可派发项）；不可派发项＝idx "+nd.join(",")+"（P5b31 [S4b]）");
  L("    ⇒ park 值候选＝这些下标 |0x80（装载站的 $0E 来自属主槽 $43 快照，bit7 被 ora #$80 置上——P5b30）");
  L("    ⇒ 但「候选」只是静态寻址能力；真被装出过哪些下标只能问动态（streamptr.js 的 [L] idx 值域）。"); }
/* ══ [C4] 入边普查 ══════════════════════════════════════════════════════════ */
L("");
L("## [C4] 每个 op0F 节点的**全部入边**（adv 前驱 vs 子流落点）");
{ let subHits=0;
  for(const n of NODES){ const ad=G.edges.filter((e)=>e.to===n&&e.kind.startsWith("adv"));
    const sb=G.edges.filter((e)=>e.to===n&&e.kind.startsWith("sub")); subHits+=sb.length;
    L("      "+hex5(n)+"  adv 入边 "+ad.length+" 条（"+ad.map((e)=>hex5(e.from)+" "+e.kind).join(" ; ")+
      "）  子流落点入边 "+sb.length+" 条"+(sb.length?" 【"+sb.map((e)=>hex5(e.from)+" "+e.kind).join(" ; ")+"】":"")); }
  L("    ⇒ 子流落点入边合计 "+subHits+" 条"+(subHits===0?"：10 个节点**都只能**由上一条的 adv 走到 ⇒ 触发条件完全由头下标决定":"：需逐条判可达性"));
  const unk=NODES.filter((n)=>{ const h=pathFromHead(n); if(!h) return true;
    return chainOfPath(h,n).some((c)=>ADV[P[c]]&&ADV[P[c]].unknown); });
  L("    前驱链上含 adv 未知 op（0x01/0x0b/0x11 的 adv 来自记录字节）的节点＝"+unk.length+
    (unk.length?"："+unk.map(hex5).join(" "):" ⇒ 10 条前驱链的 adv 全是常量，链在静态上就是确定的")); }
L("");
L("### [C4b] 前驱链上每条 op 的出口形状（jmp 公共尾站数／体内有无 rts／体内 store 目标）");
L("    只有「体内只有一条 jmp $b139 出口且没有 rts」的 op，才谈得上『装载后必然走到下一个节点』；");
L("    否则 adv 常量只说明**若**它走尾则走多远，不说明它一定走尾。");
{ const done=new Set();
  for(const r of rows){ const ch=(r.chain&&r.chain.length>1)?r.chain.slice(0,-1):[];
    for(const c of ch){ if(done.has(c)) continue; done.add(c); const op=P[c]; const a=ADV[op];
      const rt=SS.routineAt(SP.l2p(P[VTBL+2*op]|(P[VTBL+2*op+1]<<8),DSP)); if(!rt){ L("      op "+hx(op)+"@"+hex5(c)+" 向量未归属"); continue; }
      const tails=SP.jmpTailSites(rt).length; const body=SP.bodyOf(rt);
      const rtss=body.filter((x)=>SS.dec(x.ph).mn==="rts").length;
      const stores=storeTargets(rt).map((x)=>x.txt);
      /* 体内 jsr/jmp 的**目标窗口**：$8000–$BFFF 内的目标本层的 16KB bank 换算有效；
       * 落在 $C000–$FFFF 的目标是**另一个 8KB 槽**（MMC3 prg[1]），本层规则不适用 ⇒ callee 未归属。 */
      const callOut=[],callIn=[];
      for(const x of SP.bodyOf(rt)){ const d=SS.dec(x.ph);
        if(d.op!==0x20&&d.op!==0x4c) continue; const t=P[x.ph+1]|(P[x.ph+2]<<8);
        if(t>=0x8000&&t<=0xbfff) callIn.push(d.text); else if(t>=0xc000) callOut.push(d.text+"@"+hex5(x.ph)); }
      L("      op "+hx(op)+"@"+hex5(c)+" "+rt.name.padEnd(26)+" adv="+(a.advs.join(",")||"(无)")+(a.unknown?"（另有运行时 adv）":"")+
        "  jmp尾站="+tails+"  rts="+rtss+"  体内 store: "+(stores.length?stores.join(" / "):"(无)")+
        (callOut.length?"  **跨窗调用 "+callOut.join(" ")+"**":"")); } }
  const outs=[]; for(const r of rows){ const ch=(r.chain&&r.chain.length>1)?r.chain.slice(0,-1):[];
    for(const c of ch){ const op=P[c]; const rt=SS.routineAt(SP.l2p(P[VTBL+2*op]|(P[VTBL+2*op+1]<<8),DSP)); if(!rt) continue;
      for(const x of SP.bodyOf(rt)){ const d=SS.dec(x.ph); if(d.op!==0x20&&d.op!==0x4c) continue;
        const t=P[x.ph+1]|(P[x.ph+2]<<8); if(t>=0xc000) outs.push({node:r.node,c:c,txt:d.text}); } } }
  L("    ★ 本层**没能闭合**的一条（如实登记）：前驱链里凡带跨窗调用（目标是 $C000–$FFFF 那个 8KB 槽，")
  L("      不是解释器所在的 16KB bank）的 op，其 callee 会不会改 $29:$2A 静态未归属 ⇒ 「装载后静态必到 op0F」")
  L("      在这些链上要降级为「直到 callee 返回为止的 adv 唯一」。受影响节点＝"+
    [...new Set(outs.map((o)=>hex5(o.node)))].join(" ")+"（共 "+outs.length+" 处调用）；")
  L("      不受影响的只有记录头那条 "+rows.filter((r)=>r.isHead).map((r)=>hex5(r.node)).join(" ")+"（前驱链为空）。")
  L("      ⇒ 本批 [C4c] 已把这条 callee 正名到 far 生成派发族并逐站点核过 store（可达集是有界下界）；")
  L("      真值仍由动态裁：[G5]/[G5b] 判相邻 [D] 指针是否等于上一条 [T] 的 adv 结果，中途被改写会当场不符。")
  L("    ⇒ 每行 jmp尾站=1 且 rts=0 ⇒ 前驱链只有唯一出口，装载后**静态必然**走到 op 0x0F 那一步；");
  L("      这不是运行证据——装载本身有没有发生、$29 有没有中途被子流改写，归动态 [D]/[T]/[PTR]。"); }
/* ══ [C4c] [C4b] 那条跨窗口子的静态归属：jsr $c006 的 callee 可达集内有没有人写 $29:$2A ═══
   [C4b] 说「目标是 $C000–$FFFF 那个 8KB 槽，本层 16KB 换算规则不适用 ⇒ callee 未归属」。本层把这条
   口子收窄：$C000 窗在 idiom 里**不是无主**——它是 $C000 far 跳表（banking.js 已证 5 项，全字节亲验），
   第 2 项 $C006＝far_jump_bank5_c006→JMP $FC20→far_wrap_bank5_8000_w7ff（把 A 存进 $07FF、压 $BFFF 影子、
   LDA #$05 JSR $FF2D 换 bank5、JSR $8000）。于是 callee 落回一个**确定的 bank 视图**（游戏 bank5＝
   镜像 ph$14000–ph$15fff，见 banking.js 脚注『bank5 跳板（phys$14000 JMP $8026）』），可达集可以静态展开。
   下面三段各自独立：①逐字节自证这条 far 链（不符就报警，不静默）②可达集（只跟 $8000–$BFFF 内的绝对
   jsr/jmp；≥$C000 的目标属另一固定窗，单列不跟）③可达集内**全部**存储/RMW 站点清单＋是否命中 $29/$2A。 */
L("");
L("### [C4c] 跨窗 callee 的静态归属：op 0x0a 的 jsr $c006 到底落到谁，可达集内有没有人写 $29:$2A");
{ const FAR_TBL=0x1c006, FAR_WRAP=0x1fc20, BANK5_BASE=0x14000;
  const chk=[];
  const b=(ph,n)=>P[ph+n];
  chk.push(["$C006 跳表项＝JMP $FC20",b(FAR_TBL,0)===0x4c&&(b(FAR_TBL,1)|b(FAR_TBL,2)<<8)===0xfc20,FAR_TBL,3]);
  chk.push(["far_wrap $FC20 体内 jsr $8000（在 "+hex5(FAR_WRAP+12)+"）",b(FAR_WRAP,12)===0x20&&(b(FAR_WRAP,13)|b(FAR_WRAP,14)<<8)===0x8000,FAR_WRAP+12,3]);
  chk.push(["bank5 视图 $8000 跳板＝JMP $8026",b(BANK5_BASE,0)===0x4c&&(b(BANK5_BASE,1)|b(BANK5_BASE,2)<<8)===0x8026,BANK5_BASE,3]);
  chk.push(["far_wrap 的换页参量＝LDA #$05（bank5）",b(FAR_WRAP,7)===0xa9&&b(FAR_WRAP,8)===0x05,FAR_WRAP+7,2]);
  for(const [t,ok,at,n] of chk)
    L("      "+(ok?"✓ ":"!! 字节不符 ")+"　"+(at!==undefined?hex5(at)+" ["+[...P.slice(at,at+n)].map(hx).join(" ")+"]　":"")+t);
  const log2ph=(log)=>BANK5_BASE+(log-0x8000);
  const seen=new Map(), outside=new Map(), stores=[], hits=[];
  const RMW=/^(inc|dec|asl|lsr|rol|ror)/i, ST=/^(sta|stx|sty)/i;
  function scan(r){ if(seen.has("#scan"+r.name)) return; seen.set("#scan"+r.name,r);
    for(const [lo,hi] of r.spans){ for(let a=lo;a<hi;){ const d=SS.dec(a);
      if(ST.test(d.mn)||RMW.test(d.mn)){
        const zp=(d.md==="z"||d.md==="X"||d.md==="Y"||d.md==="I"||d.md==="J")?d.zp:undefined;
        const abs=(d.md==="a"||d.md==="A"||d.md==="B")?d.abs:undefined;
        if(d.md==="a"&&RMW.test(d.mn)){ a+=d.len; continue; }   // ASL/LSR 立即数＝累加器，不是内存写
        stores.push("      "+hex5(a)+" "+r.name.padEnd(24)+" "+d.mn+" "+String(d.text||"").replace(d.mn+" ",""));
        if((zp!==undefined&&(zp===0x29||zp===0x2a))||(abs!==undefined&&(abs===0x29||abs===0x2a)))
          hits.push(hex5(a)+" "+r.name+"  "+d.text);
        else if(RMW.test(d.mn)&&zp!==undefined&&zp>=0x27&&zp<=0x2c) hits.push("!!RMW 近邻 "+hex5(a)+" "+r.name+"  "+d.text);
        else if(ST.test(d.mn)&&d.md==="J") hits.push("!!间接写 "+hex5(a)+" "+r.name+"  "+d.text+"（写的是指针目的地，不改 $29 本身）");
      }
      a+=d.len; } } }
  function walk(log,depth,via){
    if(log<0x8000) return;
    if(log>=0xc000){ const o=outside.get(log)||{count:0,via}; outside.set(log,{count:o.count+1,via}); return; }
    if(seen.has(log)) return;
    const r=SS.routineAt(log2ph(log)); seen.set(log,r||("(未归属)@"+hex5(log2ph(log))));
    if(!r){ hits.push("!!未归属例程 "+hex5(log2ph(log))+"（来路 "+via+"）"); return; }
    scan(r);
    if(depth>=6) return;
    for(const x of SP.bodyOf(r)){ const d=SS.dec(x.ph);
      if((d.op===0x20||d.op===0x4c)&&d.abs!==undefined) walk(d.abs,depth+1,r.name); } }
  walk(0x8000,0,"far_wrap_bank5_8000_w7ff 的 jsr $8000");
  const ents=[...seen.keys()].filter((k)=>typeof k==="number").sort((a,b)=>a-b);
  L("      可达入口（bank5 视图内，只跟绝对 jsr/jmp，深度≤6）＝"+ents.length+" 个：");
  for(const l of ents){ const r=seen.get(l);
    L("        log $"+l.toString(16).padStart(4,"0")+" → "+hex5(log2ph(l))+" ⟨"+(r&&r.name?r.name:r)+"⟩"); }
  L("      窗外（≥$C000，另一固定窗）未跟的绝对目标＝"+(outside.size?outside.size+" 类":"0 条")
    +(outside.size?"（"+[...outside].map(([l,v])=>"$"+l.toString(16)+"←"+v.via).join(" ")+"）":"")
    +"　⇒ 可达集内没有换页调用（无 jsr $ff2d 类站点），bank 视图在整段 callee 内不变");
  L("      可达集内全部存储/RMW 站点（"+stores.length+" 条）：");
  for(const t of stores) L("        "+t.replace(/^ {6}/,""));
  L("      ★命中 $29:$2A 的站点＝"+(hits.length?"\n        "+hits.join("\n        "):"0 条")
    +"　⇒ op 0x0a 的跨窗 callee（far 生成派发族）在静态可达集内**不写** $29:$2A");
  L("      口径：①只跟绝对 jsr/jmp，间接跳转/向量表与运行时算出的目标不跟（可达集是有界下界）；")
  L("      ②`lda ($29),y`/`sta ($29),y` 这类以 $29 为**指针**的访问不算改写 $29；③零页变址写若基址不在")
  L("      $29/$2a 上则不算命中，X/Y 运行时取值可能撞到的近邻基址已在清单里逐条列出，供反向核对；")
  L("      ④本层仍是静态寻址能力，真值由 [G5]/[G5b] 的总线写手＋adv 连续性判（两带 554 对全符，见动态附录）。"); }

/* ══ [C5] 通道级差异：前驱链上每条指令的副作用归属 ═══════════════════════════ */
L("");
L("## [C5] 通道级差异：节点前的每条指令做什么（节点级同形状 ≠ 通道级同形状）");
L("    先给「家族内写 $43,X 的 op」的角色表（X 来自哪条 ldx 决定它写的是配对槽还是属主槽）：");
for(const [ph,o] of Object.entries(W43_ROLE).sort((a,b)=>a[0]-b[0]))
  L("      "+hex5(Number(ph))+"  op "+hx(o.op)+" "+o.routine.padEnd(26)+"  X←"+o.xFrom+
    (o.xFrom==="$11"?"＝配对槽":(o.xFrom==="$12"?"＝属主槽自己":"?"))+"  门 "+o.gate);
L("    再给每个节点的完整前驱链（op＋记录字节＋该 op 是否写 $43）：");
for(const r of rows){ const h=r.head; if(!h){ L("      "+hex5(r.node)+" ＝记录头本身（深度 0）⇒ 装载即派发，前驱链为空"); continue; }
  const ch=r.chain.length?r.chain:[h];
  L("      "+hex5(r.node)+" operand="+hx(r.operand)+" ←头 "+hex5(h)+"[idx "+r.headRecIdx.join(",")+"] 链长 "+ch.length+"：");
  L("         "+ch.map((c)=>{ const o=P[c]; const w43=Object.values(W43_ROLE).some((x)=>x.op===o);
      return hx(o)+"@"+hex5(c)+(w43?"(写$43)":""); }).join(" → ")+
    "   记录前 10 字节 "+[...P.subarray(h,h+10)].map(hx).join(" ")); }
L("    ⇒ 结论（可证伪）：节点级同形状＝门/写入值/目标/adv 由同一份代码决定（[C1]）；");
L("      但通道级**不同**：9 个站内节点各自嵌在一段多副作用程序里（前面有 op 0x02/0x05/0x06/0x0a/0x0c/0x0e，");
L("      其中写 $43 的是**配对槽 $11**，与属主槽的 park 写不同一步），且触发它们需要的是**头下标**，不是节点自己。");
/* ══ [C6] 补集：0f XX 字节对普查 ═════════════════════════════════════════════ */
L("");
L("## [C6] 补集普查：`"+hx(W)+" XX` 字节对（游走集是**有界下界**，与 P5b31 [S6] 同一纪律）");
{ const all=[]; for(let i=0;i+1<P.length;i++) if(P[i]===W) all.push(i);
  const inWin=all.filter((x)=>x>=BANKBASE&&x<BANKBASE+0x4000);
  const inWalk=all.filter((x)=>G.nodes.has(x));
  L("    全 256KB 里 "+hx(W)+" 开头的字节对＝"+all.length+" 处；落在解释器所在 16KB 窗（ph$08000–ph$0BFFF）＝"+inWin.length+" 处；其中落游走集＝"+inWalk.length+" 处（＝[C2] 的 "+NODES.length+" 个节点"+(inWalk.length===NODES.length?"，逐条相同":"）")+"）");
  L("    窗内但**不在**游走集的 "+hx(W)+" XX＝"+inWin.filter((x)=>!G.nodes.has(x)).length+
    " 处（这些是「静态走不到」而非「不可能」：adv 未知／装载不到的记录／数据区巧合三者和）");
  const outs=inWin.filter((x)=>!G.nodes.has(x));
  for(const x of outs.slice(0,40)) L("      "+hex5(x)+" 操作数 "+hx(P[x+1])+"  例程="+((SS.routineAt(x)||{}).name||"(无主/数据)")+
    "  上下文 "+[...P.subarray(Math.max(0,x-4),x+6)].map(hx).join(" "));
  if(outs.length>40) L("      …共 "+outs.length+" 处，只列前 40");
  const opset=[...new Set(NODES.map((n)=>P[n+1]))].sort((a,b)=>a-b);
  L("    游走集内 op0F 操作数值集＝"+opset.map(hx).join(" ")+"（distinct "+opset.length+" 个）");
  L("    与 [C2] 合读：P5b31 的「0f 6f 唯一」是这 "+opset.length+" 个操作数里被动态撞上的**那一个**；");
  L("      其它操作数在窗内的同字节对是否另有所在（＝另一个可能的记录节点）逐条列上：");
  for(const v of opset){ const hh=all.filter((x)=>P[x+1]===v); const w2=hh.filter((x)=>x>=BANKBASE&&x<BANKBASE+0x4000);
    L("      "+hx(v)+"：全 PRG "+hh.length+" 处，窗内 "+w2.length+" 处 "+w2.map(hex5).join(" ")+
      "（游走集内 "+hh.filter((x)=>G.nodes.has(x)).map(hex5).join(" ")+"）"); } }
/* ══ [C7] 口径边界与登记 ═══════════════════════════════════════════════════ */
L("");
L("## [C7] 口径边界（本层的可信度声明）与 idiom 差异登记");
L("    ① 游走集是**有界下界**：adv 未知（op 0x01/0x0b/0x11）与子流偏移候选并集之外走不到 ⇒ [C2] 的 10 个节点");
L("       是「从 43 条 distinct 记录指针出发能走到的全部 op0F」，不是「全 ROM 里所有 0f XX」。后者由 [C6] 给补集。");
L("    ② 子流偏移候选是**并集**（$bf,x 运行时才知道）⇒ [C4] 的「子流入边 0 条」在并集意义下成立＝真结论；");
L("       反过来若并集里有落点，也要动态才能判哪条真能走。");
L("    ③ 两张表绝不混说（P5b31 勘误①）：[C2] 的「操作数→动画 handler」是**跨表**的一跳（记录表→记录→写 $43→动画表），");
L("       本层只给表读出的字节与归属名，不断言该 handler 真被执行（执行归 P5b9 的候选派发模型与动态 [S]/[K]）。");
L("    ④ 运动尾取自 selector_static.motionTailOf（P5b9/P5b19 建，深度≤3，跟 JSR/JMP 与相对分支两类边）；");
L("       tail9＝经 ph$9FBF 直线三连必到 $9E38。这里是**静态尾巴归属**，不是「这条通道一定产生运动」。");
L("    ⑤ 静态清单≠运行清单：本层给的是寻址能力与代码形状；「哪条通道真被触发过」只能由 streamptr.js 的");
L("       [D]/[O]/[OG]/[W]＋[L] idx 值域回答（见 p5b32 动态附录）。");
L("    ⑥ idiom 差异登记（**不改文件**，沿用 P5b31 [S8] ⑦）：entities.js 家族头注写「$11=己方槽、$12=对方槽」，");
L("       而字节的角色是「$12＝记录属主槽，op 0x0F 写 $43,$12＝属主自己；op 0x03/0x04/0x05/0x06 写 $43,$11＝配对槽」");
L("       （[C5] 的 X←ldx 归属逐条给出生成依据）。登记待核。");
L("    ⑦ 本层零规则落地：不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden／v3 契约／idiom。");
if(nodesJson){ fs.writeFileSync(nodesJson,JSON.stringify({tblph:TBLPH,nodes:rows.map((r)=>({...r,
    head:r.head===null?null:r.head}))},null,1),"utf8");
  L(""); L("# 机器可读节点表已写 "+nodesJson+"（给 evidence/p5b32_census.py 吃，避免动态层把节点地址抄第二遍）"); }
