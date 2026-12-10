"use strict";
/* P5b35 hit_target_gate_b14b 四写站到达条件 动态层采集器（纯取证，零规则落地；不命名 R-MOVE-2、
 * 不连 Game::tick()、不改 Rust、不动 golden／v3 契约／idiom；不改 tools/proxsite.js，本文件独立）。
 *
 * 本量具只**记现场、不复算**：到达条件的独立复算在 evidence/p5b35_recompute.py（两份实现互查）。
 * 挂点（全部来自本批静态层 tools/hitgate_static.js [H1]/[H3]/[H4] 的逐指令反汇编）：
 *   调用对    ph$0ad6b jsr $b14b 前（HTP 全量入口现场）→ ph$0ad6e bcs（HTQ 返回现场）
 *   决策分支  敌侧六门＋公共尾两门＋玩家侧两门共 21 个分支/到达点，逐点记**该分支所测之标志**
 *             （bcc 记 C、beq/bne 记 Z、bpl 记 N、bvs 记 V）——标志在挂钩时刻＝指令执行前，正是要验的
 *   写站      四写站 WB0/WB1/WB2/WB3 与在场掩码 SM1/SM2（pre/post $04）
 *   出口      SEC 桩 ph$0b149（HS1）／ph$0b20c CLC（HS2）／ph$0b20e SEC（HS3）
 *   资格位    掩码站 ph$0b3e4（SKM）＋两条 $7F 空记录短路 ph$0b415/ph$0b438（SK1/SK2）
 *             ＋两条条件 ORA 站 ph$0b432/ph$0b455（SO1/SO2，pre/post＋A＋X=$1C）
 *   调用站    指针门三站 ph$0ad38/0ad66/0bf1c（PC1/PC2/PC3：外环 $1C=0、内环 $1C=6、带外 mode3）
 *   中断      interruptSequence 唯一入口 ⇒ [INT]（同 P5b34 口径）
 * 纪律：观测在 orig(c) 之前取（post 字段单列）；静态清单≠运行清单；自检含"每层计数非零"，
 *      零事件先区分「采集失效」与「本带真无样本」（看上游站计数）；手柄必须喂。
 * 用法: node tools/hitgate.js --tape tape_advL4 --frames 11200 --win 0-11200 --json /tmp/hg.jsonl */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const N=parseInt(arg("--frames","11200"),10);
const [S0,S1]=arg("--win","0-"+N).split("-").map((v)=>parseInt(v,10));
const inWin=(f)=>f>=S0&&f<S1;
const TAPE=arg("--tape","tape_advL4");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames;
const pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
/* ── 挂点表 ─────────────────────────────────────────────────────────────────── */
const SITE={
  0x0ad6b:["jsr","HTP 进 hit_target_gate 前（全量现场）"],
  0x0ad6e:["bcs","HTQ 返回后的 bcs（carry＋$04 出口现场）"],
  0x0b155:["bcc","HSD 侧别分岔（C=1⇒玩家侧 $1A<4）"],
  0x0b15f:["beq","H6F 敌门1a $43[$1A]&$7F==#$6F"],
  0x0b163:["beq","H66 敌门1b ==#$66"],
  0x0b16c:["beq","HGP 敌门2 $044A[$1A]&$7F==$19 →桩"],
  0x0b177:["bne","HC1 敌门3a 类别表不等→续"],
  0x0b17b:["beq","HC2 敌门3b 同型且==2→桩"],
  0x0b180:["bpl","HN3 敌门4a $0034 bit7 清→公共尾"],
  0x0b182:["bvs","HV3 敌门4b $0034 bit6 置→公共尾"],
  0x0b186:["bcs","HX2 敌门4c $19>=2 跳过 P/P 锁"],
  0x0b18a:["bcc","HY2 敌门4d $19<2∧partner<2→桩"],
  0x0b193:["bne","HF1 敌门5a $03E0[$19]!=$19…→公共尾"],
  0x0b19d:["beq","HF2 敌门5b 正向映射合→SEC"],
  0x0b19f:["lda","HT0 公共尾到达（敌侧四门全过）"],
  0x0b1a5:["bne","HW1 W1 资格 $04&$A0==$A0?"],
  0x0b1b3:["bne","HW2 W2 资格 $04&$60==$60?"],
  0x0b1bb:["lda","HTE 敌侧尾判到达（记 $04）"],
  0x0b1bf:["beq","HTEB 敌侧尾判分支 $04&7==0?"],
  0x0b1c4:["lda","HPI 玩家侧到达"],
  0x0b1ca:["bne","HP2 W3 资格 $04&$90==$90?"],
  0x0b1d3:["bne","HL1 正向映射（$1A→$19）不合→W3"],
  0x0b1dd:["beq","HL2 epoch 合→W3 跳过"],
  0x0b1eb:["bne","HP1 W4 资格 $04&$60==$60?"],
  0x0b1f4:["bne","HR1 反向映射（$19→$1A）不合→W4"],
  0x0b1fe:["beq","HR2 epoch 合→W4 跳过"],
  0x0b206:["lda","HTL 玩家侧尾判到达（记 $04）"],
  0x0b20a:["beq","HTLB 玩家侧尾判分支 $04&7==0?"],
  0x0b149:["sec","HS1 SEC 桩出口（$b149＝JSR 站早退）"],
  0x0b20c:["clc","HS2 CLC 出口"],
  0x0b20e:["sec","HS3 SEC 出口（映射合/尾判零）"],
  0x0b1ab:["sta","WB0 W1 置 $04 bit0"], 0x0b1b9:["sta","WB1 W2 置 $04 bit1"],
  0x0b1e3:["sta","WB2 W3 置 $04 bit2"], 0x0b204:["sta","WB3 W4 置 $04 bit1"],
  0x0adae:["sta","SM1 在场掩码 $19 段 &=#$94"], 0x0adc3:["sta","SM2 在场掩码 $1A 段 &=#$62"],
  0x0b3e4:["sta","SKM 资格位掩码站（$1C==0→#$3F 否则 #$CF）"],
  0x0b415:["beq","SK1 半段1 空记录 $7F 短路（跳过 SO1/SO1W）"],
  0x0b430:["ora","SO1 ORA 站1 执行前（A＝装载常量 X==0→$40 否则 $10）"],
  0x0b432:["sta","SO1W STA $04（ORA1 结果落盘）"],
  0x0b438:["beq","SK2 半段2 空记录 $7F 短路（跳过 SO2/SO2W）"],
  0x0b453:["ora","SO2 ORA 站2 执行前（A＝装载常量 X==0→$80 否则 $20）"],
  0x0b455:["sta","SO2W STA $04（ORA2 结果落盘）"],
  0x0ad38:["jsr","PC1 外环指针门（$1C=0）"],
  0x0ad66:["jsr","PC2 内环指针门（$1C=6）"],
  0x0bf1c:["jsr","PC3 带外 mode3_sched 指针门"]};
const shells={};
{ for(const k of Object.keys(SITE).map(Number)){ const [want,why]=SITE[k]; const d=SS.dec(k);
    if(!(d&&d.len>0&&d.mn===want)) throw new Error("挂点自检失败 "+hex5(k)+"（"+why+"）应为 "+want+
      "，实为 "+((d&&d.text)||"?")+"  字节="+[SS.P[k],SS.P[k+1],SS.P[k+2]].map((v)=>v.toString(16).padStart(2,"0")).join(" "));
    shells[hex5(k)]={want,why,shell:cpu.compiled[k]&&cpu.compiled[k].__idioShell?1:0}; } }
const logs=[],miss=[]; let seq=0, frame=0, lap=-1;
const oe=cpu.onEnd;
cpu.onEnd=()=>{ if(cpu.pc===0xed88&&cpu.physOf(cpu.pc)===0x10000+cpu.pc) lap++; if(oe) oe(); };
const iseqProto=Object.getPrototypeOf(cpu).interruptSequence;
Object.getPrototypeOf(cpu).interruptSequence=function(vector){
  if(inWin(frame)) push({s:seq++,t:"INT",f:frame,lap,vector:vector.toString(16),
    pc:hex5(cpu.physOf(cpu.pc)),pclog:cpu.pc.toString(16),v04:m[0x04],v1c:m[0x1c],
    irq:this.pendingIrq?1:0,nmi:this.pendingNmi?1:0},"INT");
  return iseqProto.call(this,vector); };
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ miss.push({neg:"no_compiled_fn",ph:hex5(ph)}); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
const chain=(c,n)=>{ const out=[]; for(let l=0;l<n;l++){ const sp=c.sp&0xff;
    const r=(m[0x100|((sp+2+2*l)&0xff)]<<8)|m[0x100|((sp+1+2*l)&0xff)];
    if(!r){ out.push(null); continue; }
    const ph=cpu.physOf((r-2)&0xffff);
    out.push("$"+r.toString(16)+"@"+(ph>=0?hex5(ph):"ram")+"/"+((ph>=0&&SS.routineAt(ph)||{}).name||"?")); }
  return out; };
const push=(rec,tag)=>{ if(rec.t!==tag||typeof rec.s!=="number"||typeof rec.f!=="number")
    throw new Error("事件字段冲突：期望 t="+tag+" 实得 t="+JSON.stringify(rec.t));
  logs.push(rec); return rec; };
/* 类别表 physOf 口径：HT 窗内逻辑 $AD93 的落点（本批 [H6] 预测＝ph$0ad93 表） */
let adPhys=null, adMismatch=0;
const adBase=()=>{ const p=cpu.physOf(0xad93); if(adPhys===null) adPhys=p; else if(p!==adPhys) adMismatch++; return p; };
/* 标志字段简写 */
const fl={c:(c)=>c.c?1:0,z:(c)=>c.z?1:0,n:(c)=>c.n?1:0,v:(c)=>c.v?1:0};
/* 决策分支类挂钩：记该分支所测标志（指令执行前）＋最小操作数 */
const BR={ HSD:[0x0b155,"c"], H6F:[0x0b15f,"z","a"], H66:[0x0b163,"z","a"], HGP:[0x0b16c,"z","a","s19"],
  HC1:[0x0b177,"z"], HC2:[0x0b17b,"z","a"], HN3:[0x0b180,"n"], HV3:[0x0b182,"v"], HX2:[0x0b186,"c"],
  HY2:[0x0b18a,"c"], HF1:[0x0b193,"z"], HF2:[0x0b19d,"z"], HW1:[0x0b1a5,"z"], HW2:[0x0b1b3,"z"],
  HP2:[0x0b1ca,"z"], HL1:[0x0b1d3,"z"], HL2:[0x0b1dd,"z"], HP1:[0x0b1eb,"z"], HR1:[0x0b1f4,"z"],
  HR2:[0x0b1fe,"z"], HTEB:[0x0b1bf,"z"], HTLB:[0x0b20a,"z"], SK1:[0x0b415,"z","a","x"], SK2:[0x0b438,"z","a","x"] };
for(const tag of Object.keys(BR)){ const [ph,...fs]=BR[tag];
  hook(ph,(c,orig)=>{ if(inWin(frame)){ const rec={s:seq++,t:tag,f:frame,lap,ph:hex5(ph)};
      for(const x of fs) rec[x]= x==="a"?c.a : x==="x"?c.x : x==="s19"?m[0x19] : fl[x](c);
      logs.push(rec); }
    orig(c); }); }
/* 到达/尾判挂钩（记 $04） */
for(const [ph,tag] of [[0x0b19f,"HT0"],[0x0b1bb,"HTE"],[0x0b1c4,"HPI"],[0x0b206,"HTL"]])
  hook(ph,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:tag,f:frame,lap,v04:m[0x04],
      s19:m[0x19],s1a:m[0x1a]}); orig(c); });
/* 出口挂钩 */
for(const [ph,tag] of [[0x0b149,"HS1"],[0x0b20c,"HS2"],[0x0b20e,"HS3"]])
  hook(ph,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:tag,f:frame,lap,v04:m[0x04],
      s19:m[0x19],s1a:m[0x1a]}); orig(c); });
/* 写站挂钩（pre/post） */
for(const [ph,tag] of [[0x0b1ab,"WB0"],[0x0b1b9,"WB1"],[0x0b1e3,"WB2"],[0x0b204,"WB3"],
                       [0x0adae,"SM1"],[0x0adc3,"SM2"]])
  hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame); const pre=m[0x04], X=c.x, Y=c.y;
    orig(c); if(!on) return;
    logs.push({s:es,t:tag,f:frame,lap,ph:hex5(ph),pre,post:m[0x04],X,Y,s19:m[0x19],s1a:m[0x1a]}); });
/* 资格位装载挂钩：掩码站与两 ORA 站（pre/post＋执行前 A＋X），两空记录短路在 BR 里 */
hook(0x0b3e4,(c,orig)=>{ const es=seq++, on=inWin(frame); const pre=m[0x04], A=c.a, X=c.x;
  orig(c); if(!on) return;
  logs.push({s:es,t:"SKM",f:frame,lap,ph:hex5(0x0b3e4),pre,post:m[0x04],A,X,s1c:m[0x1c],s1b:m[0x1b]}); });
for(const [ph,tag] of [[0x0b430,"SO1"],[0x0b453,"SO2"]])
  hook(ph,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:tag,f:frame,lap,ph:hex5(ph),
      pre:m[0x04],A:c.a,X:c.x,s1c:m[0x1c],s1b:m[0x1b]}); orig(c); });
for(const [ph,tag] of [[0x0b432,"SO1W"],[0x0b455,"SO2W"]])
  hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame); const pre=m[0x04];
    orig(c); if(!on) return;
    logs.push({s:es,t:tag,f:frame,lap,ph:hex5(ph),pre,post:m[0x04]}); });
/* 指针门三调用站 */
for(const [ph,tag] of [[0x0ad38,"PC1"],[0x0ad66,"PC2"],[0x0bf1c,"PC3"]])
  hook(ph,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:tag,f:frame,lap,s1b:m[0x1b],s1c:m[0x1c],
      v04:m[0x04],s19:m[0x19],s1a:m[0x1a]}); orig(c); });
/* HTP 全量入口现场 / HTQ 返回现场 */
hook(0x0ad6b,(c,orig)=>{ if(inWin(frame)){ const s19=m[0x19], s1a=m[0x1a], ap=adBase();
    logs.push({s:seq++,t:"HTP",f:frame,lap,v04:m[0x04],v05:m[0x05],s19,s1a,s1b:m[0x1b],s1c:m[0x1c],
      v34:m[0x34],a43a:m[0x43+s1a],p44a:m[0x044a+s1a],cat19:SS.P[ap+s19],catP:SS.P[ap+(m[0x044a+s1a]&0x7f)],
      adp:hex5(ap),tab:[...Array(8).keys()].map((i)=>SS.P[ap+i]),
      e19:m[0x03e0+s19],ee19:m[0x03ee+s19],e1a:m[0x03e0+s1a],ee1a:m[0x03ee+s1a],
      c1_19:m[0x03c1+s19],c1_1a:m[0x03c1+s1a],p19:m[0x03cc+s19],p1a:m[0x03cc+s1a],
      c0:chain(c,1)[0]}); }
  orig(c); });
hook(0x0ad6e,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:"HTQ",f:frame,lap,v04:m[0x04],
    low3:m[0x04]&7,carry:c.c?1:0,s19:m[0x19],s1a:m[0x1a]}); orig(c); });
/* ── 主循环（磁带注入口径＝直接写 RAM；手柄必须喂）─────────────────────────── */
for(;frame<N;frame++){
  if(frame<tape.length) ours.bus.setButtons(1,tape[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
}
fs.writeFileSync(arg("--json","/tmp/hitgate.jsonl"),
  logs.sort((a,b)=>a.s-b.s).map((l)=>JSON.stringify(l)).join("\n")+"\n");
/* ── 汇总 ───────────────────────────────────────────────────────────────────── */
const L=(s="")=>console.log(s);
const cnt=(t)=>logs.filter((l)=>l.t===t).length;
L("# P5b35 hit_target_gate 四写站到达条件 动态层  tape="+TAPE+" frames="+N+" win="+S0+"-"+S1+"  挂钩缺失="+miss.length);
L("# $AD93 physOf 落点＝"+adPhys+(adPhys===0x0ad93?"（＝静态预测 ph$0ad93 类别表）":"（**≠静态预测，须查窗**）")+
  " ｜ 窗漂移次数＝"+adMismatch);
L("");
L("## [Q0] 逐层计数自检（任何一层为 0 ⇒ 先区分「采集失效」与「本带真无样本」：看上游站计数）");
const GROUPS=[["HTP",cnt("HTP")],["HTQ",cnt("HTQ")],["HSD",cnt("HSD")],
  ["敌门 H6F/H66/HGP/HC1/HC2/HN3/HV3/HX2/HY2/HF1/HF2",[cnt("H6F"),cnt("H66"),cnt("HGP"),cnt("HC1"),cnt("HC2"),cnt("HN3"),cnt("HV3"),cnt("HX2"),cnt("HY2"),cnt("HF1"),cnt("HF2")]],
  ["尾 HT0/HTE/HPI/HTL",[cnt("HT0"),cnt("HTE"),cnt("HPI"),cnt("HTL")]],
  ["尾门 HW1/HW2/HP2/HL1/HL2/HP1/HR1/HR2",[cnt("HW1"),cnt("HW2"),cnt("HP2"),cnt("HL1"),cnt("HL2"),cnt("HP1"),cnt("HR1"),cnt("HR2")]],
  ["出口 HS1/HS2/HS3",[cnt("HS1"),cnt("HS2"),cnt("HS3")]],
  ["写站 WB0/WB1/WB2/WB3",[cnt("WB0"),cnt("WB1"),cnt("WB2"),cnt("WB3")]],
  ["在场 SM1/SM2",[cnt("SM1"),cnt("SM2")]],
  ["资格 SKM/SK1/SO1/SO1W/SK2/SO2/SO2W",[cnt("SKM"),cnt("SK1"),cnt("SO1"),cnt("SO1W"),cnt("SK2"),cnt("SO2"),cnt("SO2W")]],
  ["指针门 PC1/PC2/PC3",[cnt("PC1"),cnt("PC2"),cnt("PC3")]],["INT",cnt("INT")]];
for(const [n,v] of GROUPS) L("  ["+n+"] ＝ "+JSON.stringify(v));
L("");
L("## [Q1] 漏斗与出口");
const htp=logs.filter((l)=>l.t==="HTP"), htq=logs.filter((l)=>l.t==="HTQ");
const sd=logs.filter((l)=>l.t==="HSD");
L("  [HSD] 侧别（bcc 于 cpx #$4 后：C=0⇒bcc 跳⇒**玩家侧 $1A<4**；C=1⇒敌侧）分布＝"+JSON.stringify(sd.reduce((o,l)=>(o[l.c]=(o[l.c]||0)+1,o),{})));
L("  出口：HS1 桩="+cnt("HS1")+" HS2 CLC="+cnt("HS2")+" HS3 SEC="+cnt("HS3")+
  " ｜ HTQ carry：0="+htq.filter((l)=>l.carry===0).length+" 1="+htq.filter((l)=>l.carry===1).length);
L("  写站：WB0="+cnt("WB0")+" WB1="+cnt("WB1")+" WB2="+cnt("WB2")+" WB3="+cnt("WB3")+
  " ｜ 逐盘与 P5b34 [W4B*] 互校在复算层做");
L("");
L("## [Q2] 资格位 $04 bit4–7（[HTP] 入口值分布 × [SKM]/[SO1]/[SO2] 装载形态）");
const h4={}; for(const l of htp){ const k=(l.v04>>4); h4["0x"+k.toString(16)]=(h4["0x"+k.toString(16)]||0)+1; }
L("  [HTP] $04[7:4] 分布＝"+JSON.stringify(h4));
const skm={}; for(const l of logs.filter((x)=>x.t==="SKM")) skm["1C="+l.s1c+" pre0x"+((l.pre>>4)&0xf).toString(16)+"→post0x"+((l.post>>4)&0xf).toString(16)]=(skm["1C="+l.s1c+" pre0x"+((l.pre>>4)&0xf).toString(16)+"→post0x"+((l.post>>4)&0xf).toString(16)]||0)+1;
L("  [SKM] 掩码站 $1C×高位 pre→post top＝"+JSON.stringify(Object.entries(skm).sort((a,b)=>b[1]-a[1]).slice(0,10)));
for(const t of ["SO1","SO2"]){ const o={}; for(const l of logs.filter((x)=>x.t===t)) o["X="+l.X+" A=0x"+l.A.toString(16)]=(o["X="+l.X+" A=0x"+l.A.toString(16)]||0)+1;
  L("  ["+t+"] X×A 分布＝"+JSON.stringify(o)); }
const sko={}; for(const t of ["SK1","SK2"]) for(const l of logs.filter((x)=>x.t===t)) sko[t+" z="+l.z]=(sko[t+" z="+l.z]||0)+1;
L("  [SK1/SK2] 空记录短路命中（z=1＝跳过 ORA）＝"+JSON.stringify(sko));
L("");
L("## [Q3] 双向映射三元组现状（[HTP]）");
const pairState={}; for(const l of htp){ const fwd=(l.e1a===l.s19&&l.ee1a===l.c1_19)?1:0, rev=(l.e19===l.s1a&&l.ee19===l.c1_1a)?1:0;
  pairState["fwd"+fwd+"rev"+rev]=(pairState["fwd"+fwd+"rev"+rev]||0)+1; }
L("  正向合（$03E0[$1A]==$19∧$03EE[$1A]==$03C1[$19]）× 反向合（对偶）＝"+JSON.stringify(pairState));
const c1hist={}; for(const l of htp){ c1hist["c1_19="+l.c1_19]=(c1hist["c1_19="+l.c1_19]||0)+1; }
L("  [HTP] $03C1[$19] 值分布 top＝"+JSON.stringify(Object.entries(c1hist).sort((a,b)=>b[1]-a[1]).slice(0,8)));
L("");
L("## [Q4] 敌门操作数分布（[HTP]）");
L("  $43[$1A]&$7F top＝"+JSON.stringify(Object.entries(htp.reduce((o,l)=>{const k="0x"+(l.a43a&0x7f).toString(16);o[k]=(o[k]||0)+1;return o;},{})).sort((a,b)=>b[1]-a[1]).slice(0,8)));
L("  $044A[$1A]&$7F top＝"+JSON.stringify(Object.entries(htp.reduce((o,l)=>{const k=(l.p44a&0x7f);o[k]=(o[k]||0)+1;return o;},{})).sort((a,b)=>b[1]-a[1]).slice(0,8)));
L("  $0034 值分布＝"+JSON.stringify(htp.reduce((o,l)=>{const k="0x"+l.v34.toString(16);o[k]=(o[k]||0)+1;return o;},{})));
L("  类别表运行期快照（8 字节 join）分布＝"+JSON.stringify(htp.reduce((o,l)=>{const k=l.tab.join(" ");o[k]=(o[k]||0)+1;return o;},{}) )+ "（ROM 静态＝0 1 2 2 3 3 3 3；槽0 读值 0 与 255 之差将暴露窗映射问题）");
L("");
L("## [Q5] 中断与 HT 调用窗口（HTP→HTQ）重叠");
const srt=logs.slice().sort((a,b)=>a.s-b.s); let inw=false, hitw=0;
for(const l of srt){ if(l.t==="HTP") inw=true; else if(l.t==="HTQ") inw=false; else if(inw&&l.t==="INT") hitw++; }
L("  [INT] 总数＝"+cnt("INT")+" ｜ 落在 HTP→HTQ 窗口内＝"+hitw);
L("");
if(miss.length) L("## ⚠ 挂钩缺失清单＝"+JSON.stringify(miss));
