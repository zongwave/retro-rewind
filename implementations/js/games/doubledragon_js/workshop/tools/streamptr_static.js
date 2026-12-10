"use strict";
/* P5b31 idx111 通道的**值来源链** 静态层（纯取证，零规则落地；不命名 R-MOVE-2、不连 Game::tick()、
 * 不改 Rust、不动 golden/v3 契约/idiom——idiom 差异只在 [S8] 登记，不改文件）。
 *
 * P5b30 把 idx111（state75_relay_9b2f）的**自然入口**归给了 ph$0b0f8（state_if_negative_b0ee
 * 238→111，三例），但当时明写「静态只到入口」：这条站读的 ($29)+1 那个字节属于哪条流程序、
 * 指针 $29:$2A 由谁装载、0x6f 能不能是别的来源——全都没有答案。本层只做静态可判的四件事：
 *   [S1] $29/$2A 这对指针的**全 ROM 写站形态普查**（＋别名候选、＋「按写指令基址筛」的盲区声明）
 *   [S2] ($29) 系间接访问站（读与写）与所在域——$29 是多例程**复用指针**，归属按例程不按地址
 *   [S3] 流程序解释器本体：opcode 派发器 ph$0ae66 与向量表 ph$0ae79（18 项）→ 每条 handler 的
 *        adv 集合与 $43 写入偏移；三处签名的**全 32 bank 唯一性**（同名异体检查）
 *   [S4] 装载链：ph$0ae21 用 ($0E&$7F)×2 读表 $BA32 → $29:$2A；表窗按**下标定义域**定界
 *        （不是按「看起来像表」定界）＋逐表项「首字节是否落在派发域」＋$0E 写手普查
 *   [S5] 记录游走：按 adv 集合与三类子流跳法走记录链，求「0x0f 的操作数能不能是 0x6f」
 *   [S6] 全 PRG `0f 6f` 字节对普查（上界式补集：游走集**不是**上界，理由见 [S8]）
 *   [S7] 家族体内 $43,x 写站全表（记录偏移＋门）
 * 纪律：**静态清单≠运行清单**；**游走集是有界下界不是上界**（adv 未知处断链）；
 *      **表域按寻址定义域定界，不按内容观感定界**；log 址≠phys（换算用取指指令自身 bank）。
 */
const SS=require("./selector_static.js");
const DR=require("./decayreach_static.js");
const P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+n.toString(16).toUpperCase().padStart(4,"0");
const hx=(v)=>"0x"+v.toString(16).padStart(2,"0");
const L=(s="")=>console.log(s);
/* ── 常量（全部由 ROM 实字节反查得到，注释里给证据）──────────────────────────── */
const BANKBASE=0x08000;                 /* 解释器与扫描环同在一个 16KB PRG bank（phys $08000–$0BFFF）*/
const DSP=0x0ae66;                      /* attr_vector_jmpi：ldy #0/lda ($29),Y/asl/tay/lda $ae79,Y/sta $2b/lda $ae7a,Y/sta $2c/jmpi ($002b) */
const VTBL=0x0ae79, VTBL_N=18;          /* 向量表：项＝opcode×2，18 项 ⇒ 派发域 opcode∈[0x00,0x11] */
const ADV_TAIL=0x0b139;                 /* stream_advance_tail_b139：$29:$2A+=A 后 jmp DSP */
const EMIT=0x0ae21;                     /* sprite_attr_dispatch_patch：($0E&$7F)×2 查 $BA32 → $29:$2A，jsr DSP */
const EMIT2=0x0adc6;                    /* dual_slot_emit_stage：$0E..$10 ← 槽三连，$11/$12 ← 槽号 */
const ST_TBL_LOG=0xba32;                /* 记录指针表（log 址）*/
const H_B0EE=0x0b0ee, H_W=0x0b0f8;      /* state_if_negative_b0ee 入口 / 站内 sta $43,X（事件 PC $0b0fa）*/
const STREAM_TBL_ROWS=128;              /* Y=(\$0E&$7F)<<1 ∈ [0,254] ⇒ 表窗＝128 项，这是**寻址定义域**不是观感 */
const W_OPF=0x0f, WANT=0x6f;            /* 本批要追的那条 op 与它的操作数（＝idx111 的选择子值）*/
/* log→phys：16KB bank 基址＋窗口内偏移（log $8000–$BFFF 的低 14 位）。
 * 不用 P5b30 的 bankBaseOf(ph)=ph-(ph&0x1FFF)：那个式子假设「取数指令与表在同一 8KB 窗」，
 * 本批恰好有跨窗读表（host ph$0ae29 在 $A000 窗、表 log $BA32 也在 $A000 窗——这例同窗，
 * 但家族里 $80A4/$884D 一类跳板是跨窗的），统一按 16KB bank 算才不用逐例判断。*/
const bankBase16=(ph)=>ph-(ph&0x3fff);
const l2p=(log,host)=>bankBase16(host)+(log&0x3fff);
const p2log=(ph)=>0x8000+(ph&0x3fff);
const l7=(v)=>v&0x7f, b7=(v)=>(v&0x80)?1:0;
/* ── 家族＝派发器＋向量表落点＋公共尾＋装载站（按**入口**取，不按地址区间）──────── */
const FAM_NAMES=new Set(["attr_vector_jmpi","stream_advance_tail_b139","sprite_attr_dispatch_patch",
  "dual_slot_emit_stage","rts_land_ae20"]);
const famRoutineOf=(log)=>{ const ph=l2p(log,DSP); return SS.routineAt(ph); };
for(let i=0;i<VTBL_N;i++){ const w=P[VTBL+2*i]|(P[VTBL+2*i+1]<<8); const r=famRoutineOf(w);
  if(r) FAM_NAMES.add(r.name); }
const inFam=(name)=>!!name&&FAM_NAMES.has(name);
/* 站内反汇编（按 span 逐指令走，遇到不可解码字节标数据）*/
function bodyOf(r){ const out=[]; for(const [lo,hi] of r.spans){ let p=lo;
    while(p<hi){ const d=SS.dec(p); if(!(d.len>0)){ out.push({ph:p,text:"(不可解码/数据段)"}); break; }
      out.push({ph:p,...d}); p+=d.len; } } return out; }
const phInSpans=(r,ph)=>r.spans.some(([a,b])=>ph>=a&&ph<b);
/* ── adv 集合：对每条「jmp ADV_TAIL」回找到最近一次给 A 赋值的指令 ────────────────
 * 回找遇到任何写 A 的指令就停：lda #imm ⇒ 常量 adv；其它（lda 内存/间接/pla/ALU/jsr）⇒ 未知。
 * 不写 A 的指令（ldx/ldy/tay/pha/分支…）跳过。跨例程跳板（如 op 0x0d BMI 进邻例程内标签）
 * 记成「并入该例程的 adv 集」，深度上限 2。*/
const A_WRITERS=new Set(["lda","pla","adc","sbc","and","ora","eor","asl","lsr","rol","ror"]);
function jmpTailSites(r){ const out=[]; for(const x of bodyOf(r))
  if(x.op===0x4c&&(P[x.ph+1]|(P[x.ph+2]<<8))===ADV_TAIL) out.push(x.ph); return out; }
function insBefore(r,uptoPh){ /* 只认真正**指令边界**上的指令（从 span 起点正向解码）；
   * 逐字节回退会把 jmp 的立即数字节 $4c 误读成 lda #$4c——首版就是这么把 5 条 op 的 adv
   * 读成 76/未知的（本批实测踩到，见证据正文 §勘误）。 */
  const out=[]; for(const [lo,hi] of r.spans){ let p=lo;
    while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) break; if(p<uptoPh) out.push({ph:p,...d}); p+=d.len; } }
  return out.filter((x)=>x.ph>=r.spans.reduce((a,b)=>Math.min(a,b[0]),0x7fffffff)); }
function advAtSite(r,jmpPh){ const ins=insBefore(r,jmpPh);
  for(let i=ins.length-1;i>=0;i--){ const q=ins[i];
    if(A_WRITERS.has(q.mn)) return q.md==="i"?{kind:"CONST",val:q.imm,ph:q.ph}:{kind:"UNKNOWN",ph:q.ph,txt:q.text};
    if(q.mn==="jsr"||q.mn==="rts"||q.md==="r"&&q.target>=jmpPh) return {kind:"UNKNOWN",ph:q.ph,txt:"(先遇到 "+q.mn+"，A 可能被改)"}; }
  return {kind:"UNKNOWN",ph:null,txt:"(体内找不到 A 的赋值)"}; }
function advSetOf(op,depth){ const r=famRoutineOf(P[VTBL+2*op]|(P[VTBL+2*op+1]<<8));
  if(!r) return {advs:[],unknown:true,why:"向量未归属"};
  const sites=jmpTailSites(r); const advs=new Set(); let unknown=false; const ev=[];
  for(const s of sites){ const a=advAtSite(r,s);
    if(a.kind==="CONST"){ advs.add(a.val); ev.push(hex5(s)+"←"+hex5(a.ph)+" lda #"+hx(a.val)); }
    else { unknown=true; ev.push(hex5(s)+"←"+(a.ph?hex5(a.ph):"?")+" "+(a.txt||"?")+"（adv 运行时才知道）"); } }
  if(!sites.length){ /* 没有 jmp 公共尾＝这条 handler 自己 rts（记录链到此结束）或有跨例程跳板 */
    const jump=r.spans.length?bodyOf(r).filter((x)=>x.op===0x4c&&!phInSpans(r,P[x.ph+1]|(P[x.ph+2]<<8))):[];
    for(const j of jump){ const t=P[j.ph+1]|(P[j.ph+2]<<8); const sub=SS.routineAt(l2p(t,DSP));
      if(sub&&sub.name!==r.name&&depth<2&&inFam(sub.name)){ const got=advSetOfOpName(sub.name,depth+1);
        got.advs.forEach((v)=>advs.add(v)); if(got.unknown) unknown=true;
        ev.push(hex5(j.ph)+" 跳到 "+sub.name+" 的尾（并入其 adv）"); } }
    if(!advs.size&&!unknown) ev.push("(体内无 jmp 公共尾＝rts 返回调用方 ⇒ 记录链结束)"); }
  return {advs:[...advs].sort((a,b)=>a-b),unknown,r,why:ev.join(" ; ")}; }
function advSetOfOpName(name,depth){ for(let i=0;i<VTBL_N;i++){ const r=famRoutineOf(P[VTBL+2*i]|(P[VTBL+2*i+1]<<8));
    if(r&&r.name===name) return advSetOf(i,depth); } return {advs:[],unknown:true}; }
/* 子流跳法（三类，全部由体内反汇编字确）*/
const SUBSTREAM={7:{kind:"word",host:0x0afc2,note:"op7 substream_call_by_table_afc2：Y=表[$bf,$11]（$12<2 用 $AFF5 否则 $B007）；$29:$2A←记录内字对（$29),Y/+$1），PLA 复原"},
  8:{kind:"rel",host:0x0b019,note:"op8 stream_relocate_nested_b019：Y=表[$bf,$11]（$12<2 用 $B04E 否则 $B060）；$29:$2A+=($29),Y（相对偏移，PLA 复原）"},
  17:{kind:"word",host:0x0b10f,note:"op17(0x11) substream_word_call_b10f：Y=$bf,$12×2+2；$29:$2A←($29),Y/+$1（PLA 复原）"} };
/* 子流偏移候选：op7/op8 由四条静态偏移表逐字节读出（$AFF5/$B007 给 op7，$B04E/$B060 给 op8，
 *   表长 18 项＝$bf 的索引域上界，值集分别 {1,3}/{5,7} 与 {1}/{3}）；
 *   op0x11 的偏移＝$bf,x×2+2，而 $bf,x 没有静态定义域 ⇒ 取 P5b30 全 33 带普查的自有写手值域
 *   {0x00,0x12,0x15,0x16,0x17,0x1a,0x1b,0x1e}（**观测集不是定义域**，见 [S8] ②）。*/
const tblBytes=(log,n)=>{ const ph=l2p(log,DSP); const o=[]; for(let i=0;i<n;i++) o.push(P[ph+i]); return o; };
const uniq=(a)=>[...new Set(a)].sort((x,y)=>x-y);
const SUB_OFFSETS={7:uniq(tblBytes(0xaff5,18).concat(tblBytes(0xb007,18))),
  8:uniq(tblBytes(0xb04e,18).concat(tblBytes(0xb060,18))),
  17:uniq([0x00,0x12,0x15,0x16,0x17,0x1a,0x1b,0x1e].map((v)=>((v*2+2)&0xff)))};
module.exports={DSP,VTBL,VTBL_N,ADV_TAIL,EMIT,EMIT2,ST_TBL_LOG,H_B0EE,H_W,l2p,p2log,inFam,FAM_NAMES,
  advSetOf,SUBSTREAM,SUB_OFFSETS,bodyOf,jmpTailSites,W_OPF,WANT};
if(require.main!==module) return;

L("# P5b31 idx111 通道的值来源链——静态层（$29:$2A 指针族 ＋ 记录字节 0x6f 的来源）");
L("# 追问的三件事各自独立：① 写手是谁（$29:$2A 由谁装载）② 写入参数从哪来（($29)+1 那个字节）③ 什么条件决定写/不写");
L("");
/* ══ [S1] $29/$2A 写站形态普查 ══════════════════════════════════════════════ */
L("## [S1] $29/$2A 写站全 ROM 形态普查（形态表同 P5b29：STA/STX/STY 的 zp,zpX,zpY,abs,absX,absY ＋ 六种 RMW ＋ 间接）");
for(const [base,nm] of [[0x29,"$29 指针低位"],[0x2a,"$2A 指针高位"]]){
  const all=DR.census(base), pr=all.filter((x)=>x.inProven&&x.aligned);
  const ind=all.filter((x)=>x.indirect), indP=pr.filter((x)=>x.indirect);
  const own=pr.filter((x)=>!x.indirect), fam=own.filter((x)=>inFam(x.routine));
  L("");
  L("### "+nm+"（基址 "+hx(base)+"）：形态命中 "+all.length+"｜已证 spans 且指令边界对齐 "+pr.length+
    "｜其中**间接写出站**（STA (zp),Y / (zp,X)＝经指针写内存，不是写指针）"+indP.length+
    "｜**真写指针**（自有基址存储/RMW）"+own.length+"｜落在流程序家族内的 "+fam.length);
  L("    ┌ 站址        指令                  归属例程                                  类别");
  for(const x of own){ L("    │ "+hex5(x.ph)+"  "+(x.txt||"(未对齐)").padEnd(20)+" "+
    ((x.routine||"(未归属)")+(inFam(x.routine)?" ⟨家族⟩":"")).padEnd(40)+" "+
    (x.indirect?"间接（不计入写指针）":"自有基址")+((x.idxReg==="Y"||x.idxReg==="X")?"  ["+x.idxReg+" 索引⇒落点随 "+x.idxReg+" 变（同址异变量）]":"")); }
  if(ind.length) { L("    ├ 间接写出站（经 $"+base.toString(16)+" 指针写**内存**，本站不修改指针本身，单列）");
    for(const x of ind) L("    │   "+hex5(x.ph)+"  "+(x.txt||"?").padEnd(20)+" "+(x.routine||"(未归属)")); }
  L("    └ 盲区声明：形态普查按**写指令自身基址**筛 ⇒ 看不见 ①变基址别名（如 sta $20,X 且 X=9）"+
    "②栈回传（pla 后由别处 sta $29）之外的间接改写 ③未归属 spans 的 "+(all.length-pr.length)+" 条形态命中。");
}
/* [S1b] 别名候选：基址在指针邻域且带 X/Y 索引的存储/RMW */
{ const cand=[]; const lo=0x29-7, hi=0x2a;
  for(let i=0;i+2<P.length;i++){ const op=P[i]; const isSt=[0x95,0x96,0x94,0x9c,0x9e,0x85,0x8d,0x8c,0x8e,0x9d,0x99].includes(op);
    const isRmw=[0x16,0x56,0x36,0x76,0xf6,0xd6].includes(op); if(!(isSt||isRmw)) continue;
    const b=P[i+1]; const idxed=[0x95,0x96,0x94,0x9c,0x9e,0x16,0x56,0x36,0x76,0xf6,0xd6].includes(op);
    if(!idxed||b<lo||b>hi||b===0x29||b===0x2a) continue;
    const r=SS.routineAt(i); cand.push({ph:i,b,r:r?r.name:null}); }
  L("");
  L("### [S1b] 邻域别名候选（基址∈["+hx(lo)+","+hx(hi)+"] 且带 X/Y 索引的存储/RMW，可越过 $29/$2A）＝"+cand.length+" 条");
  L("    这些站**只有运行时 X/Y 落在 9/$1、$1 时才真碰到指针**，静态不能判 ⇒ 全部交给动态总线写钩子（[S8] 口径）。");
}
/* ══ [S2] ($29) 系间接访问站 ═══════════════════════════════════════════════ */
L("");
L("## [S2] 以 $29 为指针的间接访问站（0xB1=(zp),Y／0xA1=(zp,X)，含读与写）与所在域");
{ const byFam={}, rows=[];
  for(let i=0;i+1<P.length;i++){ const op=P[i]; if(op!==0xb1&&op!==0xa1&&op!==0x91&&op!==0x81) continue;
    if(P[i+1]!==0x29) continue; const r=SS.routineAt(i);
    const aligned=r&&r.spans.some(([a,b])=>i>=a&&i<b)&&(()=>{ let p=r.spans[0][0];
        while(p<i){ const d=SS.dec(p); if(!(d.len>0)) return false; p+=d.len; } return p===i; })();
    const key=(r?r.name:"(未归属)")+(aligned?"":"（未对齐/数据段巧合）");
    byFam[key]=(byFam[key]||0)+1; if(aligned&&inFam(r&&r.name)) rows.push(hex5(i)+" "+SS.dec(i).text+" ⟨家族⟩ "+r.name); }
  const al=Object.entries(byFam).filter(([k])=>!k.includes("未对齐")), un=Object.entries(byFam).filter(([k])=>k.includes("未对齐"));
  const totA=al.reduce((a,[,n])=>a+n,0), totU=un.reduce((a,[,n])=>a+n,0);
  L("    指令字节 b1/a1/91/81 + 29 的原始命中所在例程（已证且对齐 "+totA+" 条／未对齐 "+totU+" 条，键含对齐标记）");
  for(const [k,n] of al.sort((a,b)=>b[1]-a[1])) L("      "+String(n).padStart(4)+"  "+k);
  L("    家族内（流程序解释器读记录字节）的站点：");
  rows.forEach((x)=>L("      "+x));
  L("    ⇒ $29:$2A 是**多例程复用指针**：归属必须按「写指令所在例程＋当时在跑哪条流」判定，不能按地址区间。");
}
/* ══ [S3] 派发器与向量表 ═══════════════════════════════════════════════════ */
L("");
L("## [S3] 流程序解释器：opcode 派发器 "+hex5(DSP)+" 与向量表 "+hex5(VTBL)+"（项＝opcode×2，2 字节）");
L("    派发器体（逐字节）：ldy #0 / lda ($29),Y / asl / tay / lda "+hex4(VTBL&0xffff)+",Y / sta $2b / lda $ae7a,Y / sta $2c / jmpi ($002b)");
L("    ⇒ 记录首字节＝opcode（asl 后作索引）；asl 丢 bit7 ⇒ **opcode≥$80 与 <\$80 撞同一项**（本表只 18 项，$12 起越表）");
const ADV={};
for(let i=0;i<VTBL_N;i++){ const w=P[VTBL+2*i]|(P[VTBL+2*i+1]<<8); const r=famRoutineOf(w);
  const a=advSetOf(i,0); ADV[i]=a;
  const w43=bodyOf(r||{spans:[]}).filter((x)=>x.op===0x95&&x.zp===0x43);
  L("    op "+hx(i).padEnd(5)+"→"+hex4(w).padEnd(7)+((r?r.name:"(向量未归属)")+"").padEnd(34)+
    "adv="+JSON.stringify(a.advs)+(a.unknown?"+运行时":"")+(a.advs.length?"":"（无 adv）")+"  "+
    (w43.length?"站内写 $43,X ×"+w43.length+"（"+w43.map((x)=>hex5(x.ph)).join(",")+"）":"不写 $43"));
  if(!a.advs.length&&!a.unknown) L("        └ "+a.why);
  else if(a.unknown) L("        └ adv 证据："+a.why); }
L("    op "+hx(W_OPF)+" 就是本批主角：入口 "+hex5(H_B0EE)+"（ldx $12 / lda $43,X / bpl 跳过 / ldy #1 / lda ($29),Y / sta $43,X / lda #2 / jmp $b139）");
L("      写指令起始 PC＝"+hex5(H_W)+"，写入事件 PC＝"+hex5(0x0b0fa)+"（两个口径必须同时留下）");
/* 签名唯一性（同名异体检查）*/
L("");
L("### [S3b] 三处签名的全 32 bank 唯一性（同名异体检查：若某签名在多 bank 出现，表址必须按执行 bank 换算）");
{ const pat=(i,sig)=>sig.every((v,k)=>v<0||P[i+k]===v);
  const sigs={ "派发器 a0 00 b1 29 0a a8 b9 ?? ?? 85 2b b9 ?? ?? 85 2c 6c 2b 00":
      [0xa0,0x00,0xb1,0x29,0x0a,0xa8,0xb9,-1,-1,0x85,0x2b,0xb9,-1,-1,0x85,0x2c,0x6c,0x2b,0x00],
    "装载站 a6 12 a5 0e 29 7f 0a a8 b9 32 ba 85 29 b9 33 ba 85 2a":
      [0xa6,0x12,0xa5,0x0e,0x29,0x7f,0x0a,0xa8,0xb9,0x32,0xba,0x85,0x29,0xb9,0x33,0xba,0x85,0x2a],
    ["op"+hx(W_OPF)+" 例程 a6 12 b5 43 10 06 a0 01 b1 29 95 43 a9 02 4c"]:
      [0xa6,0x12,0xb5,0x43,0x10,0x06,0xa0,0x01,0xb1,0x29,0x95,0x43,0xa9,0x02,0x4c] };
  for(const [nm,sig] of Object.entries(sigs)){ const hits=[];
    for(let i=0;i+sig.length<P.length;i++) if(pat(i,sig)) hits.push(hex5(i));
    L("    "+(hits.length===1?"唯一":"★"+hits.length+" 体")+"  "+nm+"  →  "+hits.join(" ")); } }
/* ══ [S4] 装载链与记录指针表 ═══════════════════════════════════════════════ */
L("");
L("## [S4] 装载链：谁把 $29:$2A 装成记录址");
L("    "+hex5(EMIT2)+" dual_slot_emit_stage（"+(SS.routineAt(EMIT2)||{}).name+"）：");
L("      $23:$24:$25 ← 槽 $19 的 $43/$0063/$030F 三连；$26:$27:$28 ← 槽 $1a 的同三连；");
L("      $05 bit1 置 → $0E..$10 ← $26/$27/$28 且 $11←$19、$12←$1a → jsr "+hex4(EMIT&0xffff));
L("      $05 bit2 置 → $0E..$10 ← $23/$24/$25 且 $11←$1a、$12←$19 → jsr "+hex4(EMIT&0xffff));
L("      ⇒ **$0E ＝ 记录属主槽（＝$12）自己的选择子**；多数 handler 写 $43,$11＝配对的另一槽，");
L("        而 op "+hx(W_OPF)+" 写的正是 $43,$12＝**属主槽自己**（P5b30 观测到的「槽 4/5 被写」就是这个 $12）。");
L("    "+hex5(EMIT)+" sprite_attr_dispatch_patch：ldx $12 / lda $0E / and #$7F / asl / tay /");
L("      lda "+hex4(ST_TBL_LOG)+",Y → sta $29 / lda $ba33,Y → sta $2a / ldx $11 / jsr $ae66（＝派发）");
const TBLPH=l2p(ST_TBL_LOG,EMIT);
L("      表 log "+hex4(ST_TBL_LOG)+" 在取数指令自身 bank（host "+hex5(EMIT)+"，16KB 基址 "+hex5(bankBase16(EMIT))+
  "）→ phys "+hex5(TBLPH)+"（log 同名≠同一张表，必须按取指 bank 换算）");
L("");
L("### [S4b] 记录指针表 phys "+hex5(TBLPH)+"，长度按**下标定义域**定界：Y=(\$0E&\$7F)<<1 ∈ [0,254] ⇒ "+STREAM_TBL_ROWS+" 项 2 字节");
const S4B=(function(){ const rows=[]; let ok=0,bad=0; const dist=new Map();
  for(let i=0;i<STREAM_TBL_ROWS;i++){ const w=P[TBLPH+2*i]|(P[TBLPH+2*i+1]<<8); const ph=l2p(w,EMIT);
    const first=P[ph]; const disp=first<VTBL_N; disp?ok++:bad++;
    if(!dist.has(ph)) dist.set(ph,[]); dist.get(ph).push(i);
    rows.push({i,log:w,ph,first,disp}); }
  L("    首字节落在派发域 [0x00,0x"+(VTBL_N-1).toString(16)+"] 的项＝"+ok+"／不可派发（首字节>$11）＝"+bad);
  const badRows=rows.filter((x)=>!x.disp);
  L("    不可派发项＝idx "+badRows.map((x)=>x.i).join(",")+"（这些选择子若真走到派发，会派发进非记录字节；本批不断言运行期是否发生）");
  L("    distinct 记录指针＝"+dist.size+" 个；下表给每条记录指针及其链（[S5]）");
  return {rows,dist};
})();
/* $0E 写手普查 */
L("");
L("### [S4c] $0E 的写手（表下标＝记录属主槽的选择子拷贝）");
{ const all=DR.census(0x0e), pr=all.filter((x)=>x.inProven&&x.aligned&&!x.indirect);
  L("    形态命中 "+all.length+"｜已证且对齐的自有写站 "+pr.length+"（上界式：能不能装出某个值还要看各自的值来源）");
  const fam=pr.filter((x)=>inFam(x.routine));
  for(const x of pr.slice(0,24)) L("      "+hex5(x.ph)+"  "+(x.txt||"?").padEnd(18)+" "+(x.routine||"(未归属)")+(inFam(x.routine)?" ⟨家族⟩":""));
  if(pr.length>24) L("      …（其余 "+(pr.length-24)+" 条略，全表见 [S4c] 输出行数 "+pr.length+"）");
  L("    家族内写 $0E 的站＝"+fam.length+" 条："+fam.map((x)=>hex5(x.ph)+" "+(x.routine||"")).join("　")+"（＝dual_slot_emit_stage 两臂）"); }
/* ══ [S5] 记录游走 ═══════════════════════════════════════════════════════════ */
L("");
L("## [S5] 记录游走：从 "+S4B.dist.size+" 条 distinct 记录指针出发，按 adv 集合与三类子流跳法走链");
L("    子流跳法（静态可枚举的偏移候选，运行时按 $bf,x 选一个 ⇒ 本层取**并集**，只会多走不会少走）：");
for(const k of Object.keys(SUBSTREAM)) L("      op "+hx(+k)+"  偏移候选="+SUB_OFFSETS[+k].map(hx).join(",")+"  "+SUBSTREAM[k].note);
function walkSet(starts,limit){ const seen=new Map(); const q=[...starts]; let steps=0, forks=0, breaks=0;
  while(q.length&&steps<limit){ const ph=q.shift(); if(seen.has(ph)) continue; steps++;
    if(!(ph>=0&&ph<P.length)) continue;
    const op=P[ph]; const rec={op,operand:P[ph+1],subs:[],advs:[],boundary:0,term:null,dead:null}; seen.set(ph,rec);
    const a=ADV[op];
    if(!a){ rec.dead="opcode "+hx(op)+" 不在派发域 [00,"+hx(VTBL_N-1)+"]"; continue; }
    rec.advs=a.advs.slice();
    if(a.unknown){ rec.boundary++; breaks++; }
    const sub=SUBSTREAM[op];
    if(sub){ for(const off of (SUB_OFFSETS[op]||[])){ const p=ph+off; if(p+1>=P.length) continue;
        let t=null; if(sub.kind==="word") t=l2p(P[p]|(P[p+1]<<8),DSP); else t=l2p(p2log(ph)+P[p],DSP);
        if(t>=0&&t<P.length){ rec.subs.push({off,to:t,raw:P[p]|(P[p+1]<<8)}); forks++; if(!seen.has(t)) q.push(t); } } }
    for(const v of a.advs){ if(v>0&&ph+v<P.length) q.push(ph+v); }
    if(!a.advs.length&&!a.unknown) rec.term="无 adv＝rts 返回调用方，链结束"; }
  return {seen,steps,forks,breaks}; }
const W0=walkSet([...S4B.dist.keys()],20000);
L("    游走集＝"+W0.seen.size+" 个记录节点（步数 "+W0.steps+"，子流跳边 "+W0.forks+" 条，adv 未知断链节点 "+W0.breaks+" 个）");
{ const ops={}; for(const [,r] of W0.seen) ops[hx(r.op)]=(ops[hx(r.op)]||0)+1;
  L("    游走集内 opcode 分布="+JSON.stringify(Object.entries(ops).sort()));
  const dead=[...W0.seen.entries()].filter(([,r])=>r.dead);
  L("    走歪（首字节不可派发）的节点＝"+dead.length+(dead.length?" 例："+dead.slice(0,4).map(([p,r])=>hex5(p)+" "+r.dead).join(" ; "):"")); }
L("");
L("### [S5b] 记录链全表（每条 distinct 记录指针一行；链＝按 adv 串起来的 opcode/operand 序列）");
function chainOf(start){ const out=[]; const seen=new Set(); const st=[start];
  while(st.length){ const ph=st.pop(); if(seen.has(ph)) continue; seen.add(ph);
    if(!(ph>=0&&ph<P.length)) continue; const op=P[ph]; out.push({ph,op}); const a=ADV[op]; if(!a) continue;
    for(const v of a.advs) if(v>0) st.push(ph+v); }
  return out.sort((a,b)=>a.ph-b.ph); }
for(const [ph,idxs] of [...S4B.dist].sort((a,b)=>a[0]-b[0])){
  const ch=chainOf(ph).filter((x)=>x.ph>=ph&&x.ph<ph+24);
  const s=ch.map((x)=>hx(x.op)+(x.op===W_OPF||ADV[x.op]&&ADV[x.op].advs.length?"("+hx(x.ph===ph?P[x.ph+1]:P[x.ph+1])+")":"")).join(" ");
  const hit=ch.some((x)=>x.op===W_OPF&&P[x.ph+1]===WANT);
  L("    "+hex5(ph)+" ←记录表 idx "+(idxs.length>6?idxs.length+" 项":idxs.join(","))+(hit?"  ★链内含 op"+hx(W_OPF)+" 操作数="+hx(WANT):"")+
    "   "+s.slice(0,150)); }
const HITS6F=[];
{ const hits=HITS6F; for(const [ph,r] of [...W0.seen].sort((a,b)=>a[0]-b[0]))
    if(r.op===W_OPF){ (r.oper=[P[ph+1]]); if(r.oper[0]===WANT) hits.push(ph); }
  const n0f=[...W0.seen.values()].filter((r)=>r.op===W_OPF).length;
  L("");
  L("### [S5c] 本批的答案（静态半边）：游走集里 op "+hx(W_OPF)+" 的节点＝"+n0f+" 个，其中操作数="+hx(WANT)+" 的＝"+hits.length+" 个");
  for(const ph of hits){ const ent=[]; for(const [pp,idxs] of S4B.dist) if(pp===ph) ent.push(...idxs);
    const ch=chainOf(ph); L("      记录节点 "+hex5(ph)+"（log "+hex4(p2log(ph))+"）＝记录链起点，链长 "+ch.length+" 节点，前 8 字节 "+
      [...P.subarray(ph,ph+8)].map(hx).join(" "));
    L("      被记录表直接指向的项＝idx "+(ent.length?ent.map((i)=>i+"/0x"+i.toString(16)).join(","):"(不是链起点)")+
      "；op"+hx(W_OPF)+" 的语义＝该槽 $43 为负（bit7 置位＝park）时把 $43 写成记录第二字节 "+hx(WANT));
    L("      ⇒ 装载参数：$0E＝"+hx(ent.length?ent[0]:0)+"（属主槽选择子低 7 位）→ 表项 "+hex5(TBLPH+2*(ent.length?ent[0]:0))+
      " → 记录址 "+hex4(p2log(ph))+" → 第二字节 "+hx(WANT)+"；门＝lda $43,X / bpl（bit7）");
    L("      ⇒ 0x6E（记录表项＝park 值 0xEE 的低 7 位）与 0x6F（写回 $43 的字节＝idx111 的选择子）**不在同一张表**，");
    L("        下标域看起来重叠只因为两张表都是 2 字节索引：记录表读出记录 → 记录第二字节被写进 $43 → $43 低 7 位再作**动画 handler 表**的下标");
    L("        （跨表配对，逐行见 [S5e]；勘误：本层首版把它写成「同一张表的自解锁对」，实测是两张不同的表，见 [S5e] 与证据正文 §勘误①）"); }
  const others=[...W0.seen].filter(([,r])=>r.op===W_OPF).map(([p])=>p).filter((p)=>!hits.includes(p));
  L("      其余 op"+hx(W_OPF)+" 节点（操作数≠"+hx(WANT)+"）＝"+others.length+" 个："+
    others.slice(0,12).map((p)=>hex5(p)+":"+hx(P[p+1])).join(" ")); }
/* 谁还可能把指针指到这条记录：全 ROM 里等于该记录 log 址的小端字对 */
L("");
L("### [S5d] 还有谁能把 $29:$2A 指向这些记录（按 ROM 内出现的**字对**扫描，上界式）");
for(const ph of (HITS6F.length?HITS6F:[...S4B.dist.keys()].slice(0,3))){ const log=p2log(ph);
  const lo=log&0xff, hi=(log>>8)&0xff; const found=[];
  for(let i=0;i+1<P.length;i++) if(P[i]===lo&&P[i+1]===hi) found.push(hex5(i)+(SS.routineAt(i)?"("+SS.routineAt(i).name+")":"(数据段)"));
  L("      字对 "+hx(lo)+" "+hx(hi)+"（="+hex4(log)+"）全 PRG 出现 "+found.length+" 处："+found.slice(0,8).join("　")+
    (found.length>8?" …":"")+"（RAM 里的指针只能由动态层观测，ROM 字对只是候选）"); }
/* ══ [S5e] 跨表配对：记录指针表 vs 动画 handler 表 ═══════════════════════════
 * 本层首版把「记录表项 0x6E」与「写回值 0x6F」说成同一张表的自解锁对——**错**。
 * 两张表：①记录指针表 log $BA32（装载站 ph$0ae21 用 Y=($0E&$7F)<<1 索引，P5b31 [S4]）；
 *        ②动画 handler 表 ph$80CA（扫描环 ph$080B9 用 A=($43,x&$7F)<<1 索引，P5b9 已证缩放＝×2）。
 * 两者下标都是 ×2 字节，所以数值域重叠；但**读出的东西不同**：①给记录址（→$29:$2A），②给 handler 入口。
 * 真实链路＝①的第 idx 项 → 记录 → 记录第二字节被 op 0x0F 写进 $43 → 低 7 位作为②的下标。*/
L("");
L("## [S5e] 跨表配对：记录指针表 phys "+hex5(TBLPH)+"（装载站索）vs 动画 handler 表 ph$80ca（扫描环索，P5b9 已证 ×2）");
L("    两张表都是 2 字节项 ⇒ 下标数值域重叠，但**不是一张表**；本节的对照就是 [S5c] 那条勘误的证据。");
{ const ANIM=0x080ca;
  L("      idx   十进制  记录表→记录址（首 6 字节／归属）                 动画表→handler（运动尾 kind）");
  for(let i=0x6a;i<=0x72;i++){
    const w=P[TBLPH+2*i]|(P[TBLPH+2*i+1]<<8); const rph=l2p(w,EMIT); const rr=SS.routineAt(rph);
    const aw=P[ANIM+2*i]|(P[ANIM+2*i+1]<<8); const ar=SS.routineAt(aw); const t=SS.motionTailOf(i);
    const mark=(i===0x6e?"★":(i===0x6f?"←":" "));
    L("    "+mark+" 0x"+i.toString(16).padStart(2,"0")+"  "+String(i).padStart(4)+
      "   "+hex4(w)+" "+hex5(rph)+" ["+[...P.subarray(rph,rph+6)].map(hx).join(" ")+"] "+((rr||{}).name||"(无主/数据)").padEnd(26)+
      "   "+hex5(aw)+" "+((ar||{}).name||"(无主)").padEnd(24)+" "+(t?t.kind:"(未归属)")); }
  L("      ⇒ 记录表 idx 0x6e（＝park 值 0xEE 的低 7 位）指向的记录头两字节是 0f 6f；op 0x0F 把第二个字节写进 $43");
  L("        ⇒ 该槽下一步在**动画表**里落到 idx 0x6f＝state75_relay_9b2f（运动尾 none）。这是**跨表**的一次交接，不是同一张表内 0x6e→0x6f 的自迁移。");
  L("      ⇒ 顺带一条与运动派发候选直接相关的对照：park 期间该槽的动画表项是 idx 0x6e＝state74_snd_9b12，运动尾 kind=tail9");
  L("        （经 state70_snd_9a31 直线三连必到 $9E38）⇒ 「park 住的槽」并不等于「不产生运动」，本批 [S] 路由 l7=110 的自然样本与此一致。");
  L("      ⇒ 记录表 idx 0x6a–0x6d 四项**同名**（都指 "+hex4(P[TBLPH+2*0x6a]|(P[TBLPH+2*0x6a+1]<<8))+"）⇒ 表下标到记录的映射不是一对一，$0E 的值域不能反推记录唯一性。"); }
/* ══ [S6] 全 PRG 字节对普查 ════════════════════════════════════════════════ */
L("");
L("## [S6] 全 PRG `"+hx(W_OPF)+" "+hx(WANT)+"` 字节对普查（[S5] 游走集是有界下界，这里给补集）");
{ const hits=[]; for(let i=0;i+1<P.length;i++) if(P[i]===W_OPF&&P[i+1]===WANT) hits.push(i);
  L("    256KB 里共 "+hits.length+" 处（每条给所在 bank、是否在解释器所在 16KB bank、是否落游走集）：");
  for(const x of hits){ const inBank=x>=BANKBASE&&x<BANKBASE+0x4000; const inWalk=W0.seen.has(x);
    L("      "+hex5(x)+"  bank"+(x>>13)+"  "+(inBank?"★本 bank（$8000–$BFFF 窗）":"其它 bank（派发器取不到）")+
      "  游走集"+(inWalk?"内":"外")+"  例程="+((SS.routineAt(x)||{}).name||"(无主/数据)")+
      "  上下文 "+[...P.subarray(Math.max(0,x-4),x+8)].map(hx).join(" ")); }
  const nb=hits.filter((x)=>x>=BANKBASE&&x<BANKBASE+0x4000);
  L("    ⇒ 落在解释器可读窗内的只有 "+nb.length+" 处："+nb.map(hex5).join(" ")+"；"+
    (nb.length===1&&HITS6F.includes(nb[0])?"与 [S5c] 的游走命中是同一条 ⇒ **静态唯一候选**":"多于一处，需动态判是哪一条")+"。"); }
/* ══ [S7] 家族体内 $43,x 写站与记录偏移 ═══════════════════════════════════ */
L("");
L("## [S7] 家族体内写 $43,X 的站（＝选择子能从流程序记录来的全部通道）＋记录偏移与门");
{ const rows=[];
  for(const nm of FAM_NAMES){ const r=SS.routineByName.get(nm); if(!r) continue;
    for(const x of bodyOf(r)){ if(!(x.op===0x95&&x.zp===0x43)) continue;
      /* 回找最近的 ldy #imm／ldy $2b（＝记录内偏移）与 lda ($29),Y */
      let off=null,offTxt="",indirect=false,gate="";
      for(let p=x.ph-1;p>=x.ph-14&&p>=0;p--){ const d=SS.dec(p); if(!(d.len>0)) continue;
        if(!indirect&&d.op===0xb1&&d.zp===0x29){ indirect=true; continue; }
        if(off===null&&d.op===0xa0){ off=d.imm; offTxt=d.text; continue; }
        if(off===null&&(d.op===0xa4||d.op===0xb4)&&d.zp===0x2b){ off="运行时($2b)"; offTxt=d.text; continue; }
        if(d.md==="r"){ gate=d.text+"@"+hex5(p); break; } }
      rows.push({ph:x.ph,routine:nm,off,offTxt,indirect,gate}); } }
  rows.sort((a,b)=>a.ph-b.ph);
  for(const x of rows) L("    "+hex5(x.ph)+"  "+(x.routine+"").padEnd(32)+" 记录偏移="+
    (x.off===null?"(回找 14 字节内未见 ldy)":(typeof x.off==="number"?hx(x.off):x.off))+"（"+x.offTxt+"）"+
    "  lda ($29),Y="+x.indirect+"  门="+(x.gate||"(无分支夹在中间)"));
  L("    其中 "+hex5(H_W)+"（op "+hx(W_OPF)+"）＝偏移 1、门 bpl＝bit7；本批唯一有自然样本的一条。"); }
/* ══ [S8] 自检与口径边界 ═══════════════════════════════════════════════════ */
L("");
L("## [S8] 自检与口径边界（这一节是本层的可信度声明，不是装饰）");
L("    ① 游走集是**有界下界**不是上界：adv 未知的节点 "+W0.breaks+" 个（adv 来自记录字节本身，静态不知道）");
L("       ⇒ 「游走集里只有一处 0f 6f」不能单独当结论，必须与 [S6] 全 ROM 普查合起来读；");
L("       [S6] 说明落在解释器可读窗内的 `"+hx(W_OPF)+" "+hx(WANT)+"` 也只有同一处 ⇒ 两条各给一半，合起来才是「静态唯一候选」。");
L("    ② 子流跳法取的是**偏移候选并集**（$bf,x 运行时才知道）⇒ 游走集对子流方向是上界式，对 adv 未知方向是下界式，两个方向不可混说。");
L("    ③ adv 回找**只在指令边界上**进行（从 span 起点正向解码取边界，再逆向找最近一条写 A 的指令）；");
L("       勘误（本批实测踩到）：首版是**逐字节回退**，把 jmp $b139 的操作数字节 $4c 当成 lda #$4c，");
L("       于是 5 条 op 的 adv 被读成 76/未知——**误读不是保守失败，而是伪造出一个常量 adv 让链走歪**；");
L("       改正后 18 条 op 的 adv 与 idiom 文档逐条吻合（[S3]），这条从「风险声明」升级为「已修并核对」。");
L("    ④ 表定界用**下标定义域**（128 项）而不是「看起来像表」；逐项目录再给可派发性，"+
    (S4B.rows.filter((x)=>!x.disp).length)+" 项首字节不可派发 ⇒ 那张表的**有效定义域比寻址定义域小**，但小的那部分要靠动态证明（$0E 真取值范围）。");
L("    ⑤ log→phys 一律按取指指令自身 16KB bank 换算（"+hex5(EMIT)+" → phys "+hex5(TBLPH)+"）；")
L("       记录内的子流字对同样按派发器所在 bank 解释（运行时 bank 若不同，动态层用 cpu.physOf 复核）。");
L("    ⑥ $29:$2A 是多例程复用指针（[S2] 给了域分布）⇒ 本层 [S1] 的「谁有资格装载」是静态清单，");
L("       「这两带里真装载过什么」只有动态总线写钩子能答；**静态清单≠运行清单**。");
L("    ⑦ idiom 差异登记（**不改文件**）：entities.js 家族头注写「$11=己方槽、$12=对方槽」，");
L("       而 "+hex5(EMIT2)+" 的字节是「$0E..$10 ← 属主槽三连、$12 ← 属主槽号」且 op "+hx(W_OPF)+" 写的是 $43,$12（属主槽自己）");
L("       ⇒ 该注释的己方/对方口径与「记录属主」角色不一致（多数 handler 写 $43,$11＝配对槽）。登记待核，不改文件。");
L("    ⑧ 本层零规则落地：不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden/v3 契约/idiom。");
