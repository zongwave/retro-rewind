"use strict";
/* P5b34 距离闸门的**语义与使能链** 静态层（纯取证，零规则落地；不命名 R-MOVE-2、不连 Game::tick()、
 * 不改 Rust、不动 golden／v3 契约／idiom——idiom 头注发现的错只登记、不改文件，见 [G7]）。
 *
 * P5b33 留下的最大未闭合＝`proximity_hit_detect` 的调用者与判定条件（＝$05 bit1/bit2 的真正语义；
 * 也是「1,601 次门调用里 1,295 次连 bit 都不置」的正解候选）。本节只摊静态边界：
 *   [G1] ph$0b210–ph$0b359 逐指令（交付层把它切成 obj_state_gate_b210 与 proximity_hit_detect 两份
 *        span，本节先证明**它们是一段连续程序**：前者的三条「他窗出口」全是后者的入口 ph$b276）。
 *   [G2] 结构断言：三段（bit0/bit1/bit2）各自的 使能位／两路 16 位差值／正负两侧的阈值／
 *        高字节必须为零／命中后的目标记录写回／尾段唯一的 C 出口——逐条打印实读字节。
 *   [G3] 出口唯一性：区域内所有分支目标都在区域内，RTS 只在尾段两条＋绝对值子程一条。
 *   [G4] 谁能进这段：全 PRG 字面 jsr/jmp 目标 ∈ [$b210,$b35a) 的站普查，逐站按**站点自身 16KB bank 窗**
 *        换算并比对 6 字节（P5b33 [E2] 同一判据；`jmp (abs)`（0x6c）的操作数是**指针地址**，不算落点）。
 *   [G5] $04（使能掩码）与 $05（命中结果）在**已证例程内**的写站普查，标出动低三位的站。
 *   [G6] 四路比较用到的 16 位操作数对与阈值单元的写站普查——只给候选与定义域，不据静态命名语义。
 *   [G7] idiom 头注差异登记（**只登记不改文件**）。
 * 纪律：静态清单≠运行清单；每条断言打印比对字节；间接写（变址/指针）不可枚举 ⇒ 本层所有普查是**有界下界**；
 *      $04/$05/$1C 这类零页单元在别的例程里是各自的 scratch（同一单元多重语义），只有**本扫描链上下文**内的
 *      读写关系才是本节结论（口径同 P5b33 对 $0f/$10 的处理）。
 * 用法: node tools/proxsite_static.js */
const SS=require("./selector_static.js");
const SP=require("./streamptr_static.js");
const P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hx=(v)=>"0x"+v.toString(16).padStart(2,"0");
const L=(s="")=>console.log(s);
const bytes=(ph,n)=>{ const o=[]; for(let i=0;i<n;i++) o.push(P[ph+i].toString(16).padStart(2,"0")); return o.join(" "); };
const LO=0x0b210, HI=0x0b35a, SEG0=0x0b210, SEG1=0x0b276, SEG2=0x0b2d8, TAIL=0x0b33a, ABS=0x0b344;
let PASS=0, FAIL=0;
const eq=(label,ph,pat)=>{ const n=pat.trim().split(/\s+/).length; const got=bytes(ph,n);
  const ok=got===pat; PASS+=ok?1:0; FAIL+=ok?0:1;
  L("      "+(ok?"✓":"✗")+" "+label+"  "+hex5(ph)+" 期望["+pat+"] 实读["+got+"]"); return ok; };
const name=(ph)=>((SS.routineAt(ph)||{}).name||"(无主/数据)");
/* 站点所在 span 起点的线性解码 ⇒ 取"写入前 N 条"（值来源），比跨 span 回找更贴实际路径 */
function ctxOf(site,n){ for(const r of SS.routines) for(const [lo,hi] of r.spans){ if(site<lo||site>=hi) continue;
    const out=[]; for(let p=lo;p<site;){ const d=SS.dec(p); if(!(d&&d.len>0)) break; out.push(d.text+"@"+hex5(p)); p+=d.len; }
    return {r,out:out.slice(-n)}; } return {r:null,out:[]}; }
/* 写站普查：直写(STA abs$00xx/zp)＋RMW 归入 rows，变址形态单列 idxRows */
const STORE={0x85:["STA","z",2],0x8d:["STA","a",3]};
const RMW={0xe6:["INC","z",2],0xee:["INC","a",3],0xc6:["DEC","z",2],0xce:["DEC","a",3],
  0x06:["ASL","z",2],0x26:["ROL","z",2],0x46:["LSR","z",2],0x66:["ROR","z",2]};
const IDX={0x95:["STA","zX",2,"X"],0x9d:["STA","aX",3,"X"],0x99:["STA","aY",3,"Y"],0x94:["STY","zX",2,"Y"],
  0x96:["STX","zY",2,"Y"],0xd6:["DEC","zX",2,"X"],0xf6:["INC","zX",2,"X"],0x16:["ASL","zX",2,"X"],
  0x56:["LSR","zX",2,"X"],0x76:["ROR","zX",2,"X"]};
function census(cell){ const rows=[],idxRows=[];
  for(const r of SS.routines) for(const [lo,hi] of r.spans) for(let i=lo;i<Math.min(hi,P.length-3);i++){
    for(const tbl of [STORE,RMW]){ const w=tbl[P[i]]; if(!w) continue; const [mn,md,len]=w;
      const imm=P[i+1]|(len===3?(P[i+2]<<8):0);
      if(md==="a"&&((imm>>8)&0xff)!==0x00) continue; if((imm&0xff)!==cell) continue;
      const c=ctxOf(i,2);
      rows.push({ph:i,txt:mn+" $"+cell.toString(16),own:r.name,prev:c.out}); }
    for(const t of Object.keys(IDX).map(Number)){ if(P[i]!==t) continue; const [mn,md,len,ix]=IDX[t];
      const imm=P[i+1]|(len===3?(P[i+2]<<8):0);
      if((md==="aX"||md==="aY")&&((imm>>8)&0xff)!==0x00) continue; if((imm&0xff)!==cell) continue;
      idxRows.push({ph:i,txt:mn+" $"+imm.toString(16)+","+ix,own:r.name}); } }
  return {rows,idxRows}; }
/* 低三位归属判定：扫描链上只有三类形态——lda $cell/and #imm（按掩码清位）、
 * lda $cell/ora #imm 与 lda #v/ora $cell（按掩码置位）、lda #v（写常量）；其余＝运行期值。
 * 注：反汇编文本的立即数宽度不固定（#$0 / #$f8），正则按 1–2 位十六进制匹配。 */
function low3(prev,cell){ const t=prev.map((x)=>x.split("@")[0]); const last=t.length?t[t.length-1]:"";
  const cs=cell.toString(16);
  const imm=(x,re)=>{ const m=x.match(re); return m?parseInt(m[1],16):null; };
  const mAnd=(x)=>imm(x,/^and #\$([0-9a-f]{1,2})/), mOra=(x)=>imm(x,/^ora #\$([0-9a-f]{1,2})/), mImm=(x)=>imm(x,/^lda #\$([0-9a-f]{1,2})/);
  const isOraSelf=(x)=>x==="ora $"+cs, isLdaSelf=(x)=>x==="lda $"+cs;
  if(isLdaSelf(last)&&t.length>1){ const v=mOra(t[t.length-2]); if(v!==null) return "置位 "+hx(v&7)+"（lda $"+cs+"; ora #"+hx(v)+"）"; }
  if(isOraSelf(last)&&t.length>1){ const v=mImm(t[t.length-2]); if(v!==null) return "置位 "+hx(v&7)+"（lda #"+hx(v)+"; ora $"+cs+"）"; }
  const o=mOra(last); if(o!==null) return "置位 "+hx(o&7)+"（lda $"+cs+"; ora #"+hx(o)+"）";
  if(last==="and $"+cs&&t.length>1){ const v=mImm(t[t.length-2]);
    if(v!==null) return "清位（lda #"+hx(v)+"; and $"+cs+" ⇒ 保留低三位 "+hx(v&7)+"）"; }
  const a=mAnd(last); if(a!==null) return "清位（lda $"+cs+"; and #"+hx(a)+" ⇒ 保留低三位 "+hx(a&7)+"）";
  const l=mImm(last); if(l!==null) return "写常量 "+hx(l)+"（低三位 "+hx(l&7)+"）";
  return "运行期值（上一条="+last+"）"; }
L("# P5b34 距离闸门——静态层（ph$0b210 区域：三段距离比较 × $04 使能 × $05 命中 × 唯一 C 出口）");
L("# 口径：phys 址＝ph$xxxxx；逻辑址＝$xxxx；已证例程归属取交付层 idiom spans。本区域所在 bank 窗使");
L("#       phys 与 log 数值重合（$a000–$bfff 窗），故区域逻辑址区间＝[$b210,$b35a)。");
L("");
/* ══════════════════════════════════════════════════════════════ [G1] 逐指令 */
L("## [G1] 区域逐指令（"+hex5(LO)+"–"+hex5(HI)+"；交付层 span：obj_state_gate_b210=["+hex5(0x0b210)+","+hex5(0x0b276)+")，proximity_hit_detect=["+hex5(0x0b276)+","+hex5(0x0b35a)+")）");
const MARK={};
MARK[0x0b210]="   ⟨段0 入口：整字节清 $05⟩"; MARK[0x0b214]="   ⟨段0 使能＝$04 bit0⟩";
MARK[0x0b218]="   ⟨使能关闭 → 直接进段1 入口 ph$b276⟩";
MARK[0x0b21c]="   ✗死写：$1B 写完后 cmp1 用的是 $1C，本路 $1B 直到 "+hex5(0x0b240)+" 被覆盖都没被读⟩";
MARK[0x0b22d]="   ⟨A<B：$2A:$29 取补（绝对值子程）⟩";
MARK[0x0b232]="   ✗死写：负向阈值 $10 装进 $1B，但下面的 cmp 用 $1C ⇒ 段0 cmp1 的阈值与符号无关⟩";
MARK[0x0b23a]="   ★段0 cmp1 判定：lo < $1C（正负两侧同一个阈值）";
MARK[0x0b240]="   ⟨段0 cmp2 正向阈值 $0D⟩"; MARK[0x0b256]="   ⟨段0 cmp2 负向阈值 $13⟩";
MARK[0x0b25e]="   ⟨段0 cmp2 判定：lo < $1B⟩";
MARK[0x0b262]="   ⟨段0 命中：$05|=#1（只参与尾段 C，不参与 P5b33 的两臂资格）⟩";
MARK[0x0b268]="   ⟨段0 记录：$03EE[$19]←$03C1[$1A]；$03E0[$19]←$1A⟩";
MARK[0x0b276]="   ⟨段1 入口＝段0 三条出口的落点⟩"; MARK[0x0b27a]="   ⟨段1 使能＝$04 bit1⟩";
MARK[0x0b27e]="   ⟨段1 cmp1 正向阈值 $1F⟩"; MARK[0x0b294]="   ⟨段1 cmp1 负向阈值 $10⟩";
MARK[0x0b29c]="   ★段1 cmp1 判定：lo < $1B（随符号换阈值）";
MARK[0x0b2a2]="   ⟨段1 cmp2 正向阈值 $22⟩"; MARK[0x0b2b8]="   ⟨段1 cmp2 负向阈值 $13⟩";
MARK[0x0b2c0]="   ⟨段1 cmp2 判定：lo < $1B⟩";
MARK[0x0b2c4]="   ★段1 命中：$05|=#2（＝P5b33 的 arm1 资格位）"; MARK[0x0b2ca]="   ⟨段1 记录：同段0 方向（X=$19）⟩";
MARK[0x0b2d8]="   ⟨段2 入口⟩"; MARK[0x0b2de]="   ⟨段2 使能＝$04 bit2⟩";
MARK[0x0b2e0]="   ⟨段2 cmp_a 正向阈值 $0A⟩"; MARK[0x0b2f6]="   ⟨段2 cmp_a 负向阈值 $25⟩";
MARK[0x0b2fe]="   ⟨段2 cmp_a 判定：lo < $1B⟩";
MARK[0x0b304]="   ⟨段2 cmp_b 正向阈值 $0D⟩"; MARK[0x0b31a]="   ⟨段2 cmp_b 负向阈值 $28⟩";
MARK[0x0b322]="   ⟨段2 cmp_b 判定：lo < $1B⟩";
MARK[0x0b326]="   ★段2 命中：$05|=#4（＝P5b33 的 arm2 资格位；cmp_a 与 cmp_b 都过才置）";
MARK[0x0b32c]="   ⟨段2 记录：方向与段0/段1 相反（X=$1A、Y=$19）⟩";
MARK[0x0b33a]="   ⟨尾段：全区域唯一的 C 出口⟩"; MARK[0x0b340]="   ⟨$05&7≠0 → CLC（放行装载）⟩";
MARK[0x0b342]="   ⟨$05&7==0 → SEC（跳过装载）⟩";
MARK[0x0b344]="   ⟨绝对值子程：$2A:$29 取二补（16 位）⟩";
{ let ph=LO, n=0;
  while(ph<HI){ const d=SS.dec(ph);
    if(!(d&&d.len>0)){ L("    "+hex5(ph)+"  (不可解码/数据段)  "+bytes(ph,4)); break; }
    L("    "+hex5(ph)+"  "+(d.bytes||bytes(ph,d.len)).padEnd(9)+"  "+d.text+(MARK[ph]||""));
    ph+=d.len; n++; }
  L("    ⇒ 区域内解码 "+n+" 条指令，"+hex5(LO)+" 起、"+hex5(0x0b359)+" 止（末条 rts），解码无断裂、无数据段 ⇒ 整块是一条直线流。"); }
L("");
/* ══════════════════════════════════════════════════════════════ [G2] 结构断言 */
L("## [G2] 结构断言（逐条打印实读字节）");
L("    · 段0（$04 bit0 → $05 bit0）");
eq("清 $05",0x0b210,"a9 00"); eq("sta $05",0x0b212,"85 05");
eq("使能读 $04",0x0b214,"a5 04"); eq("and #$01",0x0b216,"29 01"); eq("beq ph$b276",0x0b218,"f0 5c");
eq("✗死写 lda $0A",0x0b21a,"a5 0a"); eq("✗死写 sta $1b",0x0b21c,"85 1b");
eq("cmp1 低字节 A=$0E",0x0b21e,"a5 0e"); eq("sec",0x0b220,"38"); eq("sbc $08",0x0b221,"e5 08"); eq("sta $29",0x0b223,"85 29");
eq("cmp1 高字节 A=$0F",0x0b225,"a5 0f"); eq("sbc $09",0x0b227,"e5 09"); eq("sta $2a",0x0b229,"85 2a");
eq("非负跳过取补",0x0b22b,"10 07"); eq("jsr $b344",0x0b22d,"20 44 b3"); eq("✗死写 lda $10",0x0b230,"a5 10");
eq("✗死写 sta $1b",0x0b232,"85 1b");
eq("高字节必须为 0",0x0b234,"a5 2a"); eq("bne → 段1 入口",0x0b236,"d0 3e");
eq("cmp1 lo",0x0b238,"a5 29"); eq("★cmp $1C（非 $1B）",0x0b23a,"c5 1c"); eq("bcs → 段1 入口",0x0b23c,"b0 38");
eq("cmp2 正向阈值 $0D",0x0b23e,"a5 0d"); eq("sta $1b",0x0b240,"85 1b");
eq("cmp2 低 A=$11",0x0b242,"a5 11"); eq("sec",0x0b244,"38"); eq("sbc $0B",0x0b245,"e5 0b"); eq("sta $29",0x0b247,"85 29");
eq("cmp2 高 A=$12",0x0b249,"a5 12"); eq("sbc $0C",0x0b24b,"e5 0c"); eq("sta $2a",0x0b24d,"85 2a");
eq("非负跳过取补",0x0b24f,"10 07"); eq("jsr $b344",0x0b251,"20 44 b3"); eq("cmp2 负向阈值 $13",0x0b254,"a5 13");
eq("高字节必须为 0",0x0b258,"a5 2a"); eq("bne → 段1 入口",0x0b25a,"d0 1a");
eq("cmp2 lo",0x0b25c,"a5 29"); eq("cmp $1B",0x0b25e,"c5 1b"); eq("bcs → 段1 入口",0x0b260,"b0 14");
eq("置 bit0",0x0b262,"a9 01"); eq("ora $05",0x0b264,"05 05"); eq("sta $05",0x0b266,"85 05");
eq("记录 ldy $1A",0x0b268,"a4 1a"); eq("lda $03C1,Y",0x0b26a,"b9 c1 03"); eq("ldx $19",0x0b26d,"a6 19");
eq("sta $03EE,X",0x0b26f,"9d ee 03"); eq("tya",0x0b272,"98"); eq("sta $03E0,X",0x0b273,"9d e0 03");
L("    · 段1（$04 bit1 → $05 bit1＝arm1 资格）");
eq("使能读 $04",0x0b276,"a5 04"); eq("and #$02",0x0b278,"29 02"); eq("beq ph$b2d8",0x0b27a,"f0 5c");
eq("cmp1 正向阈值 $1F",0x0b27c,"a5 1f"); eq("sta $1b",0x0b27e,"85 1b");
eq("cmp1 低 A=$0E",0x0b280,"a5 0e"); eq("sec",0x0b282,"38"); eq("sbc $1D",0x0b283,"e5 1d"); eq("sta $29",0x0b285,"85 29");
eq("cmp1 高 A=$0F",0x0b287,"a5 0f"); eq("sbc $1E",0x0b289,"e5 1e"); eq("sta $2a",0x0b28b,"85 2a");
eq("非负跳过取补",0x0b28d,"10 07"); eq("jsr $b344",0x0b28f,"20 44 b3"); eq("cmp1 负向阈值 $10",0x0b292,"a5 10");
eq("sta $1b",0x0b294,"85 1b");
eq("高字节必须为 0",0x0b296,"a5 2a"); eq("bne → 段2 入口",0x0b298,"d0 3e");
eq("cmp1 lo",0x0b29a,"a5 29"); eq("cmp $1B",0x0b29c,"c5 1b"); eq("bcs → 段2 入口",0x0b29e,"b0 38");
eq("cmp2 正向阈值 $22",0x0b2a0,"a5 22"); eq("sta $1b",0x0b2a2,"85 1b");
eq("cmp2 低 A=$11",0x0b2a4,"a5 11"); eq("sec",0x0b2a6,"38"); eq("sbc $20",0x0b2a7,"e5 20"); eq("sta $29",0x0b2a9,"85 29");
eq("cmp2 高 A=$12",0x0b2ab,"a5 12"); eq("sbc $21",0x0b2ad,"e5 21"); eq("sta $2a",0x0b2af,"85 2a");
eq("非负跳过取补",0x0b2b1,"10 07"); eq("jsr $b344",0x0b2b3,"20 44 b3"); eq("cmp2 负向阈值 $13",0x0b2b6,"a5 13");
eq("sta $1b",0x0b2b8,"85 1b");
eq("高字节必须为 0",0x0b2ba,"a5 2a"); eq("bne → 段2 入口",0x0b2bc,"d0 1a");
eq("cmp2 lo",0x0b2be,"a5 29"); eq("cmp $1B",0x0b2c0,"c5 1b"); eq("bcs → 段2 入口",0x0b2c2,"b0 14");
eq("置 bit1",0x0b2c4,"a9 02"); eq("ora $05",0x0b2c6,"05 05"); eq("sta $05",0x0b2c8,"85 05");
eq("记录 ldy $1A",0x0b2ca,"a4 1a"); eq("lda $03C1,Y",0x0b2cc,"b9 c1 03"); eq("ldx $19",0x0b2cf,"a6 19");
eq("sta $03EE,X",0x0b2d1,"9d ee 03"); eq("tya",0x0b2d4,"98"); eq("sta $03E0,X",0x0b2d5,"9d e0 03");
L("    · 段2（$04 bit2 → $05 bit2＝arm2 资格；两路都过才置位）");
eq("使能读 $04",0x0b2d8,"a5 04"); eq("and #$04",0x0b2da,"29 04"); eq("beq ph$b33a",0x0b2dc,"f0 5c");
eq("cmp_a 正向阈值 $0A",0x0b2de,"a5 0a"); eq("sta $1b",0x0b2e0,"85 1b");
eq("cmp_a 低 A=$23",0x0b2e2,"a5 23"); eq("sec",0x0b2e4,"38"); eq("sbc $08",0x0b2e5,"e5 08"); eq("sta $29",0x0b2e7,"85 29");
eq("cmp_a 高 A=$24",0x0b2e9,"a5 24"); eq("sbc $09",0x0b2eb,"e5 09"); eq("sta $2a",0x0b2ed,"85 2a");
eq("非负跳过取补",0x0b2ef,"10 07"); eq("jsr $b344",0x0b2f1,"20 44 b3"); eq("cmp_a 负向阈值 $25",0x0b2f4,"a5 25");
eq("sta $1b",0x0b2f6,"85 1b");
eq("高字节必须为 0",0x0b2f8,"a5 2a"); eq("bne → 尾段",0x0b2fa,"d0 3e");
eq("cmp_a lo",0x0b2fc,"a5 29"); eq("cmp $1B",0x0b2fe,"c5 1b"); eq("bcs → 尾段",0x0b300,"b0 38");
eq("cmp_b 正向阈值 $0D",0x0b302,"a5 0d"); eq("sta $1b",0x0b304,"85 1b");
eq("cmp_b 低 A=$26",0x0b306,"a5 26"); eq("sec",0x0b308,"38"); eq("sbc $0B",0x0b309,"e5 0b"); eq("sta $29",0x0b30b,"85 29");
eq("cmp_b 高 A=$27",0x0b30d,"a5 27"); eq("sbc $0C",0x0b30f,"e5 0c"); eq("sta $2a",0x0b311,"85 2a");
eq("非负跳过取补",0x0b313,"10 07"); eq("jsr $b344",0x0b315,"20 44 b3"); eq("cmp_b 负向阈值 $28",0x0b318,"a5 28");
eq("sta $1b",0x0b31a,"85 1b");
eq("高字节必须为 0",0x0b31c,"a5 2a"); eq("bne → 尾段",0x0b31e,"d0 1a");
eq("cmp_b lo",0x0b320,"a5 29"); eq("cmp $1B",0x0b322,"c5 1b"); eq("bcs → 尾段",0x0b324,"b0 14");
eq("置 bit2",0x0b326,"a9 04"); eq("ora $05",0x0b328,"05 05"); eq("sta $05",0x0b32a,"85 05");
eq("记录 ldy $19（方向相反）",0x0b32c,"a4 19"); eq("lda $03C1,Y",0x0b32e,"b9 c1 03"); eq("ldx $1A",0x0b331,"a6 1a");
eq("sta $03EE,X",0x0b333,"9d ee 03"); eq("tya",0x0b336,"98"); eq("sta $03E0,X",0x0b337,"9d e0 03");
L("    · 尾段（唯一的 C 出口）＋绝对值子程");
eq("lda $05",0x0b33a,"a5 05"); eq("and #$07",0x0b33c,"29 07"); eq("beq ph$b342",0x0b33e,"f0 02");
eq("clc",0x0b340,"18"); eq("rts",0x0b341,"60"); eq("sec",0x0b342,"38"); eq("rts",0x0b343,"60");
eq("子程读 $2A",0x0b344,"a5 2a"); eq("eor #$FF",0x0b346,"49 ff"); eq("sta $2a",0x0b348,"85 2a");
eq("读 $29",0x0b34a,"a5 29"); eq("eor #$FF",0x0b34c,"49 ff"); eq("clc",0x0b34e,"18"); eq("adc #$1",0x0b34f,"69 01");
eq("sta $29",0x0b351,"85 29"); eq("lda $2a",0x0b353,"a5 2a"); eq("adc #$0",0x0b355,"69 00");
eq("sta $2a",0x0b357,"85 2a"); eq("子程 rts",0x0b359,"60");
L("      断言合计 "+PASS+"/"+(PASS+FAIL)+(FAIL?"（**失败 "+FAIL+" 条**）":" 通过"));
L("    ⇒ 五条静态结论（字节本身，不需要动态）：");
L("      ① **$b210–$b359 是一段连续程序**：段0 的三条出口（beq/bne/bcs）全部落在 "+hex5(SEG1)+"，而 "+hex5(SEG1)+
   " 正是交付层 proximity_hit_detect 的入口；段1 的出口落 "+hex5(SEG2)+"，段2 的出口落 "+hex5(TAIL)+
   " ⇒ 头注里的「他窗出口」不是跨窗，是同一段的下一段（[G7] 登记）。");
L("      ② **每段先由 $04 的对应位开闸**（and #$1 / #$2 / #$4 各带一条 beq 跳过整段）⇒「1,295/1,601 次门调用");
L("         连 bit 都不置」的第一层正解候选是 **$04 使能掩码**，不是距离本身（比例归动态 [Q4]）。");
L("      ③ **判定式是带方向的双阈值距离比较**：diff=A−B（16 位，负则 jsr "+hex5(ABS)+" 取二补），命中 ⟺ diff 高字节==0");
L("         且 diff 低字节 < 阈值；阈值**默认正向、取补后换负向**（$1B 两段式装载）：");
L("           段0 cmp1 (A=$0F:$0E,B=$09:$08) ★阈值恒 $1C（见④） ｜ 段0 cmp2 (A=$12:$11,B=$0C:$0B) 正 $0D 负 $13");
L("           段1 cmp1 (A=$0F:$0E,B=$1E:$1D) 正 $1F 负 $10      ｜ 段1 cmp2 (A=$12:$11,B=$21:$20) 正 $22 负 $13");
L("           段2 cmp_a (A=$24:$23,B=$09:$08) 正 $0A 负 $25      ｜ 段2 cmp_b (A=$27:$26,B=$0C:$0B) 正 $0D 负 $28");
L("         三段都需**两路全过**才置位（第二路被第一路的 bne/bcs 短路）。");
L("      ④ **例外：段0 cmp1 的阈值与符号无关**——"+hex5(0x0b21c)+" 与 "+hex5(0x0b232)+" 两条 sta $1B 之后");
L("         紧跟的 cmp 用的却是 $1C（"+hex5(0x0b23a)+" 字节[c5 1c]），而那两处写入的 $1B 在此之前从未被读");
L("         （段0 cmp2 又在 "+hex5(0x0b240)+" 重写 $1B）⇒ 两条**死写**（不定性、只登记）：段0 cmp1 恒用 $1C。");
L("         $1C 在本扫描链里由 ph$0ad62 写 6（ph$0ad32 写 0 是给更早一次 jsr $b3d8 用的）⇒ 是否恒为 6 归动态 [Q6]。");
L("      ⑤ **尾段给出唯一的 C 出口，方向是「C=1 ⟺ $05&7==0」**（三段全未命中才 SEC）⇒ 调用方 ph$0ad76 的");
L("         bcs 语义＝「谁都没命中就跳过装载」。这同时**解释 P5b33 那条反例**：$05=0x01（只有 bit0）⇒ C=0 放行，");
L("         但 bit1/bit2 都没置 ⇒ 两臂都不跑、一次装载也不发生。头注写的「C=命中」方向相反（[G7] 登记）。");
L("");
/* ══════════════════════════════════════════════════════════════ [G3] 出口唯一性 */
L("## [G3] 出口唯一性（区域内控制流是否自包含）");
{ const inside=[],outside=[],rts=[]; let ph=LO;
  while(ph<HI){ const d=SS.dec(ph); if(!(d&&d.len>0)) break;
    if(d.mn==="rts") rts.push(hex5(ph));
    if(/^b[a-z]{2}$/.test(d.mn)){ const off=P[ph+1]<128?P[ph+1]:P[ph+1]-256; const t=ph+2+off;
      (t>=LO&&t<HI?inside:outside).push({ph,t,txt:d.text,how:"相对分支（按 ph+2+off 手算）"}); }
    else if((d.mn==="jmp"||d.mn==="jsr")&&d.md==="a"){ const t=SP.l2p(d.abs,ph);
      (t>=LO&&t<HI?inside:outside).push({ph,t,txt:d.text,how:"绝对跳转（站点自身窗 l2p）"}); }
    else if(d.mn==="jmp"||d.mn==="jsr") outside.push({ph,t:-1,txt:d.text,how:"⚠ 间址形态：操作数是指针址，不算落点"});
    ph+=d.len; }
  L("    区域内转移 "+(inside.length+outside.length)+" 条：区域内 "+inside.length+" 条、越界 "+outside.length+" 条");
  for(const x of inside) L("      "+hex5(x.ph)+"  "+x.txt.padEnd(16)+" → "+hex5(x.t)+"   ["+x.how+"] 目标归属="+name(x.t));
  for(const x of outside) L("      → "+hex5(x.ph)+"  "+x.text+"  ["+x.how+"]");
  L("    RTS 出现位置＝"+rts.join(" ")+"  ⇒ 尾段 clc/sec 之后各一条（"+hex5(0x0b341)+"／"+hex5(0x0b343)+
    "）＋绝对值子程自身一条（"+hex5(0x0b359)+"，由区内的 jsr $b344 返回，不是区域出口）。");
  L("    ⇒ 从 ph$0ad73 走进来，**只有尾段 clc/sec 两条返回**；中间没有任何提前 RTS ⇒「门被调一次」与");
  L("      「走到尾段一次」是同一件事 ⇒ $05 的清零、三段的置位、C 的产出必然同帧同调用一次完成。"); }
L("");
/* ══════════════════════════════════════════════════════════════ [G4] 入口站普查 */
L("## [G4] 谁能进这段（全 PRG 字面 jsr/jmp 落点普查，两口径并列）");
{ const hits=[];
  for(let i=0;i<P.length-3;i++){ const op=P[i];
    if(op!==0x20&&op!==0x4c) continue;              /* 0x6c＝jmp (abs)：操作数是指针址，不算落点 */
    const t=P[i+1]|(P[i+2]<<8); if(t<0x0b210||t>=0x0b35a) continue;   /* 目标**逻辑址**落区域内 */
    const own=SP.l2p(t,i), naive=SP.l2p(t,LO);
    hits.push({i,kind:op===0x20?"jsr":"jmp",t,own,naive,
      ok:(own>=LO&&own<HI&&bytes(own,6)===bytes(LO,6)),inRegion:(i>=LO&&i<HI)}); }
  const nIn=hits.filter((h)=>h.inRegion).length;
  L("    字面站合计 "+hits.length+" 处（其中区域**内部**站 "+nIn+" 处＝区域内对 $b344 子程的 jsr，不是入口）：");
  for(const h of hits){ if(h.inRegion) continue;
    L("    "+hex5(h.i)+"  "+h.kind+" $"+h.t.toString(16).padStart(4,"0")+"  字节["+bytes(h.i,3)+"]  bank"+(h.i>>13)+
      "  站点归属="+name(h.i));
    L("        本站窗→"+(h.own>=0?hex5(h.own)+" 6 字节["+bytes(h.own,6)+"]":"窗外")+"  区域首 6 字节["+bytes(LO,6)+
      "]  ⇒ "+(h.ok?"**真入口**":"别的代码（"+name(h.own)+"）＝假入口"));
    if(!h.ok) L("        若误按区域所在 bank 窗换算会得到 "+hex5(h.naive)+"（"+name(h.naive)+"）＝假入口风险（P5b9 phys$081CA 同类坑）"); }
  const inR=hits.filter((h)=>h.inRegion);
  L("    区域**内部**站（子程 jsr $b344，不是入口）"+inR.length+" 处："+
    inR.map((h)=>hex5(h.i)+"→"+hex5(h.t)).join(" "));
  const real=hits.filter((h)=>h.ok&&!h.inRegion);
  L("    ⇒ 外部真入口 **"+real.length+" 处**："+real.map((h)=>hex5(h.i)+"("+name(h.i)+")").join(" ")+
    "；目标逻辑址落区域内的外部站共 "+hits.filter((h)=>!h.inRegion).length+" 处，其余均已按字节否证。");
  L("    ⇒ 且真入口只打到 "+hex5(LO)+"（段0 起头），没有任何站直接打进段1/段2/尾段 ⇒ 三段是**同一次调用的直线三段**，");
  L("      段1/段2 不能单独被调用 ⇒「$05 被清零后同一次调用里最多各位置一次」。"); }
L("");
/* ══════════════════════════════════════════════════════════════ [G5] $04/$05 写站 */
L("## [G5] $04（使能掩码）与 $05（命中结果）在已证例程内的写站普查");
const CHAIN=["object_scan_driver","object_state_predicate","pair_table_ptr_gate","abs_delta_vs_four",
  "hit_target_gate_b14b","slot_presence_mask_apply","obj_state_gate_b210","proximity_hit_detect",
  "dual_slot_emit_stage","slot_load_stage_emit"];
for(const cell of [0x04,0x05]){
  const c=census(cell); const byOwner={};
  for(const r of c.rows) byOwner[r.own]=(byOwner[r.own]||0)+1;
  L("    · $"+cell.toString(16)+"：已证例程内直写/RMW 站 "+c.rows.length+" 条，分布在 "+Object.keys(byOwner).length+
    " 个例程；变址形态另有 "+c.idxRows.length+" 条。");
  const chainOwn=Object.keys(byOwner).filter((n)=>CHAIN.includes(n));
  L("      本扫描链上的例程（"+(chainOwn.length?chainOwn.map((n)=>n+"×"+byOwner[n]).join(" "):"(无)")+
    "）逐站列出；其余 "+Object.keys(byOwner).filter((n)=>!CHAIN.includes(n)).length+
    " 个例程把 $"+cell.toString(16)+" 当各自的 scratch，不参与本节结论。");
  for(const r of c.rows){ if(!CHAIN.includes(r.own)) continue;
    L("      "+hex5(r.ph)+"  字节["+bytes(r.ph,2)+"]  "+r.txt.padEnd(8)+"  ["+r.own+"]  低三位："+low3(r.prev,cell));
    L("          写入前两条＝"+(r.prev.join("  |  ")||"?")); }
  const offOwn=Object.keys(byOwner).filter((n)=>!CHAIN.includes(n));
  L("      链外占用者计数＝"+JSON.stringify(offOwn.reduce((o,k)=>(o[k]=byOwner[k],o),{})));
  const idxChain=c.idxRows.filter((x)=>CHAIN.includes(x.own)), idxOff=c.idxRows.length-idxChain.length;
  for(const x of idxChain) L("      ★链上变址 "+hex5(x.ph)+"  字节["+bytes(x.ph,3)+"]  "+x.txt+"  ["+x.own+"]  [目标随 X/Y 动，需运行时口径]");
  if(idxOff) L("      链外变址 "+idxOff+" 条（略；同样不算本链写站）");
  L("      ⚠ 间接写（指针/堆栈恢复/PPU-DMA 等）不可静态枚举 ⇒ 本普查是**有界下界**。"); }
L("    · 结论（静态层只到这一层）：$05 在已证例程内的写站全部落在本区域内（清零 1 + 置位 3）＋扫描链外的");
L("      scratch 占用者；$04 的**低三位**在扫描链上只有两类动作——hit_target_gate_b14b 入口 and #$f8 清零，");
L("      与该例程内部的 ora #$2 / ora #$4 两处置位 ⇒ **本区域三个段的使能位是上一道门（hit_target_gate_b14b）");
L("      写的**，不是本区域自己写的**；谁把 bit5/bit6/bit7 写进 $04（hit_target_gate 用 $04&$90/$60/$A0 做判据）归动态。");
L("");
/* ══════════════════════════════════════════════════════════════ [G6] 操作数/阈值单元 */
L("## [G6] 三段用到的 16 位操作数对与阈值单元：已证例程内写站普查（只给候选，不命名语义）");
const CELLS=[["$08:$09 段0/段2 的 B 轴",0x08],["        ",0x09],["$0B:$0C 段0/段2 的 B 轴第二路",0x0b],["        ",0x0c],
  ["$0E:$0F 段0/段1 cmp1 的 A 轴（＝装载臂写的 $0e/$0f 三连）",0x0e],["        ",0x0f],
  ["$11:$12 段0/段1 cmp2 的 A 轴（＝装载臂写的 $11/$12 槽号对）",0x11],["        ",0x12],
  ["$1D:$1E 段1 cmp1 的 B 轴",0x1d],["        ",0x1e],["$20:$21 段1 cmp2 的 B 轴",0x20],["        ",0x21],
  ["$23:$24 段2 cmp_a 的 A 轴（＝arm2 缓存的 $19 槽三连）",0x23],["        ",0x24],
  ["$26:$27 段2 cmp_b 的 A 轴（＝arm1 缓存的 $1a 槽三连）",0x26],["        ",0x27],
  ["$1C 段0 cmp1 阈值（扫描环 ph$0ad62 写 6）",0x1c],["$0A 段0 cmp2/段2 cmp_a 正向阈值",0x0a],
  ["$0D 段0 cmp2/段2 cmp_b 正向阈值",0x0d],["$10 段0 cmp1(死)/段1 cmp1 负向阈值",0x10],
  ["$13 段0 cmp2/段1 cmp2 负向阈值",0x13],["$1F 段1 cmp1 正向阈值",0x1f],["$22 段1 cmp2 正向阈值",0x22],
  ["$25 段2 cmp_a 负向阈值",0x25],["$28 段2 cmp_b 负向阈值",0x28],["$1B 阈值暂存（三段共用）",0x1b],
  ["$29:$2A 差值暂存（与 abs_delta_vs_four 同名共用）",0x29],["        ",0x2a],
  ["$19/$1A 槽对（扫描环所有）",0x19],["        ",0x1a],["$2B:$2C pair_table_ptr_gate 的读对暂存",0x2b]];
for(const [label,cell] of CELLS){ if(label.trim()==="") continue;
  const c=census(cell); const byOwner={};
  for(const r of c.rows) byOwner[r.own]=(byOwner[r.own]||0)+1;
  const top=Object.entries(byOwner).sort((a,b)=>b[1]-a[1]).slice(0,6);
  L("    · "+label+"  →  直写/RMW "+c.rows.length+" 站／变址 "+c.idxRows.length+" 站；占用者 top＝"+
    top.map(([k,v])=>k+"("+v+")").join(" "));
  for(const r of c.rows) if(CHAIN.includes(r.own))
    L("        ★链上写站 "+hex5(r.ph)+"  字节["+bytes(r.ph,2)+"]  "+r.txt.padEnd(8)+"  ["+r.own+"]  前一条＝"+(r.prev.slice(-1)[0]||"?")); }
L("    ⇒ 三条结构观察（静态，不定性）：");
L("      ① **段2 的两个 A 轴操作数 $24:$23 与 $27:$26 正是 P5b33 装载臂缓存槽三连的那批单元**（arm2 把 $19 槽的");
L("         $43/$0063/$030F 写进 $23/$24/$25，arm1 把 $1a 槽的写进 $26/$27/$28）⇒ **闸门消费与装载臂生产共用同一批");
L("         零页暂存**，且本层普查显示**整条扫描链上 $23/$24/$25/$26/$27/$28 只有装载臂一个写者**（链外占用者都");
L("         是别的上下文）⇒ 闸门在 ph$0ad73 读到的这六个单元**必然是上一次装载臂执行留下的缓存**（同一槽对迭代内");
L("         闸门先跑 ph$0ad73、装载臂后跑 ph$0ad78）⇒ 段2 的两个 A 轴到底是本对槽的数据还是**跨迭代残留**，只能靠");
L("         动态判定（[Q7]：段2 入口时 $23:$28 是否等于本槽对上一次的装载值）。同口径适用于 $0E:$0F 与 $10。");
L("      ② $29:$2A 既被本区域当差值暂存，又是 abs_delta_vs_four（前一道门 ph$0ad5d）的输出单元 ⇒ 本区域的写入");
L("         会**覆盖**上一道门留在 $29:$2A 的绝对差；是否有下游再读它，归 [G6] 占用者表与动态。");
L("      ③ $1B/$1C 这批阈值单元在几十个无关例程里是各自 scratch（占用者表见上）⇒「阈值由扫描环分派」只在");
L("         **本扫描链上下文**内成立；口径同 P5b33 对 $0f/$10 的处理。");
L("");
/* ══════════════════════════════════════════════════════════════ [G7] idiom 差异登记 */
L("## [G7] idiom 头注差异登记（**只登记、不改文件**；改与不改由后续批次单独裁）");
for(const r of ["obj_state_gate_b210","proximity_hit_detect"]){ const rr=SS.routineByName.get(r);
  L("    · "+r+" spans="+JSON.stringify(rr.spans.map(([a,b])=>hex5(a)+"–"+hex5(b))));
  L("      现头注＝"+(rr.doc||"").replace(/\n/g," ")); }
L("    差异清单：");
L("      ✗a **C 方向反**：proximity_hit_detect 头注写「C=命中」，字节给出的是 C=1 ⟺ $05&7==0（三段全**未**命中）；");
L("         调用方 ph$0ad76 `bcs` 因此是「谁都没命中→跳过装载」，与头注读法完全相反。");
L("      ✗b **「他窗出口」不实**：obj_state_gate_b210 头注的出口 ph$b276 与 proximity_hit_detect 入口同一地址，");
L("         同属一段连续程序（span 边界 ph$0b276 是人为切的）；三段间的 bne/bcs 出口同理。");
L("      ✗c **doc 漏 bit0**：头注只说「命中置 $05 bit1/bit2」，实际段0 还置 bit0；bit0 只进尾段的 $05&7 判据");
L("         （影响 C），不参与 P5b33 的两臂资格 ⇒ 这是 P5b33 唯一反例（$05=0x01 放行但零装载）的机制。");
L("      ✗d **段0 cmp1 阈值口径**：头注写「TBL 门 $218 beq 他窗」，未提该路阈值实际取 $1C 而非 $1B，");
L("         且正负两条装载 $1B 的指令（"+hex5(0x0b21c)+"/"+hex5(0x0b232)+"）在该路内是死写。");
L("      ✗e **差值暂存口径**：头注写「$29=$0e−$08/$2f=$0f−$09 族」，字节是 $29=低字节差/$2A=高字节差（16 位一组），");
L("         没有 $2F；与 P5b33 [E1] 交叉口径一致（沿用，不重复登记）。");
L("      · 附带登记（不定性）：段0/段1 记录写回方向相同（X=$19），**段2 相反**（X=$1A）——领域含义未证，归后续。");
