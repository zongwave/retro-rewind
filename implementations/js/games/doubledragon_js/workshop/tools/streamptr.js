"use strict";
/* P5b31 idx111 通道的**值来源链** 动态层采集器（纯取证，零规则落地；不命名 R-MOVE-2、不连
 * Game::tick()、不改 Rust、不动 golden/v3 契约/idiom）。
 *
 * 静态层（tools/streamptr_static.js）给的是一条**静态唯一候选**链：
 *   $0E(＝属主槽自己的 $43 低 7 位) → 记录指针表 log $BA32 → $29:$2A → 记录首字节＝opcode
 *   → 向量表 ph$0ae79 → op 0x0F＝state_if_negative_b0ee → 门 lda $43,X/bpl(bit7) →
 *     ldy #1/lda ($29),Y/sta $43,X，而 ph$0bdaa 那条记录的头两字节恰是 0f 6f。
 * 本量具把这条链拆成**四段独立观测**，每段各自可反证：
 *   ① 装载站到底装了什么：[E2] 双槽预置现场 ＋ [A1]/[A2] 两臂各自写 $0E；
 *   ② 表到底读了哪一项：[L] 在 lda $BA32,Y 处记 $0E/Y/表 phys/两项字节，并在 [L2] 记
 *      **CPU 真装进 $29 的值**（预测 vs 实际，两侧不符立刻可见）；
 *   ③ 派发器真读到什么：[D] 每次入口记 $29:$2A 的 log＋phys＋bank＋**CPU 真读的 opcode**，
 *      [T] 公共尾的 adv 增量（下一次 [D] 的指针就是它的结果，不靠 post 读）；
 *   ④ op0F 到底写没写：[O] 入口现场（X/$12/$43 pre/b7）＋ [OG] 门处真实 N 标志 ＋
 *      [W] 写站现场 ＋ 独立的 $43..$49 总线写窗 [P]（权威事件 PC）。
 * 另开两条独立通道回答静态层答不出的两件事：
 *   [PTR] $29/$2A 的**每一次总线写入**（写手指令起始 PC＋事件 PC＋归属例程＋是否在流程序家族内）
 *         ＝「这两带里指针真被谁装载过」；
 *   [L] 里 $0E 的观测值域 ＝「表下标真取值范围」（未闭合项：idx121–127 会不会被走到）。
 * 纪律：静态清单≠运行清单；**事件 PC≠写指令起始 PC 必须同时留**；观测一律在指令**执行前**取现场，
 *      跨指令的结果一律交给下一条事件的 pre 或总线写窗，不读 orig() 之后的内存（编译块粒度不固定）。
 * 用法: node tools/streamptr.js [--tape tape_advL4] --frames 11200 --win 10300-11200 --json /tmp/s.jsonl
 *       干预（单变量，口径先立住）：
 *         --iv-hook <ph> --fld <zp> --at F [--ge] [--each|--band] [--gate] (--and|--or|--mov) V
 *         --wkeep <写手phys> [--wframe F]（写手冻结）
 *       --ge＝落在 frame>=F 的**第一次该挂钩执行**；不给则要求精确帧。执行数为 0 时末尾打
 *       !!警告 ⇒ 该次 L3 不成立（P5b30 勘误：假手术在静默不触发时照样全绿＝假通过）。
 *       --gate＝只在 op0F 的 park 门将走**写入路径**（$43[$12] 为负）时才触发。 */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
/* NUM 必须能吃下 "ph$0b0f8"／"$bdaa" 这两种写法：前几批的 --wkeep 一律写 ph$xxxxx，
 * 本批首版只认 0x 前缀，parseInt("ph$0b0f8",10)=NaN ⇒ 写手过滤器静默永不命中
 * （幸而 !!警告 把它兜住了，没有变成假结论）。量具勘误，见证据正文 §勘误⑥。*/
const NUM=(v)=>{let t=String(v).trim(),forceHex=false;
  if(t.toLowerCase().startsWith("ph$")){ t=t.slice(3); forceHex=true; }
  else if(t.startsWith("$")){ t=t.slice(1); forceHex=true; }
  if(forceHex||t.toLowerCase().startsWith("0x")) return parseInt(t,16);
  return parseInt(t,10);};   /* 无ph$|0x 前缀一律十进制：--at 10992 之类是帧号，不能当十六进制读 */
const N=parseInt(arg("--frames","6000"),10);
const [S0,S1]=arg("--win","3227-6000").split("-").map((v)=>parseInt(v,10));
const inWin=(f)=>f>=S0&&f<S1;
const TAPE=arg("--tape","tape_advL4");
/* $29/$2A 是多例程复用指针，实测 900 帧内有 11 万条总线写（sprite_seq_reload／record_emit／
 * vram_string_paint 一类逐字节装载）⇒ 全量入流会把磁带淹掉。默认 fam＝只有**流程序家族内**
 * 的写手进事件流，其余一律进末尾聚合（站点×次数×写值值域×首末帧）；own＝自有基址全入流；
 * all＝全量入流（只用于证明聚合与全量同口径，一次性）。*/
const PTRMODE=arg("--ptr","fam");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const SP=require("./streamptr_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const logs=[],miss=[]; let seq=0, ic=0;
/* ── 址与零页（全部来自静态层，静态层再来自 ROM 实字节）─────────────────────── */
const Z05=0x05, Z0E=0x0e, Z0F=0x0f, Z10=0x10, Z11=0x11, Z12=0x12, Z19=0x19, Z1A=0x1a,
      Z29=0x29, Z2A=0x2a, Z2B=0x2b;
const A3=0x43, ABF=0xbf, C3C=0x3c, NSLOT=7, D316=0x0316, A6C=0x6c;
const EMIT2=SP.EMIT2, ARM1=0x0adee, ARM2=0x0ae0b;            /* 两臂各一条 sta $e */
const EMIT=SP.EMIT, TBLRD=0x0ae29, STA29=0x0ae2c, STA2A=0x0ae31, JSRDSP=0x0ae35;
const DSP=SP.DSP, DSPOP=0x0ae68+2, TAIL=SP.ADV_TAIL;         /* DSPOP＝asl 处，A＝刚读到的 opcode */
const OPF=SP.H_B0EE, OPG=0x0b0f2, OPF_LD=0x0b0f6, OPFW=SP.H_W, OPFW_EV=0x0b0fa;
const TBL_LOG=0xba32, REC_LOG=0x0bdaa&0x3fff;                /* 命中记录 log $BDAA */
const SCAN_JS=0x08065, KER=SS.MOTION_KERNEL;
const l7=(v)=>v&0x7f, b7=(v)=>(v&0x80)?1:0;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
/* log↔phys：一律问当前 bank 映射（cpu.physOf），静态换算只用于「预测 vs 实际」对拍 */
/* 读一个**逻辑 CPU 地址**上当前的**有效字节**，口径逐条照抄 boards/dd2/memory.js 的 read()：
 *   ·RAM（<$8000）直接取镜像；
 *   ·$8000+ 先算物理下标（MMC3 槽位值按 %n8 回绕，与 bus.read 的抹零补偿同一口径），
 *    命中 codeConst（值 ≥0＝编译期已知**数据**常量）就取它，否则取窗口副本 m[log]。
 * 这条不是可选项：本机开了 erase 之后**记录指针表 ph$0ba32 一片落在擦除范围内**（本批首跑实测
 * $BB0E 处窗口副本＝0xFF，而 CPU 经 codeConst 真读出 AA BD）。按 m[log] 观测会把装载预测算成
 * $ffff，与 CPU 实际装载值处处不符——首跑就是这么错的，已按机器口径改正并留这条注释。
 * 另记 romv（ROM 镜像 SS.P[ph]）做「运行现场 vs 镜像」对拍，两者不符 ⇒ 末尾报警。*/
const N8=ours.romInfo.prg8k.length, CC=bus.codeConst||null;
function rdAny(log){ if(log<0x8000) return {v:m[log&0xffff],ph:-1,rom:false,romv:null,src:"ram"};
  const ph=ours.mmc3.prg[(log-0x8000)>>13]%N8*0x2000+(log&0x1FFF);
  const cc=CC?CC[ph]:-1, raw=m[log&0xffff];
  return {v:(cc>=0)?(cc&0xff):raw,ph,rom:true,raw,romv:SS.P[ph],src:(cc>=0)?"codeConst":"mem"}; }
/* ── 挂点自检：每个挂点必须落在预期的那条指令上 ─────────────────────────────── */
{ const chk=(ph,want)=>{ const d=SS.dec(ph);
    if(!(d.len>0&&d.mn===want)) throw new Error("挂点自检失败 "+hex5(ph)+" 应为 "+want+"，实为 "+(d.text||"?")); };
  [[EMIT2,"ldx"],[ARM1,"sta"],[ARM2,"sta"],[EMIT,"ldx"],[TBLRD,"lda"],[STA29,"sta"],[STA2A,"sta"],
   [JSRDSP,"jsr"],[DSP,"ldy"],[DSPOP,"asl"],[OPF,"ldx"],[OPG,"bpl"],[OPF_LD,"lda"],[OPFW,"sta"],
   [TAIL,"clc"],[SCAN_JS,"jsr"],[KER,"ldy"]].forEach(([ph,mn])=>chk(ph,mn));
  const t=SS.dec(TBLRD); if(t.abs!==TBL_LOG) throw new Error("表址自检失败："+t.text);
  const w=SS.dec(OPFW); if(w.zp!==A3) throw new Error("写站自检失败："+w.text); }
/* ── 挂钩 ＋ lap（逻辑 tick 口径同 P5b10/P5b12/P5b29）───────────────────────── */
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ miss.push({neg:"no_compiled_shell",ph:hex5(ph)}); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
let frame=0, lap=-1; const oe=cpu.onEnd;
cpu.onEnd=()=>{ ic++; if(cpu.pc===0xed88&&cpu.physOf(cpu.pc)===0x10000+cpu.pc) lap++; if(oe) oe(); };
const callInfo=(lv)=>{ const sp=cpu.sp&0xff;
  const r=(m[0x100|((sp+2+2*lv)&0xff)]<<8)|m[0x100|((sp+1+2*lv)&0xff)]; if(!r) return null;
  const jsrPh=cpu.physOf((r-2)&0xffff);
  return {r:r.toString(16),ph:jsrPh>=0?hex5(jsrPh):null,
    own:jsrPh>=0?((SS.routineAt(jsrPh)||{}).name||null):null}; };
/* ── 干预：在指定挂钩执行前改一个零页字节（单变量）──────────────────────────── */
const hasIv=argv.includes("--iv-hook")||argv.includes("--fld");
const IV=hasIv?{hookPh:NUM(arg("--iv-hook",String(OPF))),fld:NUM(arg("--fld",String(Z29))),
  at:NUM(arg("--at","0")),ge:argv.includes("--ge"),band:argv.includes("--band"),each:argv.includes("--each"),
  gate:argv.includes("--gate"),and:arg("--and",null)===null?null:NUM(arg("--and","0xff")),
  or:arg("--or",null)===null?null:NUM(arg("--or","0")),mov:arg("--mov",null)===null?null:NUM(arg("--mov","0"))}:null;
let ivFired=0;
function tryIv(tag){ if(!IV||IV.hookPh!==tag[1]) return null;
  if(!IV.band&&(IV.ge?frame<IV.at:frame!==IV.at)) return null;
  if(!IV.each&&!IV.band&&ivFired) return null;
  if(IV.gate&&b7(m[A3+m[Z12]])===0) return null;   /* 门本会跳过 ⇒ 干预不触发（不是失败，是条件未到） */
  const pre=m[IV.fld]; let post=pre;
  if(IV.and!==null) post=pre&IV.and; else if(IV.or!==null) post=pre|IV.or; else post=IV.mov;
  post&=0xff; m[IV.fld]=post; ivFired++;
  logs.push({s:seq++,t:"IV",f:frame,lap,ic,hook:tag[0],fld:"$"+IV.fld.toString(16),
    slot:m[Z12],pair:m[Z11],v43:m[A3+m[Z12]],pre,post,chan:"zp"});
  return {pre,post}; }
/* ── ① 装载站：双槽预置 ＋ 两臂各写 $0E ────────────────────────────────────── */
let e2Ev=0,armEv=0,armBad=0,armStale=0;
hook(EMIT2,(c,orig)=>{ const es=seq++, on=inWin(frame);
  const s0=m[Z19], s1=m[Z1A], v5=m[Z05];
  const pre=on?[s0,s1,v5,m[Z0E],m[Z11],m[Z12]]:null; orig(c); if(!on) return; e2Ev++;
  logs.push({s:es,t:"E2",f:frame,lap,ic,s19:s0,s1a:s1,v5:v5,
    bit1:(v5&2)?1:0,bit2:(v5&4)?1:0,e0:m[Z0E],s11:m[Z11],s12:m[Z12],
    q43:[...Array(NSLOT).keys()].map((i)=>m[A3+i]),c0:callInfo(0)}); });
/* 两臂各一条 sta $e：$0E 装的是**装载站入口那一刻**的属主槽 $43 快照（lda $26／lda $23 的源），
 * 不是写 $0E 时刻的 $43。两者可以不同——p12 带内 51 次臂写实测 4 次已经不同，所以判据分两条：
 * A＝快照（必成立，否则「表下标＝属主槽选择子」这条语义不成立）；A＝当下 $43[owner]（会失效，另记）。*/
for(const [ph,arm,srcZp] of [[ARM1,1,0x26],[ARM2,2,0x23]])
  hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame); const A=c.a;
    const o=m[arm===1?Z1A:Z19], p=m[arm===1?Z19:Z1A];
    const iv=on?tryIv(["arm"+arm,ph]):null;
    const pre0E=on?m[Z0E]:0, snap=on?m[srcZp]:0, now43=on?m[A3+o]:0;
    orig(c); if(!on) return; armEv++;
    const good=(A===snap); if(!good) armBad++; if(snap!==now43) armStale++;
    logs.push({s:es,t:"AR",f:frame,lap,ic,arm,srcZp:"$"+srcZp.toString(16),owner:o,pair:p,a:A,
      snap,e0pre:pre0E,e0post:m[Z0E],v43now:now43,l7now:l7(now43),
      snapEqNow:(snap===now43)?1:0,aEqSnap:good?1:0,s11:m[Z11],s12:m[Z12],...(iv?{iv:1}:{})}); });
/* ── ② 表读与 $29:$2A 装载 ─────────────────────────────────────────────────── */
let ldrEv=0,tblMismatch=0,yBad=0,romMismatch=0,idxCnt={};
let pendLoad=null;
let streamK=0;   /* 同一次装载内的第 k 次派发（公共尾 jmp $ae66 不重新 jsr，靠它区分首入与续圈）*/
hook(EMIT,(c,orig)=>{ streamK=0; if(!inWin(frame)){ orig(c); return; } const es=seq++;
  const e=m[Z0E], X=c.x, s12=m[Z12], s11=m[Z11];
  const iv=tryIv(["emit",EMIT]);
  logs.push({s:es,t:"L0",f:frame,lap,ic,e0:e,idx:l7(e),s11,s12,X,c0:callInfo(0),...(iv?{iv:1}:{})});
  orig(c); });
hook(TBLRD,(c,orig)=>{ const es=seq++, on=inWin(frame);
  const e=m[Z0E], idx=l7(e), Y=c.y, expY=(idx<<1)&0xff;
  if(on){ if(Y!==expY) yBad++; idxCnt[idx]=(idxCnt[idx]||0)+1; }
  const tl=(TBL_LOG+Y)&0xffff, lo=rdAny(tl), hi=rdAny((tl+1)&0xffff);
  const pred=(lo.v!==null&&hi.v!==null)?(lo.v|(hi.v<<8)):null;
  const predPh=(pred!==null&&pred>=0x8000)?cpu.physOf(pred):null;
  if(on&&(lo.ph<0||lo.v!==lo.romv||hi.v!==hi.romv)) romMismatch++;
  pendLoad={s:es,f:frame,lap,ic,e:e,idx,Y,tl:"$"+tl.toString(16),tlph:lo.ph>=0?hex5(lo.ph):null,
    t0:lo.v,t1:hi.v,pred,predph:predPh>=0?hex5(predPh):null,predlog:pred!==null?("$"+pred.toString(16)):null,
    s0src:lo.src,s1src:hi.src,rom0:lo.romv,rom1:hi.romv,s11:m[Z11],s12:m[Z12]};
  orig(c); });
hook(STA29,(c,orig)=>{ if(pendLoad) pendLoad.a29=c.a; orig(c); });
hook(STA2A,(c,orig)=>{ if(pendLoad){ pendLoad.a2a=c.a;
    const pl=pendLoad; pendLoad=null;
    if(inWin(pl.f)){ ldrEv++;
      const act=(pl.a29!==undefined&&pl.a2a!==undefined)?(pl.a29|(pl.a2a<<8)):null;
      const ok=act!==null&&act===pl.pred; if(!ok) tblMismatch++;
      logs.push({s:pl.s,t:"L",f:pl.f,lap:pl.lap,ic:pl.ic,e0:pl.e,idx:pl.idx,Y:pl.Y,tablog:pl.tl,
        tabph:pl.tlph,tbl_lo:pl.t0,tbl_hi:pl.t1,reclog:pl.predlog,recph:pl.predph,
        a29:pl.a29,a2a:pl.a2a,recact:act!==null?("$"+act.toString(16)):null,
        lo_src:pl.s0src,hi_src:pl.s1src,rom_lo:pl.rom0,rom_hi:pl.rom1,predEqAct:ok?1:0,
        s11:pl.s11,s12:pl.s12}); } }
  orig(c); });
/* ── ③ 派发器入口：指针现场 ＋ CPU 真读的 opcode ＋ 公共尾 adv ──────────────── */
let dspEv=0,tailEv=0,opCnt={},ptrCnt={},famRead=0;
const pendD=[];
hook(DSP,(c,orig)=>{ const es=seq++, on=inWin(frame);
  if(on){ streamK++;
    const lg=m[Z29]|(m[Z2A]<<8), r0=rdAny(lg);
    pendD.push({s:es,f:frame,lap,ic,log:"$"+lg.toString(16),ph:r0.ph>=0?hex5(r0.ph):null,
      bank:r0.ph>=0?Math.floor(r0.ph/0x2000):null,kth:streamK,e0:m[Z0E],s11:m[Z11],s12:m[Z12],
      X:c.x,rec0:r0.v,src:r0.src,rom0:r0.romv,c0:callInfo(0)}); }
  orig(c); });
hook(DSPOP,(c,orig)=>{ const pd=pendD.pop(); if(pd){ const op=c.a;
    if(inWin(pd.f)){ dspEv++; opCnt["0x"+op.toString(16)]=(opCnt["0x"+op.toString(16)]||0)+1;
      ptrCnt[pd.log+"/"+pd.ph]=(ptrCnt[pd.log+"/"+pd.ph]||0)+1;
      logs.push({...pd,t:"D",op:op,romEq:(pd.rom0===op)?1:0}); delete pd.rom0; } }
  orig(c); });
hook(TAIL,(c,orig)=>{ const es=seq++, on=inWin(frame);
  const a=c.a, lg=m[Z29]|(m[Z2A]<<8); orig(c); if(!on) return; tailEv++;
  logs.push({s:es,t:"T",f:frame,lap,ic,adv:a,ptrlog:"$"+lg.toString(16),kth:streamK,c0:callInfo(0)}); });
/* 家族内所有 lda ($29),Y 站点：谁在用这根指针（复用指针归属）*/
{ const sites=[]; for(let i=0;i+1<SS.P.length;i++){ if(SS.P[i]!==0xb1||SS.P[i+1]!==Z29) continue;
    const r=SS.routineAt(i); if(r&&SP.inFam(r.name)) sites.push(i); }
  for(const ph of sites) hook(ph,(c,orig)=>{ if(inWin(frame)){ famRead++;
      const lg=m[Z29]|(m[Z2A]<<8), r0=rdAny(lg), es=seq++;
      logs.push({s:es,t:"R",f:frame,lap,ic,ph:hex5(ph),
        own:(SS.routineAt(ph)||{}).name,Y:c.y,ptrlog:"$"+lg.toString(16),
        ptrph:r0.ph>=0?hex5(r0.ph):null,val:r0.v,kth:streamK}); }
    orig(c); }); }
/* ── ④ op 0x0F：入口 / 门 / 写站 ───────────────────────────────────────────── */
let opfEv=0,ogEv=0,wEv=0,wMismatch=0,opSkip=0;
let pendO=null;
hook(OPF,(c,orig)=>{ const es=seq++, on=inWin(frame);
  const s12=m[Z12], X=c.x, v=m[A3+s12];
  const iv=on?tryIv(["opf",OPF]):null;
  if(on){ opfEv++;
    pendO={s:es,f:frame,lap,ic,slot:s12,pair:m[Z11],X,v43:v,b7:b7(v),
      lg:"$"+(m[Z29]|(m[Z2A]<<8)).toString(16),ph:(cpu.physOf(m[Z29]|(m[Z2A]<<8))>=0?hex5(cpu.physOf(m[Z29]|(m[Z2A]<<8))):null),
      e0:m[Z0E],vbf:m[ABF+s12],s11:m[Z11],c0:callInfo(0),iv:iv?1:0};
    logs.push({...pendO,t:"O"}); }
  orig(c); });
hook(OPG,(c,orig)=>{ if(pendO&&inWin(pendO.f)){ pendO.n=c.n?1:0; pendO.aven=c.a;
    const es=seq++; logs.push({s:es,t:"OG",f:pendO.f,lap:pendO.lap,ic:pendO.ic,slot:pendO.slot,
      aven:c.a,n:c.n?1:0,writePath:(c.n?1:0),ptrlog:pendO.lg,ptrph:pendO.ph}); ogEv++; }
  orig(c); });
hook(OPF_LD,(c,orig)=>{ if(pendO&&inWin(pendO.f)){ const Y=c.y, lg=m[Z29]|(m[Z2A]<<8);
    const r1=rdAny(lg+Y); pendO.ry=Y; pendO.p1=r1.v;
    pendO.p1rom=(r1.ph>=0)?SS.P[r1.ph]:null; pendO.p1ph=r1.ph>=0?hex5(r1.ph):null; }
  orig(c); });
hook(OPFW,(c,orig)=>{ const es=seq++, on=inWin(frame);
  const X=c.x, A=c.a, pre=m[A3+X], Y=c.y;
  const po=pendO; pendO=null;
  if(on&&po){ wEv++;
    const bad=!(po.p1!==null&&po.p1===A&&Y===1); if(bad) wMismatch++;
    logs.push({s:es,t:"W",f:frame,lap,ic,slot:X,pair:po.pair,v43pre:pre,l7pre:l7(pre),b7pre:b7(pre),
      willWrite:A,l7w:l7(A),b7w:b7(A),ptrlog:po.lg,ptrph:po.ph,recp1:po.p1,recp1ph:po.p1ph,
      recp1rom:po.p1rom,aven:po.aven,n:po.n,c0:po.c0,e0:po.e0,vbf:po.vbf,iv:po.iv,
      consistent:(!bad&&po.n===1)?1:0}); }
  orig(c); });
/* 门跳过的圈（没有 [W] 跟着）也登记：入口 [O] 单独打印一次即可，见末尾统计 */
/* ── [S] 路由现场（扫描环 jsr $80ad 之前）与 [K] 运动内核 ──────────────────── */
let sEv=0,kEv=0,l7cnt={};
hook(SCAN_JS,(c,orig)=>{ const Y=c.y, es=seq++, on=inWin(frame);
  const v=on?m[A3+Y]:0; if(on) l7cnt[l7(v)]=(l7cnt[l7(v)]||0)+1;
  orig(c); if(!on) return; sEv++;
  logs.push({s:es,t:"S",f:frame,lap,ic,slot:Y,X:c.x,v43:v,l7:l7(v),b7:b7(v),
    vbf:m[ABF+Y],v3c:m[C3C+Y],v316:m[D316+Y],v6c:m[A6C+Y],
    ptrlog:"$"+(m[Z29]|(m[Z2A]<<8)).toString(16)}); });
hook(KER,(c,orig)=>{ const es=seq++, on=inWin(frame), sl=m[Z19];
  const d=on?m[D316+sl]:0, th=on?m[0x030f+sl]:0, c0=on?callInfo(0):null;
  orig(c); if(!on) return; kEv++;
  logs.push({s:es,t:"K",f:frame,lap,ic,slot:sl,d,th,zero:d===0?1:0,
    v43:m[A3+sl],l7:l7(m[A3+sl]),c0}); });
/* ── 总线写窗：$29/$2A（指针）＋ $43..$49（选择子）─────────────────────────── */
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
function resolveAt(ph,addr,x,y){ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue;
    const d=SS.dec(ip); if(!d||d.len!==l||!d.mn||!WR.has(d.mn)) continue;
    const md=d.md; let ea=null;
    if(md==="z") ea=d.zp; else if(md==="X"||md==="Z") ea=(d.zp+x)&0xff; else if(md==="Y") ea=(d.zp+y)&0xff;
    else if(md==="a") ea=d.abs; else if(md==="A") ea=(d.abs+x)&0xffff; else if(md==="B") ea=(d.abs+y)&0xffff;
    if(ea===null||((ea&0xffff)!==addr)) continue;
    const base=(md==="a"||md==="A"||md==="B")?d.abs:d.zp;
    const idx=(md==="X"||md==="Z")?"X":(md==="Y"?"Y":"");
    return {ip,txt:d.text,mn:d.mn,md,base,idx}; }
  return null; }
const RMW=/^(lsr|asl|rol|ror|inc|dec)$/;
const WFLT=[];
for(let i=0;i<argv.length;i++) if(argv[i]==="--wkeep"){ const nxt=argv.indexOf("--wkeep",i+1);
  const seg=argv.slice(i,nxt<0?argv.length:nxt); const k=seg.indexOf("--wframe");
  WFLT.push({ph:NUM(seg[1]),frame:k>=0?NUM(seg[k+1]):null}); }
let ptrEv=0,ptrOwn=0,ptrUnres=0,pEv=0,wfltHit=0,lastWPh=-1,lastWTs=-1,ptrFam=0,ptrAll=0,ptrAliasAll=0;
const ptrSite={},ptrAlias={},ptrVals={},ptrFrame={};
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  const inF=inWin(frame);
  const isPtr=inF&&(addr===Z29||addr===Z2A);
  const isP=inF&&addr>=A3&&addr<A3+NSLOT;
  if(!isPtr&&!isP) return ow(addr,value);
  const pc=cpu.pc, ph=cpu.physOf(pc), r=resolveAt(ph,addr,cpu.x,cpu.y), ip=r?r.ip:null;
  const ownR=ip!==null?((SS.routineAt(ip)||{}).name||null):null;
  const inFam=!!ownR&&SP.inFam(ownR);
  let v=value;
  const wf=(WFLT.length&&ip!==null)?WFLT.find((x)=>x.ph===ip&&(x.frame===null||x.frame===frame)):null;
  if(wf){ if(v!==m[addr]){ wfltHit++;
      logs.push({s:seq++,t:"IV",f:frame,lap,ic,ip:hex5(ip),addr,slot:isP?addr-A3:null,
        arr:isPtr?("2"+(addr-Z29)):"43",pre:m[addr],from:value,to:m[addr],keep:true,chan:"wfilter"}); }
    v=m[addr]; }
  const baseR=r?r.base:null;
  const ownArr=isPtr?(baseR===Z29||baseR===Z2A):(isP&&baseR===A3);
  if(isPtr){
    const kk=(ip!==null?hex5(ip):"(未反解)")+" "+(ownR||"(未归属)")+(inFam?" ⟨家族⟩":"");
    const hist=(ptrVals[kk]=ptrVals[kk]||{}); hist[v]=(hist[v]||0)+1;
    const fr=(ptrFrame[kk]=ptrFrame[kk]||{a:frame,b:frame}); if(frame<fr.a) fr.a=frame; if(frame>fr.b) fr.b=frame;
    if(ownArr){ ptrAll++; if(inFam) ptrFam++; ptrSite[kk]=(ptrSite[kk]||0)+1; }
    else { ptrAliasAll++; ptrAlias[kk]=(ptrAlias[kk]||0)+1; }
    if(ownArr&&ip===null) ptrUnres++;
    const keepEv=inFam||(PTRMODE==="all")||(PTRMODE==="own"&&ownArr);
    if(!keepEv) return ow(addr,v);
    if(ownArr) ptrEv++;
  } else pEv++;
  const isRmw=!!(r&&RMW.test(r.mn||""));
  let rmwLeg=0;
  if(isRmw){ if(ip===lastWPh&&ic===lastWTs) rmwLeg=2; else { rmwLeg=1; lastWPh=ip; lastWTs=ic; } }
  const L={s:seq++,t:isPtr?"PTR":"P",f:frame,lap,ic,addr,pc:ph>=0?hex5(ph):null,vpre:m[addr],v,
    ip:ip!==null?hex5(ip):"?",txt:r?r.txt:"(未反解)",own:ownArr?1:0,ownR,inFam:inFam?1:0,rmw:rmwLeg,
    base:Number.isInteger(baseR)?("0x"+baseR.toString(16)):"?",idx:r?(r.idx||""):"",
    x:cpu.x,y:cpu.y,a:cpu.a};
  if(isP){ L.slot=addr-A3; L.l7v=l7(v); L.b7v=b7(v); }
  else { L.byte=addr-Z29; const hi=isPtr&&addr===Z2A;
    L.ptrpre=(m[Z29]|(m[Z2A]<<8)); }
  L.c0=callInfo(0); L.c1=callInfo(1);
  if(isPtr&&ownArr) ptrOwn++;
  logs.push(L); return ow(addr,v); };
/* ── [F] 帧末快照 ＋ 主循环 ─────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f);
  if(pk) for(const [a,v] of pk){ if(inWin(f)&&((a>=A3&&a<A3+NSLOT)||a===Z29||a===Z2A))
      logs.push({s:seq++,t:"PK",f,lap,ic,addr:a,vpre:m[a],v,slot:(a>=A3?a-A3:null),byte:(a===Z2A?1:0)});
    m[a]=v; }
  ours.frame();
  if(inWin(f)){ const q43=[],qbf=[],q316=[]; for(let i=0;i<NSLOT;i++){ q43.push(m[A3+i]);
      qbf.push(m[ABF+i]); q316.push(m[D316+i]); }
    logs.push({s:seq++,t:"F",f,lap,ic,q43,qbf,q316,ptr:(m[Z29]|(m[Z2A]<<8)),
      e0:m[Z0E],s11:m[Z11],s12:m[Z12],s19:m[Z19],s1a:m[Z1A]}); } }
logs.sort((a,b)=>a.s-b.s);
const out=arg("--json","/tmp/streamptr.jsonl");
fs.writeFileSync(out,logs.map((l)=>JSON.stringify(l)).join("\n")+"\n");
/* ── 汇总 ─────────────────────────────────────────────────────────────────── */
const cs={}; for(const l of logs) cs[l.t]=(cs[l.t]||0)+1;
const top=(o,n)=>{ const e=Object.entries(o).sort((a,b)=>b[1]-a[1]);
  return JSON.stringify(e.slice(0,n))+(e.length>n?(" …其余 "+(e.length-n)+" 类"):""); };
console.log("tape="+TAPE+" frames="+N+" win="+S0+"-"+S1+"（上界开区间）ptr="+PTRMODE+
  (IV?"  干预[zp]=@"+IV.hookPh.toString(16)+" $"+IV.fld.toString(16)+" f"+IV.at+
    (IV.ge?"(>=,首个)":"(精确帧)")+(IV.gate?" 仅门走写入路径":"")+" "+
    (IV.and!==null?"and=":IV.or!==null?"or=":"mov=")+"0x"+
    ((IV.and!==null?IV.and:(IV.or!==null?IV.or:IV.mov)).toString(16)):"")+
  (WFLT.length?"  干预[writer]="+WFLT.map((x)=>hex5(x.ph)+(x.frame!==null?"@f"+x.frame:" 整带")).join(" "):""));
console.log("  事件计数="+JSON.stringify(Object.entries(cs).sort()));
console.log("  挂钩缺失="+miss.length+(miss.length?" "+JSON.stringify(miss.slice(0,8)):""));
console.log("  [E2]装载站入口="+e2Ev+"  [AR]臂写 $0E="+armEv+
  "（写入值≠装载站入口的属主槽 $43 快照 ⇒ "+armBad+" 条；快照≠写 $0E 当下的 $43[owner] ⇒ "+armStale+" 条）");
console.log("  [L]表读装载="+ldrEv+"  预测(按机器口径读表两字节)≠实际(CPU 装进 $29/$2A)="+tblMismatch+
  "  Y≠(idx<<1)="+yBad+"  运行现场字节≠ROM 镜像="+romMismatch);
console.log("  [D]派发器入口="+dspEv+"  [T]公共尾="+tailEv+"  [R]家族读 ($29),Y 站="+famRead+
  "  distinct 指针="+Object.keys(ptrCnt).length);
console.log("  [D]opcode 分布="+top(opCnt,20));
console.log("  [D]指针分布(log/phys→次数)="+top(ptrCnt,14));
console.log("  [O]op0F 入口="+opfEv+"（写指令起始 PC="+hex5(OPFW)+"，写入事件 PC="+hex5(OPFW_EV)+"）="+opfEv+"  [OG]门="+ogEv+"  [W]写站执行="+wEv+
  "  写站现场自相矛盾(读回字节≠写入值或 Y≠1 或 N=0)="+wMismatch+
  "  门跳过(入口−写站)="+(opfEv-wEv));
console.log("  [S]路由现场="+sEv+"  [K]内核="+kEv+"  [P]$43 总线写="+pEv+
  "  [PTR]模式="+PTRMODE+"：$29/$2A 总线写合计(自有)="+ptrAll+"  家族内="+ptrFam+
  "  别名/同址异变量="+ptrAliasAll+"  未反解="+ptrUnres+"  入流事件="+ptrEv+
  "  distinct 自有站/别名站="+Object.keys(ptrSite).length+"/"+Object.keys(ptrAlias).length);
console.log("  [PTR]自有写手站（次数｜站 归属｜帧窗｜写值值域）：");
{ const e=Object.entries(ptrSite).sort((a,b)=>b[1]-a[1]);
  for(const [k,n] of e.slice(0,18)){ const hs=ptrVals[k]||{}, f=ptrFrame[k]||{};
    const vs=Object.keys(hs).map(Number).sort((x,y)=>x-y);
    console.log("    "+String(n).padStart(7)+"  "+k.padEnd(44)+" f"+f.a+"-"+f.b+
      "  值域="+JSON.stringify(vs.slice(0,12))+(vs.length>12?(" …共 "+vs.length+" 个值"):"")); }
  if(e.length>18) console.log("    …其余 "+(e.length-18)+" 站共 "+e.slice(18).reduce((a,x)=>a+x[1],0)+" 次"); }
if(Object.keys(ptrAlias).length) console.log("  [PTR]别名/同址异变量分布="+top(ptrAlias,12));
console.log("  [L]$0E 的 idx 观测值域="+JSON.stringify(Object.keys(idxCnt).map(Number).sort((a,b)=>a-b))+
  "  分布="+top(idxCnt,20));
console.log("  [S]路由 l7 分布="+top(l7cnt,20));
console.log("  干预写入拦截次数="+wfltHit+"  入口干预触发="+ivFired);
if(IV&&ivFired===0) console.log("  !!警告 入口干预从未触发（挂钩在该带没执行／帧号落空／--gate 条件未到）⇒ 本批 L3 不成立");
if(WFLT.length&&wfltHit===0) console.log("  !!警告 写手冻结从未命中（写手址或 --wframe 不对）⇒ 本批 L3 不成立");
if(tblMismatch) console.log("  !!警告 表读预测与实际装载不符 ⇒ 表址或 bank 换算口径有问题，本批 [L] 层不作数");
if(romMismatch) console.log("  !!警告 运行现场字节与 ROM 镜像不符 ⇒ 有效字节口径（codeConst／擦除）没照抄对，本批 [L] 层不作数");
