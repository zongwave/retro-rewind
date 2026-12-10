"use strict";
/* P5b30 改写腿的**两个去向**＋$bf,x 的**装载能力** 静态层（纯取证，零规则落地；
 * 不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden/idiom）。
 *
 * P5b29 把倒计时类的「怎么离开」答到一半：改写腿 ph$0994c（lda $bf,x / sbc #$12 / tay /
 * lda $9963,Y / beq / sta $43,X）在两带进腿 2 次、表值恒 0 被 beq 跳过 ⇒ sta 0 次。
 * 于是留下本批这两个问题：
 *   Q1 表 $9963 的两个**非零**去向（$bf=0x14→0x6f=idx111、$bf=0x16→0x66=idx102）到底是什么状态语义？
 *   Q2 $bf,x 由 13 个站装载，**静态上有没有站能把 $bf,x 写成 0x14 或 0x16**？
 *      （若答案是没有，「带内无样本」就不是观测运气问题，而是装载通道问题——但注意下方两条口径边界）
 * 本层只做静态可判的事；「这两带/任何磁带真出现过什么值」只有动态层（tools/bfscan.js）能答。
 * 纪律：**静态清单≠运行清单**；**候选常量集是上界近似（判「不」才可信）**；
 *      **形态普查按「写指令基址＝$bf」筛 ⇒ 天然看不见变基址别名与间接写**（见 [X1c]）。
 */
const SS=require("./selector_static.js");
const DR=require("./decayreach_static.js");
const P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+n.toString(16).toUpperCase().padStart(4,"0");
const hx=(v)=>"0x"+v.toString(16).padStart(2,"0");
const L=(s="")=>console.log(s);
const NSLOT=7, ABF=0xbf, A3=0x43, A55=0x55, A4A=0x4a, AC7=0xc7, C3C=0x3c, D316=0x0316;
const LEG=0x0994c, LEG_STA=0x09957, TBL=0x9963, TBL_Y0=0x12, TBL_LEN=13;
const RELAY111="state75_relay_9b2f", RELAY102="state66_relay_9970", DEST108="state72_table_9a9e";
const l7=(v)=>v&0x7f, b7=(v)=>(v&0x80)?1:0;
const TBLDOM=(v)=>v>=TBL_Y0&&v<TBL_Y0+TBL_LEN;
/* 表 $9963 的实际字节（逐字节读 ROM，不引用任何文档注记）*/
function tblBytes(){ const out=[]; for(let i=0;i<TBL_LEN;i++) out.push(P[TBL+i]); return out; }
/* 站内 $43,x 写指令（只认 zp,X 形态的 STA 与六种 RMW，其它同址异变量不算）*/
function sites43In(r){ const out=[]; const RMW=new Set([0x16,0x56,0x36,0x76,0xf6,0xd6]);
  for(const [lo,hi] of r.spans){ let p=lo; while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) break;
    if((d.op===0x95||RMW.has(d.op))&&d.zp===A3) out.push({ph:p,txt:d.text,rmw:RMW.has(d.op)}); p+=d.len; } }
  return out; }
/* 站内其它参数数组的写（本批判定的六组：$43/$55/$bf/$0316/$4a/$c7 ＋ $3c 扫描门）*/
const PARAMS=[[A3,"$43,x 路由选择子"],[A55,"$55,x 倒计时"],[ABF,"$bf,x 状态向量"],[D316,"$0316,x 运动距离"],
  [A4A,"$4a,x 家族选择位"],[AC7,"$c7,x 旁观姿态"],[C3C,"$3c,x 槽扫描门"]];
function paramWrites(r){ const out=[];
  for(const [lo,hi] of r.spans){ let p=lo; while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) break;
    const W=new Set([0x85,0x95,0x8d,0x9d]); const RMW=new Set([0x06,0x16,0x56,0x36,0x76,0xf6,0xd6,0x0e,0x1e,0x5e,0x3e,0x7e,0xfe,0xde]);
    if(d.mn==="sta"||d.mn==="stx"||d.mn==="sty"||RMW.has(d.op)){
      const base=(d.md==="a"||d.md==="A"||d.md==="B")?d.abs:d.zp;
      for(const [b,nm] of PARAMS){ if(base===b&&Number.isInteger(b)) out.push({ph:p,arr:nm,txt:d.text,idx:(d.md==="X"||d.md==="A")?"X":(d.md==="Y"||d.md==="B")?"Y":""}); }
      if((d.md==="a"||d.md==="A")&&Number.isInteger(d.abs)&&d.abs>=D316&&d.abs<=D316+6)
        out.push({ph:p,arr:"$0316,x 运动距离",txt:d.text,idx:d.md==="A"?"X":""}); }
    p+=d.len; } }
  return out; }
function jsrsIn(r){ const out=[];
  for(const [lo,hi] of r.spans){ let p=lo; while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) break;
    if(d.mn==="jsr"||d.mn==="jmp"){ const t=d.abs; const own=(t>=0x8000&&t<0xc000)?SS.routineAt(t):null;
      out.push({ph:p,txt:d.text,tgt:hex4(t),own:own?own.name:(t>=0xc000&&t<0xc100?"far 跳表项（$C000 窗）":"未归属")}); }
    p+=d.len; } }
  return out; }
/* bank 正确的 log→phys 换算：取数指令所在 phys 的页基址＋log 的低 13 位。
 * （P5b29 的 DR.tableOf 直接拿 log 址当 phys 用，只对 phys==log 的 bank2 成立；
 *   跨 bank 的同名 log 址是**另一片内存**——本批实测踩到，见 [X1e]。）*/
const bankBaseOf=(ph)=>ph-(ph&0x1FFF);
const physOfLog=(log,host)=>bankBaseOf(host)+(log&0x1FFF);
const ENTRIES=()=>SS.routines.map((r)=>r.entry).filter((e)=>Number.isInteger(e)).sort((x,y)=>x-y);
function nextEntryAfter(ph){ for(const e of ENTRIES()) if(e>ph) return e; return null; }
function spanEndOf(ph){ const r=SS.routineAt(ph); if(!r) return null;
  for(const [lo,hi] of r.spans) if(ph>=lo&&ph<hi) return hi; return null; }
/* ROM 表的**可信定界**＝min(宿主 span 末, 之后第一条已证例程入口)；取不到 ⇒ null（值域待动态）*/
function romTable(ph){ const c=[spanEndOf(ph),nextEntryAfter(ph)].filter((x)=>Number.isInteger(x)&&x>ph);
  if(!cands_ok(c)) return null; const end=Math.min(...c); const out=[];
  for(let i=0;i<end-ph;i++) out.push(P[ph+i]);
  out.bound=hex5(ph)+"-"+hex5(end-1)+"（长度 "+(end-ph)+"，定界依据＝min(宿主 span 末, 下一条已证例程入口)）";
  return out; }
function cands_ok(c){ return c.length>0; }
/* 值集合是否含 0x14/0x16（本批要答的那两个数）*/
const HITS=(vals)=>vals.map((v,i)=>({v,i})).filter((e)=>e.v===0x14||e.v===0x16);
function body(r){ const a=[]; for(const [lo,hi] of r.spans){ let p=lo;
    while(p<hi){ const d=SS.dec(p); if(!(d.len>0)){ a.push({ph:p,text:"(数据段/不可解码)"}); break; }
      a.push({ph:p,text:d.text,op:d.op,mn:d.mn}); p+=d.len; } } return a; }
/* [X3] 谁能把路由送进给定 idx：常量站／表通道（含定界表扫描）／不可判站 */
function routersTo(idxWant){ const res={const:[],table:[],unknown:[]};
  for(const x of DR.SITES43_PROVEN){ const src=x.src, cs=DR.constSetOf(x.ph);
    if(src&&(src.kind==="TABLE_Y"||src.kind==="TABLE_X")){ const tb=DR.tableOf(src.base);
      if(tb){ const hits=[]; tb.forEach((v,i)=>{ if(v!==null&&l7(v)===idxWant) hits.push(hx(v)+"@"+i); });
        res.table.push({ph:x.ph,txt:x.txt,routine:x.routine,src:DR.srcTag(src),hits}); }
      else res.unknown.push({ph:x.ph,txt:x.txt,routine:x.routine,why:"表定界未知⇒值域待动态"});
      continue; }
    if(src&&src.kind==="CONST"){ if(l7(src.val>>>0)===idxWant)
        res.const.push({ph:x.ph,txt:x.txt,routine:x.routine,val:hx(src.val>>>0)}); continue; }
    if(cs&&!cs.other&&cs.vals.some((v)=>l7(v)===idxWant)){ res.const.push({ph:x.ph,txt:x.txt,routine:x.routine,
        val:"候选集{"+cs.vals.map(hx).join(",")+"}"}); continue; }
    if(cs&&cs.other) res.unknown.push({ph:x.ph,txt:x.txt,routine:x.routine,
        why:"候选集含非恒值（lda 非立即／pla／ALU／jsr 之后 A 可为任何东西）"});
    /* 否则候选集是纯常量且不含 ⇒ 判「不」，不进任何清单 */ }
  return res; }
module.exports={TBL,TBL_Y0,TBL_LEN,tblBytes,RELAY111,RELAY102,DEST108,l7,b7,TBLDOM,
  sites43In,paramWrites,jsrsIn,body,routersTo,LEG,LEG_STA};

if(require.main!==module) return;
L("# P5b30 改写腿的两个去向 ＋ $bf,x 装载能力 静态层");
L("# 改写腿 ph$0994c：lda $bf,X / sec / sbc #$12 / tay / lda $9963,Y / beq +5 / sta $43,X / lsr $0316,X / …");
L("");
/* ── [X1] $bf 写站普查与装载能力 ─────────────────────────────────────────── */
const CB=DR.census(ABF), CP=CB.filter((x)=>x.inProven&&x.aligned);
L("## [X1] $bf,x 写站全 ROM 形态普查（形态表同 P5b29：STA/STX/STY 的 zp,zpX,abs,absX,absY ＋ 六种 RMW ＋ 间接）");
L("    形态命中="+CB.length+"  落在已证 spans 且指令边界对齐="+CP.length+"  其余（未归属/未对齐）="+(CB.length-CP.length));
L("    ┌ 站址        指令            归属例程                     单值来源              候选常量集（上界）");
for(const x of CP){ const cs=DR.constSetOf(x.ph);
  L("    │ "+hex5(x.ph)+"  "+x.txt.padEnd(15)+" "+(x.routine||"?").padEnd(27)+" "+DR.srcTag(x.src).padEnd(20)+" "+
    (cs?DR.csTag(cs):"?")); }
L("    └ 逐站判「能不能写 0x14 / 0x16」（候选集是上界：不含＝判不，含未知＝不可判）");
let can14=0,cannot14=0,unk14=0,domHave={},domMiss=[];
for(const x of CP){ const cs=DR.constSetOf(x.ph); const vals=new Set(cs?cs.vals:[]);
  if(x.src&&x.src.kind==="CONST") vals.add(x.src.val>>>0);
  const unknowable=(cs&&cs.other)||(x.src&&(x.src.kind==="OTHER"||x.src.kind==="VAR"||x.src.kind==="TABLE_Y"||x.src.kind==="TABLE_X"||x.src.kind==="FROM_Y"));
  const hit=[0x14,0x16].filter((v)=>vals.has(v));
  if(hit.length) can14++; else if(unknowable) unk14++; else cannot14++;
  for(const v of vals) if(TBLDOM(v)) domHave[hx(v)]=(domHave[hx(v)]||0)+1; }
for(let v=TBL_Y0;v<TBL_Y0+TBL_LEN;v++) if(!domHave[hx(v)]) domMiss.push(hx(v));
L("      候选集里含 0x14 或 0x16 的站="+can14+"；明确不含的站="+cannot14+"；**不可判**（A 来自内存/表/ALU/jsr 之后）的站="+unk14);
L("      表域 [0x12,0x1e] 内**有站能装**的值="+JSON.stringify(Object.keys(domHave).sort())+
  "（站数 "+JSON.stringify(domHave)+"）");
L("      表域内**没有任何已证站能装**的值="+JSON.stringify(domMiss)+"  ← 其中 0x14 与 0x16 正是表里两个非零项");
L("      ⇒ 表可达 ≠ 非零项可达：**装载通道侧**目前没有通往 0x14/0x16 的已知站。");
L("");
/* ── [X1b] 两条不可判站的**通道解构**（把「A 来自哪」查到 ROM 字节级） ──────────
 * [X1] 的候选常量集对这两站判不出值域（一个 lda abs,Y 表定界未知、一个 lda 自 RAM 数组）。
 * 本层顺着取数指令再走一跳，把通道结构钉死；结构判据**只放宽不收紧**：
 * 它给出「能不能写出某个值」的**可能性**，给出「可」是可用的，给出「不」仍需动态复核。*/
const CHK=(ph,wantMn,wantTxt)=>{ const d=SS.dec(ph);
  return (d.len>0&&d.mn===wantMn&&(!wantTxt||d.text.replace(/\s+/g," ")===wantTxt))
    ? "  " : "  ⚠字节核对不符 "; };
const CLS_TABLE_LOG=0xb364, CLS_LDA=0x13327, CLS_STA=0x1332c;
const SPA_LDA=0x19342, SPA_STA=0x19345, SPA_TAY=0x19348, SPA_ROSTER_LOG=0x851c, SPA_ROSTER_LDA=0x19349;
const CLS_PH=physOfLog(CLS_TABLE_LOG,CLS_LDA), SPA_PH=physOfLog(SPA_ROSTER_LOG,SPA_ROSTER_LDA);
const clsT=romTable(CLS_PH), rosT=romTable(SPA_PH);
L("## [X1b] 两条不可判 $bf 站的通道解构（顺取数指令再走一跳；表址按**该指令自身 bank** 换算）");
L("    ### 通道 A：slot_classify_b2dd 的类别表腿（站点 ph$1332c sta $00bf,Y）");
L("      字节核对："+CHK(0x132f3,"lsr").trim()+" ph$132f3 起四条 `lsr a`（把 $6a,x&$70 缩成类别号）"
  +CHK(0x1331b,"dec","dec $1a")+" ph$1331b `dec $1a`"+CHK(CLS_LDA,"lda","lda $b364,Y")+" ph$"+CLS_LDA.toString(16)+" `lda $b364,Y`");
L("      索引来源：`lda $6a,X / and #$70` >>4 ⇒ 类别 cat∈{1..7}；`cmp #$3 beq`／`cmp #$5 beq` **两条早退**");
L("                  ；再 `dec $1a` ⇒ Y = cat−1 ⇒ 实际可达索引 = {0,1,3,5}（cat 1/2/4/6）");
if(clsT){ L("      表 phys "+clsT.bound);
  L("      表内容（索引→值）= "+clsT.map((v,i)=>i+"→"+hx(v)).join("  "));
  const reach=[0,1,3,5].map((i)=>({i,v:clsT[i]}));
  L("      可达类别给出的 $bf 值集 = {"+reach.map((e)=>hx(e.v)+"(cat"+(e.i+1)+")").join(",")+"}"+
    " ；索引 2/4（cat 3/5 早退）对应 "+hx(clsT[2])+"/"+hx(clsT[4])+" 走不到");
  const hh=HITS(clsT).filter((e)=>[0,1,3,5].includes(e.i));
  L("      ⇒ **该通道能写出 0x14/0x16**："+(hh.length?hh.map((e)=>"索引"+e.i+"="+hx(e.v)).join("、"):"无")); }
else L("      ⚠ 表定界取不到 ⇒ 值域待动态");
L("      同一例程在同一条腿上还写：$0448,x=#$80|(cat−1)、$3c,y=#$82、**$43,y=#$7f**、$044a,y|=#$20、$044c,x|=#$80");
L("        （y＝从槽 4 起找到的第一个 $3c 高位为 0 的槽；y>6 ⇒ rts ⇒ 只可能落在槽 4/5/6）");
L("    ### 通道 B：slot_stream_spawn_92f7 的流程序字节腿（站点 ph$19345 sta $00bf,Y）");
L("      字节核对："+CHK(0x19321,"lda","lda ($2b),Y").trim()+" ph$19321 `lda ($2b),Y`"+CHK(0x1932e,"sta","sta $0448,X")+
  " ph$1932e `sta $0448,X`"+CHK(SPA_LDA,"lda","lda $0448,X")+" ph$"+SPA_LDA.toString(16)+" `lda $0448,X`"+
  CHK(SPA_ROSTER_LDA,"lda","lda $851c,Y")+" ph$"+SPA_ROSTER_LDA.toString(16)+" `lda $851c,Y`");
L("      值来源＝**流程序字节**：`lda ($2b),Y` 取一个字节 → 非零则 `sta $0448,X` → `lda $0448,X / sta $00bf,Y`");
L("      ⇒ 静态上无界（$2b:$2C 由 state_transition_a370 从 $A390 表装载，随状态而变），值域只有动态能答。");
if(rosT){ const nz=[]; rosT.forEach((v,i)=>{ if(v!==0) nz.push(hx(i)+"→"+hx(v)); });
  L("      但紧接的一句用刚写入的 $bf 当索引查花名册表 phys "+rosT.bound);
  L("        非零项（$bf→表值）= "+nz.join("  ")+"  ⇒ **ROM 承认合法的 $bf 取值恰是 {"+nz.map((x)=>x.split("→")[0]).join(",")+"}**");
  const hh2=[0x14,0x16].filter((k)=>rosT[k]!==undefined&&rosT[k]!==0);
  L("        以 0x14/0x16 为**下标**查该表 = "+hh2.map((k)=>hx(k)+"→"+hx(rosT[k])).join("、")+
    "（两项都非零 ⇒ 花名册把这两个值当作合法 $bf 登记）"); }
else L("      ⚠ 花名册表定界取不到 ⇒ 待动态");
L("      同一条腿还写：$3c,y=#$82、$4a,y=#$20、**$43,y=#$7f**、$044c,x|=#$80、$0448,x=花名册表值|$80");
L("");
L("## [X1c] 通道解构后的 Q2 答案（**推翻 [X1] 初判**）");
L("    [X1] 按「候选常量集不含 ⇒ 判不」给过一条负面结论：表域非零值 0x14/0x16 无站能装。");
L("    解构后：通道 A 的类别表**直接含 0x14（cat 2）与 0x16（cat 4）**，通道 B 的流程序字节腿");
L("    经花名册表承认 0x14/0x15/0x16/0x17/0x1a 五个合法值 ⇒ **静态上 0x14/0x16 有装载通道**，");
L("    P5b29 带内观测到的 $bf=0x17 正是这两条通道的公共值（动态写手＝通道 B 的 ph$19345，见正文）。");
L("    并且两条通道都把 $43,y 写成 **#$7f**（不是倒计时类），所以「装载 0x14/0x16」与");
L("    「走改写腿」不是一回事：**改写腿要求槽先落进 96–101**；而 idx111 的 $bf==$16 快路径");
L("    只要求 $43,x 的 l7=111 且 bit7=0 ＋ $bf,x==$16，**不需要改写腿**。");
L("");
L("## [X1d] 量具／口径勘误（本批新踩与复现）");
L("    ① **P5b29 的 DR.tableOf 只在 phys==log 的 bank2 成立**：它拿 log 址直接当 phys 下标。");
L("       本批差点读错两处——log$B364 在 bank2 落在 `abs_delta_vs_four` 的**代码字节**（读出来是 opcode），");
L("       log$851C 在 bank2 落在 `anim_tag_848d` 体内；正确的表在取数指令自身 bank 的 phys ph$"+
  CLS_PH.toString(16)+"／ph$"+SPA_PH.toString(16)+"。⇒ 表定界与值域必须先做 bank 换算。");
L("    ② `census` 的形态筛按「写指令自身基址＝$bf」⇒ 变基址别名写看不见。动态实测到 ph$1d7fb");
L("       `sta $0,X`（X=$bf 时 EA 落窗口）、ph$19049 `sta $c1,X`、ph$195f2 `sta $c0` 等同址异变量；");
L("       ⇒ 本层 13 站是**资格清单**，不是穷尽清单（值域判据一律以动态地址窗口钩为准）。");
L("    ③ `srcOf` 把 **RAM 数组**（$0448,x）也标成 TABLE_X[定界未知]：ROM 表与 RAM 数组不是一回事，");
L("       前者可枚举值域、后者不可 ⇒ 报告里分开写，不共用「表值域」口径。");
L("");
/* ── [X2] 表 $9963 实际字节 ─────────────────────────────────────────────── */
const TB=tblBytes();
L("## [X2] 改写腿的表 $9963（逐字节读 ROM，长度定界 ph$09963–ph$0996f＝13 项 ⇔ $bf∈[0x12,0x1e]）");
L("    "+TB.map((v,i)=>hex4(TBL_Y0+i)+"→"+hx(v)).join("  "));
const nz=TB.map((v,i)=>({i,v,bf:TBL_Y0+i})).filter((e)=>e.v!==0);
L("    非零项="+nz.length+"  "+nz.map((e)=>"$bf="+hx(e.bf)+"→"+hx(e.v)+"(l7="+l7(e.v)+"=idx"+l7(e.v)+
  " "+(l7(e.v)===111?RELAY111:l7(e.v)===102?RELAY102:"?")+")").join(" ；"));
L("    登记一条与 idiom 注记的差异（**本批不动 idiom，只登记**）：idiom/statesvc.js 的");
L("    state60_65_countdown_9933 注记写作「13B=00 00 6f 00+00×9」，实字节第 4 项（$bf=0x16）＝0x66，不是 00。");
L("    P5b29 已按实字节给出两项非零；本批逐字节复核一致。");
L("");
/* ── [X3] 谁能把路由送进 idx111 / idx102 ────────────────────────────────── */
L("## [X3] 谁能把路由送进两个去向 idx（已证对齐的 $43,x 写站共 "+DR.SITES43_PROVEN.length+" 条）");
for(const want of [111,102]){ const r=routersTo(want);
  L("    idx"+want+"（"+(want===111?RELAY111:RELAY102)+"）：常量/候选站="+r.const.length+
    "  表通道="+r.table.length+"  不可判站="+r.unknown.length);
  const hitT=r.table.filter((t)=>t.hits.length), missT=r.table.filter((t)=>!t.hits.length);
  L("      含该 idx 的表通道="+hitT.length+" 不含的表通道="+missT.length+"（"+missT.map((t)=>hex5(t.ph)+" "+t.src).join("、")+"）");
  for(const t of hitT) L("      表通道 "+hex5(t.ph)+" "+t.txt+" "+t.routine+"  "+t.src+" 命中 "+t.hits.join(","));
  for(const c of r.const) L("      常量站 "+hex5(c.ph)+" "+c.txt+" "+c.routine+"  "+c.val);
  L("      不可判站="+r.unknown.length+"/"+DR.SITES43_PROVEN.length+"（A 来自内存／RAM 数组／ALU／jsr 之后）"); }
L("    ⇒ 「常量站能送」= 0；**ROM 常量表里通往 111/102 的只有改写腿那张 $9963**。");
L("      但"+'「不可判站」'+">0 ⇒ 静态不能把「改写腿是唯一通道」判死——本批动态正好抓到一条不走改写腿的 idx111 入口，见证据正文 §5（tape_advL4 f10992→f10995：改写腿入口 0 次而 idx111 入口 1 次）。");
L("");
/* ── [X4] 两个去向的体内结构与动作 ─────────────────────────────────────── */
L("## [X4] 两个去向的体内反汇编 ＋ 参数动作表（运动尾 kind 与再路由能力）");
for(const nm of [RELAY111,RELAY102]){ const r=SS.routineByName.get(nm); const tail=SS.motionTailOf(l7(nm===RELAY111?0x6f:0x66));
  L("### "+nm+"  entry="+hex5(r.entry)+"  spans="+r.spans.map(([a,b])=>hex5(a)+"-"+hex5(b)).join(","));
  L("    运动尾 kind="+tail.kind+(tail.hops&&tail.hops.length?"  hops="+tail.hops.join(" | "):"（体内不含运动内核调用）"));
  for(const b of body(r)) L("      "+hex5(b.ph)+"  "+b.text);
  const pw=paramWrites(r); L("    站内参数写="+(pw.length?pw.map((x)=>hex5(x.ph)+" "+x.arr+"（"+x.txt+"）").join(" ；"):"无"));
  L("    站内 $43,x 写（判「会不会再改路由」）="+(sites43In(r).length?sites43In(r).map((x)=>hex5(x.ph)+" "+x.txt).join(" ；"):"无"));
  const js=jsrsIn(r); L("    站内调用="+(js.length?js.map((x)=>hex5(x.ph)+" "+x.txt+"→"+x.own).join(" ；"):"无"));
  L(""); }
/* 被调例程的参数动作 */
L("### 被调例程的参数动作（两去向共同的下半段）");
for(const nm of ["slot_reset_deactivate_a026","state_transition_a370","slot_stream_countdown_9f98","flag_mirror_clamp"]){
  const r=SS.routineByName.get(nm); if(!r){ L("    "+nm+"＝未登记例程"); continue; }
  const pw=paramWrites(r);
  L("    "+nm+"  entry="+hex5(r.entry)+"  参数写="+(pw.length?pw.map((x)=>x.txt).join(" ；"):"无（只查七组参数数组）")); }
L("    far_jump_bank5_c006＝$C000 跳表项（JMP $FC20→bank5 远包装）。idiom 注记把它按 A 的值称“音效编号”，");
L("    本批**不采用**该语义（未在本批取证范围内），只记「A 作参数、经 $C006 远跳表转出」。");
L("");
/* ── [X5] 互斥性 ─────────────────────────────────────────────────────────── */
L("## [X5] 表装载值与 relay 自检值**互斥**（静态）");
L("    表给 $bf=0x14→idx111、$bf=0x16→idx102；而 idx111 体内只认 $bf,x==$16。");
L("    改写腿写入的 0x6f 是**非负数**（bit7=0）⇒ 下一圈进 idx111 时 guard `bmi` 不跳 ⇒ 走到 $bf 比较；");
L("    但此刻 $bf 仍是 0x14（就是它把路由送进来的）⇒ 比较不成立 ⇒ 走 jsr $a026＋$C006(#$22)＋$A370(#$34) 那条腿。");
L("    ⇒ **仅靠改写腿自身装载时，idx111 的 $bf==0x16 快路径（$43,x=#$6c 早退）走不到**：");
L("      要么 $bf 在「腿写入」与「下一圈路由」之间被改写，要么 $43,x=0x6f 由别的通道装载；");
L("      而 [X3] 表明别的通道目前只剩那 27 条含非恒值的站 ⇒ 静态不能判死，只有动态能判。");
L("    对照：idx102 体内**不读 $bf**，无此互斥问题。");
L("");
L("## [X6] idx111 快路径的目的地 idx108（唯一能把两个去向接回运动内核的静态边）");
{ const r=SS.routineByName.get(DEST108); const t=SS.motionTailOf(108);
  L("    "+DEST108+"  entry="+hex5(r.entry)+"  运动尾 kind="+t.kind+"  hops="+t.hops.join(" | "));
  L("    ⇒ 静态链：改写腿 sta $43,X=#$6f →（下一圈）idx111 guard 非负 ∧ $bf,x==$16 → $43,x=#$6c");
  L("       →（再下一圈）idx108 经 hops 抵达运动内核 $9E38。这条边**同时要求** $43=0x6f 与 $bf=0x16，");
  L("       即 P5b29 的「装载选择子」与「装载状态向量」两条独立通道要在同一槽上碰头。"); }
L("");
L("## [X7] 静态层的答案与仍未闭合项");
L("    Q1（两去向的状态语义）＝**换态中继**：两者都是 TBL-$80CA 的 handler，体形是");
L("       guard($43,x bmi) →（可选装载）→ jsr $A026（park 选择子＋清 $55,x/$5c,x/$031d,x/$0335,x、$032d,x=$ff）");
L("       → A=#$34 / #$30 jsr $A370 换态（$A370＝A<<2 查 $A390 装流程序基址与计时表）→ 条件清 $3c,x（槽解除）");
L("       →（可选）经 $C006 远跳表带一个编号。两者运动尾都是 none ⇒ 改写腿的两个去向本身**不产生运动**；");
L("       唯一接回运动的静态边是 idx111 的 $bf==0x16 快路径 → idx108（kind=tail9）。");
L("    Q2（$bf 能不能被写成 0x14/0x16）＝13 条已证站里**没有任何一条的候选常量集含 0x14/0x16**，");
L("       但其中 "+unk14+" 条属「A 来自内存/表/ALU」不可判，且形态普查看不见别名/间接写 ⇒");
L("       **静态答不圆满，必须靠动态值域普查**（tools/bfscan.js，全磁带）。");
