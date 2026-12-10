"use strict";
/* P5b36 三段距离比较的 16 位操作数与阈值的「最后写者」 静态层（纯取证，零规则落地；
 * 不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden／v3 契约／idiom——idiom 头注
 * 发现的错只登记、不改文件，见 [V6]）。
 *   [V1] record8_load_recenter（含其前置 pair_table_ptr_gate，phys$0b3d8–0x0b4d0）逐指令
 *        ＋全部 sta/inc 写站 ＋ X∈{0,6} 变址展开 ⇒ 该例程的写覆盖面（并否证「有空隙」的说法）。
 *   [V2] 六条比较路（三段 × 两路）的操作数/阈值角色表：逐路把 lda/sbc/cmp 的实读字节钉死，
 *        给出 A(高:低)/B(高:低)/正阈值/负阈值所在单元，并汇总 24 个零页单元的角色。
 *   [V3] 24 格写者普查（全 PRG，按**寻址模式**判定归属，含「基址不在窗内、变址后落窗」一类）
 *        ⇒ 扫描链上/链外分列；P5b34 [G6] 的普查只按 base==cell 认变址，本层补上这个盲区。
 *   [V4] 记录来源链（$00BF→页表 $B4D2→记录指针 $2B:$2C→8 字节）与 8 字节→12 格的映射公式
 *        ＋重定心/镜像公式；同时把 phys$0b3d8–0x0b4d0 的原始字节打出来交给 python 独立解码复算。
 *   [V5] 对 P5b34 [G6] 的勘正登记（只登记）。
 *   [V6] idiom 头注差异登记（只登记不改文件）。
 * 纪律：静态清单≠运行清单；变址/间址写是**可能**而非**必然**落窗 ⇒ 普查给的是候选上界，
 *      真正的「最后写者」由 tools/awrite.js 的 bus.write 反解 ＋ evidence/p5b36_recompute.py 裁决。
 * 用法: node tools/awrite_static.js */
const SS=require("./selector_static.js");
const P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const L=(s="")=>console.log(s);
const bytes=(ph,n)=>{ const o=[]; for(let i=0;i<n;i++) o.push(P[ph+i].toString(16).padStart(2,"0")); return o.join(" "); };
let PASS=0, FAIL=0;
const eq=(label,ph,pat)=>{ const n=pat.trim().split(/\s+/).length; const got=bytes(ph,n);
  const ok=got===pat; PASS+=ok?1:0; FAIL+=ok?0:1;
  L("  "+(ok?"✓":"✗")+" "+label+"  "+hex5(ph)+" 期望["+pat+"] 实读["+got+"]"); return ok; };
const name=(ph)=>((SS.routineAt(ph)||{}).name||"(无主/数据)");
/* 扫描链上的例程（口径＝P5b35 [H7] 已证的驱动链，按 idiom 名取） */
const CHAIN=new Set(["timer_clear_if_flag34_8","object_scan_driver","pair_table_ptr_gate",
  "record8_load_recenter","hit_target_gate_b14b","slot_presence_mask_apply","obj_state_gate_b210",
  "proximity_hit_detect","dual_slot_emit_stage","object_state_predicate","abs_delta_vs_four",
  "sprite_attr_dispatch_patch","attr_vector_jmpi"]);

/* ══ [V1] record8 写覆盖面 ═══════════════════════════════════════════════════ */
L("# P5b36 距离比较操作数的最后写者 静态层（起点 HEAD 见 evidence/p5b36_operand_provenance.md §0）");
L("");
L("## [V1] pair_table_ptr_gate＋record8（ph$0b3d8–ph$0b4d0）逐指令与写覆盖面");
const R8_LO=0x0b3d8, R8_HI=0x0b4d0;
const dec={}; { let ph=R8_LO;
  while(ph<R8_HI){ const d=SS.dec(ph); if(!(d&&d.len>0)){ L("  ✗ 解码断裂@"+hex5(ph)); FAIL++; break; }
    dec[ph]=d; ph+=d.len; } }
const WMN=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
const WRITES=[]; { for(const k of Object.keys(dec).map(Number)){ const d=dec[k];
  if(!WMN.has(d.mn)) continue;
  let base=null, idx="";
  if(d.md==="z"||d.md==="Z"){ base=d.zp; idx=(d.md==="Z"?"X":""); }
  else if(d.md==="X"){ base=d.zp; idx="X"; }
  else if(d.md==="Y"){ base=d.zp; idx="Y"; }
  else if(d.md==="a"||d.md==="A"||d.md==="B"){ base=d.abs; idx=d.md==="A"?"X":(d.md==="B"?"Y":""); }
  if(base===undefined||base===null) continue;
  WRITES.push({ip:k,mn:d.mn,base,idx,txt:d.text}); } }
for(const w of WRITES) L("  写站 "+hex5(w.ip)+"  "+w.txt.padEnd(14)+"  base=$"+w.base.toString(16)+
  (w.idx?" +"+w.idx:"")+(w.idx==="X"?("   ⟶ X=0:$"+(w.base&0xff).toString(16)+" / X=6:$"+((w.base+6)&0xff).toString(16)):"   （直写，与 X 无关）")+
  "   ["+name(w.ip)+"]");
L("");
{ /* 展开 X∈{0,6}：只取零页变址 sta（record8 的全部数据写都是 sta *,X） */
  const exp=(X)=>{ const s=new Set(); for(const w of WRITES){ if(w.mn!=="sta"||w.idx!=="X"||w.base>0xff) continue;
      s.add((w.base+X)&0xff); } return [...s].sort((a,b)=>a-b); };
  const a=exp(0), b=exp(6);
  const wantA=[0x08,0x09,0x0a,0x0b,0x0c,0x0d,0x1d,0x1e,0x1f,0x20,0x21,0x22];
  const wantB=wantA.map((v)=>v+6);
  const okA=JSON.stringify(a)===JSON.stringify(wantA), okB=JSON.stringify(b)===JSON.stringify(wantB);
  PASS+=okA?1:0; FAIL+=okA?0:1;
  L("  ["+(okA?"✓":"✗")+"] X=$1C=0（外环，行指针 $1B=$19）展开写格＝"+a.map((v)=>"$"+v.toString(16)).join(" "));
  PASS+=okB?1:0; FAIL+=okB?0:1;
  L("  ["+(okB?"✓":"✗")+"] X=$1C=6（内环，行指针 $1B=$1A）展开写格＝"+b.map((v)=>"$"+v.toString(16)).join(" "));
  L("  ⇒ 两半段装载＋重定心＋镜像＋关卡基合计覆盖 **24 格无空隙**：$08–$0D $0E–$13 $1D–$22 $23–$28。");
  L("     （P5b36 前置笔记曾按「只数半段装载的 8 条 sta」推得空隙 $09/$0C/$0F/$12/$1E/$21/$24/$27，");
  L("      实为**重定心尾段**的 sta $21,X/sta $0C,X/sta $1E,X/sta $09,X 在高字节页补的 −$100 修正写。见 [V5]。）");
  eq("[V1a] 半段1 四条装载 sta $1d,x/$1f,x/$20,x/$22,x",0x0b417,"95 1d b1 2b 95 1f c8 b1 2b 95 20 c8 b1 2b 95 22");
  eq("[V1b] 半段2 四条装载 sta $8,x/$a,x/$b,x/$d,x",0x0b43a,"95 08 c8 b1 2b 95 0a c8 b1 2b 95 0b c8 b1 2b 95 0d");
  eq("[V1c] 重定心 sta $20,x…sta $21,x",0x0b459,"b5 20 08 18 79 ad 00 95 20 b9 b6 00 69 00 28 10 03 18 69 ff 95 21");
  eq("[V1d] 重定心 sta $b,x…sta $c,x",0x0b46f,"b5 0b 08 18 79 ad 00 95 0b b9 b6 00 69 00 28 10 03 18 69 ff 95 0c");
  eq("[V1e] 镜像取反两站 sta $1d,x / sta $8,x",0x0b48a,"b5 1d 18 75 1f 49 ff 18 69 01 95 1d b5 08 18 75 0a 49 ff 18 69 01 95 08");
  eq("[V1f] 关卡基 sta $1d,x…sta $1e,x / sta $8,x…sta $9,x",0x0b4a2,"b5 1d 08 18 79 77 00 95 1d b9 80 00 69 00 28 10 03 18 69 ff 95 1e b5 08 08 18 79 77 00 95 08 b9 80 00 69 00 28 10 03 18 69 ff 95 09");
  eq("[V1g] 空记录两条 $7F 短路 beq $b434 / beq $b457",0x0b413,"c9 7f f0 1d");
  eq("[V1h] 尾段落点 ph$0b434 与 ph$0b457",0x0b434,"b1 2b c9 7f f0 1d");
  eq("[V1i] 记录指针为零 ⇒ jmp $b4d0（sec/rts）",0x0b405,"05 2b d0 03 4c d0 b4"); }
L("  控制流要点（本批新增口径）：半段短路的 beq 落点 ph$0b434/ph$0b457 都在**重定心尾段之前**，");
L("  ⇒ 半段空记录只跳过那 4 条装载与那条 $04 在场位 ORA，**重定心/镜像/关卡基照常执行**，");
L("  ⇒ 空记录那一侧的 12 格会被「陈旧值＋本帧相机＋本帧关卡基」再算一遍（新鲜度问题的机制候选）。");
L("");

/* ══ [V2] 六路比较的操作数/阈值角色 ═══════════════════════════════════════════ */
L("## [V2] 六条比较路（三段×两路）：A/B 两侧 16 位操作数与正负阈值（逐路字节断言）");
const PATHS=[
  {id:"s0c1",seg:0,enb:"$04 bit0",al:0x0e,ah:0x0f,bl:0x08,bh:0x09,tp:0x1c,tn:0x10,dead:0x0a,
    ldaAl:0x0b21e,sbcBl:0x0b221,ldaAh:0x0b225,sbcBh:0x0b227,neg:0x0b22d,negThr:0x0b230,dec:0x0b23a,
    patAl:"a5 0e",patBl:"e5 08",patAh:"a5 0f",patBh:"e5 09",patDec:"c5 1c",note:"阈值恒取 $1C（＝扫描环写的常数 6）；ph$0b21c/ph$0b232 两条 sta $1b 是死写"},
  {id:"s0c2",seg:0,enb:"$04 bit0",al:0x11,ah:0x12,bl:0x0b,bh:0x0c,tp:0x0d,tn:0x13,dead:null,
    ldaAl:0x0b242,sbcBl:0x0b245,ldaAh:0x0b249,sbcBh:0x0b24b,neg:0x0b24f,negThr:0x0b254,dec:0x0b25e,
    patAl:"a5 11",patBl:"e5 0b",patAh:"a5 12",patBh:"e5 0c",patDec:"c5 1b",note:""},
  {id:"s1c1",seg:1,enb:"$04 bit1",al:0x0e,ah:0x0f,bl:0x1d,bh:0x1e,tp:0x1f,tn:0x10,dead:null,
    ldaAl:0x0b280,sbcBl:0x0b283,ldaAh:0x0b287,sbcBh:0x0b289,neg:0x0b28f,negThr:0x0b292,dec:0x0b29c,
    patAl:"a5 0e",patBl:"e5 1d",patAh:"a5 0f",patBh:"e5 1e",patDec:"c5 1b",note:""},
  {id:"s1c2",seg:1,enb:"$04 bit1",al:0x11,ah:0x12,bl:0x20,bh:0x21,tp:0x22,tn:0x13,dead:null,
    ldaAl:0x0b2a4,sbcBl:0x0b2a7,ldaAh:0x0b2ab,sbcBh:0x0b2ad,neg:0x0b2b3,negThr:0x0b2b6,dec:0x0b2c0,
    patAl:"a5 11",patBl:"e5 20",patAh:"a5 12",patBh:"e5 21",patDec:"c5 1b",note:""},
  {id:"s2ca",seg:2,enb:"$04 bit2",al:0x23,ah:0x24,bl:0x08,bh:0x09,tp:0x0a,tn:0x25,dead:null,
    ldaAl:0x0b2e2,sbcBl:0x0b2e5,ldaAh:0x0b2e9,sbcBh:0x0b2eb,neg:0x0b2f1,negThr:0x0b2f4,dec:0x0b2fe,
    patAl:"a5 23",patBl:"e5 08",patAh:"a5 24",patBh:"e5 09",patDec:"c5 1b",note:""},
  {id:"s2cb",seg:2,enb:"$04 bit2",al:0x26,ah:0x27,bl:0x0b,bh:0x0c,tp:0x0d,tn:0x28,dead:null,
    ldaAl:0x0b306,sbcBl:0x0b309,ldaAh:0x0b30d,sbcBh:0x0b30f,neg:0x0b315,negThr:0x0b318,dec:0x0b322,
    patAl:"a5 26",patBl:"e5 0b",patAh:"a5 27",patBh:"e5 0c",patDec:"c5 1b",note:""}];
const zt=(z)=>"$"+z.toString(16).padStart(2,"0");
for(const p of PATHS){
  const o1=bytes(p.ldaAl,2)===p.patAl, o2=bytes(p.sbcBl,2)===p.patBl, o3=bytes(p.ldaAh,2)===p.patAh,
        o4=bytes(p.sbcBh,2)===p.patBh, o5=bytes(p.dec,2)===p.patDec;
  const all=o1&&o2&&o3&&o4&&o5; PASS+=all?1:0; FAIL+=all?0:1;
  L("  ["+(all?"✓":"✗")+"] "+p.id+" 使能="+p.enb+"  A="+zt(p.ah)+":"+zt(p.al)+"  B="+zt(p.bh)+":"+zt(p.bl)+
    "  正阈值="+zt(p.tp)+(p.dead?("（死写 "+zt(p.dead)+"）"):"")+"  负阈值="+zt(p.tn)+"  判定@"+hex5(p.dec)+
    (p.note?"   ⟨"+p.note+"⟩":""));
  if(p.dead){ const d1=bytes(p.dec-0x0b23a+0x0b21c,2)==="85 1b", d2=bytes(0x0b232,2)==="85 1b";
    PASS+=(d1&&d2)?1:0; FAIL+=(d1&&d2)?0:1;
    L("      ["+(d1&&d2?"✓":"✗")+"] 该路正/负两条 sta $1b（ph$0b21c/ph$0b232）确实是死写，判定读 cmp $1c"); }
}
{ const side=(z)=>(z>=0x0e&&z<=0x13)||(z>=0x23&&z<=0x28)?"X=6 侧（槽 $1A 的记录）":
                    (z>=0x08&&z<=0x0d)||(z>=0x1d&&z<=0x22)?"X=0 侧（槽 $19 的记录）":"(窗外)";
  const aSide=new Set(PATHS.map((p)=>side(p.al))), bSide=new Set(PATHS.map((p)=>side(p.bl)));
  const uniform=aSide.size===1&&[...aSide][0].startsWith("X=6")&&bSide.size===1&&[...bSide][0].startsWith("X=0");
  PASS+=uniform?1:0; FAIL+=uniform?0:1;
  L("  ["+(uniform?"✓":"✗")+"] 六路的 A 侧全部落在 **X=6 侧 12 格**、B 侧全部落在 **X=0 侧 12 格**（无混侧）");
  const used=new Set(); for(const p of PATHS) for(const z of [p.al,p.ah,p.bl,p.bh,p.tp,p.tn]) used.add(z);
  const cells=[]; for(const z of [0x08,0x09,0x0a,0x0b,0x0c,0x0d,0x0e,0x0f,0x10,0x11,0x12,0x13,
      0x1d,0x1e,0x1f,0x20,0x21,0x22,0x23,0x24,0x25,0x26,0x27,0x28]) if(!used.has(z)) cells.push(zt(z));
  PASS+=cells.length?0:1; FAIL+=cells.length?1:0;
  L("  ["+(cells.length?"✗":"✓")+"] 24 格全部被六路以「操作数」或「阈值」身份引用；未被引用＝"+(cells.length?cells.join(" "):"无"));
  const both=[]; for(const p of PATHS) for(const z of [p.al,p.ah,p.bl,p.bh]) if([p.tp,p.tn].includes(z)) both.push(p.id+":"+zt(z));
  L("  · 同格既当操作数又当阈值（阈值的写入面与操作数同一）＝"+(both.length?both.join(" "):"无"));
}
{ /* 每侧 12 格 = 两条 8 字节记录半段的展开：给出角色 */
  const ROLE={0x08:"半段2 位置低（rec4，经镜像＋关卡基）",0x09:"半段2 位置高（重定心尾段）",
    0x0a:"半段2 位移 rec5（阈值）",0x0b:"半段2 相机锚低（rec6＋$00AD）",0x0c:"半段2 相机锚高（重定心尾段）",
    0x0d:"半段2 位移 rec7（阈值）",0x1d:"半段1 位置低（rec0，经镜像＋关卡基）",0x1e:"半段1 位置高（重定心尾段）",
    0x1f:"半段1 位移 rec1（阈值）",0x20:"半段1 相机锚低（rec2＋$00AD）",0x21:"半段1 相机锚高（重定心尾段）",
    0x22:"半段1 位移 rec3（阈值）"};
  L("  X=0 侧 12 格角色（X=6 侧整体 +6 同构）：");
  for(const k of Object.keys(ROLE).map(Number).sort((a,b)=>a-b)) L("    "+zt(k)+" ＝ "+ROLE[k]);
  L("  ⇒ 若最后写者确为 record8，则 8 字节记录＝**两条同构半段**（位置低/位移/相机锚低/阈值），");
  L("    三段分别是 s0=两侧半段2 ↔ 半段2、s1=X6 半段2 ↔ X0 半段1、s2=X6 半段1 ↔ X0 半段2（交叉）。");
}
L("");

/* ══ [V3] 24 格写者普查（寻址模式口径）═══════════════════════════════════════ */
L("## [V3] 24 格写者普查（全 PRG；**按写指令寻址模式算落点**，含 base 不在窗内而变址落窗者）");
L("  口径：写手指令的**模式与基址**全部由 SS.dec() 解码得到（不再自建操作码表——");
L("     本批首版自建表把 $86/$a6/$84/$a4 当成 zp,X 模式，凭空造出 stx $1b 的『变址落 $1d』假站，");
L("     已废弃）。变址写是『可能落格』而非『必然落格』⇒ 未加运行期 X/Y 的普查是**候选上界**；");
L("     本链的 X＝$1C 只取 0/6（P5b35 [H4] 已证：扫描环 ph$0ad32 写 0、ph$0ad64 写 6），");
L("     故另给一列『按 X∈{0,6} 收敛后的链上变址站』，这一列才是与动态可比的。");
const WIN=[0x08,0x09,0x0a,0x0b,0x0c,0x0d,0x0e,0x0f,0x10,0x11,0x12,0x13,
  0x1d,0x1e,0x1f,0x20,0x21,0x22,0x23,0x24,0x25,0x26,0x27,0x28];
const inWin=(z)=>WIN.includes(z);
{ const direct=[],idx=[],indir=[];
  for(let ip=0;ip<P.length-3;ip++){ const d=SS.dec(ip);
    if(!(d&&d.len>0&&WMN.has(d.mn))) continue;
    if(d.md==="z"){ if(inWin(d.zp)) direct.push({ip,base:d.zp,txt:d.text,len:d.len}); }
    else if(d.md==="X"||d.md==="Y"){ idx.push({ip,base:d.zp,txt:d.text,idx:d.md,len:d.len}); }
    else if(d.md==="a"||d.md==="A"||d.md==="B"){ const b=d.abs; if(b===undefined) continue;
      if(b<0x100&&d.md==="a"&&inWin(b)) direct.push({ip,base:b,txt:d.text,len:d.len});
      else if(b<0x100) idx.push({ip,base:b,txt:d.text,idx:d.md==="A"?"X":"Y",len:d.len}); }
    else if(d.md==="J"||d.md==="I"||d.md==="Z"||d.md==="k") indir.push({ip,txt:d.text,len:d.len}); }
  L("  全 PRG 存储/RMW 指令分类：直写落 24 格窗＝"+direct.length+" 站；零页/低页变址候选＝"+idx.length+
    " 站；间址（($29),Y 一类，静态不可枚举）＝"+indir.length+" 站。");
  const ownCnt=(arr)=>{ const o={}; for(const e of arr){ const n=name(e.ip); o[n]=(o[n]||0)+1; }
    return Object.entries(o).sort((a,b)=>b[1]-a[1]).slice(0,3).map(([k,v])=>k+"("+v+")").join(" "); };
  L("  ┌ 每格写者（链上＝P5b35 [H7] 驱动链例程；链外只给计数与占用者 top3）");
  for(const z of WIN){
    const dd=direct.filter((e)=>e.base===z), dIn=dd.filter((e)=>CHAIN.has(name(e.ip))), dOut=dd.filter((e)=>!CHAIN.has(name(e.ip)));
    const iAll=idx.filter((e)=>z>=e.base);
    const iIn=iAll.filter((e)=>CHAIN.has(name(e.ip)));
    const iConv=iIn.filter((e)=>e.idx==="X"&&[0,6].includes(z-e.base));
    L("  │ "+zt(z)+"  链上直写 "+String(dIn.length)+"  链上变址 "+String(iIn.length)+"（X∈{0,6} 收敛后 "+String(iConv.length)+
      "）  链外直写 "+String(dOut.length)+"  链外变址候选 "+String(iAll.length-iIn.length));
    for(const e of dIn) L("  │      ★链上直写 "+hex5(e.ip)+"  "+e.txt+"  ["+name(e.ip)+"]  字节["+bytes(e.ip,e.len)+"]");
    for(const e of iConv) L("  │      ★链上变址 "+hex5(e.ip)+"  "+e.txt+"  需 X="+(z-e.base)+
      "  ["+name(e.ip)+"]  字节["+bytes(e.ip,e.len)+"]");
    if(dOut.length) L("  │      · 链外直写占用者＝"+ownCnt(dOut));
  }
  L("  └ 另：链上变址但需 X∉{0,6} 的（＝上界噪声，本链不可能由 record8 落格）站数总计＝"+
    idx.filter((e)=>CHAIN.has(name(e.ip))&&e.idx==="X").map((e)=>WIN.filter((z)=>z>=e.base&&!((z-e.base)===0||(z-e.base)===6))).reduce((a,b)=>a+b.length,0)+
    " 格次；未归入上表的链上直写窗内站＝"+direct.filter((e)=>CHAIN.has(name(e.ip))).length+" 站。");
}
L("");

/* ══ [V4] 记录来源链与映射公式 ═══════════════════════════════════════════════ */
L("## [V4] 记录来源链与 8 字节→12 格映射（复算口径；原始字节交 python 独立解码）");
{ const t=[]; for(let ph=0x0b4d2;ph<0x0b4e2;ph+=2) t.push("[$00BF="+((P[ph]|(P[ph+1]<<8)))+" → ph$"+
    (P[ph]|(P[ph+1]<<8)).toString(16).padStart(5,"0")+"]");
  L("  页表 ph$0b4d2 前 8 项（下标＝$00BF[$1B]×2）＝"+t.join(" "));
  eq("[V4a] 指针门：lda $00bf,x / asl / tay / lda $b4d2,y→$29 / lda $b4d3,y→$2a",0x0b3e6,"a6 1b bd bf 00 0a a8 b9 d2 b4 85 29 b9 d3 b4 85 2a");
  eq("[V4b] 记录指针：lda $00c7,x / asl / tay / lda ($29),y→$2b / iny / lda ($29),y→$2c / ora $2b / beq→jmp $b4d0",
    0x0b3f7,"bd c7 00 0a a8 b1 29 85 2b c8 b1 29 85 2c 05 2b d0 03 4c d0 b4");
  eq("[V4c] 掩码站 lda #$3f/#$cf（按 $1C==0）and $04/sta $04",0x0b3da,"a9 3f e0 00 f0 02 a9 cf 25 04 85 04");
  eq("[V4d] 在场位 ORA 常量（X==0→$40 否则 $10；X==0→$80 否则 $20）",0x0b428,"a9 40 e0 00 f0 02 a9 10 05 04 85 04");
  L("  映射公式（本批静态口径，动态层逐调用复算比对）：");
  L("    rec0..rec7 ＝ ($2B:$2C)[0..7]，行指针 $2B:$2C ＝ *($B4D2[$00BF[$1B]×2] + 2×$00C7[$1B])");
  L("    camLo16 = $00B6[$1B]:$00AD[$1B]（有符号）   base16 = $0080[$1B]:$0077[$1B]   mir = bit7($00C7[$1B])");
  L("    half=0: d0=rec0,d1=rec1,d2=rec2,d3=rec3    half=1: d0=rec4,d1=rec5,d2=rec6,d3=rec7（rec0/rec4==#$7F ⇒ 该半段不装载）");
  L("    X 侧格基 B0=8+X（half=1）、B1=0x1d+X（half=0）：");
  L("      posLo_pre = (mir ? -(d0+d1)&$ff : d0) ；pos16 = posLo_pre + base16 ⇒ B0/B1 ← lo，B0+1/B1+1 ← hi−(bit7(posLo_pre)?$100:0)");
  L("      cam16 = d2 + camLo16 ⇒ B0+3/B1+3 ← lo，B0+4/B1+4 ← hi−(bit7(d2)?$100:0)");
  L("      B0+2 = d1（位移）   B0+5… 阈值＝d3（未改写，仍是记录字节）");
  L("  原始字节 ph$0b3d8–ph$0b4d0（供 evidence/p5b36_recompute.py 自带解码器独立复算）：");
  const RAW=[]; for(let ph=R8_LO;ph<R8_HI;ph++) RAW.push(P[ph].toString(16).padStart(2,"0"));
  L("  RAWHEX "+RAW.join("")); }
L("");

/* ══ [V5] P5b34 [G6] 勘正登记 ═══════════════════════════════════════════════ */
L("## [V5] 对 P5b34 [G6] 的勘正登记（只登记；改不改文档由后续批次单独裁）");
L("  ✗a [G6] 每行的「变址 N 站」只统计 **base==目标格** 的变址写；record8 的 18 条 sta *,X 基址是");
L("     $08/$0A/$0B/$0D 与 $1D/$1F/$20/$22，X=6 时整体右移 6 ⇒ 落点 $0E–$13/$23–$28。");
L("     于是 [G6] 中「$23:$24 变址 0 站／$26:$27 变址 0 站／$0E:$0F 变址 0 站／$11:$12 变址 0 站」");
L("     与「$08:$09 变址 3 站、$1D:$1E 变址 3 站」都是**普查口径造成的下界**，不是「链上没有变址写者」。");
L("  ✗b 由 ✗a 直接推论：[G6] 末尾「整条扫描链上 $23..$28 只有装载臂一个写者 ⇒ 段2 闸门读到的是");
L("     上一次装载臂的缓存」这一观察**不成立**——record8（链上，且跑在闸门 ph$0ad73 之前）在 X=6");
L("     时写满 $23–$28。真实的新鲜度要看每次调用两半段是否被 #$7F 短路，由动态层逐调用裁决。");
L("  ✗c [G6] 未提阈值格（$0A/$0D/$10/$13/$1F/$22/$25/$28）与操作数格同属 record8 写覆盖面，");
L("     即「阈值是记录自带字节」若成立，其写者与操作数写者是**同一条 sta 序列**，不是两套来源。");
L("");
L("## [V6] idiom 头注差异登记（**只登记、不改文件**）");
L("  ✗a record8_load_recenter 头注写「X=槽」；字节给出 X＝$1C 且扫描环只写 0/6（ph$0ad32/0ad64），");
L("     实为**侧别偏移**（0＝外环行 $1B=$19 侧，6＝内环行 $1B=$1A 侧），不是槽号；按「槽」读会把");
L("     sta $1d,x 的落点读成 $1D＋槽号。");
L("  ✗b 同头注把「$7F＝该半段空记录短路」与 ③④⑤ 并列叙述，未记**短路落点在重定心之前**");
L("     （beq→ph$0b434／ph$0b457），故空记录那一侧仍被叠加相机/关卡基；文档读法会让人以为空记录");
L("     那一侧整段不动。");
L("  ✗c 同头注 ④ 的镜像条件写「$00C7,y<0」，而 ①② 的记录行下标也取 $00C7,x（asl 后 ×2 作记录号），");
L("     即同一个字节既当**记录号**又当**镜像标志**（bit7）；文档未点明这一双重身份。");
L("  · 附带（不定性）：dual_slot_emit_stage 也写 $0E–$13/$23–$28 中的 12 格，但它在闸门**之后**");
L("     （ph$0ad78 在 ph$0ad73 之后），与 record8 是**同迭代先后**关系；两者的胜负只能由动态层给。");
L("");
L("PASS="+PASS+" FAIL="+FAIL);
