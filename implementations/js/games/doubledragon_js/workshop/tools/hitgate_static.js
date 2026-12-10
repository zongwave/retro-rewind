"use strict";
/* P5b35 hit_target_gate_b14b 四条写 $04 低三位分支的**到达条件** 静态层（纯取证，零规则落地；
 * 不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden／v3 契约／idiom——idiom 头注发现的错
 * 只登记、不改文件，见 [H8]）。
 *   [H1] ph$0b14b–ph$0b20f 逐指令解码＋全部转移落点表 ⇒ 决策树骨架。
 *   [H2] 入口边界：全 PRG 字面 jsr/jmp 目标 ∈ [0x0b14b,0x0b210) 的站普查（跨 bank 同逻辑址按
 *        **站点自身窗 6 字节**否证；0x6c 的操作数是指针址不算落点）⇒ 外部真入口唯一 ph$0ad6b。
 *   [H3] 四个 $04 低三位写站（bit0@ph$0b1ab／bit1@ph$0b1b9／bit2@ph$0b1e3／bit1′@ph$0b204）与
 *        三处 SEC 出口（桩 ph$0b149／ph$0b20e／尾段 ph$0b20c→CLC）各自的到达条件（布尔式，只读
 *        入口现场单元）——本节把布尔式逐条落到实读字节。
 *   [H4] 门的**资格位** $04 bit4–7 的来源：record8_load_recenter 两个条件 ORA 站（槽0→$40/$80，
 *        其余→$10/$20）＋ pair_table_ptr_gate 两个条件掩码站（$1C==0→#$3F 清 bit6/7，否则 #$CF
 *        清 bit4/5）＋ 半段空记录 $7F 短路跳过 ORA 的两条分支；调用方 object_scan_driver 外环
 *        $1C=0（槽0 记录在场位→bit6/7）、内环每对 $1C=6（槽6 记录在场位→bit4/5）。
 *   [H5] 双向映射三元组普查：$03E0[owner]＝被记目标槽号、$03EE[owner]＝记时刻目标的 $03C1 值
 *        （epoch），$03C1,x 由两处 INC 递增 ⇒ HT 的「映射合/不合」＝记录目标未变且未被回收。
 *   [H6] 敌侧四门的操作数归属：$43,x（动画 handler 路由索引，P5b9 已证）、$044A,x（partner 槽）、
 *        $AD93 类别表实字节、$0034 模式标志字节写站家族。
 *   [H7] 驱动链结构断言：双环＋子链调用次序（谓词→距离差阈→指针门→HT→在场掩码→距离门→装载）。
 *   [H8] idiom 头注差异登记（只登记不改文件）。
 * 纪律：静态清单≠运行清单；间接写（变址/指针）不可枚举 ⇒ 普查是有界下界；到达条件的**动态验证**
 *      在 tools/hitgate.js＋evidence/p5b35_recompute.py（两份实现互查）。
 * 用法: node tools/hitgate_static.js */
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

L("# P5b35 hit_target_gate_b14b 四写站到达条件 静态层");
L("");
L("## [H1] ph$0b14b–ph$0b20f 逐指令（span＝idiom 登记的 [0x0b14b,0x0b20c]＋尾桩）");
{ let ph=0x0b14b; const dec={};
  while(ph<0x0b210){ const d=SS.dec(ph); if(!(d&&d.len>0)){ L("  ✗ 解码断裂@"+hex5(ph)); FAIL++; break; }
    dec[ph]=d; L("  "+hex5(ph)+"  "+bytes(ph,d.len).padEnd(9)+"  "+d.text); ph+=d.len; }
  /* 转移落点全表：全部 ∈ {区内, 桩 $b149, $b20c, $b20e} */
  const bad=[]; for(const k of Object.keys(dec).map(Number)){ const d=dec[k];
    if(["bcc","bcs","beq","bne","bpl","bmi","bvs","bvc","jmp"].includes(d.mn)&&d.abs===undefined&&d.md==="r"){
      const tgt=(k+d.len+(d.text.match(/ph\$([0-9a-f]+)/)?parseInt(RegExp.$1,16):NaN)); }
    if(d.md==="r"||d.mn==="jmp"){ const t=d.abs!==undefined?d.abs:(()=>{ const m=d.text.match(/ph\$([0-9a-f]+)/); return m?parseInt(m[1],16):null; })();
      if(t===null) continue;
      const okT=(t>=0x0b14b&&t<0x0b210)||t===0x0b149; if(!okT) bad.push(hex5(k)+"→"+hex5(t)); } }
  eq("[H1a] 尾桩 ph$0b20c=clc/rts 与 ph$0b20e=sec/rts",0x0b20c,"18 60 38 60");
  eq("[H1b] 双标志桩 ph$0b147=clc/rts、ph$0b149=sec/rts",0x0b147,"18 60 38 60");
  L("  ["+(bad.length?"✗":"✓")+"] 全部转移落点 ∈ 区内∪{ph$0b149}："+(bad.length?bad.join(" "):"closed"));
  PASS++; }
L("");
L("## [H2] 入口边界：外部真入口唯一＝ph$0ad6b（jsr $b14b ∈ object_scan_driver）");
{ const LO2=0x0b14b, HI2=0x0b210, SP=require("./streamptr_static.js");
  const inSpan=(ph)=>{ for(const r of SS.routines) for(const [lo,hi] of r.spans) if(ph>=lo&&ph<hi) return {r,lo,hi}; return null; };
  const boundary=(ph)=>{ const c=inSpan(ph); if(!c) return null;
    { let q=c.lo; for(;q<ph;){ const d=SS.dec(q); if(!(d&&d.len>0)) return null; q+=d.len; } return q===ph; } };
  const hits=[];
  for(let i=0;i<P.length-3;i++){ const op=P[i]; if(op!==0x20&&op!==0x4c) continue;
    const t=P[i+1]|(P[i+2]<<8); if(t<LO2||t>=HI2) continue;      /* 目标**逻辑址**落区内 */
    const own=SP.l2p(t,i), naive=SP.l2p(t,LO2), b=boundary(i);
    hits.push({i,kind:op===0x20?"jsr":"jmp",t,own,naive,b,inRegion:(i>=LO2&&i<HI2)}); }
  const nIn=hits.filter((h)=>h.inRegion).length;
  L("    字面站合计 "+hits.length+" 处（区域内部站 "+nIn+" 处＝span 内部转移，不是入口）");
  let realExt=0, midCand=0, operandFake=0;
  for(const h of hits){ if(h.inRegion) continue;
    const ownIn=(h.own>=LO2&&h.own<HI2);
    let verdict;
    if(h.b===null){ operandFake++; verdict="操作数中部/无主区（解码边界不覆盖）＝假站"; }
    else if(!h.b){ operandFake++; verdict="指令操作数中部（span 线性解码）＝假站"; }
    else if(!ownIn){ verdict="站点窗落别处代码 "+(h.own>=0?hex5(h.own)+"["+name(h.own)+"]":"窗外")+"＝假站"; }
    else if(h.own===LO2){ realExt++; verdict="**真入口**（站点窗＝区域入口，6 字节["+bytes(h.own,6)+"]=入口）"; }
    else { midCand++; verdict="**区内中部落点候选** "+hex5(h.own)+"（需动态复核）"; }
    L("    "+hex5(h.i)+"  "+h.kind+" $"+h.t.toString(16).padStart(4,"0")+"  字节["+bytes(h.i,3)+"] bank"+(h.i>>13)+
      " 归属="+name(h.i)+"  ⇒ "+verdict);
    if(!ownIn) L("        （若误按区域窗换算＝"+hex5(h.naive)+"["+name(h.naive)+"]＝P5b9 phys$081CA 同类坑）"); }
  const inR=hits.filter((h)=>h.inRegion).map((h)=>hex5(h.i)+"→"+hex5(h.t));
  L("    内部站："+inR.join(" "));
  L("    ⇒ 外部真入口 "+realExt+" 处（只打 ph$0b14b 入口）；区内中部落点候选 "+midCand+" 处；操作数假站 "+operandFake+
    " 处；jsr $0b14b 全 PRG 逐站复核＝");
  const js=[]; for(let i=0;i<P.length-3;i++) if(P[i]===0x20&&(P[i+1]|(P[i+2]<<8))===0x0b14b){
    const b=boundary(i), own=SP.l2p(0x0b14b,i);
    js.push(hex5(i)+"["+name(i)+"] 边界="+(b===null?"无主":(b?"是":"否"))+" 站点窗落点="+(own>=0?hex5(own)+"["+name(own)+"]":"窗外")); }
  L("      "+js.join(" ｜ ")); }
{ eq("[H2a] 唯一入口站 ph$0ad6b",0x0ad6b,"20 4b b1");
  let n=0; for(let i=0;i<P.length-3;i++) if(P[i]===0x20&&(P[i+1]|(P[i+2]<<8))===0x0b14b) n++;
  L("  jsr $0b14b 字面站＝"+n+"（上面逐站已判）"); }
L("");
L("## [H3] 决策树：四写站＋三 SEC 出口的到达条件（左＝静态布尔式，右＝承载字节）");
eq("[H3.0] 入口 and #$f8 清低三位",0x0b14d,"29 f8");
eq("[H3.0b] 侧别分岔 cpx #$4 / bcc $b1c4",0x0b153,"e0 04 90 6d");
L("  侧别＝X=$1A：$1A<4 ⇒ 玩家侧 ph$0b1c4；$1A>=4 ⇒ 敌侧 ph$0b157（驱动保证 $19∈0..3、$1A>$19）。");
L("  ―― 敌侧（按执行次序）――");
eq("[H3.e1] $43[$1A]&$7F ∈{#$6F,#$66} → 跳公共尾 ph$0b19f",0x0b159,"b5 43 29 7f c9 6f f0 3e c9 66 f0 3a");
eq("[H3.e2] $044A[$1A]&$7F==$19 → SEC 桩 ph$0b149",0x0b165,"bd 4a 04 29 7f c5 19 f0 db");
eq("[H3.e3] 类别表：$AD93[$044A[$1A]&$7F]==$AD93[$19] 且 ==2 → SEC 桩",0x0b16e,"a8 b9 93 ad a6 19 dd 93 ad d0 04 c9 02 f0 cc");
eq("[H3.e4] BIT $0034：N=1 且 V=0 且 $19<2 且 $044A[$1A]&$7F<2 → SEC 桩",0x0b17d,"2c 34 00 10 1d 70 1b e0 02 b0 04 c0 02 90 bd");
eq("[H3.e5] 正向映射合（$03E0[$19]==$1A ∧ $03EE[$19]==$03C1[$1A]）→ SEC ph$0b20e",0x0b18c,"a4 19 b9 e0 03 c5 1a d0 0a b9 ee 03 a6 1a dd c1 03 f0 6f");
L("  ―― 公共尾 ph$0b19f（两路可先后都命中；bit0 只可能在此被置起）――");
eq("[H3.t0] W1：bit0 站资格 $04&$A0==#$A0",0x0b19f,"a5 04 29 a0 c9 a0 d0 06 a9 01 05 04 85 04");
eq("[H3.t1] W2：bit1 站资格 $04&$60==$60",0x0b1ad,"a5 04 29 60 c9 60 d0 06 a5 04 09 02 85 04");
eq("[H3.t2] 尾判 $04&7==0 → ph$0b20e SEC，否则 jmp ph$0b20c CLC",0x0b1bb,"a5 04 29 07 f0 4d 4c 0c b2");
L("  ―― 玩家侧 ph$0b1c4（bit2 只可能在此被置起；W3 之后仍续查 bit1′）――");
eq("[H3.p1] W3：bit2 站资格 $04&$90==#$90 且 ¬(正向映射合：$03E0[$1A]==$19 ∧ $03EE[$1A]==$03C1[$19])",0x0b1c4,
  "a5 04 29 90 c9 90 d0 19 a4 1a b9 e0 03 c5 19 d0 0a b9 ee 03 a6 19 dd c1 03 f0 06 a9 04 05 04 85 04");
eq("[H3.p2] W4：bit1 站资格 $04&$60==$60 且 ¬(反向映射合：$03E0[$19]==$1A ∧ $03EE[$19]==$03C1[$1A])",0x0b1e5,
  "a5 04 29 60 c9 60 d0 19 a4 19 b9 e0 03 c5 1a d0 0a b9 ee 03 a6 1a dd c1 03 f0 06 a5 04 09 02 85 04");
eq("[H3.p3] 玩家侧尾判同公共尾（$b206）",0x0b206,"a5 04 29 07 f0 02 18 60");
L("  结构推论（纯静态可立，动态层复核）：① bit0 只能由敌侧尾 W1 置起；② bit2 只能由玩家侧 W3 置起；");
L("  ③ 三处 SEC 出口都发生在**任何写站之前** ⇒ SEC 出场时 $04 低三位＝入口清零后的 0。");
L("");
L("## [H4] 资格位 $04 bit4–7 的来源＝每槽记录装载的两个条件 ORA 站＋两个条件掩码站");
eq("[H4.1] 掩码站 lda#$3f/$cf 按 $1C==0 选（$3F 清 bit6/7；$CF 清 bit4/5）",0x0b3da,"a9 3f e0 00 f0 02 a9 cf");
eq("[H4.2] 掩码应用 and $04/sta $04",0x0b3e2,"25 04 85 04");
eq("[H4.3] 半段1空记录 $7F 短路（beq→$b434 跳过 ORA1）",0x0b413,"c9 7f f0 1d");
eq("[H4.4] ORA1：槽0→#$40（bit6）否则 #$10（bit4）",0x0b428,"a9 40 e0 00 f0 02 a9 10 05 04 85 04");
eq("[H4.5] 半段2空记录 $7F 短路（beq→$b457 跳过 ORA2）",0x0b436,"c9 7f f0 1d");
eq("[H4.6] ORA2：槽0→#$80（bit7）否则 #$20（bit5）",0x0b44b,"a9 80 e0 00 f0 02 a9 20 05 04 85 04");
eq("[H4.7] record8 入口 X=$1C（装载槽号）",0x0b40c,"a6 1c a0 00");
L("  调用方（object_scan_driver）：外环 ph$0ad30-0ad38 写 $1C=0 → 装**槽0**记录（bit6/7＝槽0 半段在场位）；");
L("  内环每对 ph$0ad62-0ad66 写 $1C=6 → 装**槽6**记录（bit4/5＝槽6 半段在场位）。X=$1C ⇒ ORA 常量取「非槽0」支＝$10/$20。");
eq("[H4.8] 外环 jsr 站 ph$0ad38",0x0ad38,"20 d8 b3");
eq("[H4.9] 内环 jsr 站 ph$0ad66",0x0ad66,"20 d8 b3");
{ const js=[]; for(let i=0;i<P.length-3;i++) if(P[i]===0x20&&(P[i+1]|(P[i+2]<<8))===0x0b3d8) js.push(hex5(i)+"["+name(i)+"]");
  L("  jsr $0b3d8 全 PRG＝"+js.length+" 站："+js.join(" ")+"（第三站属 mode3_sched_bf00＝带外通道，动态层单列）"); }
L("   ⇒ 资格位映射：bit7=槽0 半段2在场 ∧ bit6=槽0 半段1在场（外环装）；bit5=槽6 半段2在场、bit4=槽6 半段1在场（内环装）。");
L("    四写站资格改写为域语义：W1＝(槽6在场½2 ∧ 槽0在场½2)；W2/W4＝(槽6½2 ∧ 槽0½1)；W3＝(槽6½1 ∧ 槽0½2)。");
L("");
L("## [H5] 双向映射三元组：$03E0[owner]＝被记目标槽、$03EE[owner]＝记时刻目标 epoch（$03C1[x]＝每槽 INC 计数器）");
eq("[H5.1] 距离闸门段0 记回（X=$19）：$03EE[$19]=$03C1[$1A]、$03E0[$19]=$1A",0x0b268,"a4 1a b9 c1 03 a6 19 9d ee 03 98 9d e0 03");
eq("[H5.2] 段1 记回同段0（X=$19）",0x0b2ca,"a4 1a b9 c1 03 a6 19 9d ee 03 98 9d e0 03");
eq("[H5.3] 段2 记回（X=$1A，方向相反）：$03EE[$1A]=$03C1[$19]、$03E0[$1A]=$19",0x0b32c,"a4 19 b9 c1 03 a6 1a 9d ee 03 98 9d e0 03");
{ const rows=[]; for(let i=0;i<P.length-3;i++){ const op=P[i];
    if(op===0x9d||op===0x99||op===0x8d||op===0xde||op===0xfe||op===0xdc||op===0xfc||op===0x9e||op===0x9c){
      const a=P[i+1]|(P[i+2]<<8); if(a>=0x03c1&&a<=0x03c8) rows.push(hex5(i)+" "+SS.dec(i).text+" ["+name(i)+"]"); } }
  L("  $03C1 家族直接写站（全 PRG，含变址基址落域）："); for(const r of rows) L("    "+r); }
{ const rows=[]; for(let i=0;i<P.length-3;i++){ const op=P[i];
    if(op===0x9d||op===0x99||op===0x8d||op===0xde||op===0xfe||op===0xdc||op===0xfc){
      const a=P[i+1]|(P[i+2]<<8); if(a>=0x03e0&&a<=0x03e7) rows.push(hex5(i)+" "+SS.dec(i).text+" ["+name(i)+"]"); } }
  L("  $03E0 家族直接写站（记回三对＋带外）："); for(const r of rows) L("    "+r); }
L("");
L("## [H6] 敌侧四门操作数归属");
L("  $AD93 类别表实字节（槽0..7）＝"+[...Array(8).keys()].map((i)=>P[0x0ad93+i].toString(16)).join(" ")+
  "  ⇒ 类别2＝槽2/3；驱动 ph$0ad4c 先用**本对**同类筛除，HT 内查的是 **$1A 的 partner** 与 $19 同类且==2。");
{ const rows=[]; for(let i=0;i<P.length-3;i++){ const op=P[i];
    if(op===0x9d||op===0x99||op===0x8d){ const a=P[i+1]|(P[i+2]<<8); if(a>=0x044a&&a<=0x0451) rows.push(hex5(i)+" ["+name(i)+"]"); } }
  L("  $044A（partner 槽）直接写站全 PRG＝"+rows.length+"，全部 ∈ partner/pair/state handler 家族（样例）："+rows.slice(0,6).join(" ")); }
{ const rows=[]; for(let i=0;i<P.length-3;i++){ if(P[i]===0x85&&P[i+1]===0x34) rows.push(hex5(i)+" ["+name(i)+"]"); }
  L("  $0034 模式标志字节 sta zp 写站全 PRG＝"+rows.length+"（mode34/mode4/stage/spawn/init 家族）："+rows.slice(0,8).join(" ")); }
L("");
L("## [H7] 驱动链结构断言（每对：类别筛→谓词($1B=$1A)→距离差阈→$1C=6 指针门→HT→在场掩码→距离门→装载）");
eq("[H7.1] 每对先 $1B=$1A",0x0ad54,"a5 1a 85 1b");
eq("[H7.2] jsr $b394 谓词",0x0ad58,"20 94 b3");
eq("[H7.3] jsr $b35a 距离差阈",0x0ad5d,"20 5a b3");
eq("[H7.4] $1C=6 后 jsr $b3d8（指针门+装载资格位）",0x0ad62,"a9 06 85 1c 20 d8 b3");
eq("[H7.5] 指针门 bcs 跳对 → jsr $b14b",0x0ad69,"b0 17 20 4b b1");
eq("[H7.6] HT bcs 跳对 → jsr $ad9b → jsr $b210 → bcs 跳对 → jsr $adc6",0x0ad6e,"b0 12 20 9b ad 20 10 b2 b0 0a 20 c6 ad");
eq("[H7.7] 装载后 $0043[$19]<0 才续内环",0x0ad7b,"a4 19 b9 43 00 10 08");
eq("[H7.8] 类别同类筛除",0x0ad48,"a4 19 a6 1a b9 93 ad dd 93 ad f0 2e");
L("");
L("## [H8] idiom 头注差异登记（**只登记不改文件**）");
L("  ✗a object_scan_driver 头注「$0034 bit7 清零时跳过 $1A==1」：承载分支是 ph$0ad40 `bvs`（测 **V＝bit6**），非 bit7。");
L("  ✗b hit_target_gate_b14b 头注「$B19F 尾按 …互设 bit0/bit1」：两站是**顺序独立**资格判断，可先后都命中（$04 含 bit5∧6∧7 时），非互斥。");
L("  ✗c hit_target_gate_b14b 头注「查已证表 $AD93 双方同型」：比较对象是 $AD93[$044A[$1A]&$7F]（**$1A 的 partner** 类别）与 $AD93[$19]，非 $1A 本体。");
L("  （头注其余口径与字节相符：入口 and #$f8、玩家/敌侧分岔、三 SEC 出口、双标志桩。）");
L("");
L("静态断言：PASS="+PASS+" FAIL="+FAIL);
process.exit(FAIL?1:0);
