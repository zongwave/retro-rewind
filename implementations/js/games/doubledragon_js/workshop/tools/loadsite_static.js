"use strict";
/* P5b33 装载站的**触发条件** 静态层（纯取证，零规则落地；不命名 R-MOVE-2、不连 Game::tick()、
 * 不改 Rust、不动 golden／v3 契约／idiom）。
 *
 * P5b32 的未闭合项＝「装载站的触发条件」（21 盘 1,285,700 帧里 5,018 次装载只有 6 次命中含
 * op 0x0F 的下标）。本层不猜，只把三件事的静态边界摊开：
 *   [E1] 装载臂本体（ph$0adc6 dual_slot_emit_stage）逐指令：臂由什么选、装的是谁的什么值。
 *   [E2] 谁能进这个例程（全 PRG 字面 jsr/jmp 落点普查）＝触发条件的**上游边界**；
 *        逐站按**站点自身 16KB bank 窗**换算并用字节比对判真伪（P5b9 的 phys$081CA／
 *        phys$181CA 教训：逻辑址相同≠同一份代码）。
 *   [E3] 唯一真入口所在的扫描环（object_scan_driver）全体逐指令：六道关卡＋槽对循环定义域。
 *   [E4]/[E5] $05（臂资格位）与 $19/$1a（槽对）在**已证例程内**的写站普查＋值来源回找。
 * 纪律：**静态清单≠运行清单**（本节只给候选与定义域，命中与否归动态层）；每条断言打印比对字节
 *      （P5b32 勘误：只打对勾叉无法区分「不匹配」与「没读到」）；`jmp (abs)`（0x6c）的操作数是
 *      **指针所在地址**而不是跳转目标，不算落点（本层首版把它当落点，见 [E2] 勘误行）。
 * 用法: node tools/loadsite_static.js */
const SS=require("./selector_static.js");
const SP=require("./streamptr_static.js");
const P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hx=(v)=>"0x"+v.toString(16).padStart(2,"0");
const L=(s="")=>console.log(s);
const bytes=(ph,n)=>{ const o=[]; for(let i=0;i<n;i++) o.push(P[ph+i].toString(16).padStart(2,"0")); return o.join(" "); };
const EMIT2=SP.EMIT2, EMIT=SP.EMIT, ARM1=0x0adee, ARM2=0x0ae0b, SPAN_LO=0x0adc6, SPAN_HI=0x0ae20;
const CALL=0x0ad78;
const body=(lo,hi,mark)=>{ const out=[];
  for(let p=lo;p<hi;){ const d=SS.dec(p); if(!(d.len>0)){ L("    "+hex5(p)+"  (不可解码/数据段)  "+bytes(p,4)); break; }
    L("    "+hex5(p)+"  "+(d.bytes||bytes(p,d.len)).padEnd(9)+"  "+d.text+((mark&&mark(d,p))||""));
    p+=d.len; } return out; };
const eq=(label,ph,pat)=>{ const got=bytes(ph,pat.trim().split(/\s+/).length);   /* 期望串按"字节数"取，不是字符串长度 */
  L("      "+(got===pat?"✓":"✗")+" "+label+"  "+hex5(ph)+" 期望["+pat+"] 实读["+got+"]");
  return got===pat; };
/* ══════════════════════════════════════════════════════════════════════════ [E1] */
L("# P5b33 装载站触发条件——静态层（装载臂 ph$0adc6 的臂选择／入口边界／上游扫描环／参数写站）");
L("# 口径：phys 址＝ph$xxxxx；逻辑址＝$xxxx；bank＝phys>>13（8KB 槽）；已证例程归属取交付层 idiom spans。");
L("");
L("## [E1] 装载臂本体逐指令（"+hex5(SPAN_LO)+"–"+hex5(SPAN_HI)+" dual_slot_emit_stage，span 闭区间 ["+hex5(SPAN_LO)+","+hex5(EMIT)+"）");
body(SPAN_LO,EMIT,(d,ph)=>{
  if(ph===SPAN_LO) return "   ⟨入口：X←$19⟩";
  if(ph===0x0ade6) return "   ⟨臂选择：读 $05⟩";
  if(ph===ARM1) return "   ⟨arm1 装载：sta $0e⟩";
  if(ph===0x0ae00) return "   ⟨arm1 → jsr 装载站 "+hex5(EMIT)+"⟩";
  if(ph===ARM2) return "   ⟨arm2 装载：sta $0e⟩";
  if(ph===0x0ae1d) return "   ⟨arm2 → jsr 装载站 "+hex5(EMIT)+"⟩";
  const z=d.zp;
  if(d.mn==="sta"&&z===0x23) return "   ← 缓存 $43[$19 槽]";
  if(d.mn==="sta"&&(z===0x24||z===0x25)) return "   ← 缓存该槽 $0063/$030F";
  if(d.mn==="sta"&&(z===0x26||z===0x27||z===0x28)) return "   ← 缓存 $1a 槽三连";
  if(d.mn==="sta"&&(z===0x11||z===0x12)) return "   ← 配对槽号／属主槽号";
  if(d.mn==="sta"&&z===0x0f) return "   ← $0f/$10＝随记录带走的两个参数";
  if(d.mn==="sta"&&z===0x10) return "   ← （$030F,x＝角度，与运动层衔接）";
  return ""; });
L("    结构断言（臂选择与两臂交叉；逐条打印实读字节）：");
let ok=0,all=0;
const T=(l,ph,pat)=>{ all++; if(eq(l,ph,pat)) ok++; };
T("入口 ldx $19",SPAN_LO,"a6 19");
T("入口 lda $43,X（zp,X 形态）",0x0adc8,"b5 43");
T("arm1 门 lda $05",0x0ade6,"a5 05");
T("arm1 门 and #$02",0x0ade8,"29 02");
T("arm1 门 beq 跳过",0x0adea,"f0 17");
T("arm1 取 $26（＝$1a 槽的 $43 快照）",0x0adec,"a5 26");
T("arm1 sta $0e",ARM1,"85 0e");
T("arm1 lda $19",0x0adf8,"a5 19");
T("arm1 sta $11（配对槽←$19）",0x0adfa,"85 11");
T("arm1 lda $1a",0x0adfc,"a5 1a");
T("arm1 sta $12（属主槽←$1a）",0x0adfe,"85 12");
T("arm1 jsr "+hex5(EMIT),0x0ae00,"20 21 ae");
T("arm2 门 lda $05",0x0ae03,"a5 05");
T("arm2 门 and #$04",0x0ae05,"29 04");
T("arm2 门 beq 跳过",0x0ae07,"f0 17");
T("arm2 取 $23（＝$19 槽的 $43 快照）",0x0ae09,"a5 23");
T("arm2 sta $0e",ARM2,"85 0e");
T("arm2 lda $1a",0x0ae15,"a5 1a");
T("arm2 sta $11（配对槽←$1a）",0x0ae17,"85 11");
T("arm2 lda $19",0x0ae19,"a5 19");
T("arm2 sta $12（属主槽←$19）",0x0ae1b,"85 12");
T("arm2 jsr "+hex5(EMIT),0x0ae1d,"20 21 ae");
L("      断言合计 "+ok+"/"+all+" 通过。");
L("    ⇒ 三条静态结论（不需要动态就能立，因为它们是字节本身）：");
L("      ① **臂选择＝$05 的 bit1／bit2**：and #$02 / and #$04 两个门，各带一条 beq 跳过；两位置位＝两臂都跑（双装载）。");
L("      ② **两臂交叉**：arm1 装的是 **$1a 槽**的三连（$26/$27/$28→$0e/$0f/$10，$12←$1a＝属主、$11←$19＝配对），");
L("         arm2 装的是 **$19 槽**的三连（$23/$24/$25→$0e/$0f/$10，$12←$19、$11←$1a）⇒ 属主槽不是固定的一方。");
L("      ③ **装载下标＝入口时刻缓存的属主槽 $43**（lda $43,X/sta $23 或 sta $26，两臂各自缓存一次）");
L("         ⇒ 表下标＝属主槽选择子本身；arm1 跑完一整条记录（含解释器改写 $43）之后 arm2 仍用**自己的缓存**，");
L("            这就是 P5b33 分析层 [H3] 那批 snapshot≠当下 $43 的静态解释（快照语义，不是量具故障）。");
L("      附带登记（不解释）：随槽三连还装 $0063,x→$0f 与 $030F,x→$10，$030F 正是运动层的角度参数（R-MOVE-2 参数生命周期衔接点）。");
/* ══════════════════════════════════════════════════════════════════════════ [E2] */
L("");
L("## [E2] 谁能进装载臂（全 PRG 字面 jsr/jmp 落点普查 ＋ 逐站 bank 窗真伪核对）");
L("    判据：站点自身的 16KB bank 窗把目标逻辑址换算成 phys（l2p），再比对该 phys 处 6 字节与 "+hex5(SPAN_LO)+" 处 6 字节；");
L("          字节不同＝那是一条**打到别的代码**的站（逻辑址同、物理内容异），不能算装载臂入口。");
{ const sameBytes=(a,b,n)=>{ for(let k=0;k<n;k++) if(P[a+k]!==P[b+k]) return false; return true; };
  const hits=[];
  for(let i=0;i+2<P.length;i++){ const op=P[i];
    if(op!==0x20&&op!==0x4c) continue;              /* 0x6c 是 jmp (abs)：操作数是**指针地址**，不算落点 */
    const t=P[i+1]|(P[i+2]<<8); if(t<SPAN_LO||t>=EMIT) continue;   /* 逻辑址落在装载臂 span 内的字面站 */
    const own=SP.l2p(t,i);                            /* 正确口径：站点自身 bank 窗 */
    const naive=SP.l2p(t,SPAN_LO);                    /* 错误口径：一律按装载臂所在 bank 换算 */
    hits.push({i,kind:op===0x20?"jsr":"jmp",t,own,naive,
      real:(own>=SPAN_LO&&own<EMIT&&sameBytes(own,SPAN_LO,6))}); }
  const real=hits.filter((h)=>h.real), fake=hits.filter((h)=>!h.real);
  L("    字面站（jsr/jmp 目标逻辑址 ∈ [$adc6,$ae20]）合计 "+hits.length+" 处，逐站两种口径并列：");
  for(const h of hits){ const r=SS.routineAt(h.i);
    L("    "+hex5(h.i)+"  "+h.kind+" $"+h.t.toString(16).padStart(4,"0")+"  字节["+bytes(h.i,3)+"]  bank"+(h.i>>13)+
      "  站点归属="+((r&&r.name)||"(无主/数据)"));
    L("        本站窗→"+hex5(h.own)+" 该处 6 字节["+bytes(h.own,6)+"] 装载臂首 6 字节["+bytes(SPAN_LO,6)+"]  ⇒ "+
      (sameBytes(h.own,SPAN_LO,6)?"**同一份代码＝真入口**":"别的代码（"+((SS.routineAt(h.own)||{}).name||"无主/数据")+"）"));
    if(!h.real) L("        若误按装载臂 bank 窗换算会得到 "+hex5(h.naive)+"（"+((SS.routineAt(h.naive)||{}).name||"无主")+
      "）＝**假入口**，与 P5b9 的 phys$081CA／phys$181CA 同一类坑"); }
  L("    ⇒ **真入口只有 "+real.length+" 处**："+real.map((h)=>hex5(h.i)+"("+((SS.routineAt(h.i)||{}).name)+")").join(" ")+
    "；假阳性 "+fake.length+" 处（跨 bank 同逻辑址，已按字节否证）。");
  L("    ⇒ 全 PRG **没有** jmp／落点式进法 ⇒ 装载臂只能被 jsr 调用，且调用站唯一 ⇒ 触发条件的上游边界＝"+hex5(CALL)+" 所在的扫描环 [E3]。");
  L("    勘误登记（本层首版踩坑两条）：① 0x6c 是 **jmp (abs)**，其操作数是**存放跳转目标的地址**而不是目标本身；");
  L("      首版把 ph$1597e／ph$159b2／ph$16fb8 三处 `6c 06 ae` 记成『jmp 到 $ae06』⇒ 假落点三条，已按操作码语义剔除。");
  L("      ② 首版只列本站窗为真的站，把假阳性**静默丢掉**，读者看不到跨 bank 那批站点；已改成两口径并列打印。"); }
L("      （旁证：全 PRG 字面 `20 c6 ad` 命中 "+[...Array(P.length-2).keys()].filter((i)=>P[i]===0x20&&P[i+1]===0xc6&&P[i+2]===0xad).length+" 处，逐处见上表；"+
  "字面 `4c c6 ad`（jmp $adc6）命中 "+[...Array(P.length-2).keys()].filter((i)=>P[i]===0x4c&&P[i+1]===0xc6&&P[i+2]===0xad).length+" 处）");
/* ══════════════════════════════════════════════════════════════════════════ [E3] */
L("");
L("## [E3] 唯一入口所在的扫描环 object_scan_driver（六道关卡＋槽对循环＝触发条件的真正闸门）");
{ const r=SS.routineByName.get("object_scan_driver");
  const [lo,hi]=r.spans[0];
  L("    span＝["+hex5(lo)+","+hex5(hi)+"]，逐指令：");
  body(lo,hi,(d,ph)=>{
    if(ph===CALL) return "   ★⟨装载臂唯一入口⟩";
    if(d.mn==="jsr"){ const t=P[ph+1]|(P[ph+2]<<8); const sub=SS.routineAt(SP.l2p(t,ph));
      return "   → "+((sub&&sub.name)||"(未证)")+"  "+(((sub&&sub.doc)||"").replace(/\n/g," ").slice(0,74)); }
    if(d.mn==="bit") return "   ← bit $0034（与 bvs 配成一道门）";
    if(ph===0x0ad4c||ph===0x0ad4f) return "   ← $ad93 表：两槽同类才继续（pair_class 表）";
    if(ph===0x0ad7d) return "   ← 装载后看 $43[$19]，bpl＝没 park 就跳出内层循环";
    return ""; });
  L("    循环结构（逐字节）：");
  for(const [ph,why] of [[0x0ad20,"lda #$00 / sta $19 ⇒ 外层 $19 从 0 起"],
    [0x0ad28,"inx（紧跟 ldx $19）⇒ 内层 $1a 从 $19+1 起 ⇒ 只扫**上三角**槽对"],
    [0x0ad86,"cmp #$08 ⇒ 内层 $1a<8"],[0x0ad8e,"cmp #$04 ⇒ 外层 $19<4"]])
    { const dd=SS.dec(ph);
      L("      "+hex5(ph)+"  字节["+(dd.bytes||bytes(ph,dd.len))+"]  "+dd.text+"   "+why);   /* 按指令长度取字节，1 字节指令不吞下一条 */ }
  L("    ⇒ 槽对定义域＝{(a,b): 0≤a<4, a<b<8}＝"+(7+6+5+4)+" 对／次调用；$19/$1a 是**槽号**而不是下标。");
  L("    ⇒ 走到装载入口之前必须全过六道关卡（任一 bcs/beq 命中就整对跳过）：");
  for(const [ph,label] of [[0x0ad58,"jsr $b394（第二次，X=$1b=$1a）"],[0x0ad5d,"jsr $b35a"],
    [0x0ad66,"jsr $b3d8 pair_table_ptr_gate"],[0x0ad6b,"jsr $b14b hit_target_gate_b14b"],
    [0x0ad70,"jsr $ad9b slot_presence_mask_apply（无 bcs，副作用）"],[0x0ad73,"jsr $b210 obj_state_gate_b210（最后一道）"]])
    { const t=P[ph+1]|(P[ph+2]<<8); const sub=SS.routineAt(SP.l2p(t,ph));
      L("      "+hex5(ph)+"  字节["+bytes(ph,3)+"]  "+label+"  → "+((sub&&sub.name)||"(未证)")); }
  L("    ⇒ 装载稀少的第一层解释在**这里**：绝大多数槽对被前六道关卡拦掉，根本走不到 "+hex5(CALL)+"。"); }
/* ══════════════════════════════════════════════════════════════════════════ [E4]/[E5] */
L("");
L("## [E4] $05（臂资格位）写站普查＝已证例程内 STA／RMW（zp 与 abs$00xx 两种形态）");
const STORE={0x85:["STA","z",2],0x8d:["STA","a",3]};
const RMW={0xe6:["INC","z",2],0xee:["INC","a",3],0xc6:["DEC","z",2],0xce:["DEC","a",3],
  0x06:["ASL","z",2],0x26:["ROL","z",2],0x46:["LSR","z",2],0x66:["ROR","z",2]};
const IDX={0x95:["STA","zX",2,"X"],0x9d:["STA","aX",3,"X"],0x99:["STA","aY",3,"Y"],0x94:["STY","zX",2,"Y"],
  0x96:["STX","zY",2,"Y"],0x16:["ASL","zX",2,"X"],0x36:["ROL","zX",2,"X"],0x56:["LSR","zX",2,"X"],
  0x76:["ROR","zX",2,"X"],0xd6:["DEC","zX",2,"X"],0xf6:["INC","zX",2,"X"]};
function feeder(r,site){ let out=null;
  const lo=r.spans.reduce((a,b)=>Math.min(a,b[0]),0x7fffffff);
  for(let p=lo;p<site;){ const d=SS.dec(p); if(!(d.len>0)) break;
    if(["lda","ora","and","eor","adc","sbc","asl","lsr","rol","ror","inc","dec","pla","tax","txa","tay","tya"].includes(d.mn))
      out={ph:p,text:d.text,md:d.md,imm:(d.md==="c"||d.md==="i")?P[p+1]:null};
    p+=d.len; }
  return out; }
{ const rows=[],idxRows=[];
  for(const r of SS.routines) for(const [lo,hi] of r.spans) for(let i=lo;i<Math.min(hi,P.length-3);i++){
    for(const tbl of [STORE,RMW]){ const w=tbl[P[i]]; if(!w) continue; const [mn,md,len]=w;
      const imm=P[i+1]|(len===3?(P[i+2]<<8):0);
      if(md==="a"&&((imm>>8)&0xff)!==0x00) continue;
      if((imm&0xff)!==0x05) continue;
      const f=feeder(r,i);
      rows.push({ph:i,txt:mn+" $05",own:r.name,feed:f,imm:f&&f.imm!==null?f.imm:null}); }
    for(const t of Object.keys(IDX).map(Number)){ const w=IDX[t]; if(P[i]!==t) continue;
      const [mn,md,len,ix]=w; const imm=P[i+1]|(len===3?(P[i+2]<<8):0);
      if(md==="aX"||md==="aY"){ if(((imm>>8)&0xff)!==0x00) continue; }
      if((imm&0xff)!==0x05) continue;
      idxRows.push({ph:i,txt:mn+" $"+(md==="a"||md==="aX"||md==="aY"?imm.toString(16):imm.toString(16).padStart(2,"0"))+","+ix,own:r.name}); } }
  for(const x of rows){ const f=x.feed;
    const bitable=x.imm!==null?((x.imm&6)?"bit1/bit2 相关":"只写低位"):"";
    L("    "+hex5(x.ph)+"  字节["+bytes(x.ph,2)+"]  "+x.txt.padEnd(8)+"  ["+x.own+"]"+
      "   值来源="+((f&&f.text)||"?")+((f&&f.ph!==undefined)?("  @"+hex5(f.ph)):"")+"  "+bitable);
    if(f&&(f.md==="c"||f.md==="i")) L("        （立即数＝"+hx(f.imm)+" ⇒ 该站写入的位集合＝bit0:"+((f.imm&1)?1:0)+
      " bit1:"+((f.imm&2)?1:0)+" bit2:"+((f.imm&4)?1:0)+"）"); }
  L("    ⇒ 已证例程内 $05 的直写/RMW 站合计 "+rows.length+" 条；变址形态（目标随 X/Y 动）另有 "+idxRows.length+" 条：");
  for(const x of idxRows) L("      "+hex5(x.ph)+"  字节["+bytes(x.ph,3)+"]  "+x.txt+"  ["+x.own+"]  [变址⇒需运行时 X/Y]");
  L("    ⇒ 只有 **proximity_hit_detect** 两站写 bit1/bit2（"+hx(2)+"|pre 与 "+hx(4)+"|pre）；bit0 由 obj_state_gate_b210 置；");
  L("      obj_state_gate_b210 入口 "+hex5(0x0b212)+" 又把 $05 整字节清零 ⇒ bit1/bit2 是**本次门判定内置起**的短命标志，");
  L("      不是跨帧状态。谁调 proximity_hit_detect、判的是什么条件＝本批未闭合（动态层 [W5] 给现场与栈顶）。");
  L("    边界：经 ($29),Y／($29) 一类**间接**写入不可静态枚举；未证 spans 之外（数据区巧合字节）不计入 ⇒ 本表是**有界下界**。"); }
L("");
L("## [E5] $19/$1a（槽对）写站普查＝已证例程内直写，object_scan_driver 内部那两个 inc 单列");
{ const TGT={0x19:"$19",0x1a:"$1a"}; const per={};
  for(const r of SS.routines) for(const [lo,hi] of r.spans) for(let i=lo;i<Math.min(hi,P.length-3);i++){
    for(const tbl of [STORE,RMW]){ const w=tbl[P[i]]; if(!w) continue; const [mn,md,len]=w;
      const imm=P[i+1]|(len===3?(P[i+2]<<8):0); if(md==="a"&&((imm>>8)&0xff)!==0x00) continue;
      const t=imm&0xff; if(!(t in TGT)) continue;
      (per[TGT[t]]=per[TGT[t]]||{})[r.name]=(per[TGT[t]][r.name]||0)+1; } }
  for(const k of Object.keys(per)){ const e=Object.entries(per[k]).sort((a,b)=>b[1]-a[1]);
    L("    "+k+"  已证例程内直写站共 "+e.reduce((a,b)=>a+b[1],0)+" 条，分布在 "+e.length+" 条例程；top＝"+
      e.slice(0,6).map((x)=>x[0]+"×"+x[1]).join(" / ")); }
  L("    扫描环自己推进槽对＝"+hex5(0x0ad82)+"["+bytes(0x0ad82,2)+"] "+SS.dec(0x0ad82).text+" 与 "+
    hex5(0x0ad8a)+"["+bytes(0x0ad8a,2)+"] "+SS.dec(0x0ad8a).text);
  L("    ⇒ 槽对是**每次调用重新从 0 起的双层循环**（[E3]），装载时刻的属主槽只能是 0/2/3 一类小槽号——");
  L("      这与 P5b33 分析层 [H8] 属主槽分布 {0,2,3 占 5112/5135} 一致；park 候选值却住在槽 4/5/6（[H5e]）⇒");
  L("      命中稀少是**两个定义域几乎不相交**的结果，不是某个额外闸门。"); }
/* ══════════════════════════════════════════════════════════════════════════ [E6] */
L("");
L("## [E6] 静态↔动态对照与未闭合");
L("    ① 静态预测「装载臂只能被 "+hex5(CALL)+" 调用」⇒ 动态 [CL] 次数应≈真调用次数，而挂在例程首指令的");
L("      挂钩次数会**远大于**它（该地址上装的是 idiom 整例程外壳，两臂的 jsr 出 span 时外壳就返回，");
L("      栈顶仍是刚执行的那条 jsr ⇒ 旧 jsonl 的 [E2].c0 出现 ph$0ae00/ph$0ae1d 不是重入，是外壳返回点的口径）。");
L("      裁决口径＝动态层 [Q4]（ΔSP＋入口/返回两侧栈链）。");
L("    ② 静态预测「$19<4 且 $1a<$8 且 $1a>$19」⇒ 动态 [Q3] 的 [CL] 槽对值域必须落在 22 对之内。");
L("    ③ 静态预测「bit1/bit2 只在 proximity_hit_detect 两站内被置位」⇒ 动态 [W5] 必须看到该两站先于 [CL]，");
L("      且 obj_state_gate_b210 的清零站在同一次门判定内先跑；否则本表漏了写站（间接写或数据区巧合）。");
L("    未闭合（与正面结论同等入册）：proximity_hit_detect 的调用者与判定条件（＝bit1/bit2 的真正语义）；");
L("      $05 bit0 与 $04（obj_state_gate_b210 里的 $04&1）如何从对象状态产生；前六道关卡各自拦掉多少槽对");
L("      （本层只给关卡清单，比例归动态）；$0063,x/$030F,x 随三连装入 $0f/$10 之后的去处（衔接 R-MOVE-2 参数生命周期）；");
L("      21 盘 8 条通道 0 自然样本仍只是观测带性质，不能否证其永不发生。");
L("    本层零规则落地：不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden／v3 契约／idiom。");
