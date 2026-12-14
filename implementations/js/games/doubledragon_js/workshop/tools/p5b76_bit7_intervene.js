"use strict";
/* P5b76 定点干预实验（因果层 L3；**只用于定机制，不作为 golden 的一部分**）。
 * 本文件＝tools/window_valuesrc.js（P5b70 已发表采集器）的**最小改动拷贝**：
 *   差异全集钉在 evidence/p5b76_tool_diff.txt；不带 --mut 时 stdout／--json／--jsonl 三件
 *   与 P5b70 入库事件流逐字节相同（sha256＝evidence/p5b75_checksums.txt 的 input: 行）——
 *   这条「拷贝没改坏机器」的自证是本批所有干预读数的地基。
 * 只答一条问题：在 C12 路由决策点**单变量**翻 $43,x 的 bit7，路由是否随之翻转（正反两向）。
 *   P5b75 只到 L1/L2（静态机制＋动态全集一致＋逐笔预测，无干预）；本批补 L3。
 * 干预点（P5b75 §③ 静态腿）：
 *   ph$18084 `lda $43,X` **执行前**翻位 → ph$18086 `bpl $180a3` **执行前**还原。
 *   还原点在 handler 入口之前 ⇒ handler 拿到的是原样的状态向量，唯一差异只剩 bpl 的分支方向；
 *   一次 poke 只作用一趟（还原就在紧邻的下一条指令），即便同帧该槽有多趟也不会串台。
 * 观测口径三条（写死在码里防止误读）：
 *   ① 本 hook 装在本文件全部采集 hook **之后** ⇒ 包在最外层先跑 ⇒ R 事件记的是机器真正读到的值。
 *   ② 还原先于 ph$180a0 的开窗 hook ⇒ 窗口对象的 raw7 记的是还原后的现场；但 O/X 事件只带 idx，
 *      低 7 位不受翻位影响 ⇒ 事件流里不产生口径残差（现场证人另记在 mutlog.restore）。
 *   ③ consumeRoute 的 pending.i43 消费判据拿 RAM 现值比对 ⇒ 干预那一趟会少一次 "R" 消费标记。
 *      这是观察通道的记账副作用、不是机器行为 ⇒ witness 把 consumed 字段排除在事件同一性之外。
 * 用法:
 *   node tools/p5b76_bit7_intervene.js --band 0 --frames 6000 \
 *        --json /tmp/p76/baseline.json --jsonl /tmp/p76/baseline.jsonl
 *   node tools/p5b76_bit7_intervene.js --band 0 --mut 3760:0:to0 --json ... --jsonl ... \
 *        --mutlog /tmp/p76/U_land.json
 * 进程纪律沿用 P5b10：一个进程只起一个 Machine，跑完 dump 成文件，基线与干预腿分进程比较。*/
/* P5b70 取证（一）：窗口内运动参数写的「取值来源」逐例归属＋写后流向（纯取证，零规则落地：
 * 不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，implementations/rust/** 零改动，
 * golden／idiom／契约／已发表判据工具一字未动，sabotage 区零改动零 stage）。
 *
 * 本批只答一条问题：P5b69 把「窗口内改了哪些运动参数」按执行窗归属之后，
 *  下一环是——**这笔写的值是从哪条装载指令来的，能否用该指令自己的操作数按 6502 语义
 *  逐例预测命中；写完之后这笔值是否真的被运动内核／路由消费掉**。
 *  三件事分三口径，各自可证伪：
 *   ① 括号层＝P5b69 的机器级闭合（C6 开 ph$080c7／闭 ph$08068；C12 开 ph$180a0／闭 ph$180a3，
 *      定类只按 sp==开括号 sp+2 一条判据；跨批发起证人＝windows 汇总必须与已入库
 *      p5b69_pin_band{N}.json 的 meta.windows 逐字段相等）。
 *   ② 值来源层＝selector_life（P5b14／P5b20）定案的 onEnd 连续观察对：
 *      def@D 执行过 ⇔ 上次 onEnd 的 physOf(pc)===D 且本次===D+len 且两侧 physOf 同 phys；
 *      预测只用该指令自己的操作数＋进指令前现场（上次 onEnd 的 a/x/y/sp/c）；
 *      执行当场核「预测寄存器==实际寄存器」，违例=defBad（我的读模型错，与归属无关，硬零）。
 *      写事件取该传输寄存器最近一次执行过的 def：pred===post ⇒ HIT_DEF；pred!==post ⇒ MISS_DEF；
 *      最近 def 早于宿主例程入口（值由上游带入）⇒ 用入口寄存器预测 ENTRY_HIT／ENTRY_MISS；
 *      写指令本身是内存 RMW ⇒ 用 pre 直接算 op(pre)（inc/dec/asl/lsr/rol/ror，rol/ror 用进指令进位）；
 *      静态 feederOf 的候选类别（CONST／TABLE_X／…）另记一列 fk 供对照，不当证据。
 *   ③ 流向层＝写后的第一次「同源消费」：dist／ang 由 $9E38 内核入口消费（入口当场读
 *      m[0x0316+m[0x19]]／m[0x030F+m[0x19]]；d==0 时内核只早退，故 ang 只认 d>0 的入口）；
 *      i43 由路由站消费（C6 ph$080b0／C12 ph$18084 的 lda $43,X）。
 *      写之后先来同槽同族新写 ⇒ OVERWRITTEN（这次写入没被消费就换人）。
 * ★口径继承的三条硬规定（写在码里防止漂移）：
 *   · 写手指令回解按 handler_window（P5b69）同一 INSN/STORE 表，站点键与已入库钉档可比；
 *   · 内核入口按 cpu.compiled[ph] 派发口径（P5b12 定案），phys 副本＝遍历所有 8K bank 的
 *     pg*0x2000+0x1e38／0x1fbf，只有 compiled 里真有函数的才计；
 *   · safeRead 逐行镜像 memory.js:63-81 的读语义（含 codeConst 的 %n8 回绕），绝不真发总线读。 */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), DD=path.join(W,"..");
const argv=process.argv.slice(2), arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const BANDS=[["tape_play1",6000,3227],["tape_long",6000,0],["tape_advance_p1",12000,0],["tape_bot9",12000,0]];
const bi=NUM(arg("--band","0")); if(!(bi>=0&&bi<BANDS.length)) throw new Error("--band 需 0..3");
const [TAPE,N0,S0]=BANDS[bi];
const TOTAL=NUM(arg("--frames",String(N0)));
const WINDOW=(TOTAL===N0)?"published":"wide";
const inWin=(f)=>f>=S0&&f<TOTAL;
const H5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
const H4=(n)=>"$"+Number(n).toString(16).padStart(4,"0");
const H2=(n)=>"$"+Number(n).toString(16).padStart(2,"0");
/* ── P5b76 干预规格：--mut 帧:槽:to1|to0；不带 --mut 时与 P5b70 采集器逐字节等价 ───────── */
const MUTSPEC=(()=>{ const v=arg("--mut",null); if(v===null||v==="") return null;
  const mm=/^(\d+):(\d+):(to1|to0)$/.exec(String(v).trim());
  if(!mm) throw new Error("--mut 需 帧:槽:to1|to0 实得 "+v);
  return {f:+mm[1],slot:+mm[2],mode:mm[3]}; })();
const MUTLOG={spec:MUTSPEC,poke:null};
let mutAssert=null;
/* ── 机器 ─────────────────────────────────────────────────────────────────── */
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(DD,"gen/dd2.prg.gen.js"),{
  codeConst:path.join(DD,"gen/dd2.codeconst.gen.js"),ranges:path.join(DD,"gen/dd2.code.ranges.json"),
  idiom:require(path.join(DD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus, cc=bus.codeConst;
const prg=require("./rom_image.js").readRom([]).subarray(16);
const SS=require("./selector_static.js");
const idiomAll=require(path.join(DD,"idiom/index.js")).flatMap(d=>d.routines||[]);
const lab67=(ph)=>{ for(const r of idiomAll) if((r.spans||[]).some(([lo,hi])=>ph>=lo&&ph<hi)) return r.name; return null; };
const labSS=(ph)=>{ if(ph===null||ph===undefined||ph<0) return null; const r=SS.routineAt(ph); return r?r.name:null; };
/* safeRead：镜像 memory.js read() 对 >=0x8000 的取值语义（constVal 通道除外——那只在取指时给）。 */
const n8=ours.mmc3.mm.prg8k.length;
const safeRead=(log)=>{ log&=0xffff;
  if(log<0x8000) return m[log];
  let v=m[log];
  if(cc){ const c=cc[(ours.mmc3.prg[(log-0x8000)>>13]%n8)*0x2000+(log&0x1FFF)]; if(c>=0) v=c; }
  return v; };
/* 已证指令边界图＋写指令回解（与 handler_window 逐字同口径，站点键可比）*/
const MDLEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const WRMN={sta:1,stx:1,sty:1,inc:1,dec:1,asl:1,lsr:1,rol:1,ror:1};
const RMWMN={inc:1,dec:1,asl:1,lsr:1,rol:1,ror:1};
const SPEC_TOK=(()=>{ const src=fs.readFileSync(path.join(W,"core","cpu","mos6502.js"),"utf8");
  const mm=src.match(/const SPEC=`([\s\S]*?)`;/); if(!mm) throw new Error("取不到 SPEC 表");
  const t=[mm[1]].join(" ").split(/\s+/).filter(Boolean);
  if(t.length!==256) throw new Error("SPEC 条目 "+t.length+"≠256"); return t; })();
const SPEC_MN={}; const SPEC_MD={};
for(let op=0;op<256;op++){ const e=SPEC_TOK[op], i=e.indexOf(",");
  SPEC_MN[op]=e.slice(0,i).toLowerCase(); SPEC_MD[op]=e.slice(i+1); }
const STORE={};
for(let op=0;op<256;op++){ const e=SPEC_TOK[op], i=e.indexOf(","); const mn=e.slice(0,i).toLowerCase(), md=e.slice(i+1);
  if(!WRMN[mn]) continue; const ln=MDLEN[md]; if(ln===undefined||ln<2) continue; STORE[op]=ln; }
const INSN=new Map();
for(const r of SS.routines) for(const [lo,hi] of (r.spans||[])){ let a=lo, g=0;
  while(a<hi && g++<8000){ let d; try{ d=SS.dec(a); }catch(e){ a++; continue; }
    const ln=d.len||1; if(ln<1||ln>4){ a++; continue; } if(!INSN.has(a)) INSN.set(a,ln); a+=ln; } }
const famOf=(a)=>{ if(a>=0x43&&a<=0x49) return {fam:"i43",slot:a-0x43};
  if(a>=0x030f&&a<=0x0315) return {fam:"ang",slot:a-0x030f};
  if(a>=0x0316&&a<=0x031c) return {fam:"dist",slot:a-0x0316}; return null; };
/* ── 括号层（P5b69 的机器级闭合，本批只留归属与计数所需站位）──────────────── */
const hookableTag=(ph)=>{ const fn=cpu.compiled[ph];
  if(typeof fn!=="function") return "noFn"; if(fn.__idioShell) return "shell"; return "ok"; };
const ST={ close6:0x08068, r6a:0x080b0, open6:0x080c7,
  jsr12:0x18037, post12:0x1803a, head12:0x18084, bpl12:0x18086, beq12:0x1808c,
  pha2_12:0x1809f, open12:0x180a0, rts12:0x180a3 };
const hookTable={}; for(const [k,ph] of Object.entries(ST)) hookTable[k]={ph:H5(ph),tag:hookableTag(ph)};
for(const k of Object.keys(ST)) if(hookTable[k].tag!=="ok")
  throw new Error("必需站位装不上钩 "+k+" "+H5(ST[k])+" ⇒ "+hookTable[k].tag);
/* 期望字节全部用 tools/dis_span.js 现算核对（lda $43,X 是零页变址 $b5、pha＝$48，
 * 不是绝对变址 $bd／lda #$a9——P5b69 量具自纠第 19 条的现算纪律）。*/
const BYTECHK=[["close6",0x68],["open6",0x6c],["r6a",0xb5],["jsr12",0x20],["post12",0x20],
  ["head12",0xb5],["open12",0x6c],["rts12",0x60],["bpl12",0x10],["beq12",0xf0],["pha2_12",0x48]];
for(const [k,op] of BYTECHK) if(prg[ST[k]&0x3ffff]!==op)
  throw new Error("站位字节自检失败 "+k+" "+H5(ST[k])+" 期望 "+H2(op)+" 实得 "+H2(prg[ST[k]&0x3ffff]));
let seq=0, frame=0, nmiEnter=0, irqEnter=0, intrSeq=0;
const ostep=cpu.step.bind(cpu);
cpu.step=()=>{ const pn=cpu.pendingNmi, pi=cpu.pendingIrq; ostep();
  if(pn){ nmiEnter++; intrSeq++; } else if(pi){ irqEnter++; intrSeq++; } };
const wstack=[], ctx12=[];
const windows=[];           // 已闭合窗口
const WSTAT={open6:0,open12:0,close6ok:0,close12ok:0,unclosedAtEnd:0,straddle:0,
  spBad6:0,slotBad6:0,bridgeBad12:0,closeNoMatch6:0,closeNoMatch12:0,
  earlyBpl:0,earlyBeq:0,earlyUnexplained:0,rtsNoCtx:0,
  jsr6:0,close6:0,jsr12:0,rts12:0,head12:0,post12:0,bpl12Taken:0,beq12Taken:0,
  winOpen6:0,winOpen12:0,spanHist6:{},spanHist12:{}};
const ANOM=[]; const anomTot={}; const anom=(kind,d)=>{ anomTot[kind]=(anomTot[kind]||0)+1;
  if(ANOM.length<40) ANOM.push({kind,...d}); };
const cnt={}; const bump=(k,o)=>{ o[k]=(o[k]||0)+1; };
const hook2=(ph,on)=>{ const orig=cpu.compiled[ph];
  if(typeof orig!=="function") throw new Error("站位缺编译函数 "+H5(ph));
  cpu.compiled[ph]=(c)=>{ on(c); orig(c); }; };
const stackWord=(sp)=>(m[0x100+((sp+1)&0xff)]|(m[0x100+((sp+2)&0xff)]<<8))&0xffff;
const stkAt=(sp,k)=>m[0x100+((sp+k)&0xff)];
function openWindow(chain,slot,idx,tgt,handler,raw){
  const w={s:seq++,chain,slot,idx,tgt,handler,raw7:raw,f:frame,depth:wstack.length,
    sp:cpu.sp&0xff,intr0:intrSeq,kernel:0,win:inWin(frame)?1:0};
  wstack.push(w);
  if(chain==="C6") WSTAT.winOpen6++; else WSTAT.winOpen12++;
  return w; }
function closeWindow(chain,how){
  if(!wstack.length){ anom("close_with_empty_stack",{chain,how,f:frame,s:seq,pc:H5(cpu.pc)}); return null; }
  const w=wstack[wstack.length-1];
  if(w.chain!==chain){ anom("close_chain_mismatch",{chain,how,f:frame,openChain:w.chain}); return null; }
  wstack.pop(); w.closeHow=how; w.cf=frame; w.cs=seq; w.span=frame-w.f;
  w.nmi=intrSeq-w.intr0;
  if(w.win!==(inWin(frame)?1:0)) WSTAT.straddle++;
  windows.push(w); return w; }
let pha2_12=false;
hook2(ST.close6,(c)=>{ WSTAT.close6++; const sp=cpu.sp&0xff;
  const inner=wstack.length?wstack[wstack.length-1]:null;
  if(!inner||inner.chain!=="C6"){ if(wstack.length) WSTAT.closeNoMatch6++; return; }
  if(sp===((inner.sp+2)&0xff)) WSTAT.close6ok++; else WSTAT.spBad6++;
  if(stkAt(sp,1)!==inner.slot) WSTAT.slotBad6++;
  closeWindow("C6","pla@08068"); });
hook2(ST.r6a,(c)=>{ const x=c.x&0xff; consumeRoute("C6",x,m[(0x43+x)&0xff]); });
hook2(ST.open6,(c)=>{ const x=c.x&0xff, slot=m[0x19], raw=m[(0x43+x)&0xff], idx=raw&0x7f;
  const lo=m[0x0029], hi=m[0x002a], tgt=lo|(hi<<8);
  const w=openWindow("C6",slot,idx,tgt,lab67(cpu.physOf(tgt)),raw);
  void c; return w; });
hook2(ST.jsr12,(c)=>{ WSTAT.jsr12++; ctx12.push({s:seq,f:frame,slot:c.x&0xff,head:0,g1:0,g2:0,opened:0,
  spHead:cpu.sp&0xff}); });
hook2(ST.head12,(c)=>{ WSTAT.head12++; const x=c.x&0xff;
  if(ctx12.length){ const k=ctx12[ctx12.length-1]; k.head=1; } else WSTAT.rtsNoCtx++;
  consumeRoute("C12",x,m[(0x43+x)&0xff]); });
hook2(ST.bpl12,(c)=>{ if(!c.n){ WSTAT.bpl12Taken++; if(ctx12.length) ctx12[ctx12.length-1].g1=1; } });
hook2(ST.beq12,(c)=>{ if(c.z){ WSTAT.beq12Taken++; if(ctx12.length) ctx12[ctx12.length-1].g2=1; } });
hook2(ST.pha2_12,()=>{ pha2_12=true; });
hook2(ST.open12,(c)=>{ const x=c.x&0xff, raw=m[(0x43+x)&0xff], idx=raw&0x7f;
  const sp=cpu.sp&0xff;
  const okBridge=(stkAt(sp,1)===0xa2&&stkAt(sp,2)===0x80&&stkAt(sp,3)===0x39&&stkAt(sp,4)===0x80);
  if(!okBridge) WSTAT.bridgeBad12++;
  if(!pha2_12) anom("c12_open_no_fallthrough",{f:frame,x});
  pha2_12=false;
  const lo=m[0x0029], hi=m[0x002a], tgt=lo|(hi<<8);
  const k=ctx12.length?ctx12[ctx12.length-1]:null;
  if(k&&k.slot===x) k.opened=1; else anom("c12_open_ctx",{f:frame,x,slot:k?k.slot:null});
  openWindow("C12",x,idx,tgt,lab67(cpu.physOf(tgt)),raw); });
/* ★定类只有一条判据：sp==开括号 sp+2（P5b69 量具自纠第 18 条；不是两条互证）。*/
hook2(ST.rts12,(c)=>{ WSTAT.rts12++; const sp=cpu.sp&0xff;
  const inner=wstack.length?wstack[wstack.length-1]:null;
  const k=ctx12.length?ctx12[ctx12.length-1]:null;
  const isReturn=!!(inner&&inner.chain==="C12"&&sp===((inner.sp+2)&0xff));
  if(isReturn){ WSTAT.close12ok++; closeWindow("C12","rts@180a3"); }
  else { const cls=(k?(k.g1?"earlyBpl":(k.g2?"earlyBeq":"earlyUnexplained")):"noCtx");
    if(cls==="earlyBpl") WSTAT.earlyBpl++; else if(cls==="earlyBeq") WSTAT.earlyBeq++;
    else if(cls==="earlyUnexplained") WSTAT.earlyUnexplained++;
    else WSTAT.rtsNoCtx++; }
  if(ctx12.length) ctx12.pop(); });
hook2(ST.post12,()=>{ WSTAT.post12++; const inner=wstack.length?wstack[wstack.length-1]:null;
  if(inner&&inner.chain==="C12") anom("c12_window_unclosed_at_return",{f:frame,idx:inner.idx}); });
/* ── 内核入口层：$9E38／$9FBF 的全部 phys 副本（compiled 派户口径，P5b12 定案）── */
const KOFF=0x1e38, T9OFF=0x1fbf;
const kernelCopies=[], tail9Copies=[];
for(let pg=0;pg<n8;pg++){ const phK=pg*0x2000+KOFF, phT=pg*0x2000+T9OFF;
  if(typeof cpu.compiled[phK]==="function"){ kernelCopies.push(phK);
    hook2(phK,(c)=>{ kernelEntry("kernel",phK,c); }); }
  if(typeof cpu.compiled[phT]==="function"){ tail9Copies.push(phT);
    hook2(phT,(c)=>{ kernelEntry("tail9",phT,c); }); } }
/* ── 值来源层：onEnd 连续观察对（口径逐字承 selector_life P5b14/P5b20）──────── */
const DI=SS.buildDefIndex();
const readWord=(a)=>safeRead(a&0xffff)|((safeRead((a+1)&0xffff))<<8);
let defSeq=0; const lastDef={A:null,Y:null,X:null};
let prevPh=-1, preA=0, preX=0, preY=0, preSp=0, preC=0, preD=0;
const defHit={A:[0,0,0,0],Y:[0,0,0,0],X:[0,0,0,0]};   // [执行, 自检=实际, 自检≠实际, 不可算]
const defMiss=new Map();
/* I/O 寄存器窗口（$2000-$401F）的读依赖 PPU 读缓冲/手柄移位锁存等硬件时序，
 * safeRead 不建模 ⇒ 这些操作数一律「不可算」（defHit[3]），绝不冒充可预测。
 * （P5b69 量具自纠第 17 条的推广：观察项必须真实；不建模的域就明说不建模。）*/
const ioWin=(a)=>a>=0x2000&&a<=0x401f;
function opd(d,pre){ switch(d.md){
  case "i": return d.imm; case "z": return safeRead(d.zp);
  case "X": return safeRead((d.zp+pre.x)&0xff); case "Y": return safeRead((d.zp+pre.y)&0xff);
  case "a": return ioWin(d.abs&0xffff)?null:safeRead(d.abs&0xffff);
  case "A": return ioWin((d.abs+pre.x)&0xffff)?null:safeRead((d.abs+pre.x)&0xffff);
  case "B": return ioWin((d.abs+pre.y)&0xffff)?null:safeRead((d.abs+pre.y)&0xffff);
  case "I": { const p=readWord((d.zp+pre.x)&0xff)&0xffff; return ioWin(p)?null:safeRead(p); }
  case "J": { const p=(readWord(d.zp)+pre.y)&0xffff; return ioWin(p)?null:safeRead(p); }
  default: return null; } }
const SRCMD={i:"imm/常量",z:"mem/zp",X:"mem/zp,X",Y:"mem/zp,Y",a:"mem/abs",A:"mem/abs,X",
  B:"mem/abs,Y(表)",I:"ptr/(zp,X)",J:"ptr/(zp),Y"};
function defPred(d,pre,preC,decMode){ const A=(v,p,w)=>({pred:v,psrc:p,weak:w?1:0});
  if(["adc","sbc","and","ora","eor"].includes(d.mn)&&decMode) return A(null,"bcd-mode",1);
  switch(d.mn){
    case "lda": case "ldx": case "ldy": { const v=opd(d,pre);
      return v===null?A(null,"mode-unmodeled:"+d.md,1):A(v&0xff,SRCMD[d.md]||("mem/"+d.md)); }
    case "tya": return A(pre.y,"reg"); case "tay": return A(pre.a,"reg");
    case "txa": return A(pre.x,"reg"); case "tax": return A(pre.a,"reg");
    case "iny": return A((pre.y+1)&0xff,"reg"); case "dey": return A((pre.y-1)&0xff,"reg");
    case "inx": return A((pre.x+1)&0xff,"reg"); case "dex": return A((pre.x-1)&0xff,"reg");
    case "pla": return A(m[0x100|((pre.sp+1)&0xff)],"pla",1);
    case "asl": case "lsr": case "rol": case "ror": { const v=pre.a;
      if(d.mn==="asl") return A((v<<1)&0xff,"alu",1);
      if(d.mn==="lsr") return A(v>>1,"alu",1);
      if(d.mn==="rol") return A(((v<<1)|preC)&0xff,"alu",1);
      return A((preC<<7)|(v>>1),"alu",1); }
    case "and": case "ora": case "eor": case "adc": case "sbc": {
      const v=pre.a, k=opd(d,pre);
      if(k===null) return A(null,"alu-io-or-mode:"+d.md,1);
      if(d.mn==="and") return A(v&k,"alu",1); if(d.mn==="ora") return A(v|k,"alu",1);
      if(d.mn==="eor") return A(v^k,"alu",1);
      if(d.mn==="adc") return A((v+k+preC)&0xff,"alu",1);
      return A((v-k-1+preC+0x100)&0xff,"alu",1); }
    default: return A(null,"mn-unmodeled:"+d.mn,1); } }
const oePrev=cpu.onEnd;
cpu.onEnd=()=>{ const ph=cpu.physOf(cpu.pc);
  if(ph>=0){ let d=DI.byNext[ph];
    while(d){ if(prevPh===d.ph){
      const pre={a:preA,x:preX,y:preY,sp:preSp,c:preC};
      const obsNow=d.reg==="A"?cpu.a:d.reg==="Y"?cpu.y:cpu.x;
      const pr=defPred(d,pre,preC,preD); defSeq++;
      const h=defHit[d.reg]; h[0]++;
      if(pr.pred===null) h[3]++; else if(pr.pred===obsNow) h[1]++; else { h[2]++;
        const e0=defMiss.get(d.ph);
        if(!e0) defMiss.set(d.ph,{n:1,txt:d.txt,r:d.reg,pred:pr.pred,obs:obsNow,psrc:pr.psrc});
        else e0.n++; }
      const pD=lastDef[d.reg];
      const ea=d.md==="i"?null:opdTarget(d,pre);
      const dataPh=(ea!==null&&ea>=0x8000)?((ours.mmc3.prg[(ea-0x8000)>>13]%n8)*0x2000+(ea&0x1FFF)):null;
      lastDef[d.reg]={ph:d.ph,txt:d.txt,own:d.routine,reg:d.reg,seq:defSeq,pred:pr.pred,
        psrc:pr.psrc,weak:pr.weak,obs:obsNow,f:frame,
        mn:d.mn,md:d.md,imm:d.imm,zp:d.zp,abs:d.abs,
        preA:pre.a,preX:pre.x,preY:pre.y,preSp:pre.sp,preC:preC,preD:preD,
        /* ov＝该 def 的「操作数字节值」：立即数取 imm；访存模式取 opd（含 codeConst 通道）；
           pla 的操作数是栈顶字节（JS 内存现场，Python 侧无法独立复算）⇒ 同样嵌 ov，
           与 zp/abs 的 RAM 操作数同一边界：证人只采信嵌入选出的字节，不算 ROM 级证人。 */
        ov:d.md==="i"?d.imm:(d.mn==="pla"?m[0x100|((pre.sp+1)&0xff)]:opd(d,pre)),eaData:ea,dataPh,
        pp:pD?pD.ph:null};
      break; }
      d=d.nx; } }
  prevPh=ph; preA=cpu.a; preX=cpu.x; preY=cpu.y; preSp=cpu.sp; preC=cpu.c; preD=cpu.d;
  if(oePrev) oePrev(); };
function opdTarget(d,pre){ switch(d.md){
  case "z": return d.zp; case "X": return (d.zp+pre.x)&0xff; case "Y": return (d.zp+pre.y)&0xff;
  case "a": return d.abs&0xffff; case "A": return (d.abs+pre.x)&0xffff; case "B": return (d.abs+pre.y)&0xffff;
  case "I": return readWord((d.zp+pre.x)&0xff)&0xffff; case "J": return (readWord(d.zp)+pre.y)&0xffff;
  default: return null; } }
/* ── 静态写站名册＋宿主例程 reg-def 候选集（对照列，不当证据）────────────────── */
const STORE_REG={sta:"A",stx:"X",sty:"Y"};
const staticSites=new Map();   // ph -> {fam,reg,mn,md,routine}
const routineDefSet=new Map(); // routine|reg -> Set(ph)
for(const r of SS.routines){ let acc=null;
  const ensure=()=>{ if(!acc) acc={A:new Set(),X:new Set(),Y:new Set()}; return acc; };
  for(const [lo,hi] of (r.spans||[])){ let ph=lo;
    while(ph<hi){ let d; try{ d=SS.dec(ph); }catch(e){ ph++; continue; }
      if(!(d.len>=1&&d.len<=4)){ ph++; continue; }
      const reg=SS.regOfDef(d);
      if(reg&&["A","X","Y"].includes(reg)) ensure()[reg].add(ph);
      let wreg=null;
      if(STORE_REG[d.mn]) wreg=STORE_REG[d.mn];
      else if(RMWMN[d.mn]&&d.md!=="c") wreg="M";
      if(wreg){ let base=-1;
        if(d.md==="z"||d.md==="a") base=(d.md==="z"?d.zp:d.abs);
        else if(d.md==="X") base=d.zp; else if(d.md==="A") base=d.abs;
        else if(d.md==="Y"||d.md==="B") base=(d.md==="Y"?d.zp:d.abs);
        let f=null;
        if(base>=0){ if(base>=0x43&&base<=0x49) f="i43";
          else if(d.md==="X"&&base>=0x3d&&base<=0x49) f="i43";      // zp,X 在环带内 X=0..6 可及 $43..$49
          else if(base>=0x030f&&base<=0x0315) f="ang";
          else if(base>=0x0316&&base<=0x031c) f="dist"; }
        if(f) staticSites.set(ph,{fam:f,reg:wreg,mn:d.mn,md:d.md,routine:r.name}); }
      ph+=d.len; } }
  if(acc) for(const [rg,S] of Object.entries(acc)) routineDefSet.set(r.name+"|"+rg,S); }
/* 宿主例程入口寄存器（入口→写入间无赋值指令时的弱预测）*/
const entryReg=new Map();
{ const hosts=new Set(); for(const s of staticSites.values()) hosts.add(s.routine);
  let okH=0, shellH=0, noH=0;
  for(const rn of hosts){ const r=SS.routineByName.get(rn); if(!r){ noH++; continue; }
    const prev=cpu.compiled[r.entry]; if(!prev){ noH++; continue; }
    if(prev.__idioShell) shellH++; else okH++;
    cpu.compiled[r.entry]=(c)=>{ entryReg.set(r.entry,{a:c.a,x:c.x,y:c.y,seq:defSeq}); prev(c); }; }
  var entryHostStats={hosts:hosts.size,ok:okH,shell:shellH,no:0+noH}; }
/* ── 写通道：捕获三族写、回解写指、归属窗口、按最近 def 预测、登记 pending ───── */
const V=[];              // 写事件
const pending={i43:new Array(7).fill(null),ang:new Array(7).fill(null),dist:new Array(7).fill(null)};
const siteAgg=new Map(); // siteKey -> 统计行
const clsTot={};         // fam|cls -> n
const Kev=[];            // 内核入口事件
const kStat={entries:0,d0:0,dpos:0,win:0,noWin:0,tail9:0,inWinEntries:0,winD0:0,noWinD0:0};
function kernelEntry(kind,ph,c){
  const s=m[0x19], d=m[0x0316+s], ang=m[0x030f+s];
  const inner=wstack.length?wstack[wstack.length-1]:null;
  const win=inWin(frame);
  if(kind==="tail9"){ kStat.tail9++;   /* T9 入口也入流（t:"T"），让证人能独立复算这个发表数；
     它不参与消费重放（消费只认 kind==="kernel" 的 K），也不计入内核入口账。 */
    Kev.push({t:"T",s:seq++,f:frame,win:win?1:0,kind,ph,slot:s,ang,d,
      chain:null,idx:null,handler:null,ws:null,depth:null}); return; }
  kStat.entries++; if(d===0) kStat.d0++; else kStat.dpos++;
  if(win) kStat.inWinEntries++;
  if(inner){ kStat.win++; if(d===0) kStat.winD0++; inner.kernel++; } else { kStat.noWin++; if(d===0) kStat.noWinD0++; }
  const ev={t:"K",s:seq++,f:frame,win:win?1:0,kind,ph,slot:s,ang,d,
    chain:inner?inner.chain:null,idx:inner?inner.idx:null,handler:inner?inner.handler:null,
    ws:inner?inner.s:null,depth:inner?inner.depth:null};
  Kev.push(ev);
  const pD=pending.dist[s];
  if(pD&&!pD.consumed){ pD.consumed="K"; pD.kS=ev.s; }
  if(d>0){ const pA=pending.ang[s]; if(pA&&!pA.consumed){ pA.consumed="K"; pA.kS=ev.s; } }
  void c; }
function consumeRoute(chain,x,raw){
  const p=pending.i43[x];
  if(p&&!p.consumed&&m[(0x43+x)&0xff]===p.post){ p.consumed="R"; }
  const ev={t:"R",s:seq++,f:frame,win:inWin(frame)?1:0,chain,slot:x,raw};
  ROUT.push(ev); }
const ROUT=[];
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  const F=famOf(addr);
  if(F){
    const slot=F.slot, ea=addr, ph=cpu.physOf(cpu.pc);
    let start=null,op=null,cand=0;
    for(const len of [3,2,1]){ const st=ph-len; if(INSN.get(st)!==len) continue;
      const o=prg[st&0x3ffff]; if(STORE[o]===len){ cand++; start=st; op=o; } }
    const siteKey=start===null?H5(ph)+"?":H5(start);
    const mn=SPEC_MN[op]||null, md=op!==undefined?SPEC_MD[op]:null;
    const pre=m[ea], win=inWin(frame);
    const rmw=op!==undefined&&!!RMWMN[mn];
    const rmwRead=(rmw&&value===pre)?1:0;   // RMW 第一条总线写＝回写原值，不计归属
    const inner=wstack.length?wstack[wstack.length-1]:null;
    const w=inner||null;
    const sdp=start!==null&&staticSites.get(start)?staticSites.get(start):null;
    const fk=sdp?(SS.feederOf(start,sdp.reg==="M"?"A":sdp.reg)||{}).kind:null;
    let cls=null,pv=null,psrc=null,dph=null,dseq=null,dweak=null,dcand=null,dtxt=null,dpsrcOwn=null;
    const reg=mn==="sty"?"Y":(mn==="stx"?"X":"A");
    if(rmw){ const o0=pre;
      pv = mn==="inc"?((o0+1)&0xff): mn==="dec"?((o0-1+0x100)&0xff):
           mn==="asl"?((o0<<1)&0xff): mn==="lsr"?(o0>>1):
           mn==="rol"?(((o0<<1)|preC)&0xff): ((preC<<7)|(o0>>1));
      psrc="rmw:"+mn; cls=(pv===value)?"RMW_HIT":"RMW_MISS"; }
    else if(start===null){ cls="UNRESOLVED"; }
    else {
      const D=lastDef[reg];
      const hostEntry=sdp?(SS.routineByName.get(sdp.routine)||{}).entry:null;
      const ent=hostEntry!==null&&hostEntry!==undefined?entryReg.get(hostEntry):null;
      dph=D?D.ph:null; dseq=D?D.seq:null; dpsrcOwn=D?D.psrc:null; dtxt=D?D.txt:null;
      if(D) dcand=(routineDefSet.get((sdp?sdp.routine:"-")+"|"+reg)||new Set()).has(D.ph)?1:0;
      const fresh=D&&ent?D.seq>ent.seq:null;   // null＝没有入口参照，新鲜度不可判
      if(D&&fresh===false){ pv=(reg==="A"?ent.a:reg==="X"?ent.x:ent.y);
        psrc="entry(入口→写入间无已观测赋值)"; dweak=1;
        cls=(pv===value)?"HIT_ENTRY":"MISS_ENTRY"; }
      else if(D){ if(D.pred===null){ cls="DEF_UNPREDICTABLE"; psrc=D.psrc; }
        else { pv=D.pred; psrc=D.psrc; dweak=D.weak; cls=(pv===value)?"HIT_DEF":"MISS_DEF"; }
        if(fresh===null) ev0nomark: { } }
      else if(ent){ pv=(reg==="A"?ent.a:reg==="X"?ent.x:ent.y);
        psrc="entry(自始无该寄存器赋值观察)"; dweak=1;
        cls=(pv===value)?"HIT_ENTRY":"MISS_ENTRY"; }
      else cls="NO_DEF_AT_ALL"; }
    const Dv=(!rmw&&start!==null)?lastDef[reg]:null;
    const dd=Dv?{ph:Dv.ph,mn:Dv.mn,md:Dv.md,imm:Dv.imm===undefined?null:Dv.imm,
      zp:Dv.zp===undefined?null:Dv.zp,abs:Dv.abs===undefined?null:Dv.abs,
      a:Dv.preA,x:Dv.preX,y:Dv.preY,sp:Dv.preSp,c:Dv.preC,d:Dv.preD,
      ov:Dv.ov===undefined?null:Dv.ov,eaData:Dv.eaData,dataPh:Dv.dataPh,own:Dv.own}:null;
    const ev={t:"V",s:seq++,f:frame,win:win?1:0,fam:F.fam,slot,ea,pre,post:value,
      rmw:rmw?1:0,rmwRead,site:siteKey,mn,md,labSS:start!==null?labSS(start):null,
      fk,cls,pv,psrc,dweak,dcand,dph,dtxt,dseq,dd,
      cand:sdp?1:0,
      chain:w?w.chain:null,idx:w?w.idx:null,handler:w?w.handler:null,
      wslot:w?w.slot:null,ws:w?w.s:null,wf:w?w.f:null,wdepth:w?w.depth:null,
      dIntr:intrSeq,consumed:null};
    V.push(ev);
    if(!rmwRead){
      const pend=pending[F.fam][slot];
      if(pend&&!pend.consumed) pend.consumed="O";   // 未消费即被新写换人
      pending[F.fam][slot]=ev;
      bump(F.fam+"|"+cls,clsTot);
      let S=siteAgg.get(siteKey);
      if(!S){ S={site:siteKey,mn,md,labSS:ev.labSS,fam:F.fam,reg,
        cls:{},defTop:{},fk:{},n:0,win:0,winLd:0,cand:sdp?1:0}; siteAgg.set(siteKey,S); }
      S.n++; if(win){ S.win++; if(!rmwRead) S.winLd++; }
      bump(cls,S.cls);
      if(dph!==null) bump(H5(dph)+(dtxt?" "+dtxt:""),S.defTop);
      if(fk) bump(fk,S.fk); }
  }
  return ow(addr,value); };
/* ── P5b76 干预腿（装在全部采集 hook 之后 ⇒ 最外层先跑，见文件头口径①）──────────────── */
if(MUTSPEC){
  const a=0x43+MUTSPEC.slot;
  let done=false, restored=false, intr0=0;
  hook2(ST.head12,(c)=>{ const x=c.x&0xff;
    if(done||frame!==MUTSPEC.f||x!==MUTSPEC.slot) return;
    const pre=m[a]&0xff, post=(MUTSPEC.mode==="to1")?((pre|0x80)&0xff):((pre&0x7f)&0xff);
    m[a]=post; intr0=nmiEnter+irqEnter; done=true;
    MUTLOG.poke={f:frame,slot:x,addr:H2(a),pre,post,inert:(pre===post)?1:0,
      win:inWin(frame)?1:0,rEventS:seq,
      pokePh:H5(ST.head12),pokeOp:"lda $43,X（执行前写入）"}; });
  hook2(ST.bpl12,()=>{ if(!done||restored) return;
    const cur=m[a]&0xff, P=MUTLOG.poke;
    P.restore={restorePh:H5(ST.bpl12),restoreOp:"bpl $180a3（执行前写回）",cur,
      clobber:(cur!==P.post)?1:0,intrInside:(nmiEnter+irqEnter)-intr0};
    m[a]=P.pre; restored=true; });
  mutAssert=()=>{ if(!done) throw new Error("干预没命中：帧 "+MUTSPEC.f+" 槽 "+MUTSPEC.slot
      +" 上 ph$18084 从未带着 X="+MUTSPEC.slot+" 到站 ⇒ 选站与事件流不符，本次读数作废");
    if(!restored) throw new Error("干预没还原：poke 之后 ph$18086 未执行 ⇒ 机器带着改写位继续跑，读数作废");
    if(!MUTLOG.poke.restore) throw new Error("mutlog 缺 restore 现场"); };
}
/* ── 跑带 ─────────────────────────────────────────────────────────────────── */
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
for(let f=0;f<TOTAL;f++){ frame=f;
  ours.bus.setButtons(1,(f<tapeDoc.frames.length?tapeDoc.frames[f]:0)|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
if(mutAssert) mutAssert();   // P5b76：poke 必须命中且必须还原，否则本次读数作废
WSTAT.unclosedAtEnd=wstack.length;
/* 站点 consumed 分布在 siteRows 构造处现算（consumed 字段在跑带期间被消费/换人事件逐笔改写）*/
/* ── 跨批证人：windows 汇总必须与已入库 p5b69 逐带钉档逐字段相等 ───────────── */
const pin69=JSON.parse(fs.readFileSync(path.join(W,"evidence/p5b69_pin_band"+bi+".json"),"utf8"));
const mk=(arr)=>({total:arr.length,win:arr.filter((w)=>w.win).length,
  c6:arr.filter((w)=>w.chain==="C6").length,c12:arr.filter((w)=>w.chain==="C12").length,
  winC6:arr.filter((w)=>w.chain==="C6"&&w.win).length,winC12:arr.filter((w)=>w.chain==="C12"&&w.win).length,
  unclosedAtEnd:WSTAT.unclosedAtEnd,
  unclosedList:wstack.map((w)=>({chain:w.chain,idx:w.idx,slot:w.slot,f:w.f,s:w.s,depth:w.depth})),
  distinctIdx6:[...new Set(arr.filter((w)=>w.chain==="C6").map((w)=>w.idx))].length,
  distinctIdx12:[...new Set(arr.filter((w)=>w.chain==="C12").map((w)=>w.idx))].length,
  spanMax6:Math.max(0,...arr.filter((w)=>w.chain==="C6").map((w)=>w.span||0)),
  spanMax12:Math.max(0,...arr.filter((w)=>w.chain==="C12").map((w)=>w.span||0)),
  nmiInside:arr.filter((w)=>w.nmi).length});
const windowsRow=mk(windows);
const CMPK=["total","win","c6","c12","winC6","winC12","unclosedAtEnd",
  "distinctIdx6","distinctIdx12","spanMax6","spanMax12","nmiInside"];
const metaDiff={};
for(const k of CMPK){ const a=windowsRow[k], b=pin69.meta.windows[k];
  if(a!==b) metaDiff[k]={now:a,pin69:b}; }
/* ── 汇总 ─────────────────────────────────────────────────────────────────── */
const defBad=defHit.A[2]+defHit.X[2]+defHit.Y[2];
const defExec=defHit.A[0]+defHit.X[0]+defHit.Y[0];
const defNull=defHit.A[3]+defHit.X[3]+defHit.Y[3];
const vEv=V.filter((e)=>!e.rmwRead);
const vWin=vEv.filter((e)=>e.win);
const byFamCls={}; const consumedTot={};
const dcandTot={"1":0,"0":0,"null":0}; const entrySamples=[]; const missSamples=[];
for(const e of vEv){ bump(e.fam+"|"+(e.cls||"?"),byFamCls); bump(e.fam+"|"+(e.consumed||"PENDING"),consumedTot);
  dcandTot[e.dcand===null?"null":String(e.dcand)]++;
  if(e.cls==="HIT_ENTRY"&&entrySamples.length<6) entrySamples.push({f:e.f,fam:e.fam,site:e.site,slot:e.slot,pre:e.pre,post:e.post,pv:e.pv,dd:e.dd});
  if((e.cls==="MISS_DEF"||e.cls==="MISS_ENTRY"||e.cls==="RMW_MISS"||e.cls==="NO_DEF_AT_ALL"||e.cls==="UNRESOLVED")&&missSamples.length<10) missSamples.push({f:e.f,fam:e.fam,site:e.site,cls:e.cls,pre:e.pre,post:e.post,pv:e.pv,dph:e.dph}); }
const winK=vEv.filter((e)=>e.win&&e.chain);
const siteRows=[...siteAgg.values()].filter((S)=>S.winLd>0).sort((a,b)=>b.winLd-a.winLd)
  .map((S)=>({...S,consumed:Object.fromEntries(vEv.filter((e)=>e.site===S.site)
    .reduce((mp,e)=>{ mp.set(String(e.consumed||"PENDING"),(mp.get(String(e.consumed||"PENDING"))||0)+1); return mp; },new Map())),
    defTop:Object.fromEntries(Object.entries(S.defTop).sort((a,b)=>b[1]-a[1]).slice(0,6)),
    cls:S.cls,fk:Object.fromEntries(Object.entries(S.fk).sort((a,b)=>b[1]-a[1]).slice(0,8))}));
const pin={band:bi,tape:TAPE,from:S0,frames:TOTAL,window:WINDOW,seqMax:seq,
  hooks:hookTable,entryHostStats,
  meta:{windows:windowsRow},metaDiff,
  wstat:WSTAT,
  def:{hit:defHit,bad:defBad,exec:defExec,unpred:defNull,
    missTop:[...defMiss.entries()].sort((a,b)=>b[1].n-a[1].n).slice(0,10)
      .map(([ph,v])=>({ph:H5(ph),n:v.n,txt:v.txt,reg:v.reg,pred:v.pred,obs:v.obs,psrc:v.psrc}))},
  kernel:{copies:kernelCopies.map(H5),tail9Copies:tail9Copies.map(H5),...kStat},
  writes:{all:V.length,rmwFirstWrite:V.length-vEv.length,win:vWin.length,valid:vEv.length,
    inWindow:winK.length,byFamCls,consumedTot},
  siteRows,anomTot,
  dcandTot,entrySamples,missSamples,
  ANOM,intr:{nmiEnter,irqEnter}};
const top=(o,n)=>Object.entries(o||{}).sort((a,b)=>b[1]-a[1]).slice(0,n).map(([k,v])=>k+":"+v).join(" ");
const L0=[`band=${bi} tape=${TAPE} window=${WINDOW} frames=${TOTAL} from=${S0}`,
  `T0 括号: C6 闭合(pla@08068) ${WSTAT.close6} ok ${WSTAT.close6ok} 开窗 ${WSTAT.winOpen6} | C12 jsr $8081 ${WSTAT.jsr12} 头 ${WSTAT.head12} 开窗 ${WSTAT.winOpen12} rts ${WSTAT.rts12}（返回 ${WSTAT.close12ok} bpl早退 ${WSTAT.earlyBpl} beq早退 ${WSTAT.earlyBeq} 未解释 ${WSTAT.earlyUnexplained} 无上下文 ${WSTAT.rtsNoCtx}）续跑 ${WSTAT.post12}`,
  `跨批证人 vs p5b69_pin_band${bi}.meta.windows: diff=${JSON.stringify(metaDiff)}`,
  `机器判据: spBad6 ${WSTAT.spBad6} slotBad6 ${WSTAT.slotBad6} bridgeBad12 ${WSTAT.bridgeBad12} closeNoMatch C6 ${WSTAT.closeNoMatch6} C12 ${WSTAT.closeNoMatch12} 未闭合 ${WSTAT.unclosedAtEnd} straddle ${WSTAT.straddle}`,
  `def 层: 执行 ${defExec}（分寄存器 ${JSON.stringify(defHit)}）自检违例 defBad=${defBad}（硬零）不可算 ${defNull}；入口例程钩 ${JSON.stringify(entryHostStats)}`,
  `defMiss top ${JSON.stringify(pin.def.missTop.slice(0,4))}`,
  `内核: compiled 副本 K=${pin.kernel.copies.length} T9=${pin.kernel.tail9Copies.length} | 入口 ${kStat.entries}（d=0 ${kStat.d0} / d>0 ${kStat.dpos}）窗内 ${kStat.win}（其中 d=0 ${kStat.winD0}）窗外 ${kStat.noWin}（d=0 ${kStat.noWinD0}）发布窗内 ${kStat.inWinEntries} tail9 ${kStat.tail9}`,
  `写事件: 总线 ${V.length}（RMW 回写 ${V.length-vEv.length}）有效 ${vEv.length} 发布窗 ${vWin.length} 窗口内 ${winK.length}`,
  `分类合计 ${JSON.stringify(byFamCls)}`,
  `消费合计 ${JSON.stringify(consumedTot)}`,
  `站表（winLd>0 共 ${siteRows.length} 站）`];
for(const S of siteRows.slice(0,40))
  L0.push(`  ${S.site} ${S.mn||"?"},${S.md||"?"} ${S.labSS||""} fam=${S.fam} n=${S.n} win=${S.win} winLd=${S.winLd} cand=${S.cand} | ${top(S.cls,6)} | 消费 ${top(S.consumed,4)} | def ${top(S.defTop,2)}`);
L0.push(`dcand（最近 def 是否属宿主例程静态候选集）=${JSON.stringify(dcandTot)} | HIT_ENTRY 样本 ${JSON.stringify(entrySamples)} | MISS 类样本 ${JSON.stringify(missSamples)}`);
L0.push(`ANOMtot=${JSON.stringify(anomTot)}`);
L0.push(`ANOM=${ANOM.length} ${ANOM.length?JSON.stringify(ANOM.slice(0,3)):""}`);
console.log(L0.join("\n"));
if(arg("--json")) fs.writeFileSync(arg("--json"),JSON.stringify(pin,null,1));
if(arg("--jsonl")){ const L=[
  ...V.map((e)=>JSON.stringify({t:"V",s:e.s,f:e.f,win:e.win,fam:e.fam,slot:e.slot,pre:e.pre,post:e.post,
    rmw:e.rmw,rmwRead:e.rmwRead,site:e.site,mn:e.mn,md:e.md,labSS:e.labSS,fk:e.fk,cls:e.cls,pv:e.pv,psrc:e.psrc,
    dweak:e.dweak,dcand:e.dcand,dph:e.dph,dtxt:e.dtxt,dseq:e.dseq,dd:e.dd,cand:e.cand,
    chain:e.chain,idx:e.idx,handler:e.handler,wslot:e.wslot,ws:e.ws,wf:e.wf,wdepth:e.wdepth,
    dIntr:e.dIntr,consumed:e.consumed})),
  ...Kev.map((e)=>JSON.stringify({t:e.kind==="tail9"?"T":"K",s:e.s,f:e.f,win:e.win,kind:e.kind,ph:e.ph,slot:e.slot,ang:e.ang,d:e.d,
    chain:e.chain,idx:e.idx,handler:e.handler,ws:e.ws,depth:e.depth})),
  ...ROUT.map((e)=>JSON.stringify({t:"R",s:e.s,f:e.f,win:e.win,chain:e.chain,slot:e.slot,raw:e.raw})),
  ...windows.map((w)=>JSON.stringify({t:"O",s:w.s,f:w.f,win:w.win,chain:w.chain,idx:w.idx,
    slot:w.slot,handler:w.handler,tgt:w.tgt,depth:w.depth,sp:H2(w.sp)})),
  ...windows.filter((w)=>w.cf!==undefined).map((w)=>JSON.stringify({t:"X",s:w.cs,f:w.cf,win:w.win,chain:w.chain,
    idx:w.idx,slot:w.slot,how:w.closeHow,span:w.span,nmi:w.nmi}))];
/* 同 s 时 X 最前（口径同 p5b69 量具自纠第 12 条：闭合事件的 s 是闭合点的 seq）*/
const RANK={X:0,O:1,V:2,K:3,R:4,T:5};
L.sort((a,b)=>{ const A=JSON.parse(a), B=JSON.parse(b);
  return A.s!==B.s ? A.s-B.s : RANK[A.t]-RANK[B.t]; });
  fs.writeFileSync(arg("--jsonl"),L.join("\n")+"\n"); }
/* P5b76 输出：mutlog 单独成档；缺省腿（无 --mut）的 stdout 与 P5b70 逐字节相同。*/
if(arg("--mutlog")) fs.writeFileSync(arg("--mutlog"),JSON.stringify(MUTLOG,null,1));
if(MUTLOG.spec) console.log("MUT "+JSON.stringify(MUTLOG.poke));
