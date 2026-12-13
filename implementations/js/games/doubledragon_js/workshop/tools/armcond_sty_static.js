"use strict";
/* P5b60 静态层（一）：四个 `sty $43,X` 站的**臂结构**＝写手站这一次为什么写出这个值。
 * 答 P5b59 挂的账：`ph$184af`／`ph$182f1` 的臂前是 bcs／bpl，进位与正负的来源没查。
 * 三条独立账（本层只给静态下界，动态层另跑）：
 *   ① 守护分支＝支配该 STY 的相对分支（跨例程 CFG＋CHK 支配集，口径与 armcond_static.js 相同）；
 *   ② 旗标来源＝沿 idom 链离分支最近的旗标改写者，分三类：
 *        inline  ＝ 分支前的普通指令（lda/and/cmp/asl a…），动态层可用观测值复算走向；
 *        jsr     ＝ idom 链上先碰到 jsr ⇒ 旗标由子程序的 rts 带回（**本层不解释其语义**），
 *                   动态层挂在 jsr 返回址取回传旗标；
 *        entry   ＝ idom 链到入口都没有旗标改写者 ⇒ 旗标来自调用方的入口现场。
 *   ③ ldy 割集＝这些 `ldy #imm` 是否构成 entry→STY 的必经点集（删掉它们 STY 是否还可达）；
 *      另逐条查"装载点到 STY 之间是否还有别的改 Y 指令"（clobber）。
 * ★口径：过程间 CFG 是**过近似**（rts 回边/跳板宁多勿少）⇒ 支配集在偏宽图上算，
 *   报出的守护分支与割集都是**下界**：只会漏报条件，不会误报条件。这条同样适用于动态层。
 * ★本层不改已发表的 armcond_static.js：CFG 段按行取自它（构建法一字不动）。证人三条见
 *   evidence/p5b60_witness_static.py：① 两边 cfgNodes 相等；② 它的 writers43 里 `sty $43,X`
 *   四站的 (ph,routine) 与本层名册逐站相同；③ 它的 sites4a 99 条 (ph,routine,text) 三元组与
 *   evidence/p5b51_sites.json（P5b51 归档）逐条同序相同。
 *   【头注勘正】本段早先写"把它的 --json 产物与 evidence/p5b51_sites.json 逐字节比对当证人"，
 *   实跑不成立：那份归档只有 sites4a 一个键（形状早于现行 --json 输出），现行产物另有
 *   cfgNodes/writers43 与 base/idx/off_cfg 字段 ⇒ 逐字节 cmp 必然红。换成上面三条能成立的证人，
 *   比对口径写进头注，不留一句脚本里做不到的话。
 * 用法: node tools/armcond_sty_static.js [--md /tmp/p5b60_static.md] [--json /tmp/p5b60_static.json] */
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
/* ── 6. 目标站名册（数据驱动＋期望自检）─────────────────────────────── */
const STY=W43.filter(r=>r.mn==="STY"&&r.idx==="X"&&r.base===0x43);
const EXPECT=[0x184af,0x1827a,0x182aa,0x182f1];
if(STY.length!==EXPECT.length||STY.some(r=>!EXPECT.includes(r.ph)))
  throw new Error("sty $43,X 站名册与本批期望不符（已发表 P5b59 的 sty=4 口径变了 ⇒ 先查 census 再谈臂）："
    +STY.map(r=>H(r.ph)+"("+r.routine+")").join(" "));
const FLAGSET={N:new Set(["lda","ldx","ldy","and","ora","eor","adc","sbc","cmp","cpx","cpy","bit","asl","lsr","rol","ror","dec","inc","pla","tya","txa","tay","tax","iny","dey","inx","dex"]),
  Z:new Set(["lda","ldx","ldy","and","ora","eor","adc","sbc","cmp","cpx","cpy","bit","asl","lsr","rol","ror","dec","inc","pla","tya","txa","tay","tax","iny","dey","inx","dex"]),
  C:new Set(["adc","sbc","cmp","cpx","cpy","asl","lsr","rol","ror"]),
  V:new Set(["adc","sbc","bit"])};
const BRFLAG={bpl:"N",bmi:"N",beq:"Z",bne:"Z",bcc:"C",bcs:"C",bvc:"V",bvs:"V"};
const YWRITE=new Set(["ldy","iny","dey","pla","tya"]);
const pcCache=new Map();
const popcnt=(m)=>{ const hit=pcCache.get(m); if(hit!==undefined) return hit;
  let x=m,n=0; while(x){ n+=Number(x&1n); x>>=1n; } pcCache.set(m,n); return n; };
/* idom(p)＝dom(p)\{p} 里支配集最大的那个＝支配树上 p 的父节点 */
function idomOf(dom,order,p){ if(dom[p]===null) return null;
  const dp=dom[p]; let best=null,bc=-1;
  for(const q of order){ if(q===p||dom[q]===null) continue;
    if(!(dp>>BigInt(q)&1n)) continue; const c=popcnt(dom[q]); if(c>bc){ bc=c; best=q; } }
  return best; }
function flagSrc(dom,order,bi){ const n=nodesArr[bi], fl=BRFLAG[n.d.mn];
  let q=idomOf(dom,order,bi), hops=0;
  while(q!==null&&hops<4096){ const mn=nodesArr[q].d.mn; hops++;
    if(mn==="jsr") return {kind:"jsr",ph:nodesArr[q].ph,mn,text:nodesArr[q].d.text,tgt:nodesArr[q].tgt,hops};
    if(FLAGSET[fl]&&FLAGSET[fl].has(mn)) return {kind:"inline",ph:nodesArr[q].ph,mn,text:nodesArr[q].d.text,hops};
    q=idomOf(dom,order,q); }
  return {kind:"entry",ph:null,mn:null,text:"idom 链到入口没有旗标改写者⇒旗标来自调用方入口现场",hops}; }
const {evalRecipe,takenOf}=require("./armcond_recipe.js");
/* ── 7. 臂结构：臂分支（在 ldy→STY 的路径上的分支）＋旗标配方（可复算性判据）── */
const XY_WRITE=new Set(["ldx","ldy","tax","tay","iny","dey","inx","dex","pla","plp","rti"]);
const ANY_FLAG=new Set([...FLAGSET.N,...FLAGSET.C,...FLAGSET.V]);
const OPAQUE=new Set(["jsr","jmp","rts","rti","brk"]);
const LOADMD={z:"zp",X:"zpx",a:"abs",A:"absx",Y:"zpy"};
function regionOf(aI,bI){ const from=reachFrom(aI), to=revReachTo(bI); const out=[];
  for(let i=0;i<NL;i++) if(from[i]&&to[i]) out.push(i); return out; }
/* 配方算子：每条"操作数要现场读"的算子带 key="ph$…"（动态层挂在这条指令上取操作数）。*/
function opOf(ph,d){
  if(d.md==="c"&&(d.mn==="asl"||d.mn==="lsr")) return d.mn==="asl"?{op:"a_asl"}:{op:"a_lsr"};
  if(d.mn==="lda"){ if(d.md==="i") return {op:"a_imm",v:d.imm};
    const k=LOADMD[d.md]; if(!k) return null;
    return {op:"a_load",mode:k,base:(k==="zp"||k==="zpx"||k==="zpy")?d.zp:d.abs}; }
  if(d.mn==="ldx"||d.mn==="ldy"){ const rg=d.mn.slice(2);
    if(d.md==="i") return {op:"ld_imm",reg:rg,v:d.imm};
    const k=LOADMD[d.md]; if(!k) return null;
    return {op:"ld_mem",reg:rg,mode:k,base:(k==="zp"||k==="zpx"||k==="zpy")?d.zp:d.abs}; }
  if((d.mn==="and"||d.mn==="ora"||d.mn==="eor")&&d.md==="i")
    return {op:d.mn==="and"?"a_and":(d.mn==="ora"?"a_or":"a_eor"),v:d.imm};
  if(d.mn==="cpx"||d.mn==="cpy"||d.mn==="cmp"){ const rg=d.mn==="cmp"?null:d.mn.slice(2);
    if(d.md==="i") return {op:"cmp_imm",reg:rg,v:d.imm};
    const k=LOADMD[d.md]; if(!k) return null;
    return {op:"cmp_mem",reg:rg,mode:k,base:(k==="zp"||k==="zpx"||k==="zpy")?d.zp:d.abs}; }
  return null; }
/* 观察键＝"这条算子自己的现场读数"。装载类要内存字节，比较类还要它自己的寄存器。*/
const NEEDS_MEM=new Set(["a_load","ld_mem","cmp_mem"]);
const NEEDS_REG=new Set(["cmp_imm","cmp_mem"]);
function obsKeys(ops){ const k=new Set();
  for(const o of ops){ if(o.entry) k.add("entry_a");
    else if(NEEDS_MEM.has(o.op)||NEEDS_REG.has(o.op)) k.add("ph$"+o.ph.toString(16)); }
  return [...k].sort(); }
const CONSUMES=new Set(["a_and","a_or","a_eor","a_asl","a_lsr","cmp_imm","cmp_mem"]);
/* cpx/cpy 读自己的寄存器，不欠 A；cmp（无寄存器）才欠 A */
const consumesA=(o)=>(o.op==="cmp_imm"||o.op==="cmp_mem")?o.reg===null:CONSUMES.has(o.op);
const DEFINES_A=new Set(["a_load","a_imm"]);
/* 链（chain[0]＝旗标来源，越往后越早）还欠不欠一个 A：
 * 从链头往后扫，遇到"消耗 A"就欠账，遇到更早的"定义 A"的算子把欠账还掉。*/
function stillNeedsA(chain){ let need=false;
  for(const o of chain){ if(need&&DEFINES_A.has(o.op)) need=false;
    if(consumesA(o)) need=true; } return need; }
/* 旗标配方：从来源 S 沿 idom 链往上收，直到被测试位不再需要输入；
 * 要求 region(链顶→分支) 内除链上指令外没有旗标改写者／不透明指令／数据形态（分支自己不改旗标，允许）；
 * 否则 fail-closed 判 UNSUPPORTED。*/
function recipeOf(dom,order,bi,S,ei){
  const fl=BRFLAG[nodesArr[bi].d.mn];
  const chain=[]; let q=S, why=[], done=false, atEntry=false;
  while(q!==null&&q!==undefined){ const n=nodesArr[q];
    if(!n){ why.push("idom 链指到 CFG 外"); break; }
    const d=n.d;
    if(isGarbage(d)){ why.push("数据形态 "+H(n.ph)); break; }
    if(OPAQUE.has(d.mn)){ why.push("不透明指令 "+H(n.ph)+":"+d.mn); break; }
    if(BR.has(d.mn)){ q=idomOf(dom,order,q); continue; }   /* 分支不改旗标：能走到这里＝它落空了，跳过 */
    const op=opOf(n.ph,d); if(!op){ why.push("配方外指令 "+H(n.ph)+":"+d.mn); break; }
    op.q=q; op.ph=n.ph; op.text=d.text; chain.push(op);
    if(!stillNeedsA(chain)){ done=true; break; }
    if(chain.length>10){ why.push("配方链超过 10 条"); break; }
    q=idomOf(dom,order,q); }
  /* idom 链走到头（q＝null）而 A 仍欠账：只有链顶那条指令本身＝子图入口，
   * 入口 A 才是"动态层能在例程入口直接取到"的输入 ⇒ 收口成 entry_a。
   * 否则入口到链顶之间可能隔着未观测的 A 改写者（它们一律写旗标，本层看不见），
   * 一律 fail-closed 交动态层，不拿"大概是入口 A"当证人。*/
  if(!done&&!why.length&&chain.length&&chain[chain.length-1].q===ei){ done=true; atEntry=true; }
  if(!done){ if(!why.length) why.push("链收到头仍未定住位="+fl);
    else if(chain.length&&chain[chain.length-1].q!==ei) why.push("链顶不是子图入口（入口 A 不可直接观测）");
    return {ok:false,why:[...new Set(why)],input:null,ops:[],keys:[]}; }
  chain.reverse();
  /* done 为真时 stillNeedsA(chain)＝false ⇒ A 全部由链内装载定住，不需要入口现场；
   * 唯一的例外是上面 atEntry 那条（欠的 A 由例程入口现场提供）。*/
  const top=chain[0], input=atEntry?"entry_a":null;
  const ops=input?[{op:"a_load",entry:true,ph:null,ei}].concat(chain):chain;
  const onChain=new Set(chain.map(o=>o.q)); onChain.add(bi);
  const reg=top===null?[]:regionOf(top.q,bi);
  for(const q2 of reg){ if(onChain.has(q2)) continue; const n=nodesArr[q2], d=n.d;
    if(isGarbage(d)){ why.push("区内有数据形态 "+H(n.ph)); break; }
    if(OPAQUE.has(d.mn)){ why.push("区内有 "+d.mn+" "+H(n.ph)); break; }
    if(ANY_FLAG.has(d.mn)){ why.push("区内还有旗标改写者 "+H(n.ph)+":"+d.mn); break; } }
  const keys=obsKeys(ops);
  const pure=keys.length===0;
  let fold=null;
  if(pure){ const r=evalRecipe(ops,()=>null);
    if(r&&!r.bad) fold={n:r.n,z:r.z,c:r.c,taken:takenOf(nodesArr[bi].d.mn,r)}; }
  return {ok:why.length===0,why:[...new Set(why)],input,
    /* entryFrom＝欠的那个 A 由哪个例程入口现场提供（动态层挂 [E] 的那条地址取 A）*/
    entryFrom:(input==="entry_a"&&ops[0]&&ops[0].ei!==undefined)?nodesArr[ops[0].ei].ph:null,
    ops:ops.map(o=>({op:o.op,ph:o.ph===null?null:o.ph,v:o.v===undefined?null:o.v,
      reg:o.reg===undefined?null:o.reg,mode:o.mode===undefined?null:o.mode,
      base:o.base===undefined?null:o.base,entry:!!o.entry})),keys,fold}; }
function reachAvoid(startI,avoid){ const v=new Uint8Array(NL); const st=[startI]; v[startI]=1;
  while(st.length){ const p=st.pop(); for(const q of nodesArr[p].succ)
    if(!v[q]&&!avoid.has(q)){ v[q]=1; st.push(q); } } return v; }
/* taken 腿是否"不经过任何别的 ldy"直达 STY ⇒ taken⇒本臂值被写入 */
function takenStraight(ti,li,si,ldSet){ if(ti===si) return true;
  const av=reachAvoid(ti,new Set(ldSet)); return !av[si]; }
const OUT=[];
for(const rec of STY){
  const si=IDX.get(rec.ph); const toSite=revReachTo(si);
  const r0=SS.routineByName.get(rec.routine);
  const ents=[...(entriesOf.get(rec.routine)||[])].filter(e=>nodes.has(e));
  const per=[];
  for(const e of ents){ const ei=IDX.get(e);
    if(!toSite[ei]){ per.push({entry:e,reachable:false,guards:[],ldys:[],arms:[],cut:null,leak:null}); continue; }
    const rv=reachFrom(ei); const sub=[]; for(let i=0;i<NL;i++) if(rv[i]&&toSite[i]) sub.push(i);
    const {dom,order}=dominators(ei,rv);
    const gset=new Set(); const guards=[];
    for(const p of sub){ const n=nodesArr[p]; if(!BR.has(n.d.mn)||p===si) continue;
      if(!(dom[si]>>BigInt(p)&1n)) continue; gset.add(p);
      const ti=(n.tgt!==undefined&&IDX.has(n.tgt))?IDX.get(n.tgt):-1;
      guards.push({ph:n.ph,mn:n.d.mn,text:n.d.text,target:n.tgt,flag:BRFLAG[n.d.mn],
        kind:(ti>=0&&toSite[ti])?"interior-skip":"dominating-no-skip",src:flagSrc(dom,order,p),
        recipe:(()=>{ const sp=flagSrc(dom,order,p).ph; return (sp===null||!IDX.has(sp))
          ?{ok:false,why:["旗标来源＝调用方入口现场或 CFG 外"],input:null,ops:[],keys:[],fold:null}
          :recipeOf(dom,order,p,IDX.get(sp),ei); })()}); }
    const ldyRows=[];
    for(const [lo,hi] of r0.spans){ let ph=lo;
      while(ph<hi){ let d; try{ d=SS.dec(ph); }catch(err){ break; } if(!(d.len>0)) break;
        if(d.mn==="ldy"&&nodes.has(ph)&&rv[IDX.get(ph)]&&toSite[IDX.get(ph)])
          ldyRows.push({ph,li:IDX.get(ph),imm:d.md==="i"?d.imm:null,md:d.md,text:d.text});
        ph+=d.len; } }
    const ldSet=new Set(ldyRows.map(l=>l.li));
    for(const l of ldyRows){ const fromL=reachFrom(l.li); const onPath=[];
      for(const q of sub) if(fromL[q]) onPath.push(q);
      l.clobber=onPath.filter(q=>q!==l.li&&YWRITE.has(nodesArr[q].d.mn)).map(q=>H(nodesArr[q].ph)+":"+nodesArr[q].d.mn); l.onPath=onPath; }
    const armMap=new Map();
    for(const l of ldyRows) for(const q of l.onPath){ const n=nodesArr[q]; if(!BR.has(n.d.mn)||q===l.li) continue;
      if(!armMap.has(q)) armMap.set(q,{ph:n.ph,mn:n.d.mn,text:n.d.text,target:n.tgt,flag:BRFLAG[n.d.mn],
        guardsSty:gset.has(q),armOf:[],straight:0});
      armMap.get(q).armOf.push(l.ph); }
    for(const [qi,a] of armMap){ const ti=(a.target!==undefined&&IDX.has(a.target))?IDX.get(a.target):-1;
      const sp=flagSrc(dom,order,qi); a.src=sp;
      a.recipe=(sp.ph===null||!IDX.has(sp.ph))
        ?{ok:false,why:["旗标来源＝"+(sp.kind==="entry"?"调用方入口现场":"CFG 外")],input:null,ops:[],keys:[],fold:null}
        :recipeOf(dom,order,qi,IDX.get(sp.ph),ei);
      a.straight=ldyRows.filter(l=>ti>=0&&takenStraight(ti,l.li,si,ldSet)).map(l=>l.ph); }
    const arms=[...armMap.values()].sort((x,y)=>x.ph-y.ph).map(a=>({ph:a.ph,mn:a.mn,text:a.text,target:a.target,
      flag:a.flag,guardsSty:a.guardsSty,arms:a.armOf,straight:a.straight,
      srcKind:a.src.kind,srcPh:a.src.ph,srcText:a.src.text,recipe:a.recipe}));
    const cutSet=ldSet; const av=reachAvoid(ei,cutSet);
    const leak=av[si]?sub.filter(q=>av[q]&&toSite[q]&&!cutSet.has(q)).slice(0,10).map(q=>H(nodesArr[q].ph)+":"+nodesArr[q].d.mn):null;
    per.push({entry:e,reachable:true,guards,ldys:ldyRows,arms,cut:ldyRows.length&&!av[si],leak}); }
  OUT.push({...rec,entries:per}); }
/* ── 8. 输出 ─────────────────────────────────────────────────────────── */
const L=[];
L.push("# P5b60 静态层：`sty $43,X` 四站的臂结构（臂分支／旗标配方／ldy 割集）");
L.push("# 已证例程 "+SS.routines.length+" 条；CFG 节点 "+NL+"；$43,x 写手 "+W43.length+" 站，其中 STY 变址 X "+STY.length+" 站（名册自检："+EXPECT.map((x)=>H(x)).join(" ")+"）");
L.push("# 口径①：过程间 CFG 过近似 ⇒ 守护分支/割集是**下界**（只漏不误）。");
L.push("# 口径②：臂分支＝在某条 `ldy→STY` 路径上的相对分支；它决定这一臂的值是否被后面的装载覆盖，**不要求**它支配 STY。");
L.push("# 口径③：旗标配方 fail-closed——链顶到分支之间除链上指令外不许有别的旗标改写者/不透明指令/数据形态（分支不改旗标，允许穿过），");
L.push("#        且配方必须能把分支测试的那一位定住；否则登记 UNSUPPORTED 的原因，交给动态层只记账不复算。");
L.push("# 口径④：配方不含任何现场读数时直接静态求值（fold），给出恒 taken／恒 fall。");
for(const s of OUT){ L.push("");
  L.push("## "+H(s.ph)+"  `"+s.text+"`  例程="+s.routine+(tailAmb.has(s.routine)?"  **TAIL-AMBIG**":""));
  for(const p of s.entries){ L.push("");
    if(!p.reachable){ L.push("- 入口 "+H(p.entry)+" ⇒ 该入口到不了本站"); continue; }
    L.push("- 入口 "+H(p.entry)+"：守护 STY 的分支 "+p.guards.length+" 条；臂分支 "+p.arms.length+" 条；ldy 装载点 "
      +p.ldys.length+" 条；ldy 割集＝"+(p.cut?"**是**（删掉它们入口到不了本站）":"否")+(p.leak?("  泄漏路径样例 "+p.leak.join("→")):""));
    for(const g of p.guards) L.push("    [守] "+g.kind.padEnd(19)+g.mn.padEnd(4)+H(g.ph)+"  `"+g.text+
      "`  绕过腿="+H(g.target)+"  位="+g.flag+"  来源["+g.src.kind+"] "+(g.src.ph?H(g.src.ph)+" `"+g.src.text+"`":g.src.text)+
      (g.recipe.ok?(g.recipe.fold?("  可复算 静态定死="+(g.recipe.fold.taken?"恒 taken":"恒 fall")):"  可复算 "+g.recipe.ops.map((o)=>(o.entry?"entry_a":o.op)).join(">")):"  **UNSUPPORTED** "+g.recipe.why.join("；")));
    for(const a of p.arms) L.push("    [臂] "+a.mn.padEnd(4)+H(a.ph)+"  `"+a.text+"`  taken→"+H(a.target)+
      "  位="+a.flag+"  支配STY="+(a.guardsSty?"是":"否")+"  taken直达STY且值不被覆盖的臂="+
      (a.straight.length?a.straight.map((x)=>H(x)).join(","):"无")+"  服务臂="+a.arms.map(x=>H(x)).join(",")+
      "  来源="+a.srcKind+(a.srcPh?"@"+H(a.srcPh)+" `"+a.srcText+"`":"")+
      (a.recipe.ok?(a.recipe.fold?("  可复算 静态定死="+(a.recipe.fold.taken?"恒 taken":"恒 fall")):"  可复算 "+a.recipe.ops.map((o)=>(o.entry?"entry_a":o.op)).join(">")):"  **UNSUPPORTED** "+a.recipe.why.join("；")));
    for(const l of p.ldys) L.push("    [值] "+H(l.ph)+"  `"+l.text+"`  imm="+(l.imm===null?"非立即数":"$"+l.imm.toString(16))+
      (l.clobber.length?"  可被覆盖于 "+l.clobber.join(","):"  不可被覆盖（其值直达 STY）")); } }
/* ── 9. 汇总读数与动态层挂钩名册（写进 md 与 json，供判据钉值用）──────────── */
const SUM={entries:0,guards:0,arms:0,recompute:0,unsupport:0,foldTaken:0,foldFall:0,
  srcInline:0,srcJsr:0,srcEntry:0,cut:0};
const obsKeysAll=new Set(), unsup=[], jsrSrc=[];
for(const st of OUT) for(const e of st.entries){ SUM.entries++; if(e.cut) SUM.cut++;
  for(const row of e.guards.concat(e.arms)){ const isGuard=e.guards.includes(row);
    if(isGuard) SUM.guards++; else SUM.arms++;
    const sk=isGuard?row.src.kind:row.srcKind;
    if(sk==="inline") SUM.srcInline++; else if(sk==="jsr") SUM.srcJsr++; else SUM.srcEntry++;
    if(sk==="jsr") jsrSrc.push((isGuard?"[守] ":"[臂] ")+row.mn+"@"+H(row.ph)+" ← jsr@"+H(row.src?row.src.ph:row.srcPh));
    if(row.recipe.ok){ SUM.recompute++; row.recipe.keys.forEach(k=>obsKeysAll.add(k));
      if(row.recipe.fold){ if(row.recipe.fold.taken) SUM.foldTaken++; else SUM.foldFall++; } }
    else { SUM.unsupport++; unsup.push((isGuard?"[守] ":"[臂] ")+row.mn+"@"+H(row.ph)+"  "+row.recipe.why.join("；")); } } }
L.push("");
L.push("## 汇总");
L.push("- 站点 "+OUT.length+"；(站,入口) 组合 "+SUM.entries+"，其中 ldy 割集＝是 "+SUM.cut+"。");
L.push("- 分支合计 "+(SUM.guards+SUM.arms)+"＝守护 "+SUM.guards+"＋臂 "+SUM.arms+
  "；可复算 "+SUM.recompute+"／UNSUPPORTED "+SUM.unsupport+"；静态定死 恒taken "+SUM.foldTaken+"／恒fall "+SUM.foldFall+"。");
L.push("- 旗标来源 kind：inline "+SUM.srcInline+"／jsr "+SUM.srcJsr+"／entry "+SUM.srcEntry+"。");
L.push("- UNSUPPORTED 明细 "+unsup.length+" 条："); for(const u of unsup) L.push("    "+u);
L.push("- jsr 来源臂 "+jsrSrc.length+" 条（动态层 [R] 取回传旗标）："); for(const u of jsrSrc) L.push("    "+u);
L.push("- 动态层配方挂钩名册（可复算配方涉及的算子现场，共 "+obsKeysAll.size+" 键，含 entry_a）：");
L.push("    "+[...obsKeysAll].sort().join(" "));
const txt=L.join("\n");
if(arg("--md")) fs.writeFileSync(arg("--md"),txt+"\n"); else console.log(txt);
if(arg("--json")){ const sortk=(o)=>{ if(Array.isArray(o)) return o.map(sortk);
    if(o&&typeof o==="object"){ const r={}; for(const k of Object.keys(o).sort()) r[k]=sortk(o[k]); return r; } return o; };
  const rmQ=(rc)=>({ok:rc.ok,why:rc.why,input:rc.input,entryFrom:(rc.entryFrom===undefined?null:rc.entryFrom),keys:rc.keys,fold:rc.fold,
    ops:rc.ops.map(o=>({op:o.op,ph:o.ph,key:o.key,v:o.v,reg:o.reg,entry:!!o.entry}))});
  const j={cfgNodes:NL,writers43:W43.length,sites:OUT.map(s=>({ph:s.ph,routine:s.routine,text:s.text,
    entries:s.entries.map(p=>({entry:p.entry,reachable:p.reachable,cut:p.cut,leak:p.leak||null,
      guards:p.guards.map(g=>({ph:g.ph,mn:g.mn,target:g.target,kind:g.kind,flag:g.flag,
        src:{kind:g.src.kind,ph:g.src.ph===null?null:g.src.ph,mn:g.src.mn||null},recipe:rmQ(g.recipe)})),
      ldys:p.ldys.map(l=>({ph:l.ph,imm:l.imm===null?null:l.imm,md:l.md,clobber:l.clobber})),
      arms:p.arms.map(a=>({ph:a.ph,mn:a.mn,target:a.target,flag:a.flag,guardsSty:a.guardsSty,arms:a.arms,
        straight:a.straight,srcKind:a.srcKind,srcPh:a.srcPh,recipe:rmQ(a.recipe)}))}))}))};
  j.summary=SUM; j.obsKeys=[...obsKeysAll].sort(); j.unsupport=unsup; j.jsrSrc=jsrSrc;
  fs.writeFileSync(arg("--json"),JSON.stringify(sortk(j),null,1)); }
