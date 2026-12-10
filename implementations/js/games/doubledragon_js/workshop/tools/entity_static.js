"use strict";
/* P5c5 「六个按槽数组」中最后两条的写者静态普查：$00C7,x（记录号／镜像位）与 $03F5,Y（谓词 f1）。
 * 零规则落地：不命名 R-*、不连 Game::tick()、不改 Rust、不动 golden／v3 契约／idiom
 * （idiom 头注差异只登记不改文件）。
 *
 * 为什么是这两条：P5c3 把 $B394 的六个字段逐字节钉成了 f0=$003C,Y / f1=$03F5,Y / f2=$0043,Y /
 * f3=$004A,Y / f4=$00C7,Y / f5=$00BF,Y，但六条数组的**写者归属**极不均衡——
 *   $0043 → P5b13/P5b14/P5b19/P5b24/P5b27/P5b29/P5b30/P5b31/P5b33（选择子，站级归属）
 *   $004A → P5b21/P5b22（bit7 写手全归属＋重放闭合）
 *   $003C → P5b10（bit7 门控有正反定点干预）＋P5b24/P5b30（清除站）
 *   $00BF → P5b30（13 条写站＋两条装载通道＋全值域普查）
 *   $00C7 → **只被当作读取方出现在 P5b16/P5b23/P5b24/P5b25/P5b36，写者一族从未普查**
 *   $03F5 → **只在 P5b37/P5c3 的谓词里露过一次面**
 * 本工具先把这两条的静态超集摊开（超集≠证据，纪律同 P5b13/P5b22：静态只回答
 * 「这个站存不存在」，「带内谁真的写了」由 tools/entity_life.js 的 bus.write 全采集裁决）。
 *
 * [E1] 区域布局：六个窗口＋$03E0/$03E7/$03EE 三条邻居数组的相邻关系（决定「变址溢出」风险）
 * [E2] **全 PRG 原始字节**的「绝对址直写」负证明：$3F5..$3FB 有没有任何一条 sta/stx/sty 直址写
 *      （口径＝整张 PRG 图逐字节，不限已证 spans ⇒ 这是一条**图像级**负面证据，不是图上没找到）
 * [E3] 可及性普查：基址＋索引**可能**落进目标窗的存储/RMW，按 cand／operandCoinc／outsideMap 三分
 * [E4] 间接写盲区：已证 spans 内的 sta (zp,X) / sta (zp),Y，逐条列出（落点静态无权判定）
 * [E5] 索引寄存器来源候选：对每条 cand 站从例程入口线性反汇编回找最后一次给 X/Y 赋值的指令
 *      （候选，不算证据；分支是否夹在中间记 cond 标志）
 * [E6] 读取侧：谁读这两条数组、用哪个索引寄存器
 * 用法: node tools/entity_static.js
 */
const fs=require("fs"),path=require("path");
const WS=path.join(__dirname,"..");
const SS=require("./selector_static.js");
const P=SS.P;
/* 权威操作码表：直接吃核内 SPEC（手抄表曾把 0x96 的助记符抄错，见 P5b22 勘误）*/
const specSrc=fs.readFileSync(path.join(WS,"core","cpu","mos6502.js"),"utf8");
const T=specSrc.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
const MN=T.map(e=>e.slice(0,e.indexOf(',')));const MD=T.map(e=>e.slice(e.indexOf(',')+1));
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const WSET=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
const RSET=new Set(["lda","ldx","ldy","cmp","cpx","cpy","bit","adc","sbc","and","ora","eor"]);
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const NSLOT=7;                       // 七槽口径（P5b9/P5b12：每 tick 扫 7 槽）；域外索引由动态层给
const ARRAYS=[
  {n:"$003C",b:0x3c,page:0,status:"P5b10 bit7 正反干预＋P5b24/P5b30 清除站"},
  {n:"$0043",b:0x43,page:0,status:"P5b13/P5b14/P5b19/P5b24/P5b27/P5b29/P5b30/P5b31/P5b33 站级归属"},
  {n:"$004A",b:0x4a,page:0,status:"P5b21/P5b22 bit7 写手全归属＋重放闭合"},
  {n:"$00BF",b:0xbf,page:0,status:"P5b30 13 条写站＋通道 A/B＋全值域普查"},
  {n:"$00C7",b:0xc7,page:0,status:"★ 本批焦点：写者一族此前从未普查"},
  {n:"$03F5",b:0x3f5,page:3,status:"★ 本批焦点：只在 P5b37/P5c3 的谓词里出现过"},
  {n:"$03E0",b:0x3e0,page:3,status:"P5b35 [H4] 记录新鲜度三元组之一（被记目标槽号）"},
  {n:"$03E7",b:0x3e7,page:3,status:"P5b16 状态转换写面（邻居，本批只作溢出对照）"},
  {n:"$03EE",b:0x3ee,page:3,status:"P5b35 [H4] 记录新鲜度三元组之一（记时刻的 $03C1）"},
];
const L=(s="")=>console.log(s);
const win=(a)=>[a.b,a.b+NSLOT-1];

/* 已证 spans：指令起点集合＋每条字节所属指令（三分法用）*/
const isStart=new Uint8Array(P.length), owner=new Array(P.length).fill(null), encloses=new Int32Array(P.length).fill(-1);
for(const r of SS.routines) for(const [lo,hi] of r.spans){ let p=lo;
  while(p<hi&&p<P.length){ const d=SS.dec(p); if(!d||!(d.len>0)){p++;continue;}
    isStart[p]=1; owner[p]=r.name; for(let q=p;q<Math.min(p+d.len,P.length);q++) encloses[q]=p; p+=d.len; } }
const decAt=(ph)=>{ try{ const d=SS.dec(ph); if(!d||!(d.len>0)) return null; return d; }catch(e){ return null; } };
/* 统一的「操作数＋索引」解析：返回 {base,idx,eaMax} */
function ea(d){ let base=null;
  if(d.md==="z"||d.md==="X"||d.md==="Y") base=d.zp;
  else if(d.md==="a"||d.md==="A"||d.md==="B") base=d.abs;
  if(base===null) return null;
  const idx=(d.md==="X"||d.md==="A")?"X":((d.md==="Y"||d.md==="B")?"Y":"");
  return {base,idx}; }

/* ══ [E1] 区域布局 ═════════════════════════════════════════════════════════ */
L("# P5c5 静态层：$00C7,x 与 $03F5,Y 的写者普查（六条按槽数组的最后两条空白；起点 HEAD 见 evidence/p5c5_entity_identity.md §0）");
L("");
L("## [E1] 区域布局（七槽口径：base..base+6；相邻关系决定变址溢出风险）");
for(const a of ARRAYS){ const [lo,hi]=win(a);
  const nb=ARRAYS.filter(x=>x!==a&&x.page===a.page&&x.b<=hi+1&&x.b+NSLOT-1>=lo-1).map(x=>x.n);
  L("  "+a.n.padEnd(6)+" = $"+lo.toString(16).padStart(4,"0")+("..$"+hi.toString(16).padStart(4,"0"))+
    "  page"+a.page+(nb.length?"  相邻："+nb.join(" "):"")+"   现状："+a.status); }
L("  ⇒ 零页三条连续：$003C/$0043/$004A 首尾相接（sta $3c,X 在 X=7.. 时可溢进 $43/$4A）；");
L("    第 3 页四条连续：$03E0/$03E7/$03EE/$03F5 首尾相接 ⇒ **任何一条基址更低的变址写都可能落进 $03F5**，");
L("    所以本批按「可及性」而不是「基址相等」普查（P5b36 [V5]✗a 踩过的那类口径盲区）。");

/* ══ [E2]/[E3] 写手普查：分层可及性 ═══════════════════════════════════════
 * A 层  基址**落在窗内**的存储/RMW（该数组自己的写手；X/Y 取 0..6）
 * B 层  基址在窗前 7 格内且带变址（上一条数组的写手在索引≥7 时**溢出**进来）
 * C 层  基址更靠前的变址写（索引必须 ≥14 才够得着）：只计数，逐站清单交动态层
 * 每层再按「指令起点／操作数巧合／静态图外」三分。
 * ⚠ A/B 两层用「索引 0..6」这个**槽域假设**收窄；该假设由动态层实测的索引域反过来背书
 *   （tools/entity_life.js 的 [W] 层对每一次写入都记 X/Y），C 层的存在正是为了在索引域
 *   被实测否证时不至于完全失明。 */
function hits(a,tier){ const [lo,hi]=win(a); const out=[];
  for(let i=0;i+3<P.length;i++){ const d=decAt(i); if(!d||!WSET.has(d.mn)) continue; const e=ea(d); if(!e) continue;
    if(a.page===0&&e.base>0xff) continue;             // 零页数组：绝对址 >$FF 不可能落进来
    if(a.page===3&&e.base<=0xff) continue;            // 第 3 页数组：零页形态与它无关
    if(e.base>hi) continue;
    let t;
    if(!e.idx) t=(e.base>=lo&&e.base<=hi)?"A":"X";             // 直址：只有基址在窗内才算
    else { const need=lo-e.base;                              // 变址：需要索引≥need 才够得着
      t=need<=0?"A":(need<=7?"B":(need<=20?"C":"X")); }
    if(t!==tier) continue;
    out.push({ph:i,txt:d.text,mn:d.mn,md:d.md,base:e.base,idx:e.idx,own:owner[i],start:!!isStart[i],
      need:Math.max(0,lo-e.base)}); }
  return out; }
const cls=(rows)=>{ const c=[],k=[]; for(const x of rows){ if(x.start) c.push(x); else k.push(x); } return {cand:c,rest:k}; };
const dump=(t,rows)=>{ const g=new Map();
  for(const x of rows){ const key=x.own||"(已证 spans 内但未归属)"; if(!g.has(key)) g.set(key,[]); g.get(key).push(x); }
  L("    ─ "+t+" = "+rows.length+" 条（已证 spans 内且落在指令起点）");
  for(const [k,v] of [...g.entries()].sort((a,b)=>b[1].length-a[1].length))
    L("      "+k.padEnd(30)+" ×"+String(v.length).padStart(2)+"  "+
      v.slice(0,4).map(x=>hex5(x.ph)+" "+x.txt).join(" / ")+(v.length>4?" …":"")); };

L("");
L("## [E2] A 层：基址落在窗内的写手（该数组自己的写手）");
const focus=ARRAYS.filter(a=>a.n==="$00C7"||a.n==="$03F5"||a.n==="$00BF");
const A_rows=new Map();
for(const a of focus){ const all=hits(a,"A"); const {cand,rest}=cls(all); A_rows.set(a.n,cand);
  L("### "+a.n+"  A 层命中="+all.length+"（指令起点="+cand.length+"，图内未对齐/图外="+rest.length+"）");
  if(cand.length) dump("按例程分组",cand);
  else L("    ⚠ **图像内不存在任何基址落在本窗内、且落在指令起点上的存储/RMW 指令**"+
    (rest.length?"（另有 "+rest.length+" 条原始字节巧合，全部不在已证代码的指令边界上）":"")); }
L("");
L("## [E3] B 层：上一条数组的写手在索引≥7 时溢出进来");
const B_rows=new Map();
for(const a of focus){ const all=hits(a,"B"); const {cand}=cls(all); B_rows.set(a.n,cand);
  const cC=hits(a,"C").filter(x=>x.start);
  L("### "+a.n+"  B 层候选（需索引 1–7）="+cand.length+"   C 层（需索引 8–20）指令起点="+cC.length);
  for(const x of cand){ const need=x.need;
    L("      "+hex5(x.ph)+"  "+x.txt.padEnd(16)+" ["+x.own+"]   需要 "+x.idx+"≥"+need+" 才落进 $"+
      a.b.toString(16)); }
  if(cC.length){ const g=new Map(); for(const x of cC) g.set(x.own,(g.get(x.own)||0)+1);
    L("      C 层分布："+[...g.entries()].sort((x,y)=>y[1]-x[1]).slice(0,6).map(x=>x[0]+"×"+x[1]).join("  ")); } }

/* ══ [E4] 间接写盲区 ═══════════════════════════════════════════════════════ */
L("");
L("## [E4] 间接写盲区（已证 spans 内 sta (zp,X) / sta (zp),Y：落点静态无权判定）");
{ const ind=[];
  for(const r of SS.routines) for(const [lo,hi] of r.spans){ let p=lo;
    while(p<hi&&p<P.length){ const d=decAt(p); if(!d){p++;continue;}
      if(WSET.has(d.mn)&&(d.md==="I"||d.md==="J")) ind.push({ph:p,txt:d.text,own:r.name}); p+=d.len; } }
  L("  合计 "+ind.length+" 条；按例程 Top10：");
  const g=new Map(); for(const x of ind) g.set(x.own,(g.get(x.own)||0)+1);
  for(const [k,v] of [...g.entries()].sort((a,b)=>b[1]-a[1]).slice(0,10)) L("    "+k+" ×"+v);
  const zp3=ind.filter(x=>{ const z=P[x.ph+1]; return z>=0x29&&z<=0x35; });
  L("  其中零页指针址在 $29..$35（record8 的 ($2B),Y 一族）×"+zp3.length+"："+
    zp3.slice(0,6).map(x=>hex5(x.ph)+" "+x.txt+"["+x.own+"]").join(" / ")); }

/* ══ [E5] 索引寄存器来源候选（只跑 A/B 层的 cand 站）═══════════════════════ */
L("");
L("## [E5] A/B 层 cand 站的索引寄存器来源候选（候选≠证据；真裁决在动态层）");
const ZPSRC=new Set(["ldx","ldy","tax","tay","txa","tya","pla","inx","iny","dex","dey","asl","lsr","adc","sbc","and","ora"]);
function feederOf2(sitePh,reg){ const r=SS.routineAt(sitePh); if(!r) return null;
  const lo=r.spans.reduce((m,s)=>Math.min(m,s[0]),0x7fffffff);
  const ins=[]; for(let p=lo;p<sitePh;){ const d=decAt(p); if(!d) break; ins.push(d); p+=d.len; }
  const want=reg==="X"?new Set(["ldx","tax"]):new Set(["ldy","tay"]);
  const last=ins.filter(d=>want.has(d.mn)).pop();
  const after=ins.filter(d=>ZPSRC.has(d.mn)&&last&&d.ph>last.ph).pop();
  if(!last) return {expr:"(体内无 "+reg+" 装载指令)"};
  return {expr:last.mn+" "+(last.text||"").replace(/^[a-z]+ +/,"")+(after?" ⟶ 之后还有 "+after.mn:""),
    branch:ins.some(d=>d.md==="r"&&d.ph<sitePh&&d.ph>last.ph)}; }
for(const a of focus){ const rows=[...(A_rows.get(a.n)||[]),...(B_rows.get(a.n)||[])];
  if(!rows.length) continue;
  L("### "+a.n+"  cand 站="+rows.length);
  const g=new Map();
  for(const x of rows){ const reg=x.idx||"-"; const f=reg==="-"?{expr:"(直址，无索引)"}:feederOf2(x.ph,reg);
    const k=(f?f.expr:"?")+(f&&f.branch?"  [中间有分支]":"");
    if(!g.has(k)) g.set(k,[]); g.get(k).push(x); }
  for(const [k,v] of [...g.entries()].sort((p,q)=>q[1].length-p[1].length))
    L("    "+String(v.length).padStart(2)+"× 索引来源候选: "+k.padEnd(34)+
      "  站："+v.slice(0,3).map(x=>hex5(x.ph)).join(" ")+(v.length>3?" …":"")); }

/* ══ [E6] 读取侧 ═══════════════════════════════════════════════════════════ */
L("");
L("## [E6] 读取侧（谁读、用哪个索引寄存器）");
for(const a of ARRAYS){ if(a.n!=="$00C7"&&a.n!=="$03F5"&&a.n!=="$00BF") continue; const [lo,hi]=win(a);
  const rd=[]; for(let i=0;i+3<P.length;i++){ if(!isStart[i]) continue; const d=decAt(i); if(!d||!RSET.has(d.mn)) continue;
    const e=ea(d); if(!e) continue; if(a.page===0&&e.base>0xff) continue;
    if(!(e.base<=hi&&e.base+(e.idx?NSLOT-1:0)>=lo)) continue; rd.push({i,txt:d.text,idx:e.idx,own:owner[i]}); }
  const direct=rd.filter(x=>x.idx==="");
  L("### "+a.n+"  读手合计="+rd.length+"（其中基址恰为窗首="+rd.filter(x=>x.base===a.b).length+"）");
  const g=new Map(); for(const x of rd){ const k=(x.idx||"直址"); g.set(k,(g.get(k)||0)+1); }
  L("    索引寄存器分布："+[...g.entries()].map(x=>x[0]+"×"+x[1]).join("  "));
  const g2=new Map(); for(const x of rd) g2.set(x.own||"(未归属)",(g2.get(x.own||"(未归属)")||0)+1);
  L("    读手例程 Top8："+[...g2.entries()].sort((a,b)=>b[1]-a[1]).slice(0,8).map(x=>x[0]+"×"+x[1]).join("  "));
  for(const x of direct.slice(0,8)) L("      直址读 "+hex5(x.i)+"  "+x.txt+"  ["+x.own+"]"); }
L("");
L("静态清单≠运行清单：cand 是**可能**，带内谁真的写、写到哪个槽、值从哪来，一律由 tools/entity_life.js 裁决。");
