"use strict";
/* P5b69 取证（一）：把「一次 handler 执行窗口」做成机器级可闭合的括号（纯取证，零规则落地：
 * 不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，implementations/rust/** 零改动，
 * golden／idiom／契约／已发表判据工具一字未动，sabotage 区零改动零 stage）。
 *
 * 本批只答一条问题：P5b66／P5b67／P5b68 把写事件挂到「当时 ambient 派发的那个 handler」上，
 *  但 ambient 只是共现。本批先回答前置问题——**handler 的执行区间在机器上从哪里到哪里**，
 *  并把「窗口内改了哪些运动参数（$43..$49 路由索引／$0316,x 距离／$030F,x 角度）」按窗口归属，
 *  最后给出「窗口归属 vs ambient 归属」的失配率，给那三批的 ambient 列划射程。
 *
 * ★两条分派链的括号站位（本批静态实测，逐字节可复算）
 *  · C6＝page6 `slot_animator_jmpi_80ad`（逻辑 $80ad）：
 *      $8058 ldy #$00 / $805a lda $003c,Y / $805d bpl $806a / $805f and #$20 / $8061 bne $806a
 *      $8063 tya / $8064 pha / **$8065 jsr $80ad** / **$8068 pla** / $8069 tay / $806a iny / $806d bcc $805a
 *      例程体 $80ad sta $19 / $80af tax / $80b0 lda $43,X / $80b2 bmi $80b7 / $80b4 inc $03c1,X
 *      / $80b7 lda $43,X / $80b9 asl / $80ba tay / $80bb lda $80ca,Y / $80c0 lda $80cb,Y
 *      / $80c5 ldx $19 / **$80c7 jmpi ($0029)**
 *    ⇒ 分派器体内无分支出口、也没有 handler 返回点（handler 的 RTS 直接弹 $8065 压的帧，
 *      这正是 P5b13 motion_paramlife 注释里说「挂不到返回点」的那件事）；
 *      ★但扫描环给了闭合点 **ph$08068**：jsr $80ad 全库唯一（静态枚举见 §T0 自证），
 *      所以「执行到 ph$08068」＝「handler 的 RTS 弹掉了这一帧」。
 *      机器级配套判据：开括号当场 m[sp+2]==槽号（$8064 pha 压进去的 Y），
 *      闭括号当场 sp==开括号 sp+2 且 m[sp]==槽号。
 *  · C12＝page12 `far_vector_trampoline_8081`（逻辑 $8081）：
 *      $8020 ldx #$00/$8022 stx $3b/$8024 ldx $3b/$8026 lda $3c,X/$8028 bpl $8040/$802a jsr $fc83
 *      /$802d lda $36,X/$802f bpl $8037/$8031 jsr $8061/$8034 jmp $803a/★$8037 jsr $8081/★$803a jsr $8739
 *      例程体 $8081 jsr $86df / $8084 lda $43,X / **$8086 bpl $80a3** / $8088 and #$7f / $808a cmp #$7f
 *      / **$808c beq $80a3** / $808e asl / $808f tay / $8090 lda $80a4,Y / $8095 lda $80a5,Y
 *      / $809a lda #$80/$809c pha/$809d lda #$a2/$809f pha / **$80a0 jmpi ($0029)** / **$80a3 rts**
 *    ⇒ 开括号＝**ph$180a0**（人造帧：栈顶两字节必须是 $80a2，下面两字节是 $8039）；
 *      闭合＝**ph$180a3**，但这一条 RTS 同时是三件事的落点：handler 返回、$8086 bpl 早退、
 *      $808c beq 早退 ⇒ 单看 ph$180a3 无法定类。★定类只有一条机器级判据（量具自纠第 4 条）：
 *      闭合当场 **sp == 开括号当场的 sp + 2** 才算 handler 返回——开括号在 $80a0 之前、两次 pha
 *      之后，handler 的 RTS 弹掉人造帧正好回退 2 字节；两条早退路没压人造帧，sp 不变。
 *      ★不能用栈顶字定类：handler 返回时人造帧已被 RTS 弹掉、栈顶是 $8039，早退路根本没压
 *      人造帧、栈顶同样是 $8039（首版拿栈顶字判据 ⇒ 788 次全 DISAGREE，即第 4 条本体）。
 *      bpl／beq 是否 taken（BPL 看 N、BEQ 看 Z，P5b10 口径）只用来给早退命名
 *      （earlyBpl／earlyBeq／earlyUnexplained），不参与定类 ⇒ 它不是第二判据，
 *      「两条判据互证」在当前实现里不成立（量具自纠第 18 条；DISAGREE 与 c12_rts_class
 *      两个分支同源不可达）。分类的外部旁证是四带计数恒等式（T0 行）：
 *      rts 总数 == jsr $8081 总数，且 jsr == bpl 早退 + beq 早退 + 开括号数。
 *      ph$1803a（jsr $8081 的续跑点）用来兜底：
 *      走到那里却还有未闭合的 C12 窗口＝handler 没按 RTS 回来，登记不当证人。
 *
 * ★为什么不能只用一条通道：P5b67 §4.3／P5b68 §⑥ 已证「编译模式下入口钩有没有记录 ≠ 这条指令
 *  有没有执行」。所以括号另配一条**独立 bus 通道**：C6 读向量表 $80ca/$80cb、C12 读 $80a4/$80a5
 *  （两条链的逻辑地址不同 ⇒ 可按地址分家），按「读地址＋当刻 phys 是否落在分派器那四条指令上」
 *  配对计数，与钩计数逐项相等才算数；表值另与 ROM 逐字节比。 */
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
/* ── 机器 ─────────────────────────────────────────────────────────────────── */
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(DD,"gen/dd2.prg.gen.js"),{
  codeConst:path.join(DD,"gen/dd2.codeconst.gen.js"),ranges:path.join(DD,"gen/dd2.code.ranges.json"),
  idiom:require(path.join(DD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const prg=require("./rom_image.js").readRom([]).subarray(16);
const SS=require("./selector_static.js");
const idiomAll=require(path.join(DD,"idiom/index.js")).flatMap(d=>d.routines||[]);
const lab67=(ph)=>{ for(const r of idiomAll) if((r.spans||[]).some(([lo,hi])=>ph>=lo&&ph<hi)) return r.name; return null; };
const labSS=(ph)=>{ if(ph===null||ph===undefined||ph<0) return null; const r=SS.routineAt(ph); return r?r.name:null; };
const logNow=(ph)=>{ const pg=ph>>13, off=ph&0x1FFF, pr=ours.mmc3.prg;
  for(let sl=0;sl<4;sl++) if(pr[sl]===pg) return 0x8000+sl*0x2000+off; return -1; };
/* 已证指令边界图＋写指令回解（口径与 P5b66／P5b67／P5b68 逐字相同，保证站点键可比）*/
const MDLEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const WRMN={sta:1,stx:1,sty:1,inc:1,dec:1,asl:1,lsr:1,rol:1,ror:1};
const RMWMN={inc:1,dec:1,asl:1,lsr:1,rol:1,ror:1};
const SPEC_TOK=(()=>{ const src=fs.readFileSync(path.join(W,"core","cpu","mos6502.js"),"utf8");
  const mm=src.match(/const SPEC=`([\s\S]*?)`;/); if(!mm) throw new Error("取不到 SPEC 表");
  const t=[mm[1]].join(" ").split(/\s+/).filter(Boolean);
  if(t.length!==256) throw new Error("SPEC 条目 "+t.length+"≠256"); return t; })();
const SPEC_MN={}; for(let op=0;op<256;op++) SPEC_MN[op]=SPEC_TOK[op].slice(0,SPEC_TOK[op].indexOf(",")).toLowerCase();
const STORE={};
for(let op=0;op<256;op++){ const e=SPEC_TOK[op], i=e.indexOf(","); const mn=e.slice(0,i).toLowerCase(), md=e.slice(i+1);
  if(!WRMN[mn]) continue; const ln=MDLEN[md]; if(ln===undefined||ln<2) continue; STORE[op]=ln; }
const INSN=new Map();
for(const r of SS.routines) for(const [lo,hi] of (r.spans||[])){ let a=lo, g=0;
  while(a<hi && g++<8000){ let d; try{ d=SS.dec(a); }catch(e){ a++; continue; }
    const ln=d.len||1; if(ln<1||ln>4){ a++; continue; } if(!INSN.has(a)) INSN.set(a,ln); a+=ln; } }
/* ── 站位自检：括号与闸门站位必须可挂钩（入口 shell 装不上钩，本批一律不用入口站）── */
const hookableTag=(ph)=>{ const fn=cpu.compiled[ph];
  if(typeof fn!=="function") return "noFn"; if(fn.__idioShell) return "shell"; return "ok"; };
const ST={ ring6:0x0805a, gate6a:0x0805d, gate6b:0x08061, jsr6:0x08065, close6:0x08068,
  r6a:0x080b0, bmi6:0x080b2, inc6:0x080b4, r6b:0x080b7, asl6:0x080b9, vec6lo:0x080bb, vec6hi:0x080c0,
  ldx6:0x080c5, open6:0x080c7,
  gate12a:0x18026, bpl12a:0x18028, ld36:0x1802d, bpl12b:0x1802f, jsr61:0x18031, jmp3a:0x18034,
  jsr12:0x18037, post12:0x1803a, head12:0x18084, bpl12:0x18086, beq12:0x1808c, asl12:0x1808e,
  vec12lo:0x18090, vec12hi:0x18095, pha12:0x1809c, pha2_12:0x1809f, open12:0x180a0, rts12:0x180a3 };
const hookTable={}; for(const [k,ph] of Object.entries(ST)) hookTable[k]={ph:H5(ph),tag:hookableTag(ph)};
const NEED=["jsr6","close6","open6","jsr12","post12","head12","bpl12","beq12","open12","rts12","r6a",
  "asl6","ldx6","vec6lo","vec6hi","vec12lo","pha12","pha2_12","ring6","gate6a","gate6b","bmi6"];
for(const k of NEED) if(hookTable[k].tag!=="ok") throw new Error("必需站位装不上钩 "+k+" "+H5(ST[k])+" ⇒ "+hookTable[k].tag);
/* 字节自检：括号站位的真实操作码必须与本批反汇编一致（防止站位漂移到别的指令上）*/
const BYTECHK=[["jsr6",0x20],["close6",0x68],["open6",0x6c],["jsr12",0x20],["post12",0x20],
  ["open12",0x6c],["rts12",0x60],["bpl12",0x10],["beq12",0xf0],["asl6",0x0a],["asl12",0x0a]];
for(const [k,op] of BYTECHK) if(prg[ST[k]&0x3ffff]!==op)
  throw new Error("站位字节自检失败 "+k+" "+H5(ST[k])+" 期望 "+H2(op)+" 实得 "+H2(prg[ST[k]&0x3ffff]));
/* ── 事件序号／帧／中断 ───────────────────────────────────────────────────── */
let seq=0, frame=0, nmiEnter=0, irqEnter=0, intrInsideWin=0, intrSeq=0;
const ostep=cpu.step.bind(cpu);
cpu.step=()=>{ const pn=cpu.pendingNmi, pi=cpu.pendingIrq; ostep();
  if(pn){ nmiEnter++; intrSeq++; if(wstack.length) intrInsideWin++; }
  else if(pi){ irqEnter++; intrSeq++; if(wstack.length) intrInsideWin++; } };
/* ── 括号栈＋调用上下文 ───────────────────────────────────────────────────── */
const wstack=[];            // 开着的窗口，末尾＝最内层
const ctx12=[];             // C12 调用上下文（ph$18037 起，ph$180a3 止）
const windows=[];           // 已闭合窗口（只留统计，事件级不入库）
const winOpen=[];           // 发布窗内且未闭合的窗口（收尾登记）
const ANOM=[]; const anomTot={}; const anom=(kind,d)=>{ anomTot[kind]=(anomTot[kind]||0)+1;
  if(ANOM.length<40) ANOM.push({kind,...d}); };
const cnt={}; const bump=(k,o)=>{ o[k]=(o[k]||0)+1; };
const T0={}; const t0=(k,n)=>{ T0[k]=(T0[k]||0)+(n===undefined?1:n); };
const hook2=(ph,on)=>{ const orig=cpu.compiled[ph];
  if(typeof orig!=="function") throw new Error("站位缺编译函数 "+H5(ph));
  cpu.compiled[ph]=(c)=>{ on(c); orig(c); }; };
/* ★栈口径（本核 core/cpu/mos6502.js:77 `push(v){ this.write(0x100|this.sp,v); this.sp=(this.sp-1)&0xFF; }`）
 *  push 先写后减 ⇒ **栈顶在 sp+1**，与 P5b68 取返回址用 `m[sp+1]/m[sp+2]` 同一口径。
 *  stkAt(sp,k)＝距栈顶第 k 字节（k=1 是栈顶）。首版按 6502 教科书「栈顶在 sp」写，
 *  于是人造帧自检、槽号自检全线假红（P5b69 量具自纠第 1 条）。*/
const stackWord=(sp)=>(m[0x100+((sp+1)&0xff)]|(m[0x100+((sp+2)&0xff)]<<8))&0xffff;
const stkAt=(sp,k)=>m[0x100+((sp+k)&0xff)];
/* ── ambient 归属（口径照 P5b68 通道⑤：C6 首读＋落点；另加 C12 自己的 ambient）──── */
const lastRoute6=new Map(); let pend6=null, amb6Missing=0, amb6VecMis=0;
const lastRoute12=new Map(); let amb12VecMis=0;
/* 窗口统计累加器 */
const WSTAT={open6:0,open12:0,close6ok:0,close12ok:0,unclosedAtEnd:0,straddle:0,
  depthMax6:0,depthMax12:0,nestMixed:0,spanHist6:{},spanHist12:{},nmiInWin:0,
  spBad6:0,slotBad6:0,bridgeBad12:0,closeNoMatch6:0,closeNoMatch12:0,
  earlyBpl:0,earlyBeq:0,earlyUnexplained:0,rtsNoCtx:0,ctxNoHead:0,
  jsr6:0,close6:0,open6:0,jsr12:0,rts12:0,head12:0,post12:0,
  hookOpen6:0,hookOpen12:0,winOpen6:0,winOpen12:0,
  aliasOpen6:0,aliasOpen6Pc:{},aliasOpen12:0,aliasOpen12Pc:{},aliasClose6:0,aliasClose6Pc:{},
  aliasRts12:0,aliasRts12Pc:{},
  raAtOpen6:{},raNot67:0,open6NoFallthrough:0,open6Nested:0,open12NoFallthrough:0,
  xSlotMismatch6:0,m19SlotMismatch6:0,xSlotMismatch12:0,vecMis6:0,vecMis12:0,
  ring6:0,scan6:0,gate6b7:0,gate6b5:0,pass6:0,scan12:0,gate12b7:0,d36set:0,d36clr:0,jsr61:0,
  /* *这几个计数以前靠 `(WSTAT.x||0)+1` 惰性创建：某带没执行到时打印 `undefined`，
   *  跨带 diff 不稳定（P5b69 量具自纠第 7b 条）=> 全部进初值，钩子改回纯自增。*/
  bpl12:0,beq12:0,bpl12Taken:0,beq12Taken:0,rts12WordOther:0};
function openWindow(chain,slot,idx,tgt,handler,raw7){
  const w={s:seq++,chain,slot,idx,tgt,handler,raw7,f:frame,depth:wstack.length,
    sp:cpu.sp&0xff,nmi0:nmiEnter+irqEnter,win:inWin(frame)?1:0};
  wstack.push(w);
  if(chain==="C6"){ WSTAT.winOpen6++; if(w.depth>WSTAT.depthMax6) WSTAT.depthMax6=w.depth; }
  else { WSTAT.winOpen12++; if(w.depth>WSTAT.depthMax12) WSTAT.depthMax12=w.depth; }
  if(wstack.length>1){ const outer=wstack[wstack.length-2]; if(outer.chain!==chain) WSTAT.nestMixed++; }
  return w; }
function closeWindow(chain,how){
  if(!wstack.length){ anom("close_with_empty_stack",{chain,how,f:frame,s:seq,pc:H5(cpu.pc),
    sp:H2(cpu.sp),ra:H4(stackWord(cpu.sp))}); return null; }
  const w=wstack[wstack.length-1];
  if(w.chain!==chain){ anom("close_chain_mismatch",{chain,how,f:frame,openChain:w.chain,
    openIdx:w.idx,openSlot:w.slot,openF:w.f,openS:w.s,pc:H5(cpu.pc)}); return null; }
  wstack.pop(); w.closeHow=how; w.cf=frame; w.cs=seq;
  w.span=frame-w.f; w.nmi=(nmiEnter+irqEnter)-w.nmi0;
  bump(String(w.span),w.chain==="C6"?WSTAT.spanHist6:WSTAT.spanHist12);
  if(w.nmi) WSTAT.nmiInWin++;
  /* *首版写成 `w.win!==inWin(frame)`：左边是 0/1、右边是布尔，`!==` 恒真
   *  => 「跨发布窗开口」把每一条窗口都算进去（3222/3222），一个本该为个位数的
   *  判据变成永真计数（P5b69 量具自纠第 7c 条）。同口径比较后才真正量「开在发布窗外、
   *  闭合时已进发布窗」的跨界窗口。*/
  if(w.win!==(inWin(frame)?1:0)) WSTAT.straddle++;
  windows.push(w);
  return w; }
/* ── C6 链站位 ───────────────────────────────────────────────────────────── */
hook2(ST.ring6,(c)=>{ WSTAT.scan6++; const y=c.y&0xff, v=m[0x003c+y];
  WSTAT.ring6++; if(y>6) t0("scan6_y_over_6"); });
hook2(ST.gate6a,(c)=>{ const y=c.y&0xff, v=m[0x003c+y];
  if(!!c.n!==!!(v&0x80)) t0("gate6a_n_vs_ram");   // BPL 看 N，N 应等于 bit7（P5b10 口径）
  if(v&0x80) WSTAT.gate6b7++; });
hook2(ST.gate6b,(c)=>{ if(!c.z) WSTAT.gate6b5++; });  // BNE taken＝bit5 置位 ⇒ 跳过该槽
hook2(ST.jsr6,(c)=>{ WSTAT.jsr6++; const y=c.y&0xff;
  if(y>6) t0("jsr6_slot_over_6");
  if(stkAt(c.sp&0xff,1)!==y) anom("c6_pushed_y_not_slot",{f:frame,slot:y,sp:H2(c.sp),
    top:H2(stkAt(c.sp&0xff,1))}); });
hook2(ST.close6,(c)=>{ WSTAT.close6++; if(c.pc!==0x8068){ WSTAT.aliasClose6++; bump(H4(c.pc),WSTAT.aliasClose6Pc); }
  const sp=cpu.sp&0xff;
  const inner=wstack.length?wstack[wstack.length-1]:null;
  if(!inner||inner.chain!=="C6"){ if(wstack.length) WSTAT.closeNoMatch6++; return; }
  if(sp!==((inner.sp+2)&0xff)) WSTAT.spBad6++;
  if(stkAt(sp,1)!==inner.slot) WSTAT.slotBad6++;
  if(sp===((inner.sp+2)&0xff)&&stkAt(sp,1)===inner.slot) WSTAT.close6ok++;
  closeWindow("C6","pla@08068"); });
hook2(ST.r6a,(c)=>{ const x=c.x&0xff; pend6={s:seq,x,raw:m[(0x43+x)&0xff],slot:m[0x19],f:frame}; });
hook2(ST.bmi6,(c)=>{ const raw=m[(0x43+(c.x&0xff))&0xff];
  if(!!c.n!==!!(raw&0x80)) t0("bmi6_n_vs_ram");
  if(c.n) WSTAT.bmi6=(WSTAT.bmi6||0)+1; });
hook2(ST.open6,(c)=>{ const x=c.x&0xff, slot=m[0x19], raw=m[(0x43+x)&0xff], idx=raw&0x7f;
  WSTAT.hookOpen6++;
  if(x!==slot) WSTAT.xSlotMismatch6++;
  if(c.pc!==0x80c7){ WSTAT.aliasOpen6++; bump(H4(c.pc),WSTAT.aliasOpen6Pc); }
  const lo=m[0x0029], hi=m[0x002a], tgt=lo|(hi<<8);
  const y=((raw&0x7f)<<1)&0xff, tb=(cpu.physOf(0x80ca)+y)&0x3ffff;
  const etgt=prg[tb]|(prg[(tb+1)&0x3ffff]<<8);
  if(tgt!==etgt) WSTAT.vecMis6++;
  const sp=cpu.sp&0xff, ra=stackWord(sp);
  WSTAT.raAtOpen6=(WSTAT.raAtOpen6||{}); bump(H4(ra),WSTAT.raAtOpen6);
  if(ra!==0x8067) WSTAT.raNot67++;
  if(stkAt(sp,3)!==slot) anom("c6_open_stackshape",{f:frame,slot,x,sp:H2(sp),ra:H4(ra),
    top:H2(stkAt(sp,1)),y:H2(stkAt(sp,3))});
  if(!ldx6Fell){ WSTAT.open6NoFallthrough++; WSTAT.open6Nested=(WSTAT.open6Nested||0)+1;
    if(noFallEx.length<10) noFallEx.push({f:frame,slot,x,idx,ra:H4(ra),sp:H2(sp),
      prevOpen:wstack.filter((w)=>w.chain==="C6").length}); }
  if(pend6&&pend6.x===x){ if(pend6.raw!==raw) amb6VecMis++;
    lastRoute6.set(x,{s:pend6.s,f:pend6.f,slot,raw7:raw,tgt,handler:lab67(cpu.physOf(tgt))}); pend6=null; }
  else amb6Missing++;
  const w=openWindow("C6",slot,idx,tgt,lab67(cpu.physOf(tgt)),raw);
  w.labSS=labSS(cpu.physOf(tgt)); w.fell=ldx6Fell?1:0; ldx6Fell=false; });
/* ── C12 链站位 ──────────────────────────────────────────────────────────── */
hook2(ST.gate12a,(c)=>{ WSTAT.scan12++; });
hook2(ST.bpl12a,(c)=>{ const v=m[(0x3c+(c.x&0xff))&0xff]; if(v&0x80) WSTAT.gate12b7++; });
hook2(ST.ld36,(c)=>{ const v=m[(0x36+(c.x&0xff))&0xff]; if(v&0x80) WSTAT.d36set++; else WSTAT.d36clr++; });
hook2(ST.jsr61,()=>{ WSTAT.jsr61++; });
hook2(ST.jsr12,(c)=>{ WSTAT.jsr12++; ctx12.push({s:seq,f:frame,slot:c.x&0xff,sl3b:m[0x3b],
  d36:m[(0x36+(c.x&0xff))&0xff],head:0,g1:0,g2:0,opened:0}); });
hook2(ST.head12,(c)=>{ WSTAT.head12++; if(ctx12.length){ const k=ctx12[ctx12.length-1];
  k.head=1; k.xHead=c.x&0xff; k.spHead=c.sp&0xff; k.raw0=m[(0x43+(c.x&0xff))&0xff]; } else WSTAT.rtsNoCtx++; });
hook2(ST.bpl12,(c)=>{ WSTAT.bpl12++; if(!c.n){ WSTAT.bpl12Taken++;
  if(ctx12.length) ctx12[ctx12.length-1].g1=1; } });
hook2(ST.beq12,(c)=>{ WSTAT.beq12++; if(c.z){ WSTAT.beq12Taken++;
  if(ctx12.length) ctx12[ctx12.length-1].g2=1; } });
hook2(ST.open12,(c)=>{ WSTAT.hookOpen12++; const x=c.x&0xff, raw=m[(0x43+x)&0xff], idx=raw&0x7f;
  if(c.pc!==0x80a0){ WSTAT.aliasOpen12++; bump(H4(c.pc),WSTAT.aliasOpen12Pc); }
  const sp=cpu.sp&0xff;
  const okBridge=(stkAt(sp,1)===0xa2&&stkAt(sp,2)===0x80&&stkAt(sp,3)===0x39&&stkAt(sp,4)===0x80);
  if(!okBridge) WSTAT.bridgeBad12++;
  if(!pha2_12) WSTAT.open12NoFallthrough++;
  pha2_12=false;
  const lo=m[0x0029], hi=m[0x002a], tgt=lo|(hi<<8);
  const y=((raw&0x7f)<<1)&0xff, tb=(cpu.physOf(0x80a4)+y)&0x3ffff;
  const etgt=prg[tb]|(prg[(tb+1)&0x3ffff]<<8);
  if(tgt!==etgt) WSTAT.vecMis12++;
  const k=ctx12.length?ctx12[ctx12.length-1]:null;
  if(k&&k.slot===x) k.opened=1; else anom("c12_open_ctx",{f:frame,x,slot:k?k.slot:null});
  const w=openWindow("C12",x,idx,tgt,lab67(cpu.physOf(tgt)),raw);
  w.labSS=labSS(cpu.physOf(tgt)); w.bridgeOk=okBridge?1:0;
  lastRoute12.set(x,{s:w.s,f:frame,slot:x,raw7:raw,tgt,handler:lab67(cpu.physOf(tgt))}); });
hook2(ST.pha2_12,()=>{ pha2_12=true; });
/* ★$80a3 处「栈顶字」不能定类：handler 的 RTS 已经把人造帧 $80a2 弹掉，
 *  走到这里栈顶是 $8039；bpl／beq 早退根本没压人造帧，栈顶也是 $8039。
 *  真正分得开的是 **sp 相对开括号时的位移**：开括号在 $80a0 前、两次 pha 之后，
 *  handler 回来弹了 2 字节 ⇒ sp==open.sp+2；早退没压 ⇒ sp==上下文头（$8084）的 sp。
 *  （P5b69 量具自纠第 4 条：首版拿栈顶字判据 ⇒ 788 次全 DISAGREE。）*/
/* ★量具自纠第 18 条（归档前自查发现的口径问题，不改行为，只登记）：
 *  下面 stackSaysReturn 只是 winSaysReturn 的别名，两个布尔同源 ⇒ cls 永不取 "DISAGREE"、
 *  anom("c12_rts_class") 分支不可达；ctxSaysEarly 算了但没参与定类。
 *  ⇒ 本实现**只有一条**定类判据（sp 位移）。「bpl／beq 是否 taken 是第二判据、两者互证」
 *  这句话在当前代码里不成立，证据文与头注释都不得那样写。
 *  分类当前真正的旁证是 T0 的计数恒等式：四带逐项 rts 总数 == jsr $8081 总数，
 *  且 jsr == bpl 早退 + beq 早退 + 开括号数（外部通道＝向量表 bus 读，见 §独立第二通道）。
 *  要做成真正的第二判据：把 ctxSaysEarly 接入定类并复跑四带，本批不做。 */
hook2(ST.rts12,(c)=>{ WSTAT.rts12++; if(c.pc!==0x80a3){ WSTAT.aliasRts12++; bump(H4(c.pc),WSTAT.aliasRts12Pc); }
  const sp=cpu.sp&0xff;
  const word=stackWord(sp);
  const inner=wstack.length?wstack[wstack.length-1]:null;
  const k=ctx12.length?ctx12[ctx12.length-1]:null;
  const winSaysReturn=!!(inner&&inner.chain==="C12"&&sp===((inner.sp+2)&0xff));
  const ctxSaysEarly=!!(k&&!k.opened&&sp===k.spHead);  // 自纠第 18 条：算了未参与定类
  const stackSaysReturn=winSaysReturn;  // 自纠第 18 条：winSaysReturn 的别名，非独立判据
  let cls;
  if(stackSaysReturn&&winSaysReturn) cls="handlerReturn";
  else if(!stackSaysReturn&&!winSaysReturn) cls=(k?(k.g1?"earlyBpl":(k.g2?"earlyBeq":"earlyUnexplained")):"noCtx");
  else cls="DISAGREE";
  if(word!==0x8039) WSTAT.rts12WordOther++;
  if(cls==="handlerReturn") WSTAT.close12ok++;
  else if(cls==="earlyBpl") WSTAT.earlyBpl++;
  else if(cls==="earlyBeq") WSTAT.earlyBeq++;
  else if(cls==="earlyUnexplained") WSTAT.earlyUnexplained++;
  else if(cls==="noCtx") WSTAT.rtsNoCtx++;
  else anom("c12_rts_class",{f:frame,cls,word:H4(word),sp:H2(sp),
    inner:inner?inner.chain+"/"+inner.idx:null,g1:k?k.g1:null,g2:k?k.g2:null});
  if(cls==="handlerReturn") closeWindow("C12","rts@180a3");
  if(ctx12.length) ctx12.pop(); });
hook2(ST.post12,()=>{ WSTAT.post12++; const inner=wstack.length?wstack[wstack.length-1]:null;
  if(inner&&inner.chain==="C12") anom("c12_window_unclosed_at_return",{f:frame,sp:H2(cpu.sp),
    idx:inner.idx,openF:inner.f,openS:inner.s,pc:H5(cpu.pc)}); });
/* ── 独立第二通道：向量表 bus 读（与钩计数互相校验）─────────────────────────
 * C6 读 $80ca,Y／$80cb,Y（page6 映射在 $8000 时 phys 落 page6）；
 * C12 读 $80a4,Y／$80a5,Y（page12 映射在 $8000 时 phys 落 page12）。
 * 两条链的逻辑地址区间**重叠**（$80ca..$80e3），所以分家必须看 phys 落在哪一页，
 * 不能只看逻辑地址——这是本批新登记的一条口径。
 * ★归属办法（第二版）：**按 phys 认站**——取向量那四条指令的 phys 固定
 *  （$80bb/$80c0→phys 页 4，$18090/$18095→phys 页 12），bus 读到的地址只要落在那个
 *  phys 上就一定是那一条指令在执行，逻辑地址是 $80xx 还是 $a0xx 别名都不影响认站。
 *  首版按「逻辑地址＋前后站之间计数」配对，撞上 MMC3 逻辑别名 ⇒ 大面积假 bad
 *  （P5b69 量具自纠第 2 条）。地址期望值改用读发生当场的 cpu.y 算，
 *  配对另用「本链 lo 读计数在开括号之间的增量必须＝1」核。*/
const VEC={ lo6:0x80ca, lo12:0x80a4 };
const PG6=0x080ca>>13, PG12=0x180a4>>13;
const noFallEx=[]; let ldx6Fell=false, pha2_12=false;
const VC={ cap6:0,cap12:0,ok6:0,bad6:0,ok12:0,bad12:0,romBad6:0,romBad12:0,
  pairOk6:0,pairBad6:0,pairOk12:0,pairBad12:0,
  /* *括号外读表区有两条口径，必须分家：phys 口径（真读了那张表）与逻辑址口径
   *  （凡是逻辑 $80ca..$81c8／$80a4..$1a2 的数据读都算）。首版只有逻辑口径，带 2 量到
   *  C12 4382 笔、C6 52 笔，看着像「表在括号外被大量读」；实际是按逻辑址认表，
   *  把别的 bank 里同逻辑址的数据读了进来（P5b69 量具自纠第 10 条）。
   *  y=(idx<<1)&$ff 可达偏移＝base..base+0xfe，窗口按这个算，不是随手取的 64 字节。*/
  /* ★括号外读表区的读分三档（量具自纠第 14 条）：`dummyY`＝`lda abs,Y` 跨页时本核多发的丢弃读
   *  （下一笔同 pc、同低字节、不同页的读就是真读）；`dummyBr`＝相对跳转跨页的丢弃读
   *  （读址＝(pc&$ff00)|(target&$ff)，pc 已是指令后址，可用 ROM 字节算出来）；
   *  `other`＝两者都不像，**只有这一档进 F 的硬零裁决**。
   *  首版把三档混成一个 outPh 计数并当硬零，四带量到 C6 6332 笔／C12 2571 笔，
   *  看着像「分派器之外还有人在读 handler 向量表」；逐笔回查 JS 调用栈后全部是丢弃读
   *  （C6 只有一格 `$81f6→$8119`，来自 `$81f4 bmi $8219`；C12 的 `$8101…$8106` 全部来自
   *  `$81c0 lda $81fe,Y` 的跨页丢弃读）——丢弃读不读表项，值被丢掉。*/
  outPh6:0,outPh12:0,outDum6:0,outDum12:0,
  outRows6:{},outRows12:{},outLog6:0,outLog12:0,outLog6Pg:{},outLog12Pg:{},
  outEx6:[],outEx12:[],
  sig6:{},sig12:{},cross6:0,cross12:0,ex6:[],ex12:[],exp6:[],exp12:[],
  /* *NMI/IRQ 劈开捕获括号：带 0 实测 3 例（n=22/18/27）在 `lda $80ca,Y` 与
   *  `ldx $19` 之间取了一次中断，中断服务程序把 $8000-$9fff 的取指读之外的一堆
   *  **数据读**灌进了同一个捕获窗口（样本见证据文 §6 第 9 条：want=[$80ca,$80cb]
   *  却读到 22 笔）。这不是向量表形状错，是**观测通道被中断劈开**，因此单列一档：
   *  不进 ok/bad，只登记笔数与「两笔真读是否仍按序在场」，并把笔数钉进证人
   *  （以后谁让 intr 档数变了，证人即红）。*/
  intr6:0,intr12:0,intrReals6:0,intrReals12:0,isig6:{},isig12:{},exi6:[],exi12:[] };
/* *lastOpenVec 初值必须是 0 而不是 -1：首开括号的 delta 会算成 2，造出一笔假 pairBad
 *  （P5b69 量具自纠第 6b 条）。*/
let vecGen6=0, vecGen12=0, lastOpenVec6=0, lastOpenVec12=0, vecCap=null;
const oread=bus.read.bind(bus);
/* ★跨页丢弃读的识别：本核按 6502 语义对跨页访问多发一笔被丢掉的读。
 *  编译产物里逐字可见：`lda abs,Y` 是 `if(((ea&0xff00)!==(eb&0xff00))) c.read((eb&0xff00)|(ea&0xFF)); c.read(ea)`；
 *  相对跳转是 `const t=(c.pc+off)&0xFFFF; if((t&0xff00)!==(c.pc&0xff00)) c.read((c.pc&0xff00)|(t&0xFF)); c.pc=t`
 *  ⇒ 跳转的丢弃读址可以从 ROM 字节**算**出来，`lda abs,Y` 的丢弃读必有同 pc 同低字节的后一笔。*/
const BRANCH=[0x10,0x30,0x50,0x90,0xb0,0xd0,0xf0];   // BPL BMI BVC BVS BCC BCS BEQ BNE（相对寻址，2 字节）
let pendR=null;
const winOf=(ph)=>{ if(ph>=0x08000&&ph<0x0a000){ const o=ph-0x08000; if(o>=0xca&&o<=0xca+0xfe) return "6"; }
  if(ph>=0x18000&&ph<0x1a000){ const o=ph-0x18000; if(o>=0xa4&&o<=0xa4+0xfe) return "12"; } return null; };
function kindOfOut(q,next){
  if(next&&next.pc===q.pc&&(next.addr&0xff)===(q.addr&0xff)&&((next.addr^q.addr)&0xff00)!==0) return "dummyY";
  /* *查 ROM／反汇编表必须用 **phys**：C12 的读者逻辑址 $81c3 实际在 ph$181c3，
   *  拿逻辑址去查会读到 phys page 2 的同名偏移（实测 ROM[$81c0]=9b，真字节在 ph$181c0=b9）。
   *  目标址算式仍用**逻辑** pc——跳转目标是 CPU 看到的地址，与 bank 无关（量具自纠第 16 条）。*/
  const st=q.pcPh-2;
  if(INSN.get(st)===2){ const op=prg[st&0x3ffff];
    if(BRANCH.indexOf(op)>=0){ const r=prg[(st+1)&0x3ffff], off=r<0x80?r:r-256, t=(q.pc+off)&0xffff;
      if(((t&0xff00)!==(q.pc&0xff00))&&q.addr===((q.pc&0xff00)|(t&0xff))) return "dummyBr"; } }
  return "other";
}
function settleOut(q,next){ const suf=winOf(q.ph); if(!suf){ return; }
  const k=kindOfOut(q,next), R=VC["outRows"+suf], key=H4(q.pc)+"→"+H4(q.addr);
  const row=R[key]||(R[key]={n:0,pcPh:H5(q.pcPh),kind:k});
  if(row.kind!==k) anom("out_kind_split",{key,was:row.kind,now:k,f:q.frame});
  /* 钉档要把读者 phys 一起钉住 ⇒ 同一格只允许出现一种 phys；换 bank 让同一逻辑读者
   *  落到不同 phys 时必须显式分裂，否则 J 钉的 phys 只是「第一次见到」的那一个。*/
  if(row.pcPh!==H5(q.pcPh)) anom("out_pcph_split",{key,was:row.pcPh,now:H5(q.pcPh),f:q.frame});
  row.n++;
  if(k==="other"){ VC["outPh"+suf]++;
    if(VC["outEx"+suf].length<4) VC["outEx"+suf].push({f:q.frame,pcLog:H4(q.pc),pcPh:H5(q.pcPh),addr:H4(q.addr),ph:H5(q.ph)}); }
  else VC["outDum"+suf]++;
}
bus.read=function(addr,constVal){
  const v=oread(addr,constVal);
  /* ★归属靠「捕获括号」而不是靠地址：bus 读到的 phys 是**数据**所在页，与执行读取的那条
   *  指令的 phys 无关（首版拿数据 phys 去认指令站 ⇒ 站点永远不命中，整条通道读数归零，
   *  P5b69 量具自纠第 5 条）。所以改成：在取向量的那条指令上装钩开括号、在它后面那条
   *  指令上装钩闭括号，括号内且 addr!=cpu.pc（排除取指读，第 3 条）的读就是那两次表读，
   *  逻辑地址是 $80xx 还是 $a0xx 别名都能收进来。*/
  /* ★待定读的「下一笔」不分括号内外（量具自纠第 15 条）：首版只在括号外的读之间配对，
   *  一开括号就把待定读丢掉 ⇒ 带 3 实测括号外的表区读只归类到 6656 笔（dummy），
   *  另有 13506 笔从未归类就被丢掉，「括号外全是丢弃读」这句话只剩三分之一证据。
   *  现在改成下一笔**任意数据读**即结算：三档归类覆盖括号外每一笔表区读，
   *  开括号处不再掐掉待定读：括号内的第一笔读照常结算它，之后 pendR 才转交括号；
   *  带尾若还剩一笔（整条带最后一笔表区读没有后一笔）按 next=null 结算，
   *  算不出 dummyY 就落进 other 进 F 硬零——宁可假红也不放过未归类读。*/
  if(addr>=0x8000&&addr<=0x9fff&&addr!==cpu.pc){
    const p={addr,pc:cpu.pc,pcPh:cpu.physOf(cpu.pc),ph:cpu.physOf(addr),frame};
    if(pendR){ settleOut(pendR,p); pendR=null; }
    if(vecCap){ vecCap.reads.push({addr,v,ph:p.ph}); }
    else{
      pendR=p;
      /* phys 口径：读的确实是 ph$080ca..／ph$180a4.. 那块数据 */
      const ph=p.ph;
    /* 直方图按「读者逻辑址→被读逻辑址」键，不按数据 phys 键：MMC3 换 bank 时同一段代码
     *  的同一笔读会落到不同 phys（首版按 phys 键 ⇒ 带 2 的同一读者被拆成 ph$08101 与
     *  ph$18101 两格，读者身份反而看不清）。pc 用**逻辑**址打印（cpu.pc 本来就是逻辑址，
     *  首版写成 H5(cpu.pc) 挂 ph$ 前缀是误标，P5b69 量具自纠第 11 条）。*/
    /* 逻辑址口径：旧口径，只登记不当证人 */
      const lo=(addr&0xff00)===0x8000?addr:((addr&0xff00)===0xa000?addr-0x2000:-1);
      if(lo>=0x80ca&&lo<=0x81c8){ VC.outLog6++; bump(H5(ph),VC.outLog6Pg); }
      else if(lo>=0x80a4&&lo<=0x81a2){ VC.outLog12++; bump(H5(ph),VC.outLog12Pg); } } }
  return v; };
function closeVecCap(){ if(!vecCap) return; const C=vecCap; vecCap=null;
  const is6=C.chain==="C6", base=is6?VEC.lo6:VEC.lo12;
  const want0=(base+C.y)&0xffff, want1=(base+C.y+1)&0xffff;
  const r=C.reads;
  /* *形状判据容忍**跨页 dummy 读**（P5b69 量具自纠第 6a 条）：`lda abs,Y` 跨页时本核
   *  会多发取数——带 0 实测 C6 有 467 例读到 [$807c,$817c,$807d,$817d]，want=[$817c,$817d]，
   *  多出的两笔恰是 `0x8000|(want&0xff)`＝同低字节的页 $80 镜像（首版要求「恰好两笔」
   *  把这 467 例全判成形状错，而它们其实是跨页 dummy）。
   *  放宽不是放弃判据，而是换成三条各自可证伪的腿：
   *    (1) want0 与 want1 必须**按序**出现在 reads 里；
   *    (2) 其余每一笔必须等于 0x8000|(want0&0xff) 或 0x8000|(want1&0xff)；
   *    (3) 只有对应那笔 want **真的跨页**（want&0xff00 !== base&0xff00）才允许它带 dummy。
   *  另把「几笔读 + 哪几笔 want 出了 dummy」原样钉成签名直方图 sig6/sig12，
   *  证人只放行 `2:` 与 `4:01` 两键——出现第三种签名即红。*/
  const pgBase=base&0xff00;
  const d0=0x8000|(want0&0xff), d1=0x8000|(want1&0xff);
  const cross0=(want0&0xff00)!==pgBase, cross1=(want1&0xff00)!==pgBase;
  if(cross0||cross1){ if(is6) VC.cross6++; else VC.cross12++; }
  let si=0, sig="";
  for(const x of r){ const a=x.addr;
    if(si===0&&a===want0){ si=1; continue; }
    if(si===1&&a===want1){ si=2; continue; }
    if(a===d0&&cross0){ sig+="0"; continue; }
    if(a===d1&&cross1){ sig+="1"; continue; }
    si=-9; break; }
  const shape=(si===2);
  let romOk=shape;
  if(shape) for(const x of r) if(x.ph>=0&&prg[x.ph]!==x.v) romOk=false;
  const sgn=r.length+":"+sig;
  /* 中断劈开的捕获：另走一档。仍数进 vecGen（配对判据看的是「两次开括号之间有没有恰好
   *  一次捕获」，被劈开的这一笔确实属于本开括号，不能从配对里消失）。*/
  const hit=(intrSeq!==C.i0);
  if(hit){ let t=0;
    for(const x of r){ if(t===0&&x.addr===want0) t=1; else if(t===1&&x.addr===want1) t=2; }
    const isg=r.length+":"+(t===2?"R":"r");
    if(is6){ VC.cap6++; VC.intr6++; VC.isig6[isg]=(VC.isig6[isg]||0)+1; if(t===2) VC.intrReals6++; }
    else   { VC.cap12++; VC.intr12++; VC.isig12[isg]=(VC.isig12[isg]||0)+1; if(t===2) VC.intrReals12++; }
    vecGen6+=is6?1:0; vecGen12+=is6?0:1;
    const exi={f:frame,chain:C.chain,y:C.y,n:r.length,reals:t===2,
      got:r.map((x)=>H4(x.addr)).slice(0,10),want:[H4(want0),H4(want1)],dIntr:intrSeq-C.i0};
    const ai=is6?VC.exi6:VC.exi12; if(ai.length<6) ai.push(exi);
    return; }
  if(is6){ VC.cap6++; VC.sig6[sgn]=(VC.sig6[sgn]||0)+1;
    if(shape){ VC.ok6++; if(!romOk) VC.romBad6++; } else VC.bad6++; vecGen6++; }
  else     { VC.cap12++; VC.sig12[sgn]=(VC.sig12[sgn]||0)+1;
    if(shape){ VC.ok12++; if(!romOk) VC.romBad12++; } else VC.bad12++; vecGen12++; }
  if(!shape||!romOk){ const ex={f:frame,chain:C.chain,y:C.y,n:r.length,shape,romOk,
      got:r.map((x)=>H4(x.addr)),want:[H4(want0),H4(want1)],
      cross:[cross0,cross1],sig:sgn};
    const arr=is6?VC.ex6:VC.ex12; if(arr.length<6) arr.push(ex); } }
hook2(ST.vec6lo,(c)=>{ closeVecCap(); vecCap={chain:"C6",f:frame,y:c.y&0xff,i0:intrSeq,reads:[]}; });
hook2(ST.ldx6,()=>{ closeVecCap(); });
hook2(ST.vec12lo,(c)=>{ closeVecCap(); vecCap={chain:"C12",f:frame,y:c.y&0xff,i0:intrSeq,reads:[]}; });
hook2(ST.pha12,()=>{ closeVecCap(); });
/* ldx6 另有一个用途：标记「本次 jmpi 是从 $80c5 落穿进来的」*/
hook2(ST.ldx6,()=>{ ldx6Fell=true; });
/* 向量读必须**紧挨在开括号之前**：本链捕获计数在两次开括号之间的增量必须＝1 */
hook2(ST.open6,()=>{ const d=vecGen6-lastOpenVec6; lastOpenVec6=vecGen6;
  if(d===1) VC.pairOk6++; else { VC.pairBad6++; if(VC.exp6.length<6) VC.exp6.push({f:frame,delta:d}); } });
hook2(ST.open12,()=>{ const d=vecGen12-lastOpenVec12; lastOpenVec12=vecGen12;
  if(d===1) VC.pairOk12++; else { VC.pairBad12++; if(VC.exp12.length<6) VC.exp12.push({f:frame,delta:d}); } });
/* ── 写流捕获＋窗口归属 ───────────────────────────────────────────────────── */
const famOf=(a)=>{ if(a>=0x43&&a<=0x49) return {fam:"i43",slot:a-0x43};
  if(a>=0x030f&&a<=0x0315) return {fam:"ang",slot:a-0x030f};
  if(a>=0x0316&&a<=0x031c) return {fam:"dist",slot:a-0x0316}; return null; };
const writes=[]; const sites=new Map(); const groups=new Map();
const famTot={}; const cross={}; const crossEx=[];
const siteTot={};  // fam i43 站级总数（与 P5b68 入库钉档对拍）
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  const F=famOf(addr);
  if(F){
    const slot=F.slot, ea=addr, ph=cpu.physOf(cpu.pc);
    let start=null,op=null,cand=0;
    for(const len of [3,2,1]){ const st=ph-len; if(INSN.get(st)!==len) continue;
      const o=prg[st&0x3ffff]; if(STORE[o]===len){ cand++; start=st; op=o; } }
    const siteKey=start===null?H5(ph)+"?":H5(start);
    const siteLab=start===null?null:labSS(start);
    const pre=m[ea], sp=cpu.sp&0xff;
    const inner=wstack.length?wstack[wstack.length-1]:null;
    const w=inner||null;
    const amb6=lastRoute6.get(slot)||null, amb12=lastRoute12.get(slot)||null;
    const win=inWin(frame);
    const rmw=!!RMWMN[SPEC_MN[op]]; const rmwRead=(!!rmw&&value===pre)?1:0;
    const low7=(F.fam==="i43")?(((pre^value)&0x7f)?1:0):null;
    /* 归属分类（★只按机器事实分档，不做任何因果解释）*/
    let cls;
    if(!w) cls="D_noWindow";
    else if(w.slot!==slot) cls="C_windowSlotNe";
    else if(!amb6) cls="A_noAmb6";
    else if(amb6.handler===w.handler) cls="A_ambEq";
    else cls="B_ambNe";
    const clsChain=w?(w.chain+"_"+cls.replace(/^[A-D]_/,"")):("none_"+cls);
    const ev={t:"W",s:seq++,f:frame,win:win?1:0,fam:F.fam,slot,ea,pre,post:value,rmw,rmwRead,low7,
      start,op,site:siteKey,ph,labSS:siteLab,lab67:lab67(start===null?ph:start),mn:SPEC_MN[op]||null,
      wchain:w?w.chain:null,widx:(w&&w.chain==="C6")?w.idx:(w?w.idx:null),whdl:w?w.handler:null,
      wslot:w?w.slot:null,wdepth:w?w.depth:null,ws:w?w.s:null,wf:w?w.f:null,
      amb6:amb6?{f:amb6.f,s:amb6.s,handler:amb6.handler,raw7:amb6.raw7}:null,
      amb12:amb12?{f:amb12.f,s:amb12.s,handler:amb12.handler,raw7:amb12.raw7}:null,
      cls,clsChain,sp,ra:H4(stackWord(sp))};
    writes.push(ev);
    const G0=famTot[F.fam]||(famTot[F.fam]={n:0,win:0,winLd:0,byClsChain:{},byChain:{},byDepth:{}});
    G0.n++; if(win){ G0.win++; if(!rmwRead) G0.winLd++;
      bump(clsChain,G0.byClsChain); if(w) bump(w.chain,G0.byChain); if(w) bump(String(w.depth),G0.byDepth); }
    const CX=cross[clsChain]||(cross[clsChain]={n:0,sites:{},groups:{},vals:{}});
    if(win&&!rmwRead){ CX.n++; bump(siteKey,CX.sites);
      if(w) bump(w.chain+"/"+w.idx,CX.groups); bump(String(value),CX.vals);
      if(CX.n<=1||crossEx.length<12&&(cls==="B_ambNe"||cls==="C_windowSlotNe"))
        crossEx.push({f:frame,slot,fam:F.fam,site:siteKey,mn:ev.mn,pre,post:value,cls,
          wchain:w?w.chain:null,widx:w?w.idx:null,whdl:w?w.handler:null,ws:w?w.s:null,wf:w?w.f:null,
          amb6:amb6?{f:amb6.f,handler:amb6.handler}:null}); }
    if(F.fam==="i43"){ const S0_=siteTot[siteKey]||(siteTot[siteKey]={site:siteKey,labSS:siteLab,
        lab67:ev.lab67,mn:ev.mn,rmwForm:!!rmw,n:0,win:0,winLd:0,low7:0,rmwRead:0,inWin6:0,inWin12:0,noWin:0});
      S0_.n++; if(win) S0_.win++; if(rmwRead) S0_.rmwRead++; else if(win) S0_.winLd++;
      if(win&&low7&&!rmwRead) S0_.low7++;
      if(win){ if(w&&w.chain==="C6") S0_.inWin6++; else if(w) S0_.inWin12++; else S0_.noWin++; } }
    /* 组级：窗口（chain,idx）× 参数族 × 写站 */
    if(w){ const gk=w.chain+"/"+w.idx;
      const G=groups.get(gk)||{gk,chain:w.chain,idx:w.idx,handler:w.handler,labSS:w.labSS,wins:new Set(),
        fams:{}};
      groups.set(gk,G); if(w.win) G.wins.add(w.s);
      const FM=G.fams[F.fam]||(G.fams[F.fam]={n:0,win:0,slots:{},st:{}});
      FM.n++; if(win&&!rmwRead){ FM.win++; bump(String(slot),FM.slots);
        const R=FM.st[siteKey]||(FM.st[siteKey]={site:siteKey,mn:ev.mn,labSS:siteLab,n:0,prePost:{},vals:{},slots:{}});
        R.n++; bump(H2(pre)+">"+H2(value),R.prePost); bump(String(value),R.vals); bump(String(slot),R.slots); } }
  }
  return ow(addr,value); };
/* ── 跑带 ─────────────────────────────────────────────────────────────────── */
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
for(let f=0;f<TOTAL;f++){ frame=f;
  ours.bus.setButtons(1,(f<tapeDoc.frames.length?tapeDoc.frames[f]:0)|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
if(pendR){ settleOut(pendR,null); pendR=null; }
WSTAT.unclosedAtEnd=wstack.length;
for(const w of wstack) if(winOpen.length<12) winOpen.push({chain:w.chain,idx:w.idx,slot:w.slot,f:w.f,s:w.s,depth:w.depth});
if(pend6) t0("route6_unclosed");
/* ── 汇总 ─────────────────────────────────────────────────────────────────── */
const winEv=writes.filter((e)=>e.win&&!e.rmwRead);
const winW=winEv.filter((e)=>e.wchain);
function famRow(F){ const st={};
  for(const [k,R] of Object.entries(F.st).sort((a,b)=>b[1].n-a[1].n).slice(0,12))
    st[k]={n:R.n,mn:R.mn,labSS:R.labSS,prePost:R.prePost,vals:R.vals,slots:R.slots};
  return {n:F.n,win:F.win,slots:F.slots,sites:st}; }
const grpRows=[...groups.values()].sort((a,b)=>b.wins.size-a.wins.size).map((G)=>{
  const fams={}; for(const [f,F] of Object.entries(G.fams)) fams[f]=famRow(F);
  return {gk:G.gk,chain:G.chain,idx:G.idx,handler:G.handler,labSS:G.labSS,wins:G.wins.size,fams}; });
const targetRows=[...groups.values()].sort((a,b)=>b.wins.size-a.wins.size).slice(0,80)
  .map((G)=>({gk:G.gk,idx:G.idx,handler:G.handler,labSS:G.labSS,wins:G.wins.size}));
const pin={band:bi,tape:TAPE,from:S0,frames:TOTAL,window:WINDOW,seqMax:seq,
  hooks:{table:hookTable,needed:NEED},
  t0:T0,wstat:WSTAT,vec:VC,
  windows:{total:windows.length,win:windows.filter((w)=>w.win).length,
    c6:windows.filter((w)=>w.chain==="C6").length,c12:windows.filter((w)=>w.chain==="C12").length,
    winC6:windows.filter((w)=>w.chain==="C6"&&w.win).length,winC12:windows.filter((w)=>w.chain==="C12"&&w.win).length,
    unclosedAtEnd:WSTAT.unclosedAtEnd,unclosedList:winOpen,
    distinctIdx6:[...new Set(windows.filter((w)=>w.chain==="C6").map((w)=>w.idx))].sort((a,b)=>a-b).length,
    distinctIdx12:[...new Set(windows.filter((w)=>w.chain==="C12").map((w)=>w.idx))].sort((a,b)=>a-b).length,
    spanMax6:Math.max(0,...windows.filter((w)=>w.chain==="C6").map((w)=>w.span||0)),
    spanMax12:Math.max(0,...windows.filter((w)=>w.chain==="C12").map((w)=>w.span||0)),
    nmiInside:windows.filter((w)=>w.nmi).length},
  writes:{all:writes.length,win:writes.filter((e)=>e.win).length,winLd:winEv.length,
    inWindow:winW.length,byFam:Object.fromEntries(Object.entries(famTot).map(([k,v])=>[k,
      {n:v.n,win:v.win,winLd:v.winLd,byClsChain:v.byClsChain,byChain:v.byChain,byDepth:v.byDepth}]))},
  siteTot:Object.values(siteTot).sort((a,b)=>b.n-a.n),
  cross:Object.fromEntries(Object.entries(cross).map(([k,v])=>[k,{n:v.n,
    sites:Object.fromEntries(Object.entries(v.sites).sort((a,b)=>b[1]-a[1]).slice(0,10)),
    groups:Object.fromEntries(Object.entries(v.groups).sort((a,b)=>b[1]-a[1]).slice(0,10))}])),
  crossEx,grpRows:grpRows.slice(0,80),targetRows,
  amb:{missing6:amb6Missing,vecMis6:amb6VecMis},anomTot,
  ANOM,intr:{nmiEnter,irqEnter,intrInsideWin}};
const L0=[`band=${bi} tape=${TAPE} window=${WINDOW} frames=${TOTAL} from=${S0}`,
  `T0 C6: 扫描 lda $003c,Y ${WSTAT.scan6} | bit7 放行 ${WSTAT.gate6b7} | bit5 阻挡 ${WSTAT.gate6b5} | jsr $8065 ${WSTAT.jsr6} | jmpi 钩子 ${WSTAT.hookOpen6} 开窗 ${WSTAT.winOpen6} | pla $8068 ${WSTAT.close6}`,
  `T0 C12: jsr $8081 ${WSTAT.jsr12} | 头 $8084 ${WSTAT.head12} | bpl 执行 ${WSTAT.bpl12} taken ${WSTAT.bpl12Taken}（定类早退 ${WSTAT.earlyBpl}）| beq 执行 ${WSTAT.beq12} taken ${WSTAT.beq12Taken}（定类早退 ${WSTAT.earlyBeq}）| jmpi 钩子 ${WSTAT.hookOpen12} 开窗 ${WSTAT.winOpen12} | rts $80a3 ${WSTAT.rts12}(handlerReturn ${WSTAT.close12ok} 未解释 ${WSTAT.earlyUnexplained}) | 续跑 $803a ${WSTAT.post12}`,
  `T0 C12 scan: lda $3c ${WSTAT.scan12} | bit7 过 ${WSTAT.gate12b7} | $36,X 置位 ${WSTAT.d36set} 清零 ${WSTAT.d36clr} | jsr $8061 ${WSTAT.jsr61}`,
  `T1 windows: 合计 ${pin.windows.total}（C6 ${pin.windows.c6}／C12 ${pin.windows.c12}）发布窗内 ${pin.windows.win} | 未闭合 ${WSTAT.unclosedAtEnd} | 跨帧开口 ${WSTAT.straddle} | 最大嵌套 C6 ${WSTAT.depthMax6} C12 ${WSTAT.depthMax12} | 混层嵌套 ${WSTAT.nestMixed}`,
  `T1 落穿: C6 jmpi 不是从 $80c5 落穿进来的 ${WSTAT.open6NoFallthrough}（其中当时已有 C6 窗口开着 ${WSTAT.open6Nested}）| C12 jmpi 不是从 $809f 落穿 ${WSTAT.open12NoFallthrough} | C6 开括号栈顶返回址 ${JSON.stringify(WSTAT.raAtOpen6)} 非 $8067 ${WSTAT.raNot67}`,
  `T1 机器判据: sp 不符 ${WSTAT.spBad6} 槽号不符 ${WSTAT.slotBad6} 人造帧不符 ${WSTAT.bridgeBad12} 闭合无匹配 C6 ${WSTAT.closeNoMatch6} | ANOM ${ANOM.length}`,
  `向量表通道（捕获括号）: C6 捕获 ${VC.cap6} 形状对 ${VC.ok6} 形状错 ${VC.bad6} 与 ROM 不符 ${VC.romBad6} 开括号前配对 ok ${VC.pairOk6} bad ${VC.pairBad6} | C12 捕获 ${VC.cap12} 形状对 ${VC.ok12} 错 ${VC.bad12} 与 ROM 不符 ${VC.romBad12} 配对 ok ${VC.pairOk12} bad ${VC.pairBad12} | 括号外读表区（phys 口径，按读者→被读键）C6 ${VC.outPh6} ${JSON.stringify(VC.outPh6Rg)} C12 ${VC.outPh12} ${JSON.stringify(VC.outPh12Rg)}｜其中跨页丢弃读 C6 ${VC.outDum6} C12 ${VC.outDum12}、非丢弃读（进 F 裁决）C6 ${VC.outPh6} C12 ${VC.outPh12} ${JSON.stringify(VC.outRows6)}/${JSON.stringify(VC.outRows12)}／（逻辑址旧口径）C6 ${VC.outLog6} C12 ${VC.outLog12} ${JSON.stringify(VC.outLog12Pg)}`,
  `中断: NMI ${pin.intr.nmiEnter} IRQ ${pin.intr.irqEnter} 落在窗口内 ${pin.intr.intrInsideWin}`,
  `写事件: 全带 ${pin.writes.all} 发布窗 ${pin.writes.win} 有效 ${pin.writes.winLd} 窗口内 ${pin.writes.inWindow}`,
  ...Object.entries(famTot).map(([k,v])=>`  fam ${k}: n=${v.n} win=${v.win} 有效=${v.winLd} 窗口归属 ${JSON.stringify(v.byClsChain)}`),
  `T1 逻辑别名: 开括号时 pc 非本指令 C6 ${WSTAT.aliasOpen6} ${JSON.stringify(WSTAT.aliasOpen6Pc)} C12 ${WSTAT.aliasOpen12} ${JSON.stringify(WSTAT.aliasOpen12Pc)} | 闭合 pc 非 $8068 ${WSTAT.aliasClose6} ${JSON.stringify(WSTAT.aliasClose6Pc)} | rts pc 非 $80a3 ${WSTAT.aliasRts12} ${JSON.stringify(WSTAT.aliasRts12Pc)}`,
  `向量通道签名: C6 ${JSON.stringify(VC.sig6)} 跨页 ${VC.cross6} | C12 ${JSON.stringify(VC.sig12)} 跨页 ${VC.cross12}`,
  `向量通道中断劈开: C6 ${VC.intr6}（两笔真读仍按序 ${VC.intrReals6}）签名 ${JSON.stringify(VC.isig6)} | C12 ${VC.intr12}（按序 ${VC.intrReals12}）签名 ${JSON.stringify(VC.isig12)}`,
  `向量通道中断样本 C6 ${JSON.stringify(VC.exi6)} | C12 ${JSON.stringify(VC.exi12)}`,
  `向量通道异常样本 C6 ${JSON.stringify(VC.ex6)} | C12 ${JSON.stringify(VC.ex12)} | 配对 C6 ${JSON.stringify(VC.exp6)} C12 ${JSON.stringify(VC.exp12)}`,
  `落穿失败样本 ${JSON.stringify(noFallEx.slice(0,4))}`,
  `站级 i43: ${pin.siteTot.length} 站，合计 n=${pin.siteTot.reduce((s,r)=>s+r.n,0)} winLd=${pin.siteTot.reduce((s,r)=>s+r.winLd,0)}`,
  `ANOMtot=${JSON.stringify(anomTot)}`,
  `ANOM=${ANOM.length} ${ANOM.length?JSON.stringify(ANOM.slice(0,3)):""}`];
console.log(L0.join("\n"));
if(arg("--json")) fs.writeFileSync(arg("--json"),JSON.stringify(pin,null,1));
if(arg("--jsonl")){ const L=[...writes.map((e)=>JSON.stringify({t:"W",s:e.s,f:e.f,win:e.win,fam:e.fam,slot:e.slot,
    pre:e.pre,post:e.post,rmw:e.rmw,rmwRead:e.rmwRead,low7:e.low7,site:e.site,mn:e.mn,labSS:e.labSS,lab67:e.lab67,
    wchain:e.wchain,widx:e.widx,whdl:e.whdl,wslot:e.wslot,wdepth:e.wdepth,ws:e.ws,wf:e.wf,
    amb6:e.amb6,amb12:e.amb12,cls:e.cls,clsChain:e.clsChain})),
  /* *O／X 行**不按发布窗过滤**：ambient 列记的是「同槽最近一次派发」，那条派发可能开在
   *  发布窗外（带 0 有 20 笔写事件的 ambient 指向窗外那条），过滤掉就让事件流不自洽、
   *  下游证人只能把这类笔排除掉。发布窗口径改由 O 行自带的 win 栏表达（P5b69 量具自纠第 13 条）。*/
  ...windows.map((w)=>JSON.stringify({t:"O",s:w.s,f:w.f,win:w.win,chain:w.chain,idx:w.idx,
    slot:w.slot,handler:w.handler,tgt:w.tgt,depth:w.depth,sp:H2(w.sp)})),
  ...windows.filter((w)=>w.cf!==undefined).map((w)=>JSON.stringify({t:"X",s:w.cs,f:w.cf,win:w.win,chain:w.chain,
    idx:w.idx,slot:w.slot,how:w.closeHow,span:w.span,nmi:w.nmi}))];
/* *同 s 时 X 必须排在 O／W 之前：闭合事件记的 s 是**闭合点的 seq**（＝下一个事件将拿到的
 *  序号），不是自己独占的序号。首版只按 s 稳定排序，JS 里同 s 的相对次序就是数组拼装次序
 *  （W→O→X），于是「X 在下一个 O 之后」被写成「X 在下一个 O 之前」，任何拿这份流做栈式
 *  重放的下游工具都会把括号少弹一次，归属整片假深（P5b69 量具自纠第 12 条）。*/
const RANK={X:0,O:1,W:2};
L.sort((a,b)=>{ const A=JSON.parse(a), B=JSON.parse(b);
  return A.s!==B.s ? A.s-B.s : RANK[A.t]-RANK[B.t]; });
  fs.writeFileSync(arg("--jsonl"),L.join("\n")+"\n"); }
