"use strict";
/* P5b51 静态层：装载位 $4A,x bit7 的写手普查＋每站「进入条件」＝支配该 STA 的分支集合。
 * 只答 P5b22 §11-1/§11-2 挂的账：**什么条件走到那句 sta $4a,x**。不跑机器、零规则落地。
 * 口径：
 *  · 数组归属只看**写指令本身的寻址模式**（基址＋变址寄存器），不看地址区间（P5b14 教训）；
 *    本层的 `$4a` 命名空间＝基址 $4a..$50 的 zp/zpX/zpY/abs/absX/absY 存储与 RMW。
 *  · 守护分支＝**支配(dominates)** 该 STA 的相对分支：任何走到该 STA 的执行都必经它，
 *    且它有一条腿能到该 STA、另一条腿也活着 ⇒ 它的 taken 决定 STA 是否执行。
 *    支配集在**跨例程 CFG** 上算：分支/JSR/JMP 目标/span 直落 都算边（P5b18/P5b19 跳板教训）。
 *    算法＝Cooper-Harvey-Kennedy（RPO＋交叠迭代），位集用 BigInt。
 *  · 例程可能有**多入口**（体内址被别的例程 JMP/分支跳进来）⇒ 逐入口各算一份守护集。
 *  · 入口→STA 的某条路径上出现未归属址或数据形态 ⇒ 该站标 DEGRADED：静态无权给守护集，只登记。
 * 用法: node tools/armcond_static.js [--json /tmp/p5b51_static.json] [--md 文件] */
const path=require("path"),fs=require("fs");
const SS=require("./selector_static.js");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const H=(n,w=5)=>"ph$"+n.toString(16).padStart(w,"0");
const BR=new Set(["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"]);
const TERM=new Set(["rts","jmp","brk","rti"]);
const STORES=new Set(["sta","stx","sty","inc","dec"]);
/* 数据形态：出现在入口→STA 的路径上 ⇒ 本批静态无权判该站 */
const isGarbage=(d)=>!d||!d.mn||["brk","rla","sre","lax","axs","dcp","isc","anc","alr","arr","sha",
  "shx","shy","sxs","las","kil","jam"].includes(d.mn);
/* ── 1. CFG 节点：已证 spans 内的对齐指令 ────────────────────────────────── */
const nodes=new Map();
for(const r of SS.routines){ for(const [lo,hi] of r.spans){ let ph=lo;
  while(ph<hi){ let d; try{ d=SS.dec(ph); }catch(e){ break; }
    if(!(d.len>0)) break;
    if(!nodes.has(ph)) nodes.set(ph,{ph,r,d,succ:[]});
    ph+=d.len; } } }
const IDX=new Map([...nodes.keys()].sort((a,b)=>a-b).map((p,i)=>[p,i]));
for(const n of nodes.values()) n.i=IDX.get(n.ph);
const nodesArr=[...nodes.values()].sort((a,b)=>a.i-b.i);
const NL=nodes.size;
const bad=new Uint8Array(NL);
for(const n of nodes.values()) if(isGarbage(n.d)||!SS.routineAt(n.ph)) bad[n.i]=1;
/* 边 */
const jmpSrc=new Map();
/* 目标址勘正（本批踩坑，首版全靠这条走空）：本核的 dec() 只在**相对分支**上填 `target`，
 * JSR/JMP 走 `o.abs`（模式字母 a/A/B/…）。`d.target` 对 jsr/jmp 是 **undefined** ⇒
 * `nodes.has(undefined)` 全 false ⇒ 跨例程边一条都不建，CFG 碎成直线，
 * 后果是「jsr 之后的代码不可达」⇒ 守护分支被系统性误标成 dominating-no-skip。*/
let jsrNoTarget=0,jmpNoTarget=0;
for(const n of nodes.values()){ const {ph,d}=n; const tgt=d.mn==="jsr"||d.mn==="jmp"?d.abs:d.target;
  n.tgt=tgt; let o=[];
  if(BR.has(d.mn)){ if(nodes.has(tgt)) o.push(tgt); o.push(ph+d.len); }
  else if(d.mn==="jmp"){ if(nodes.has(tgt)) o.push(tgt); else jmpNoTarget++; }
  else if(d.mn==="jsr"){ if(nodes.has(tgt)) o.push(tgt); else jsrNoTarget++; o.push(ph+d.len); }
  else if(!TERM.has(d.mn)){ if(nodes.has(ph+d.len)) o.push(ph+d.len); }
  n.succ=[...new Set(o.filter(q=>q!==undefined&&nodes.has(q)))].map(q=>IDX.get(q));
  if((d.mn==="jsr"||d.mn==="jmp")&&nodes.has(tgt)){ if(!jmpSrc.has(tgt)) jmpSrc.set(tgt,[]); jmpSrc.get(tgt).push(ph); } }
/* ── 3a. 过程间边（**过近似**，写在这里是为了让「分支能否绕过某 STA」判得不偏严）─────
 *  · rts 没有后继 ⇒ 只加 jsr→体 的边会让「jsr 之后的代码」在 CFG 里不可达，
 *    于是那条 jsr 会被误判成「跳过腿到不了 STA」。补 rts → 各调用点返回址。
 *  · jmp 尾调用的返回址在**调用方的调用方**，静态不解析；一律连到「该体的 rts →
 *    所有跳进该体的 jmp 来源的 jsr 前驱的返回址」——同样过近似。
 * ⇒ 过近似只会多给可达性，不会少给；守护集（支配集）因此在偏宽的 CFG 上算，
 *    报出来的守护分支是**下界**（可能漏报守护分支，不会误报），这条写在证据文里。*/
const rtsOfRout=new Map();
for(const n of nodes.values()) if(n.d.mn==="rts"){ if(!rtsOfRout.has(n.r.name)) rtsOfRout.set(n.r.name,[]); rtsOfRout.get(n.r.name).push(n.i); }
/* jsr→X 与 jmp→Y 构成的"调用/尾调用"图上，反向上闭包：能靠 jmp 链跳进 X 的那些 jmp 来源 */
const jmpEdge=new Map();      // src -> [tgt]
for(const n of nodes.values()) if(n.d.mn==="jmp"&&nodes.has(n.tgt)){
  if(!jmpEdge.has(n.i)) jmpEdge.set(n.i,[]); jmpEdge.get(n.i).push(IDX.get(n.tgt)); }
const jmpRev=new Map();      // tgt -> [jmp 来源节点]
for(const [src,ts] of jmpEdge) for(const t of ts){ if(!jmpRev.has(t)) jmpRev.set(t,[]); jmpRev.get(t).push(src); }
function jmpPredsOf(t){ /* 所有"沿 jmp 链能落到 t"的 jmp 来源节点 */
  const seen=new Set(), st=[t];
  while(st.length){ const p=st.pop(); for(const src of (jmpRev.get(p)||[])) if(!seen.has(src)){ seen.add(src); st.push(src); } }
  return [...seen]; }
const jsrByTarget=new Map();
for(const n of nodes.values()) if(n.d.mn==="jsr"&&nodes.has(n.tgt)){
  const t=IDX.get(n.tgt); if(!jsrByTarget.has(t)) jsrByTarget.set(t,[]); jsrByTarget.get(t).push(n); }
const tailAmb=new Set();     // 体内有 jmp 尾调用 ⇒ 它的 rts 返回点静态定不下来
for(const n of nodes.values()) if(n.d.mn==="jmp") tailAmb.add(n.r.name);
let interEdges=0, tailTouched=0, gated=0;
for(const [name,rtsList] of rtsOfRout){
  const root=SS.routineByName.get(name); if(!root) continue;
  if(tailAmb.has(name)){ gated++; continue; }   // 歧义例程：不猜返回点，交动态层判
  const ei=IDX.get(root.entry);
  const callers=new Set();  // 返回址节点集合
  for(const jsrN of (jsrByTarget.get(ei)||[])) callers.add(IDX.get(jsrN.ph+jsrN.d.len));
  for(const jp of jmpPredsOf(ei)){ const jn=nodesArr[jp];
    const jret=IDX.has(jn.ph+jn.d.len)?IDX.get(jn.ph+jn.d.len):null;
    if(jret!==null){ callers.add(jret); tailTouched++; } }
  for(const ri of rtsList){ const r=nodesArr[ri];
    for(const c of callers) if(!r.succ.includes(c)){ r.succ.push(c); interEdges++; } } }
/* span 直落边 */
for(const r of SS.routines){ for(const [lo,hi] of r.spans){ let last=null,ph=lo;
  while(ph<hi){ if(nodes.has(ph)) last=ph;
    const d=nodes.has(ph)?nodes.get(ph).d:null; if(!d||!(d.len>0)) break; ph+=d.len; }
  if(last!==null&&nodes.has(hi)){ const d=nodes.get(last).d;
    if(!TERM.has(d.mn)){ const n=nodes.get(last); const hi_i=IDX.get(hi); if(hi_i!==undefined&&!n.succ.includes(hi_i)) n.succ.push(hi_i); } } } }
for(const n of nodes.values()) n.succ=[...new Set(n.succ)];
for(const n of nodes.values()){ for(const q of n.succ){ if(!(q>=0&&q<NL)) throw new Error("bad succ idx at "+H(n.ph)+" -> "+q); } }
/* ── 2. 多入口集合 ─────────────────────────────────────────────────────── */
const entriesOf=new Map();
for(const r of SS.routines) entriesOf.set(r.name,new Set([r.entry]));
for(const [tgt,srcs] of jmpSrc){ const r=SS.routineAt(tgt); if(!r) continue;
  if(srcs.some(s=>(SS.routineAt(s)||{}).name===r.name)) continue;
  if(!entriesOf.has(r.name)) entriesOf.set(r.name,new Set()); entriesOf.get(r.name).add(tgt); }
/* ── 3. 可达／反可达／RPO／支配（CHK）──────────────────────────────────── */
const pred=Array.from({length:NL},()=>[]);
for(const n of nodes.values()) for(const q of n.succ) pred[q].push(n.i);
function reachFrom(i0){ const v=new Uint8Array(NL); const st=[i0]; v[i0]=1;
  while(st.length){ const p=st.pop(); if(!nodesArr[p]) throw new Error("reachFrom bad node p="+p+" NL="+NL+" len="+nodesArr.length);
    for(const q of nodesArr[p].succ) if(!v[q]){ v[q]=1; st.push(q); } } return v; }
function revReachTo(i1){ const v=new Uint8Array(NL); const st=[i1]; v[i1]=1;
  while(st.length){ const p=st.pop(); for(const q of pred[p]) if(!v[q]){ v[q]=1; st.push(q); } } return v; }
function rpoOf(rv,start){ /* 从 start 做迭代式 DFS 后序再反转（只看 rv 圈定的子图）*/
  const seen=new Uint8Array(NL), post=[], stk=[[start,0]]; seen[start]=1;
  while(stk.length>0){ const top=stk[stk.length-1]; const p=top[0]; let moved=false;
    for(let k=top[1];k<nodesArr[p].succ.length;k++){ const q=nodesArr[p].succ[k];
      if(!rv[q]||seen[q]) continue;
      seen[q]=1; top[1]=k+1; stk.push([q,0]); moved=true; break; }
    if(moved===false){ post.push(p); stk.pop(); } }
  post.reverse(); return {order:post}; }
function dominators(start,rv){ const {order}=rpoOf(rv,start);
  const dom=new Array(NL).fill(null);
  const allMask=(()=>{ let m=0n; for(const p of order) m|=1n<<BigInt(p); return m; })();
  const startB=1n<<BigInt(start);
  for(const p of order) dom[p]=p===start?startB:allMask;
  const inter=(a,b)=>{ let x=a&b; return x; };
  let changed=true;
  while(changed){ changed=false;
    for(const p of order){ if(p===start) continue;
      const ps=pred[p].filter(q=>rv[q]); if(!ps.length) continue;
      let nd=null; for(const q of ps){ if(dom[q]===null) continue; nd=(nd===null)?dom[q]:inter(nd,dom[q]); }
      if(nd===null) continue; nd|=1n<<BigInt(p);
      if(nd!==dom[p]){ dom[p]=nd; changed=true; } } }
  return {dom,order}; }
/* ── 4. $4a/$43 命名空间写手普查 ───────────────────────────────────────── */
const W4A=[],W43=[];
function recOf(ph,d,r){ let base=null,idx=null;
  if(d.md==="z"){ base=d.zp; idx=""; } else if(d.md==="X"){ base=d.zp; idx="X"; }
  else if(d.md==="Y"){ base=d.zp; idx="Y"; } else if(d.md==="a"){ base=d.abs; idx=""; }
  else if(d.md==="A"){ base=d.abs; idx="X"; } else if(d.md==="B"){ base=d.abs; idx="Y"; }
  if(base===undefined||base===null) return null;
  return {ph,routine:r.name,mn:d.mn.toUpperCase(),md:d.md,text:d.text,base,idx}; }
for(const r of SS.routines){ for(const [lo,hi] of r.spans){ let ph=lo;
  while(ph<hi){ let d; try{ d=SS.dec(ph); }catch(e){ break; }
    if(!(d.len>0)) break;
    if(STORES.has(d.mn)){ const rec=recOf(ph,d,r);
      if(rec){ if(rec.base>=0x4a&&rec.base<=0x50) W4A.push(rec);
        else if(rec.base===0x43) W43.push(rec); } }
    ph+=d.len; } } }
/* ── 5. 逐站算守护集 ──────────────────────────────────────────────────── */
const NSN={0x4a:"$4a,x",0x4b:"$4b,x",0x4c:"$4c,x(=lda $4a,x 别名? 见 P5b22 §8)",0x4d:"$4d,x",
  0x4e:"$4e,x",0x4f:"$4f,x",0x50:"$50,x"};
const siteOut=[];
for(const rec of W4A){ if(!nodes.has(rec.ph)){ siteOut.push({...rec,off_cfg:true,entries:[]}); continue; }
  const si=IDX.get(rec.ph); const toSite=revReachTo(si);
  if(si===undefined||si>=NL||!nodesArr[si]) throw new Error("bad si ph="+H(rec.ph)+" si="+si+" NL="+NL+" len="+nodesArr.length);
  const fromSite=reachFrom(si);
  const ents=[...(entriesOf.get(rec.routine)||[])].filter(e=>nodes.has(e));
  const per=[];
  for(const e of ents){ const ei=IDX.get(e);
    if(!toSite[ei]){ per.push({entry:e,reachable:false,guards:[]}); continue; }
    const rv=reachFrom(ei);
    if(!rv[si]){ per.push({entry:e,reachable:false,guards:[]}); continue; }
    const {dom}=dominators(ei,rv);
    /* 路径污染：入口可达 ∩ 能到 STA 的节点里有数据形态 */
    let deg=null; for(const q of order0(rv,toSite)) if(bad[q]){ deg=H(nodesArr[q].ph)+":"+(nodesArr[q].d.mn||"?"); break; }
    const guards=[];
    /* 头守护＝从入口出发**第一条**可能被执行的条件分支（入口自身到它之间没有别的分支）。
     * 这是本批交给动态层当预测变量的东西：它的一条腿绕过 STA、另一条腿通向 STA。*/
    let headPh=null; { const hf=[]; const seen=new Set([ei]), st=[ei];
      while(st.length){ const p=st.pop(); if(p!==ei&&BR.has(nodesArr[p].d.mn)&&toSite[p]){ headPh=p; break; }
        for(const q of nodesArr[p].succ) if(rv[q]&&!seen.has(q)){ seen.add(q); st.push(q); } } }
    for(const p of order0(rv,toSite)){ const n=nodesArr[p]; if(!BR.has(n.d.mn)||p===si) continue;
      if(!(dom[si]>>BigInt(p)&1n)) continue;
      const ti=(n.tgt!==undefined&&IDX.has(n.tgt))?IDX.get(n.tgt):-1;
      const skipLive=ti>=0&&rv[ti];
      const skipReaches=ti>=0&&toSite[ti];
      guards.push({ph:n.ph,mn:n.d.mn,text:n.d.text,target:n.tgt,
        head:(p===headPh),
        kind:p===headPh?"head-guard":(skipReaches?"interior-skip":"dominating-no-skip")}); }
    per.push({entry:e,reachable:true,degraded:deg,guards}); }
  siteOut.push({...rec,off_cfg:false,onpath_count:[...toSite].filter(x=>x).length,entries:per}); }
function order0(rv,toSite){ const out=[]; for(let i=0;i<NL;i++) if(rv[i]&&toSite[i]) out.push(i); return out; }
/* ── 6. 输出 ──────────────────────────────────────────────────────────── */
const L=[];
L.push("# P5b51 静态层：$4a..$50 命名空间写手＋守护分支（跨例程 CFG 支配集／CHK）");
L.push("# 已证例程 "+SS.routines.length+" 条；CFG 节点 "+NL+" 条对齐指令；$4a..$50 写手 "+W4A.length+
     " 站；$43,x 写手 "+W43.length+" 站");
L.push("# 自检：jsr 目标不在 CFG="+jsrNoTarget+"／jmp 目标不在 CFG="+jmpNoTarget+
  "（非零＝这些调用/尾调用连不出去，跨例程可达性偏窄，涉及站会缺守护分支）；"+
  "过程间回边 "+interEdges+" 条（歧义例程被门掉 "+gated+" 条，其体内有 jmp 尾调用 ⇒ 不猜返回点）");
L.push("");
L.push("## A. `$4a..$50` 写手（数组归属按写指令寻址模式定）");
for(const s of siteOut){ L.push("");
  L.push("### "+H(s.ph)+"  `"+s.text+"`  数组="+(NSN[s.base]||("$"+s.base.toString(16)))+
    "  例程="+s.routine+(s.off_cfg?"  **CFG 外（非对齐指令/未归属）**":""));
  for(const p of s.entries){ if(!p.reachable){ L.push("- 入口 "+H(p.entry)+" ⇒ 该入口不可达此 STA（该 STA 由别的入口/别的例程跑到）"); continue; }
    if(p.degraded){ L.push("- 入口 "+H(p.entry)+" ⇒ **DEGRADED**：入口→STA 的路径经过 "+p.degraded+"（数据形态/未归属）⇒ 本层不给守护集"); continue; }
    if(!p.guards.length){ L.push("- 入口 "+H(p.entry)+" ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）"); continue; }
    L.push("- 入口 "+H(p.entry)+" 守护 "+p.guards.length+" 条"+(tailAmb.has(s.routine)?"  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）":"")+"：");
    for(const g of p.guards) L.push("    · "+g.kind.padEnd(19)+H(g.ph)+"  `"+g.text+"`  绕过腿="+H(g.target)+
      (g.kind==="head-guard"?"   ← 本批交给动态层的预测变量":"")); } }
L.push("");
L.push("## B. 选择子 `$43,x` 写手（bit7＝该 handler「初始化块已跑过」；本层只登记，值来源见 P5b14）");
for(const r of W43) L.push("- "+H(r.ph)+"  `"+r.text+"`  例程="+r.routine);
L.push("");
L.push("## C. 选择子 bit7 的两条既有腿（登记）");
L.push("- 置位 "+H(0x0a028)+" `sta $43,x`（`lda $43,x / ora #$80 / sta $43,x`）在 slot_reset_deactivate_a026 体内＝六个置位站初始化块的第一条 JSR 目标");
L.push("- 绕过 "+H(0x080b2)+" `bmi "+H(0x080b7)+"` 在 slot_animator_jmpi_80ad 体内 ⇒ bit7=1 时不执行 "+H(0x080b4)+" `inc $03c1,x`");
L.push("- 路由 "+H(0x080b9)+" `asl a` ⇒ bit7 被移出（双字节表偏移只用低 7 位）⇒ 路由不受 bit7 影响");
const txt=L.join("\n");
if(arg("--md")) fs.writeFileSync(arg("--md"),txt+"\n"); else console.log(txt);
if(arg("--json")) fs.writeFileSync(arg("--json"),JSON.stringify({cfgNodes:NL,
  sites4a:siteOut.map(s=>({ph:s.ph,routine:s.routine,text:s.text,base:s.base,idx:s.idx,off_cfg:!!s.off_cfg,
    entries:s.entries.map(p=>({entry:p.entry,reachable:p.reachable,degraded:p.degraded||null,
      guards:(p.guards||[]).map(g=>({ph:g.ph,mn:g.mn,target:g.target,kind:g.kind}))}))})),
  writers43:W43.map(r=>({ph:r.ph,routine:r.routine,text:r.text,idx:r.idx}))},null,1));
