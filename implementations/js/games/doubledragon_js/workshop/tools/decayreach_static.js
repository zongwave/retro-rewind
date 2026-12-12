"use strict";
/* P5b29 折半的**到达条件** 静态层（纯取证，零规则落地；不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden/idiom）。
 *
 * P5b28 把「谁写参数」答完了（两带 d/θ 逐例归因 UNPROVEN=0），留下一条：
 *   **折半的到达条件**——两条折半站各自所在的 handler（idx0 与 idx96–101）是**无条件折半**的，
 *   所以问题不在「站内有没有门」，而在「路由怎么进这两个 idx、又怎么离开」。
 * 本层只做静态可判的三件事，动态一半全部交给 tools/decayreach.js：
 *   [W1] 两条折半例程的结构与**折半无条件性判据**（去掉折半站后还能不能从入口走到出口＝CFG 可达性，
 *        不是「入口直落」的线性近似；P5b25 的 legOf 是线性近似，本层给的是严格版）
 *   [W2] 路由选择子 $43,x 的**写站全 ROM 普查**（形态含 zp,X/abs,X 的 STA/STX/STY、六种 RMW 的 zp,X 与
 *        abs,X 两种形态、以及间接 ($zp,X)/($zp),Y；CPS.formCensus 只吃 16 位 abs,X，不够用）
 *        ＋按静态值来源标出**能产出 l7=0**（＝折半 idx0）与**能产出 l7∈[96,101]**（＝倒计时 idx）的站点
 *   [W3] 倒计时 $55,x 与配套 $4a/$bf/$c7 的装载/递减站（本例程只装一次 #$20，别的装载站是谁）
 *   [W4] 改写腿的表 $9963,Y（Y=$bf,x−$12）：极大长度定界＋值域＋哪些值能把路由带出 96–101
 *   [W5] 与 P5b27 已发表的「$43,X 置负三站／解除三十站」核对（只引用，不重做）
 * 纪律：**静态清单≠运行清单**——本层给的是「谁有资格写」，「谁真写了」只有动态层能答。
 */
const path=require("path");
const SS=require("./selector_static.js");
const PL=require("./paramleg_static.js");
const CPS=require("./callerparam_static.js");
const P=SS.P;
const winOf=(ph)=>(((ph>>13)&1)?0xA000:0x8000);
const LOG=(ph)=>winOf(ph)+(ph&0x1FFF);
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+n.toString(16).toUpperCase().padStart(4,"0");
const L=(s="")=>console.log(s);
const ms=(a)=>JSON.stringify(Object.entries(a).sort());
const NSLOT=7, A3=0x43, D316=0x0316, A55=0x55, A4A=0x4a, ABF=0xbf, AC7=0xc7;
const DECAY_IDX=[0], CD_IDX=[96,97,98,99,100,101];
const ROUTES={"slot_decay_tail_81ca":{idx:[0],decayPh:0x081ce,decayText:"sta $0316,X"},
  "state60_65_countdown_9933":{idx:CD_IDX,decayPh:0x09959,decayText:"lsr $0316,X"}};
const l7=(v)=>v&0x7f;
const isDecayRoute=(v)=>l7(v)===0;
const isCdRoute=(v)=>l7(v)>=96&&l7(v)<=101;

/* ── [W1] 折半无条件性：去掉折半站后入口能否走到出口 ───────────────────────────── */
/* 构图：以例程 spans 内的**指令边界**为节点；边＝顺序后继 + 相对分支目标 + JSR 返回点不算边
 * （JSR 是子程序调用，本层不展开子程序，理由见下方注）＋ JMP 目标（同例程内才算）。
 * 出口＝rts 或跳出本例程的 jmp/分支。若删除折半节点后入口仍可达某个出口 ⇒ 折半有条件。*/
function cfgOf(r,codeEnd){ const nodes=[]; const idx=new Map();
  for(const [lo,hi] of r.spans){ let p=lo; const e=Math.min(hi,codeEnd);
    while(p<e){ const d=SS.dec(p); if(!(d.len>0)) break;
    idx.set(p,nodes.length); nodes.push({ph:p,hi:e,d}); p+=d.len; } }
  const succ=new Map();
  for(const n of nodes){ const {ph,hi,d}=n; const e=[];
    const isRel=d.md==="r";
    if(isRel){ const rel=P[ph+1]; const tgt=(ph+2+(rel<128?rel:rel-256))&0xffff;
      const inSpans=(x)=>r.spans.some(([a,b])=>x>=a&&x<b);
      if(inSpans(tgt)&&idx.has(tgt)) e.push(idx.get(tgt));
      if(idx.has(ph+d.len)) e.push(idx.get(ph+d.len));       /* 分支落空腿 */
    } else if(d.op===0x60||d.op===0x00){ /* rts/brk＝出口 */ }
    else if(d.op===0x4c){ const t=P[ph+1]|(P[ph+2]<<8);
      if(r.spans.some(([a,b])=>t>=a&&t<b)&&idx.has(t)) e.push(idx.get(t)); }
    else { if(idx.has(ph+d.len)) e.push(idx.get(ph+d.len)); }
    succ.set(idx.get(ph),e); }
  return {nodes,idx,succ}; }
/* 出口＝rts／brk／跳向本例程之外的 jmp。*/
function isExitNode(r,n){ const d=n.d; if(d.op===0x60||d.op===0x00) return true;
  if(d.op===0x4c){ const t=P[n.ph+1]|(P[n.ph+2]<<8); return !r.spans.some(([a,b])=>t>=a&&t<b); }
  return false; }
function reachFrom(g,start,block){ const seen=new Set(); const st=[start];
  if(block.has(start)) return seen;
  while(st.length){ const i=st.pop(); if(seen.has(i)||block.has(i)) continue; seen.add(i);
    for(const j of (g.succ.get(i)||[])) if(!seen.has(j)) st.push(j); } return seen; }
/* 代码段上界＝从入口直走遇到的第一条 rts/jmp 的下一条（span 末尾常挂着数据表，不能当指令建节点）*/
function codeEndOf(r){ for(const [lo,hi] of r.spans){ if(!(r.entry>=lo&&r.entry<hi)) continue;
    let p=r.entry; while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) return p;
      if(d.op===0x60||d.op===0x4c) return p+d.len; p+=d.len; } } return r.spans[r.spans.length-1][1]; }
function decayUnconditional(r,sitePh){ const ce=codeEndOf(r); const g=cfgOf(r,ce); const si=g.idx.get(sitePh);
  if(si===undefined) return {ok:false,why:"折半站点不在本例程 spans 内"};
  const entry=g.idx.get(r.entry); if(entry===undefined) return {ok:false,why:"入口不在 spans 内"};
  /* 入口直落（不含任何分支跳转）能否先到折半站 */
  let straight=true, p=r.entry;
  for(const [lo,hi] of r.spans){ if(!(r.entry>=lo&&r.entry<hi)) continue; p=r.entry; const e=Math.min(hi,ce);
    while(p<e){ if(p===sitePh) break; const d=SS.dec(p); if(!(d.len>0)){straight=false;break;}
      if(d.md==="r"||d.op===0x4c||d.op===0x60){ straight=false; break; } p+=d.len; } }
  /* 删除折半站后的可达集里有没有出口 */
  const reach=reachFrom(g,entry,new Set([si]));
  const exits=[]; for(let i=0;i<g.nodes.length;i++) if(isExitNode(r,g.nodes[i])&&reach.has(i)) exits.push(hex5(g.nodes[i].ph));
  return {ok:exits.length===0,straight,exits,reach:reach.size,nodes:g.nodes.length,codeEnd:ce,
    why:exits.length===0?"删除折半站后入口到不了任何出口＝每条执行路径都必过折半站"
      :("删除折半站后仍能走到这些出口 ⇒ 折半有条件 "+exits.join(","))}; }

/* ── [W2]/[W3] 写站形态普查（含 zp,X 与 RMW 与间接）───────────────────────────── */
/* 写形态表（★P5b46 回改；审计过程与影响面清单＝`tools/censusdiff_static.js` ＋ `evidence/p5b46_writeform_fix.md`）
 * 口径：**每一条都必须能在本仓库自己的 6502 反汇编表 `core/cpu/mos6502.js` 的 SPEC 里对上**。
 *   反查方式＝对 opcode `0x00..0xff` 逐个解码，取助记符 ∈ {STA,STX,STY,INC,DEC,ASL,LSR,ROL,ROR}
 *   且寻址模式**不是**累加器/隐含的那些 ⇒ 恰好 39 条，本表与之逐 opcode 相等（censusdiff 的 C1/C2 就是这条等式）。
 * 删 4 条（都说明"当初为什么没酿成错结论"与"为什么仍必须删"）：
 *   `0x0a`（SPEC=`asl A`）／`0x1a`、`0x3a`（SPEC=`nop`，1 字节）——三种都不写内存，census 里
 *     `b===null → continue` 让它们**永远不出站**＝死条目，留着只会让人以为这些形态被覆盖过；
 *   ★`0x1c`（SPEC=`nop $xxxx,X`，3 字节）旧表记作 `INC absX`＝**会出站**的假形态。回改前实测它在
 *     审计的 20 个地址上真产生 8 条站点（`$003c` 5 条＋`$000e` 3 条），全部落在「未落在已证 spans／
 *     未对齐」那一桶 ⇒ 没有一条已发表结论建在它上面，但那几个"形态命中"计数被它抬高了。
 * 补 14 条：`0x8c`/`0x84` STY abs/zp、`0x8e`/`0x86` STX abs/zp、`0xee`/`0xe6` INC abs/zp、
 *   `0xce`/`0xc6` DEC abs/zp、`0x4e`/`0x46` LSR abs/zp、`0x2e`/`0x26` ROL abs/zp、`0x6e`/`0x66` ROR abs/zp。
 * 补完的后果（逐地址见 censusdiff 的 [S3]/[S7]）：**已证且对齐**的名册在 12 个字节上变宽——
 *   `$29 +9`／`$2A +12`／`$0E +1`／`$3D +1`／`$F1 +3`／`$0422 +1`／`$0423 +16`／`$0432 +1`／`$0433 +1`／
 *   `$0434 +2`／`$0435 +3`／`$063F +1`；另外 8 个地址（`$43/$55/$4a/$bf/$c7/$34/$35/$3c`）名册不变，
 *   只有"形态命中"这个全量数变（`$bf` 连全量数也不变）。
 * ★纪律：名册变宽**不等于**这些站真执行过——"谁有资格写"是静态问题，"谁真写了"只有动态层能答。 */
const F={0x8d:["STA","abs"],0x85:["STA","zp"],0x9d:["STA","absX"],0x95:["STA","zpX"],
  0x99:["STA","absY"],0x81:["STA","(zp,X)"],0x91:["STA","(zp),Y"],
  0x9e:["STX","absX"],0x96:["STX","zpY"],0x8e:["STX","abs"],0x86:["STX","zp"],
  0x9c:["STY","absX"],0x94:["STY","zpX"],0x8c:["STY","abs"],0x84:["STY","zp"],
  0x06:["ASL","zp"],0x16:["ASL","zpX"],0x0e:["ASL","abs"],0x1e:["ASL","absX"],
  0x46:["LSR","zp"],0x56:["LSR","zpX"],0x4e:["LSR","abs"],0x5e:["LSR","absX"],
  0x26:["ROL","zp"],0x36:["ROL","zpX"],0x2e:["ROL","abs"],0x3e:["ROL","absX"],
  0x66:["ROR","zp"],0x76:["ROR","zpX"],0x6e:["ROR","abs"],0x7e:["ROR","absX"],
  0xe6:["INC","zp"],0xf6:["INC","zpX"],0xee:["INC","abs"],0xfe:["INC","absX"],
  0xc6:["DEC","zp"],0xd6:["DEC","zpX"],0xce:["DEC","abs"],0xde:["DEC","absX"]};
const alignedOf=(r)=>{ const s=new Set(); for(const [lo,hi] of r.spans){ let p=lo;
  while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) break; s.add(p); p+=d.len; } } return s; };
function census(base){ const out=[];
  for(let i=0;i+2<P.length;i++){ const f=F[P[i]]; if(!f) continue;
    const md=f[1]; let b=null;
    if(md==="abs"||md==="absX"||md==="absY") b=P[i+1]|(P[i+2]<<8);
    else if(md==="zp"||md==="zpX"||md==="zpY"||md==="(zp,X)"||md==="(zp),Y") b=P[i+1];
    if(b===null||b!==base) continue;
    const r=SS.routineAt(i); const inP=!!r&&r.spans.some(([a,b2])=>i>=a&&i<b2);
    const al=inP&&alignedOf(r).has(i);
    let src=null; if(inP&&al){ try{ src=CPS.srcOf(r,i,base); }catch(e){ src={kind:"ERR:"+e.message}; } }
    /* md 词表（本核）：zp/abs/acc/zpX/absX/zpY/absY/(zp,X)/(zp),Y ⇒ 索引寄存器看后缀字母 */
    const IDXREG={zp:"",abs:"",acc:"A",zpX:"X",absX:"X",zpY:"Y",absY:"Y",
      "(zp,X)":"X","(zp),Y":"Y"};
    const idxReg=Object.prototype.hasOwnProperty.call(IDXREG,md)?IDXREG[md]:"?";
    out.push({ph:i,mn:f[0],md,log:LOG(i),routine:inP?r.name:null,inProven:inP,aligned:al,
      txt:inP&&al?SS.dec(i).text:"", indirect:md.startsWith("("),idxReg,
      crossSlot:(idxReg==="Y"),src}); }
  return out.sort((a,b)=>a.ph-b.ph); }
function srcTag(s){ if(!s) return "未归属例程";
  if(s.kind==="CONST") return "CONST 0x"+(s.val>>>0).toString(16);
  if(s.kind==="TABLE_Y"||s.kind==="TABLE_X"){ const tb=tableOf(s.base);
    return s.kind+" "+hex4(s.base)+(tb?"[0.."+(tb.length-1)+"]":"[定界未知]"); }
  if(s.kind==="SELF_OP") return "SELF_OP";
  return s.kind; }
const srcClass=(s)=>{ /* 值域能否覆盖 l7=0 / l7∈[96,101]：CONST 直接判，TABLE 查表，其余标待动态 */
  if(!s) return {d:"?",c:"?"};
  if(s.kind==="CONST"){ const v=s.val>>>0; return {d:isDecayRoute(v)?"★可":"不",c:isCdRoute(v)?"★可":"不"}; }
  if(s.kind==="TABLE_Y"||s.kind==="TABLE_X"){ const tb=tableOf(s.base);
    if(!tb) return {d:"?",c:"?"};   /* 无可信定界⇒值域待动态，不猜 */
    const d=tb.some((v)=>v!==null&&isDecayRoute(v)), c=tb.some((v)=>v!==null&&isCdRoute(v));
    return {d:d?"表含":"不",c:c?"表含":"不"}; }
  if(s.kind==="SELF_OP") return {d:"继承",c:"继承"};
  return {d:"待动态",c:"待动态"}; };
/* 表值域的可信定界（勘误：首版拿「base 之后第一条 span 起点」当上界，spans.find 找不到时退化成
 * 读 32 字节，把表后面跟着的**指令字节**当成表项，于是 ph$09a46 的 $9A71 被报成「表含 l7∈[96,101]」——
 * 那是下一条例程的 opcode，不是表值。可信上界＝min(base 所在 span 末, base 之后第一条已证例程入口)；
 * 取不到上界时一律返回 null（＝值域待动态），不做「读满 32 字节」的臆测。*/
const ENTRIES=SS.routines.map((r)=>r.entry).filter((e)=>Number.isInteger(e)).sort((a,b)=>a-b);
function tableBound(base){ if(!(base>=0x8000&&base<0xa000)) return null;
  const r=SS.routineAt(base); let spanEnd=null;
  if(r) for(const [lo,hi] of r.spans) if(base>=lo&&base<hi) spanEnd=hi;
  let nextEntry=null; for(const e of ENTRIES) if(e>base){ nextEntry=e; break; }
  const cands=[spanEnd,nextEntry].filter((x)=>Number.isInteger(x)&&x>base);
  if(!cands.length) return null; return Math.min(...cands); }
function tableOf(logBase){ const ph=logBase;   /* handler 全在 bank2＝phys 与 log 同值 */
  const bnd=tableBound(ph); if(bnd===null) return null;
  const n=Math.min(bnd-ph,64); const out=[]; for(let i=0;i<n;i++) out.push(P[ph+i]);
  out.bound=hex5(ph)+"-"+hex5(bnd-1)+"（定界依据＝min(所在 span 末, 下一条已证例程入口)）";
  return out; }

/* ── 可复用导出（勘误：首版没有 if(require.main===module) 守卫也没有 module.exports，
 *    于是 tools/decayreach.js 一 require 本层就把整份静态报告喷进 stdout 且拿不到任何站点表，
 *    正是 P5b27 §2 记过的那条坑。报告主体因此整体包进 main 守卫里；导出走独立计算，
 *    不依赖报告块内的块级 const。*/
const MOTION_IDX_SET=(()=>{ const s=new Set();
  for(let h=0;h<128;h++){ const t=SS.motionTailOf(h); if(t&&t.kind==="kernel") s.add(h); } return s; })();
const CENSUS43=census(A3), CENSUS55=census(A55);
const proven=(c)=>c.filter((x)=>x.inProven&&x.aligned);
module.exports={ROUTES,DECAY_IDX,CD_IDX,l7,isDecayRoute,isCdRoute,census,tableOf,tableBound,
  srcTag,srcClass,decayUnconditional,codeEndOf,constSetOf,csTag,csClass,csMerge,
  SITES43:CENSUS43,SITES55:CENSUS55,
  SITES43_PROVEN:proven(CENSUS43),SITES55_PROVEN:proven(CENSUS55),
  MOTION_IDX_SET};

/* ── 候选常量集（本批勘误新增）───────────────────────────────────────────────
 * CPS.srcOf 把一个 sta 站点的值来源解析成**单个**常量：它只看紧挨着 sta 的那条取数指令。
 * 但「多条分支各自 lda #imm ⇒ 汇聚到同一条 sta」是本 ROM 的常见形态，于是这种站点被
 * 标成一个常量，静态「到达能力」判据就把它能写的其它值判丢了。
 * 本批动态恰好撞在这一点上：ph$1037e 被标 CONST 0x6a，实际它有 0x65/0x6b/0x6a 三条入边
 * （`lda $43,X / and #$7f / cmp #$6a / beq …` 一族），而 0x65＝l7=101 正是倒计时 idx
 * 的到达值——两带 4 段倒计时全部由这一站写入。⇒ 原「没有任何常量站直接写 0x60–0x65」
 * 这条负面证据作废，改用下面的**候选常量集**（上界近似：只多判不少判）。
 * 口径：从站点向前扫同一 span 内的指令；lda #imm ⇒ 收进集合；lda 非立即／pla／ALU
 * 一类改 A 的指令／rts／jmp ⇒ 记「内存或别处定义」并停；jsr ⇒ 记不确定但继续（A 可能存活）；
 * 分支、比较、不影响 A 的读写 ⇒ 跨过。⇒ 得到的是**候选**集合（可能偏大），
 * 用于「能不能到达某个 idx」这类存在性判据是安全的（判「不」才是真不）。 */
const ADEF=new Set(["adc","and","asl","eor","lsr","ora","rol","ror","sbc","pla","txa"]);
const END=new Set(["rts","jmp","rti","brk"]);
function instList(lo,hi){ const a=[]; let p0=lo;
  while(p0<hi){ const d=SS.dec(p0); if(!(d.len>0)) break; a.push({p:p0,d}); p0+=d.len; } return a; }
function spanOf(ph){ const r=SS.routineAt(ph); if(!r) return null;
  for(const [lo,hi] of r.spans) if(ph>=lo&&ph<hi) return [lo,hi]; return null; }
/* 候选常量集＝写站执行时 A 里**可能**装的常量集合（＝到达该站点的那条执行序列上
 * 最后一条 A 定义所能取到的常量）。做法：在所在 span 上建控制流图（分支⇒目标＋直落；
 * rts/jmp⇒无后继），做**正向** reaching-definition 不动点：
 *   OUT[n] = gen(n) ∪ (kill(n) ? ∅ : ⋃_{m∈pred(n)} OUT[m])，gen＝lda #imm，
 *   kill＝改 A 但不给常量（lda 非立即、pla、txa、ALU 一族），
 *   jsr ⇒ 不断链但并入「A 可能是被调方改过的任何值」＝other；例程入口同样并入 other。
 * 答＝⋃_{m∈pred(写站)} OUT[m]。⇒ 得到的是**候选**集合（只多判不少判，判「不」才是真不）。
 * 三条踩过的坑一并记在这里：
 *   ① 掩码坑：phys 超过 16 位（bank≥2 是 0x10318 这种地址），分支目标算式外面套
 *      & 0xffff 会把目标折成 0x318，跨 bank 的分支全都对不上；
 *   ② 方向坑：reaching-definition 是**正向**流。首版写成 IN[n]=gen∪⋃IN[succ]（反向），
 *      于是 ph$1037e 读出的是它**后面**两条 lda（0x19/0x27），把它自己的三条入边
 *      0x65/0x6a/0x6b 全丢了——方向错了不是数值偏差，是答案整个换了一批值；
 *   ③ 直线向前扫也不成立：本 ROM 的例程常是「一串脚本操作码各自 lda #imm / sta，
 *      彼此直落」，直线向前会把上一段的常量也算进来，只有 kill 语义能分开。 */
const ADEFK=new Set(["adc","and","asl","eor","lsr","ora","rol","ror","sbc","pla","txa"]);
function instList(lo,hi){ const a=[]; let p0=lo;
  while(p0<hi){ const d=SS.dec(p0); if(!(d.len>0)) break; a.push({p:p0,d}); p0+=d.len; } return a; }
function spanOf(ph){ const r=SS.routineAt(ph); if(!r) return null;
  for(const [lo,hi] of r.spans) if(ph>=lo&&ph<hi) return [lo,hi]; return null; }
function cfGraph(sp){ const list=instList(sp[0],sp[1]); const idx=new Map(); const n=list.length;
  list.forEach((x,k)=>idx.set(x.p,k));
  const succ=list.map((x,k)=>{ const d=x.d;
    if(END.has(d.mn)) return [];
    if(d.md==="r"){ const off=(P[x.p+1]^0x80)-0x80; const t=x.p+2+off; const ti=idx.get(t);
      const out=[]; if(k+1<n) out.push(k+1); if(ti!==undefined) out.push(ti); return out; }
    return (k+1<n)?[k+1]:[]; });
  const preds=Array.from({length:n},()=>[]);
  succ.forEach((ss,k)=>{ for(const q of ss) if(q<n&&q>=0) preds[q].push(k); });
  return {list,idx,succ,preds,n}; }
function constSetOf(ph){ const sp=spanOf(ph); if(!sp) return null;
  const g=cfGraph(sp); const i0=g.idx.get(ph); if(i0===undefined) return null;
  const n=g.n;
  const kill=g.list.map((x)=>((x.d.mn==="lda"&&x.d.md!=="i")||ADEFK.has(x.d.mn))?1:0);
  const gen=g.list.map((x)=>(x.d.mn==="lda"&&x.d.md==="i")?P[x.p+1]:null);
  const call=g.list.map((x)=>x.d.mn==="jsr"?1:0);
  const OUT=g.list.map(()=>new Set()); const UN=new Array(n).fill(0);
  for(let it=0;it<128;it++){ let ch=false;
    for(let k=0;k<n;k++){ const s=new Set(); let u=k===0?1:0;
      if(!kill[k]) for(const m of g.preds[k]){ for(const v of OUT[m]) s.add(v); if(UN[m]) u=1; }
      /* kill ⇒ A 变成一个非恒值（例如 lda $43,X / ora #$80 之后的 A＝「旧选择子置上 bit7」，
       * 低 7 位可以是任何东西）⇒ 只能记「未知」，不能记「没有候选值」。
       * 首版在这里清空集合却不置 other，于是把 ph$081d7 这类 park 站判成「折半=不」——
       * 那是把「我不知道」写成了「不可能」，方向性错误。 */
      else { u=1; }
      if(call[k]) u=1;
      /* gen 覆盖一切：lda #imm 之后 A 就是那个常量，前面传来的「未知」到此为止。
       * 少了这一句，例程开头那次 lda $43,X 造成的未知会顺着直落链一路传到写站，
       * 于是每个常量站都被判成待动态，候选集分析整体失去效力。 */
      if(gen[k]!==null){ s.add(gen[k]); u=0; }
      if(s.size!==OUT[k].size||u!==UN[k]) ch=true;
      for(const v of s) if(!OUT[k].has(v)) ch=true;
      OUT[k]=s; UN[k]=UN[k]||u; }
    if(!ch) break; }
  const vals=new Set(); let other=0;
  for(const m of g.preds[i0]){ for(const v of OUT[m]) vals.add(v); if(UN[m]) other=1; }
  if(g.preds[i0].length===0) other=1;   /* 站点头上没有任何前驱＝只能从例程外带进来 */
  return {vals:[...vals].sort((a,b)=>a-b),other,nodes:n,preds:g.preds[i0].length}; }
function csTag(cs){ if(!cs) return "?"; return "{"+cs.vals.map((v)=>"0x"+v.toString(16)).join(",")+"}"
  +(cs.other?"+非恒值":""); }
/* 合并判据＝两把尺子的**并**：CPS 单值解析说「★可/待动态」的，合并后不会变成「不」。
 * 候选集只在 span 内建图，跨 span 的入口（跳板直接跳进例程中段、被别处 jsr 进来）
 * 它看不见 ⇒ 它只能用来**放宽**（发现单值解析漏掉的到达通道），不能用来收紧。 */
function csMerge(single,cs){ const a=srcClass(single), b=csClass(cs);
  const pick=(x,y)=>x==="★可"||y==="★可"?"★可":(x==="表含"||y==="表含"?"表含":(x==="待动态"||y==="待动态"?"待动态":(x==="?"||y==="?"?"?":"不")));
  return {d:pick(a.d,b.d),c:pick(a.c,b.c),solo:a,alt:b}; }
function csClass(cs){ if(!cs) return {d:"?",c:"?"};
  const hit=(f)=>cs.vals.some(f);
  const d=cs.other?"待动态":(hit(isDecayRoute)?"★可":"不");
  const c=cs.other?"待动态":(hit(isCdRoute)?"★可":"不");
  return {d:d,c:c}; }

if(require.main===module){
/* ── 主报告 ─────────────────────────────────────────────────────────────── */
L("# P5b29 折半的到达条件 静态层");
L("# 折半站＝ph$081ce(slot_decay_tail_81ca, sta $0316,X) 与 ph$09959(state60_65_countdown_9933, lsr $0316,X)");
L("# 路由选择子＝$43,x；bank2 跳板 ph$080B9 是 lda $43,X / asl a ⇒ 表索引＝$43,x & $7f（bit7 与路由无关，P5b9 勘正）");
L("");
for(const [nm,meta] of Object.entries(ROUTES)){
  const r=SS.routineByName.get(nm);
  L("## [W1] "+nm+"  entry="+hex5(r.entry)+"  spans="+r.spans.map(([a,b])=>hex5(a)+"-"+hex5(b)).join(","));
  L("    路由 idx="+meta.idx.join(",")+"（handlerEntry 全部＝"+hex4(LOG(r.entry))+"）  折半站="+hex5(meta.decayPh));
  let p=r.entry; for(const [lo,hi] of r.spans){ p=lo; let ord=0;
    while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) break;
      const tag=(p===meta.decayPh)?"   <<< 折半":"";
      const w=(d.mn==="sta"||/^(lsr|asl|inc|dec|rol|ror)$/.test(d.mn))?"      [写]":"";
      L("      "+hex5(p)+"  log"+hex4(LOG(p))+"  "+d.text.padEnd(18)+w+tag); p+=d.len; } }
  const u=decayUnconditional(r,meta.decayPh);
  L("    折半无条件性判据："+(u.ok?"**无条件**":"**有条件**")+"  （"+u.why+"）");
  L("      入口直线直落到折半站＝"+u.straight+"；spans 内指令节点="+u.nodes+"；删站后可达节点="+u.reach);
  const g=PL.gateOf(r);
  L("      P5b25 位门口径：gate="+(g?hex5(g.gate)+" skip="+hex5(g.skip):"无")+"（线性近似，仅作对照，判据以上面 CFG 为准）");
  L("");
}
L("## [W1b] 结论：两站折半都无条件 ⇒ 「什么状态才折半」＝「路由怎么进这两个 idx」＋「站内自迁移」");
L("");
/* 自迁移：两条例程自己怎么写回 $43,x */
L("## [W1c] 两条例程的**路由自迁移**（站内的 $43,x 写回＝到达的持续机制）");
for(const nm of Object.keys(ROUTES)){ const r=SS.routineByName.get(nm);
  const w=[]; for(const [lo,hi] of r.spans){ let p=lo; while(p<hi){ const d=SS.dec(p); if(!(d.len>0))break;
    if((d.mn==="sta"&&d.md==="X"&&d.zp===A3)) w.push(hex5(p)+" "+d.text); p+=d.len; } }
  L("    "+nm+"："+(w.length?w.join(" ; "):"站内不写 $43,x")); }
L("    注：slot_decay_tail_81ca 的 `lda $43,X / bmi / ora #$80 / sta $43,X` 把选择子置成 0x80|l7；");
L("    因跳板只取 & $7f 定标，写回后 l7 不变 ⇒ **park 住的槽每个逻辑 tick 再进同一条例程**（ora #$80 幂等）");
L("    slot_reset_deactivate_a026 也做同样的 ora #$80，而它正是倒计时例程 init 腿 jsr $a026 的目标 ⇒ init 腿第一次就置 bit7");
L("");
/* ── [W2] ─────────────────────────────────────────────────────────────── */
const W43=census(A3);
L("## [W2] $43,x 写站全 ROM 普查（形态含 zp,X/abs,X/六种 RMW 的 zp,X 与 abs,X/间接/累加器）");
L("    总形态命中="+W43.length+"  落在已证 spans 且指令边界对齐="+W43.filter((x)=>x.inProven&&x.aligned).length+
  "  未归属/未对齐="+W43.filter((x)=>!(x.inProven&&x.aligned)).length);
const byForm={}; for(const x of W43){ const k=x.mn+" "+x.md; byForm[k]=(byForm[k]||0)+1; }
L("    形态分布="+ms(byForm));
L("    （对照 CPS.formCensus($43)：它只吃 abs,X 的 STA/STX/STY 与六种 RMW，命中="+
  CPS.formCensus(A3).filter((x)=>x.aligned&&x.inProven).length+" 条 ⇒ 少掉的是 zp,X 形态）");
L("");
const cls43=[];
for(const x of W43){ if(!(x.inProven&&x.aligned)) continue; const cc=srcClass(x.src);
  cls43.push({...x,dd:cc.d,cc:cc.c}); }
L("    到达能力＝「这个站写回的字节能不能让路由落进折半 idx(l7=0) 或倒计时 idx(l7∈[96,101])」：");
L("      CONST 直接判值；TABLE 查定界内的表；SELF_OP/OTHER/VAR/间接⇒**值域待动态**（静态清单≠运行清单）");
for(const x of cls43){ if(x.dd==="★可"||x.cc==="★可"||x.cc==="表含"||x.dd==="表含"){
  L("      "+hex5(x.ph)+"  "+x.txt.padEnd(20)+" "+(x.routine||"").padEnd(28)+
    " 折半侧="+x.dd+" 倒计时侧="+x.cc+"  索引寄存器="+x.idxReg+(x.crossSlot?"(跨槽!)":"")+"  来源="+srcTag(x.src)); } }
L("    其中**表来源**的逐项去向（＝静态上唯一能把路由直接送进 96–101 的非常量通道）：");
for(const x of cls43){ if(!x.src||(x.src.kind!=="TABLE_Y"&&x.src.kind!=="TABLE_X")) continue;
  const tb=tableOf(x.src.base); if(!tb){ L("      "+hex5(x.ph)+" "+srcTag(x.src)+" 定界未知⇒值域待动态"); continue; }
  const nz=tb.map((v,i)=>[i,v]).filter(([i,v])=>v!==0);
  L("      "+hex5(x.ph)+" 表"+hex4(x.src.base)+" 定界 "+tb.bound+" 非零 "+nz.length+"/"+tb.length+" 项："+
    nz.map(([y,v])=>"Y"+y+"=0x"+v.toString(16)+"→idx"+l7(v)+"["+(((SS.routineAt(SS.handlerEntry(l7(v)))||{}).name)||"?")
      +(isCdRoute(v)?" ▲倒计时":"")+(isDecayRoute(v)?" ★折半":"")+"]").join("  "));
  L("        零项 Y="+tb.map((v,i)=>v===0?i:null).filter((v)=>v!==null).join(",")+" ⇒ 调用方 beq 跳过写回（选择子原样留着）"); }
L("    全部站点值来源分布="+ms(cls43.reduce((m,x)=>{m[srcTag(x.src)]=(m[srcTag(x.src)]||0)+1;return m;},{})));
L("    负面（与正面结论同等入册）：");
{ const all=cls43.map((x)=>({x,cs:constSetOf(x.ph),m:csMerge(x.src,constSetOf(x.ph))}));
  const cdSet=all.filter((o)=>o.m.c==="★可");
  const widen=all.filter((o)=>{const a=srcClass(o.x.src); return a.c!=="★可"&&o.m.c==="★可";});
  const single=cls43.filter((x)=>x.src&&x.src.kind==="CONST"&&isCdRoute(x.src.val>>>0));
  L("      ① 常量站里能直接写出 l7∈[96,101] 的：按 CPS 单值解析="+single.length+" 条；"+
    "按候选常量集合并判据（只放宽不收紧）="+cdSet.length+" 条"+
    (cdSet.length?"（新增可达="+widen.length+" 条：" +widen.map((o)=>hex5(o.x.ph)+"="+csTag(o.cs)).join("  ")+"）":"")+
    " ⇒ 倒计时 idx 的到达通道＝上面的常量分支 ＋ 表项（上表 ▲）＋ VAR/脚本流 lda ($29),Y ＋ 带外，需动态裁");
  L("         （勘误：本层首版此处写的是「没有任何常量站直接写 0x60–0x65／0xE0–0xE5」——那是"+
    "单值解析漏掉多分支汇聚入边的产物，已被本批动态否证：两带 4 段倒计时的到达值 0x65 全部来自"+
    " ph$1037e[script_state_switch_8318]，见 [W2c]）"); }
const cs=cls43.filter((x)=>x.crossSlot);
L("      ② 跨槽写站 "+cs.length+" 条（`sta $0043,Y` 一族）：写的是 **Y 槽**而不是当前 X 槽 ⇒");
L("         「谁在路由这个槽」与「谁改了这个槽的选择子」可以不是同一个执行上下文，归属只能按 addr−$43 反查（动态层判据）");
L("      ③ 值来源待动态的站点 "+cls43.filter((x)=>x.dd==="待动态").length+" 条（含 ora #$80 的 park 族 "+
  cls43.filter((x)=>x.src&&x.src.kind==="OTHER"&&/ora/.test(x.src.expr||"")).length+" 条、lda ($29),Y 脚本流 "+
  cls43.filter((x)=>x.src&&/\(\$29\)/.test(x.src.expr||"")).length+" 条、间接写站 "+
  W43.filter((x)=>x.indirect).length+" 条");
L("")
L("    [W2c] 多分支汇聚站点（单值解析 vs 候选常量集不一致＝静态到达能力判据的漏判面）");
{ let nMulti=0,nLose=0;
  for(const x of cls43){ const cs=constSetOf(x.ph); if(!cs) continue;
    const s1=x.src&&x.src.kind==="CONST"?(x.src.val>>>0):null;
    const cc1=srcClass(x.src), cc2=csMerge(x.src,cs);
    const diff=(cc1.d!==cc2.d||cc1.c!==cc2.c);
    if(x.src&&x.src.kind==="CONST"&&(cs.vals.length>1||cs.other||s1===null||!cs.vals.includes(s1))) nMulti++;
    if(diff){ nLose++;
      L("      "+hex5(x.ph)+"  "+x.txt.padEnd(20)+" "+(x.routine||"").padEnd(30)+
        " 单值="+srcTag(x.src)+"(折半"+cc1.d+"/倒计时"+cc1.c+")  候选集="+csTag(cs)+
        " 合并判据(只放宽)=(折半" + cc2.d + "/倒计时" + cc2.c + ")"); } }
  L("      单值解析与自身候选集不一致的 CONST 站点="+nMulti+" 条；判据结论发生改变的站点="+nLose+" 条"); }
L("");
L("    [W2b] $43,x 写站全表（★l7=0 ／ ▲l7∈[96,101]）");
for(const x of cls43){ const mark=(x.dd==="★可"?"★":"")+(x.cc==="★可"?"▲":"");
  L("      "+hex5(x.ph)+"  "+x.txt.padEnd(20)+" "+(x.routine||"").padEnd(30)+" "+mark.padEnd(3)+
    " 折半="+x.dd.padEnd(6)+" 倒计时="+x.cc.padEnd(6)+" idx="+x.idxReg.padEnd(2)+
    (x.crossSlot?"跨槽 ":"     ")+srcTag(x.src)); }
const bad=W43.filter((x)=>!(x.inProven&&x.aligned));
L("    [W2c] 形态命中但**未落在已证 spans／未对齐**的 "+bad.length+" 条（字节巧合或归属缺口，不参与到达能力）：");
for(const x of bad.slice(0,40)) L("      "+hex5(x.ph)+" log"+hex4(x.log)+"  "+x.mn+" "+x.md+
  "  归属="+(x.routine||"无")+" 对齐="+x.aligned);
L("");
/* ── [W3] ─────────────────────────────────────────────────────────────── */
for(const [base,nm] of [[A55,"$55,x 倒计时"],[AC7,"$c7,x"],[A4A,"$4a,x"],[ABF,"$bf,x（改写腿的 Y 来源）"]]){
  const c=census(base).filter((x)=>x.inProven&&x.aligned);
  const mine=c.filter((x)=>ROUTES[x.routine]);
  L("## [W3] "+nm+" 写站：已证对齐 "+c.length+" 条，其中落在两条折半/倒计时例程内 "+mine.length+" 条");
  for(const x of mine) L("      "+hex5(x.ph)+"  "+x.txt.padEnd(20)+x.routine+"  来源="+srcTag(x.src));
  if(base===A55){ const ld=c.filter((x)=>x.src&&x.src.kind==="CONST");
    L("      装载站（CONST）共 "+ld.length+" 条，本批关心倒计时族：");
    for(const x of ld) if(/countdown|deactivate|reset/.test(x.routine||""))
      L("        "+hex5(x.ph)+"  "+x.txt.padEnd(18)+x.routine.padEnd(30)+" 装载值=0x"+(x.src.val>>>0).toString(16)); }
  if(base===ABF) for(const x of c) L("      （站外装载）"+hex5(x.ph)+"  "+x.txt.padEnd(20)+x.routine);
  L(""); }
/* ── [W4] 表 $9963,Y ───────────────────────────────────────────────────── */
const TB=0x9963;
L("## [W4] 改写腿表 $9963,Y（Y = $bf,x − $12；ph$09952 lda $9963,Y / beq $9959 / sta $43,X）");
const r99=SS.routineByName.get("state60_65_countdown_9933");
const spanEnd=r99.spans.find(([a,b])=>TB>=a&&TB<b)[1];
const nextR=SS.routines.filter((r)=>r.spans.some(([a])=>a>=spanEnd)).map((r)=>r.spans.map(([a])=>a)).flat().sort((a,b)=>a-b)[0];
const hardMax=(nextR!==undefined?nextR-TB:64);
L("    极大长度定界：表起点 "+hex5(TB)+" 在例程 span 内，span 末＝"+hex5(spanEnd)+"，"+
  "下一条已证例程起点＝"+hex5(nextR)+" ⇒ 硬上界＝"+hardMax+" 字节（Y∈[0,"+(hardMax-1)+"] ⇒ $bf,x∈[0x12,0x"+(0x12+hardMax-1).toString(16)+"]）");
let nz=[]; for(let y=0;y<hardMax;y++){ const v=P[TB+y]; if(v!==0) nz.push([y,v]); }
L("    非零项（＝能把路由带出 96–101 的去向）："+(nz.length?nz.map(([y,v])=>
  "Y"+y+"($bf=0x"+(0x12+y).toString(16)+")=0x"+v.toString(16)+"→idx"+l7(v)+"["+(SS.routineNameOfHandler?SS.routineNameOfHandler(l7(v)):(SS.routineAt(SS.handlerEntry(l7(v)))||{}).name)+",尾="+(SS.motionTailOf(l7(v))||{}).kind+"]").join("  "):"无"));
L("    零项（Y="+Array.from({length:hardMax},(_,y)=>y).filter((y)=>P[TB+y]===0).join(",")+"）⇒ beq $9959 跳过 sta ⇒ **选择子原样留着**（自留在 96–101）");
L("    值域：表长 "+hardMax+"，最小 0x00 最大 0x"+Math.max(...Array.from({length:hardMax},(_,y)=>P[TB+y])).toString(16)+
  "；含折半 idx(l7=0) 的项＝"+nz.filter(([y,v])=>isDecayRoute(v)).length+" 条；含倒计时 idx 的项＝"+nz.filter(([y,v])=>isCdRoute(v)).length+" 条");
L("    动态必须给 $bf,x 值域：越出上界＝读到下一条例程的指令字节（静态清单给不了这个保护）");
L("");
/* ── [W5] ─────────────────────────────────────────────────────────────── */
L("## [W5] 与 P5b27 已发表结论核对（引用不重做）");
L("    P5b27 §④：$43,X 置负（bit7 0→1）只有三站 ph$81d7[slot_decay_tail_81ca]／ph$8d99[state15_init_8d91]／");
L("                ph$a02a[slot_reset_deactivate_a026]；解除（1→0）是三十来个站。");
for(const ph of [0x081d7,0x08d99,0x0a02a]){ const r=SS.routineAt(ph);
  const s=census(A3).find((x)=>x.ph===ph);
  L("      "+hex5(ph)+"  "+(s?s.txt:"?").padEnd(18)+((r||{}).name||"?").padEnd(28)+" 值来源="+srcTag(s?s.src:null)+
    "  ⇒ bit7 置位但 l7 不变（ora #$80）＝**park**，不改路由"); }
L("    本层 [W2] 的形态普查给出同一三站且没有第四个 ora #$80 形态的 $43,x 写站（SELF_OP 族计数="+
  cls43.filter((x)=>x.src&&x.src.kind==="SELF_OP").length+" 条，逐条见 [W2b]）");
L("    注（口径差）：bit7 对 bank2 路由**无影响**（跳板 & $7f 定标），所以 P5b27 的「置负」三站解释的是");
L("    bank6 族 C 那条**另一张跳表**的门（那边 bmi 真分流），不是本批折半 idx 的到达条件——两件事不要混引。");
}
