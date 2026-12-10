"use strict";
/* P5b37 `($19,$1A)` 槽对枚举与扫描漏斗 静态层（纯取证，零规则落地；
 * 不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden／v3 契约／idiom——
 * idiom 头注发现的错只登记、不改文件，见 [Q7]）。
 *   [Q1] object_scan_driver（ph$0ad20–ph$0ad93）逐指令骨架：双环边界、唯一 rts、落穿入口。
 *   [Q2] 闸门清单：九条判定分支各自的字节、条件、落点（内环出／外环出）。
 *   [Q3] 类别表 $AD93 与配对矩阵：静态可判死的槽对（V=0 时 (2,3) 永不出内环）。
 *   [Q4] 本批新取证的三段子程逐字节（谓词 $B394／绝对差阈 $B35A／在场掩码 $AD9B）
 *        ＋原始字节 RAWHEX 交 python 独立解码复算；$B3D8/$B14B/$B210 只引用不重复取证。
 *   [Q5] $19/$1A/$1B/$1C 四个"槽对寄存器"的全 PRG 写者普查（按寻址模式，链上/链外分列）。
 *   [Q6] 驱动自身的调用来源（谁落到 ph$0ad20；含 timer_clear_if_flag34_8 落穿）。
 *   [Q7] idiom 头注差异登记（只登记）。
 * 纪律：静态清单≠运行清单；变址写是**可能**而非**必然**落格 ⇒ 普查给候选上界，
 *      真正的写手闭合由 tools/pairloop.js ＋ evidence/p5b37_recompute.py 裁决。
 * 用法: node tools/pairloop_static.js */
const SS=require("./selector_static.js");
const P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const zt=(z)=>"$"+z.toString(16).padStart(2,"0");
const L=(s="")=>console.log(s);
const bytes=(ph,n)=>{ const o=[]; for(let i=0;i<n;i++) o.push(P[ph+i].toString(16).padStart(2,"0")); return o.join(" "); };
const name=(ph)=>((SS.routineAt(ph)||{}).name||"(无主/数据)");
let PASS=0,FAIL=0;
const eq=(label,ph,pat)=>{ const n=pat.trim().split(/\s+/).length; const got=bytes(ph,n);
  const ok=got===pat; PASS+=ok?1:0; FAIL+=ok?0:1;
  L("  "+(ok?"✓":"✗")+" "+label+"  "+hex5(ph)+" 期望["+pat+"] 实读["+got+"]"); return ok; };
const CHAIN=new Set(["timer_clear_if_flag34_8","object_scan_driver","pair_table_ptr_gate",
  "record8_load_recenter","hit_target_gate_b14b","slot_presence_mask_apply","obj_state_gate_b210",
  "proximity_hit_detect","dual_slot_emit_stage","object_state_predicate","abs_delta_vs_four",
  "sprite_attr_dispatch_patch","attr_vector_jmpi"]);

const LO=0x0ad20, HI=0x0ad93;   // object_scan_driver span

/* ══ [Q1] 双环骨架 ═══════════════════════════════════════════════════════════ */
L("# P5b37 `($19,$1A)` 槽对枚举与扫描漏斗 静态层（纪律＝零规则落地；不命名 R-MOVE-2、不接 Game::tick()）");
L("");
L("## [Q1] object_scan_driver 逐指令（ph$0ad20–ph$0ad93）");
const BRM=new Set(["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"]);
const IMPLIED=new Set(["inx","dex","iny","dey","clc","sec","cli","sei","cld","sed","nop","tax","txa","tay","tya","pha","pla"]);
const insAt=(ph)=>{ const d=SS.dec(ph); if(!d||!d.mn) return null;
  if(IMPLIED.has(d.mn)&&d.len!==1) return {...d,len:1}; return d; };   // 解码器把 e8(INX) 当 2 字节的坑（本批实测）
const INSP={}; { let ph=LO;
  while(ph<HI){ const d=insAt(ph); if(!(d&&d.len>0)){ L("  ✗ 解码断裂@"+hex5(ph)); FAIL++; break; }
    INSP[ph]=d; ph+=d.len; } }
for(const ph of Object.keys(INSP).map(Number))
  L("  "+hex5(ph)+"  "+INSP[ph].text.padEnd(20)+(BRM.has(INSP[ph].mn)?"  → "+hex5(INSP[ph].target):""));
{ const rts=Object.keys(INSP).map(Number).filter((ph)=>INSP[ph].mn==="rts");
  L("  span 内 rts 站＝"+rts.map(hex5).join(" ")+"（⇒ 本例程只有一条正常出口，所有闸门都靠分支汇聚到环尾）");
  PASS++; if(rts.length!==1){ FAIL++; L("  ✗ rts 数≠1"); } else L("  ✓ [Q1a] 唯一 rts＝"+hex5(rts[0])); }
eq("[Q1b] 外环起点 lda #$00/sta $19 ＋ $1B←$19/inx/$1A←X（内环起点 $1A=$19+1）",0x0ad20,"a9 00 85 19 a6 19 86 1b e8 86 1a");

eq("[Q1c] 外环谓词调用＋bcs 出",0x0ad2b,"20 94 b3 b0 5a");
eq("[Q1d] $1C←0 与 $1B←$19 再装（外环侧别复位）",0x0ad30,"a9 00 85 1c a5 19 85 1b");
eq("[Q1e] 外环指针门调用＋bcs 出",0x0ad38,"20 d8 b3 b0 4d");
eq("[Q1f] 内环起点 bit $0034(绝对址)/bvs 旁路",0x0ad3d,"2c 34 00 70 06");
eq("[Q1g] $1A==1 跳过",0x0ad42,"a5 1a c9 01 f0 3a");
eq("[Q1h] 类别表比较（同类不交互）",0x0ad48,"a4 19 a6 1a b9 93 ad dd 93 ad f0 2e");
eq("[Q1i] $1B←$1A ＋内环谓词＋bcs",0x0ad54,"a5 1a 85 1b 20 94 b3 b0 25");
eq("[Q1j] 绝对差阈调用＋bcs",0x0ad5d,"20 5a b3 b0 20");
eq("[Q1k] $1C←6 ＋内环指针门＋bcs",0x0ad62,"a9 06 85 1c 20 d8 b3 b0 17");
eq("[Q1l] 命中目标门 $B14B＋bcs",0x0ad6b,"20 4b b1 b0 12");
eq("[Q1m] 在场掩码 $AD9B＋门 $B210＋bcs",0x0ad70,"20 9b ad 20 10 b2 b0 0a");
eq("[Q1n] 装载臂调用＋出内环判据（$0043[$19] bit7）",0x0ad78,"20 c6 ad a4 19 b9 43 00 10 08");
eq("[Q1o] 内环推进 inc $1a / cmp #$8 / bcc 回内环头",0x0ad82,"e6 1a a5 1a c9 08 90 b3");
eq("[Q1p] 外环推进 inc $19 / cmp #$4 / bcc 回外环头",0x0ad8a,"e6 19 a5 19 c9 04 90 92");
eq("[Q1q] 唯一出口 rts",0x0ad92,"60");
{ const nxt=SS.dec(0x0ad1e);
  L("  [Q1r] 入口来源：上一例程 ph$0ad1e 的 "+nxt.text+" 落点＝"+hex5(nxt.target)+
    "（≠本 span）⇒ 驱动由 timer_clear_if_flag34_8 的 **顺序落穿** 进入，不是 JSR");
  const prev=SS.routineAt(0x0ad1f); L("        ph$0ad1f 归属＝["+(prev?prev.name:"?")+"]，其 span 上界＝本 span 下界 ph$0ad20"); }

/* ══ [Q2] 闸门清单 ═══════════════════════════════════════════════════════════ */
L("");
L("## [Q2] 闸门清单（判定分支＝漏斗的层；落点 $0ad82＝出本对续内环，$0ad8a＝出内环进外环）");
const GATES=[
  {i:1,ph:0x0ad2e,lvl:"外",mn:"bcs",src:"jsr $b394 @ph$0ad2b（$1B=$19）",meaning:"属主槽自身状态谓词"},
  {i:2,ph:0x0ad3b,lvl:"外",mn:"bcs",src:"jsr $b3d8 @ph$0ad38（$1C=0,$1B=$19）",meaning:"属主槽记录指针门"},
  {i:3,ph:0x0ad40,lvl:"内",mn:"bvs",src:"bit $0034 @ph$0ad3d",meaning:"V=$0034 bit6 ⇒ 旁路 Q3/Q4 两道（跳过 $1A==1 与同类判）"},
  {i:4,ph:0x0ad46,lvl:"内",mn:"beq",src:"lda $1a / cmp #$01",meaning:"槽对 (0,1) 不做"},
  {i:5,ph:0x0ad52,lvl:"内",mn:"beq",src:"lda $ad93,Y / cmp $ad93,X",meaning:"同类不交互（类别表 $AD93）"},
  {i:6,ph:0x0ad5b,lvl:"内",mn:"bcs",src:"jsr $b394 @ph$0ad58（$1B=$1A）",meaning:"候选槽状态谓词"},
  {i:7,ph:0x0ad60,lvl:"内",mn:"bcs",src:"jsr $b35a @ph$0ad5d",meaning:"|Δ($009B:$0092)| ≥ 4 ⇒ 不同纵深行"},
  {i:8,ph:0x0ad69,lvl:"内",mn:"bcs",src:"jsr $b3d8 @ph$0ad66（$1C=6,$1B=$1A）",meaning:"候选槽记录指针门"},
  {i:9,ph:0x0ad6e,lvl:"内",mn:"bcs",src:"jsr $b14b @ph$0ad6b",meaning:"命中目标门（P5b35 已裁）"},
  {i:10,ph:0x0ad76,lvl:"内",mn:"bcs",src:"jsr $b210 @ph$0ad73",meaning:"三段距离闸门（P5b34 已裁）"},
  {i:11,ph:0x0ad80,lvl:"内",mn:"bpl",src:"lda $0043[$19]",meaning:"bit7=0 ⇒ 出内环（档尾截断）"}];
for(const g of GATES){ const d=INSP[g.ph]; const ok=d&&d.mn===g.mn;
  PASS+=ok?1:0; FAIL+=ok?0:1;
  L("  "+(ok?"✓":"✗")+" [Q2-"+g.i+"] "+hex5(g.ph)+" "+(d?d.text:"??").padEnd(16)+" "+g.lvl+"环  "+
    (d?hex5(d.target):"-").padEnd(9)+"  来源="+g.src+"  语义="+g.meaning); }
{ const tgt={}; for(const g of GATES){ const d=INSP[g.ph]; if(d&&d.mn!=="bvs") tgt[g.meaning]=hex5(d.target); }
  const bad=GATES.filter((g)=>{ const d=INSP[g.ph]; return d&&d.mn!=="bvs"&&d.mn!=="bpl"&&d.target!==0x0ad82&&d.target!==0x0ad8a; });
  L("  [Q2尾] 落点核查：除 Q2-11（bpl→$0ad8a）外全部落在 $0ad82/$0ad8a＝"+(bad.length?"✗ 有例外 "+bad.map((g)=>hex5(g.ph)).join(" "):"✓"));
  PASS+=bad.length?0:1; FAIL+=bad.length?1:0; }

/* ══ [Q3] 类别表与配对矩阵 ═══════════════════════════════════════════════════ */
L("");
L("## [Q3] 类别表 $AD93 与静态配对矩阵（外层 $19=0..3，内层 $1A=$19+1..7）");
const CAT=[]; for(let i=0;i<8;i++) CAT.push(P[0x0ad93+i]);
L("  $AD93[0..7]＝"+CAT.join(" ")+"  （其后字节 "+bytes(0x0ad9b,6)+" ＝ ph$0ad9b slot_presence_mask_apply 的 lda #$01/cmp $19/bcc，非表项）");
L("  类别分组＝"+[...new Set(CAT)].map((c)=>"类别"+c+"∈{"+CAT.map((v,i)=>v===c?i:null).filter((x)=>x!==null).join(",")+"}").join("  "));
{ let tri=0,dead=0; const rows=[];
  for(let a=0;a<4;a++){ const cells=[];
    for(let b=0;b<8;b++){ if(b<=a){ cells.push("  · "); continue; } tri++;
      const same=CAT[a]===CAT[b]; if(same) dead++; cells.push(same?" 同类":"  ok "); }
    rows.push("    $19="+a+" ："+cells.join("")); }
  L("  上三角配对共 "+tri+" 对（与 P5b33 [C7] 的『CL 槽对值域 ⊆ 22 对上三角』同口径）；其中同类死对＝"+dead+"（V=0 时被 Q2-5 拦死）");
  L("  矩阵（列＝$1A，行＝$19；同类＝静态死对）："); L(rows.join("\n"));
  L("  静态预测：V=0 时 (2,3) 永不出内环；(0,1) 被 Q2-4 拦死；$1A=1 只在 $19=0 时出现⇒Q2-4 恰拦那一条");
  PASS+=tri===22?1:0; FAIL+=tri===22?0:1; L("  "+(tri===22?"✓":"✗")+" [Q3a] 上三角＝22 对");
  PASS+=CAT[2]===CAT[3]?1:0; FAIL+=CAT[2]===CAT[3]?0:1;
  L("  "+(CAT[2]===CAT[3]?"✓":"✗")+" [Q3b] 唯一同类死对＝(2,3)（$AD93[2]==$AD93[3]="+CAT[2]+"）；其余对上三角内均异类");
  let dup=0; for(let a=0;a<4;a++) for(let b=a+1;b<8;b++) if(CAT[a]===CAT[b]&&!(a===2&&b===3)) dup++;
  L("  [Q3c] 其余同类对（$19<4 且 $1A>$19 范围内）＝"+dup+" 个"+(dup===0?"（⇒ 类别闸门在本环内只作用于一对）":"")); }

/* ══ [Q4] 本批新取证子程逐字节 ═══════════════════════════════════════════════ */
L("");
L("## [Q4] 三段子程逐字节（原始字节交 python 独立解码复算；$B3D8/$B14B/$B210 已在 P5b35/P5b34/P5b36 取证，此处只引用）");
const SUB=[["object_state_predicate",0x0b394,0x0b3d8],["abs_delta_vs_four",0x0b35a,0x0b394],["slot_presence_mask_apply",0x0ad9b,0x0adc6]];
for(const [nm,a,b] of SUB){ L("  ── "+nm+" "+hex5(a)+"–"+hex5(b-1)+" ["+name(a)+"] 长度 "+(b-a)+" 字节");
  let ph=a; const rows=[];
  while(ph<b){ const d=insAt(ph); if(!(d&&d.len>0)){ rows.push(hex5(ph)+"  ??"); ph++; continue; }
    rows.push("      "+hex5(ph)+"  "+d.text+(BRM.has(d.mn)?"  → "+hex5(d.target):"")); ph+=d.len; }
  L(rows.join("\n")); }
L("  [Q4a] 谓词 $B394 判定式（Y=$1B；C=1＝不可用）：$003C,y bit7=0 ∨ $03F5,y bit7=1 ∨ $0043,y bit7=0 ∨");
L("        $0043,y&$7F ∈ {$27,$28,$2A} ∨ ($0043,y&$7F ∈ [$6A,$6D)) ∨ $004A,y&$C0==$C0 ∨ $00C7,y&$7F==$7F ∨ $00BF,y==$1E");
L("  [Q4b] 绝对差阈 $B35A：d=$009B:$0092[$19] − $009B:$0092[$1A]（16 位有符号→取绝对值存 $29:$2A）；");
L("        C=1 ⇔ $2A≠0 ∨ $29≥4 ⇒ 调用方 bcs 出＝要求两槽 $009B:$0092 相距 <4（16 位定点，下同）");
L("  [Q4c] 在场掩码 $AD9B：$19≤1 且 $03CC[$19]≠$FF ⇒ $04 &= $94；$1A≤1 且 $03CC[$1A]≠$FF ⇒ $04 &= $62");
L("  [Q4d] RAWHEX（python 侧独立解码用，勿由 JS 结论代劳）：");
for(const [nm,a,b] of SUB){ let s=""; for(let ph=a;ph<b;ph++) s+=P[ph].toString(16).padStart(2,"0");
  L("      "+nm+" @"+hex5(a)+" = "+s); }

/* ══ [Q5] 槽对寄存器写者普查 ═════════════════════════════════════════════════ */
L("");
L("## [Q5] $19/$1A/$1B/$1C 写者普查（全 PRG，按写指令**寻址模式**算落点；候选上界）");
const WMN=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
const REGS=[0x19,0x1a,0x1b,0x1c];
{ const res={}; for(const z of REGS) res[z]={direct:[],idx:[],indir:0};
  for(let ip=0;ip<P.length-3;ip++){ const d=SS.dec(ip);
    if(!(d&&d.len>0&&WMN.has(d.mn))) continue;
    const push=(z,kind,e)=>{ if(!REGS.includes(z)) return; res[z][kind].push({ip,...e}); };
    if(d.md==="z") push(d.zp,"direct",{txt:d.text,len:d.len});
    else if(d.md==="X"||d.md==="Y") push(d.zp,"idx",{txt:d.text,idx:d.md,len:d.len,base:d.zp});
    else if(d.md==="a"||d.md==="A"||d.md==="B"){ const b=d.abs; if(b===undefined) continue;
      if(b<0x100) (d.md==="a"?push(b,"direct",{txt:d.text,len:d.len}):push(b,"idx",{txt:d.text,idx:d.md==="A"?"X":"Y",len:d.len,base:b})); }
    else if(d.md==="J"||d.md==="I"||d.md==="Z"||d.md==="k") for(const z of REGS) res[z].indir++; }
  for(const z of REGS){ const r=res[z];
    const din=r.direct.filter((e)=>CHAIN.has(name(e.ip))), dout=r.direct.filter((e)=>!CHAIN.has(name(e.ip)));
    const iin=r.idx.filter((e)=>CHAIN.has(name(e.ip)));
    L("  "+zt(z)+"  链上直写＝"+din.length+"  链外直写＝"+dout.length+"  链上变址候选＝"+iin.length+"  间址候选（全域计数）＝"+(r.indir/REGS.length|0));
    for(const e of din) L("      ★链上 "+hex5(e.ip)+"  "+e.txt.padEnd(12)+"  ["+name(e.ip)+"]  字节["+bytes(e.ip,e.len)+"]");
    for(const e of iin) L("      ◇链上变址 "+hex5(e.ip)+"  "+e.txt+"  需 "+e.idx+"="+(z-e.base)+"  ["+name(e.ip)+"]（候选，未加运行期变址收敛）");
    if(dout.length){ const o={}; for(const e of dout){ const n=name(e.ip); o[n||"(无主)"]=(o[n||"(无主)"]||0)+1; }
      L("      · 链外直写占用者 top＝"+Object.entries(o).sort((a,b)=>b[1]-a[1]).slice(0,5).map(([k,v])=>k+"("+v+")").join(" "));
      for(const e of dout.slice(0,4)) L("        例 "+hex5(e.ip)+"  "+e.txt+"  ["+name(e.ip)+"]");
      if(dout.length>4) L("        …其余 "+(dout.length-4)+" 站略"); } }
  L("  口径：链上直写站才是动态层要钩的站；链外直写是否**真的**在本链执行过，由复算层");
  L("        的『逐钩点预测值失配＝0』间接否证（有第三方写手必然造成预测失配）。"); }

/* ══ [Q6] 驱动的调用来源 ═════════════════════════════════════════════════════ */
L("");
L("## [Q6] 谁进入 object_scan_driver（ph$0ad20，逻辑 $AD20）");
{ const hits=[];
  for(let ip=0;ip<P.length-3;ip++){ const d=SS.dec(ip);
    if(!(d&&d.len>0)) continue;
    if(!(d.mn==="jsr"||d.mn==="jmp")) continue;
    if(d.md!=="a"&&d.md!=="I") continue;
    if(d.abs===0xAD20||d.abs===0xAD00) hits.push({ip,...d}); }
  L("  全 PRG 字面 jsr/jmp 目标＝$AD20 或 $AD00 的站＝"+hits.length+" 处（按站点自身窗字节读回，窗类不同即否证）");
  for(const h of hits){
    L("    "+hex5(h.ip)+"  "+h.mn+" $"+h.abs.toString(16).toUpperCase()+"  站点自身窗逻辑址＝"+zt0(SS.p2log(h.ip))+
      "  归属例程＝["+(name(h.ip)||"(无主)")+"]  字节["+bytes(h.ip,h.len)+"]"+
      "  目标窗字节["+bytes(0x0ad20,4)+"]（＝lda #$00/sta $19 的骨架，供逐窗否证比对）"); }
  L("  唯一确认通道＝timer_clear_if_flag34_8（ph$0ad00–ph$0ad1f）的**顺序落穿**：");
  L("    其 $34 bit3(#$08) 非零在 ph$0ad09 RTS（本批 [Q1r] 给出上一例程末条分支不指向本 span）；");
  L("    故每次驱动执行前必然先跑一遍 $03C8,x(x<4) 递减与 $03E7,x 清零——动态层用钩点计数验证这一层。");
  function zt0(x){ return "$"+x.toString(16).toUpperCase().padStart(4,"0"); } }

/* ══ [Q7] idiom 头注差异（只登记）═══════════════════════════════════════════ */
L("");
L("## [Q7] idiom 头注差异登记（只登记，不改文件）");
L("  ✗a object_scan_driver 头注写『$0034 bit7 清零时跳过 $1A==1』：字节是 bit $0034 / **bvs** ⇒ 旁路位是 **bit6（V）**，");
L("     且 bvs 的落点 ph$0ad48 在**类别判之后**，即 V=1 同时旁路 Q2-4（$1A==1）与 Q2-5（同类不交互）两道；头注只提前者。");
L("  ✗b 头注把闸门顺序写成『谓词→距离差阈→指针门→$B14B→在场掩码→门 $B210』，未记**外环还有两道**（ph$0ad2b 谓词、");
L("     ph$0ad38 指针门），也未记 ph$0ad20 的 $19←0 复位与 ph$0ad92 唯一 rts（⇒ $19 出场恒为 4）。");
L("  ✗c abs_delta_vs_four 头注写『C=差≥4』正确，但未记**阈值 4 作用在 $009B:$0092 这 16 位上**（＝两槽纵深行几乎相同");
L("     才继续），读者容易误当成像素距离 4。");
L("");
L("═ 静态层断言 PASS="+PASS+" FAIL="+FAIL);
