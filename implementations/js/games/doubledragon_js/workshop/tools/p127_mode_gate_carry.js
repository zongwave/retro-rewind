"use strict";
/* P5b127 量具：mode_gate_8507 的进位语义——JSR $8507 之后那条 bcc 的 C 从哪里来。零规则：只读数。
 * 静态决策树（dis_span 现算，phys＝去 16 字节头的文件序 ROM）：
 *   ph$10507 lda $0422 / ph$1050a cmp #$6 / ph$1050c bne ph$10556          ；mode≠6 → C=0
 *   ph$1050e lda $0359,X / cmp #$4  / ph$10513 bcc $10556                  ；v<4      → C=0
 *                       cmp #$7  / ph$10517 bcc ph$10523                   ；4<=v<7   → 臂 A
 *                       cmp #$12 / ph$1051b bcc $10556                     ；7<=v<$12 → C=0
 *                       cmp #$17 / ph$1051f bcc ph$10535                   ；$12<=v<$17 → 臂 B
 *                            ph$10521 bcs $10556                           ；v>=$17   → C=0
 *   臂 A ph$10523 cmp $0379 / beq $10556 / SEC SBC #$4 / TAY / lda $8558,Y / sta $0359,X / jmp $8544
 *   臂 B ph$10535 cmp $0379 / beq $10556 / SEC SBC #$12 / TAY / lda $855B,Y / sta $0359,X（落穿 $8544）
 *   尾 ph$10544 lda $4a,X / bmi ph$1054c / lda #$23 / sta $43,X / jsr $85d3 / lda $23 / sta $0361,X
 *      ph$10554 SEC / ph$10555 RTS  ← 全例程唯一 C=1 出口
 *   ph$10556 CLC / ph$10557 RTS                                            ← C=0 出口
 * 本件三条独立腿：①挂钩侧＝决策前现场（mode/v/$0379/$4a,x/X/caller）→ 现算 pred_C；
 *   ②退休环侧＝span 内每条指令退休笔数＋每条分支的 taken/not-taken 归属（含抢占单独命名）；
 *   ③调用方侧＝两个 bcc 站挂钩时读 cpu.c＝机器真正交给判定者的进位（观测真值）。
 *   pred(①) 与 obs(③) 逐笔按调用方序列对账，写站值(②) 与预测查表值对账。
 * ★退休判据一律用退休址（lastPc/lastPh），不用 next-pc 认指令；next-pc 只用于分支落向。
 * ★phys 只作属性：同逻辑址的别的 bank 副本另计 *_otherph（P5b126 的 chimera 教训）。
 * 用法: node tools/p127_mode_gate_carry.js --tape=... [--from=] [--frames=] [--mode=idle]
 *       [--forcemode=6] [--mutate=] [--dump=4] [--out=]
 */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const WS=path.join(__dirname,"..");
const SS=require("./selector_static.js");
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const MODS=require(path.join(WS,"../idiom/index.js"));
const GEN=path.join(WS,"game/gen/dd2.prg.gen.js");
const readRom=require(path.join(WS,"tools/rom_image.js")).readRom;
const POS=process.argv.slice(2).filter(a=>!a.startsWith("--"));
if(POS.length) throw new Error("未识别的位置参数（本工具只收 --k=v）："+POS.join(" "));
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const h2=n=>(n&0xff).toString(16).padStart(2,"0");
const h4=n=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const h5=n=>"ph$"+n.toString(16).padStart(5,"0");
const ROM=require(path.join(WS,"tools/rom_image.js")).readRom([]).subarray(16);
const TBL8558=Array.from(ROM.subarray(0x10558,0x1055b));
const TBL855B=Array.from(ROM.subarray(0x1055b,0x10560));
const A={ent:0x10507,lda359:0x1050e,b1:0x1050c,b2:0x10513,b3:0x10517,b4:0x1051b,b5:0x1051f,b6:0x10521,
  armA:0x10523,beqA:0x10526,sta359a:0x1052f,jmpA:0x10532,armB:0x10535,beqB:0x10538,sta359b:0x10541,
  lda4a:0x10544,bmi4a:0x10546,sta43:0x1054a,jsr85d3:0x1054c,lda23:0x1054f,sta361:0x10551,
  sec:0x10554,rtsC1:0x10555,clc:0x10556,rtsC0:0x10557};
const JSR1=0x10312,BCC1=0x10315,JSR2=0x100d7,BCC2=0x100da;
const SPAN_LO=A.ent,SPAN_HI=A.rtsC0;
/* 分支表：addr → {t:目标, nx:落穿}（长度取自 dis_span 现算） */
const BR={};BR[h5(A.b1)]={t:A.clc,nx:A.lda359};BR[h5(A.b2)]={t:A.clc,nx:0x10515};
BR[h5(A.b3)]={t:A.armA,nx:0x10519};BR[h5(A.b4)]={t:A.clc,nx:0x1051d};
BR[h5(A.b5)]={t:A.armB,nx:A.b6};BR[h5(A.b6)]={t:A.clc,nx:A.armA};
BR[h5(A.beqA)]={t:A.clc,nx:0x10528};BR[h5(A.beqB)]={t:A.clc,nx:0x1053a};
BR[h5(A.bmi4a)]={t:0x1054c,nx:0x10548};
const MUT=arg("mutate","");
const MUTS=["none","pred_no379","tbl_off1","exit_swap","caller_fixed","no_preempt_split","pred_ge17_as_c1","span_logical"];
if(MUT&&!MUTS.includes(MUT)) throw new Error("未知 --mutate="+MUT);
const NDUMP=parseInt(arg("dump","6"),10);
let ram=null,cpu=null,m=null,CUR=0,boots=0;
/* ★v3-B 修（口径级）：老写法 for(f=0;f<from+frames;f++) 全程计数 ⇒ --from 只是"跑到哪一帧"，
 *   不是统计窗口；老账本里"窗口 from+frames"实际是前缀带 [0,from+frames)。现改成真窗口：
 *   ACTIVE 只在 f>=from 后置真，预热段只推进机器不计数；跨窗口的挂起态在边界显式登记。 */
let ACTIVE=false;
const TOT={};const T=k=>{if(ACTIVE)TOT[k]=(TOT[k]||0)+1;};
const HIST={};const bump=(g,k)=>{if(!ACTIVE)return;const o=HIST[g]=HIST[g]||{};o[k]=(o[k]||0)+1;};
const histSorted=(g,n)=>{const o=HIST[g]||{};return Object.keys(o).sort((a,b)=>o[b]-o[a]||a.localeCompare(b))
  .slice(0,n||14).reduce((mm,k)=>(mm[k]=o[k],mm),{});};
const histSum=g=>Object.values(HIST[g]||{}).reduce((a,b)=>a+b,0);
const DQ={},DUMPS=[],dump=(why,o)=>{if(!ACTIVE)return;DQ[why]=(DQ[why]||0)+1;if(DQ[why]<=NDUMP)DUMPS.push(Object.assign({why,f:CUR,boot:boots,dq:DQ[why]},o));};
const DC=new Map();const decOf=ph=>{if(ph===null||ph===undefined||ph<0)return null;let d=DC.get(ph);
  if(d===undefined){d=SS.dec(ph)||null;DC.set(ph,d);}return d;};
const routOf=ph=>(SS.routineAt(ph)||{}).name||"?";
/* ── ① 决策现场与预测 ─────────────────────────────────────────────── */
function predict(sc){
  if(sc.mode!==6) return {c:0,why:"mode_ne_6"};
  const v=sc.v;
  if(v<4) return {c:0,why:"v_lt_4"};
  if(v<7){ if(v===sc.c379&&MUT!=="pred_no379") return {c:0,why:"armA_eq379"};
    return {c:1,why:"armA",nv:TBL8558[(v-4+(MUT==="tbl_off1"?1:0))%TBL8558.length],arm:"A"}; }
  if(v<0x12) return {c:0,why:"v_07_11"};
  if(v<0x17){ if(v===sc.c379&&MUT!=="pred_no379") return {c:0,why:"armB_eq379"};
    return {c:1,why:"armB",nv:TBL855B[(v-0x12+(MUT==="tbl_off1"?1:0))%TBL855B.length],arm:"B"}; }
  return {c:MUT==="pred_ge17_as_c1"?1:0,why:"v_ge_17"};
}
let DEPTH=0,MAXDEPTH=0;
const PREDQ={};           // caller hex → 预测序列（C 值）
const SEQMATCH=[];        // 每调用方 {n, mismatch, first[]}
const CALLS=[],CALLCAP=400;
let callSeq=0;
let LAST_RET=null,HOOKSEEN_ENT=false,ENT_HOOK_FLAG=false,PENDING_CALLER=null;
const J1L=0x8312,J2L=0x80d7,B1L=0x8315,B2L=0x80da;
const JSR2BCC={};JSR2BCC[h4(J1L)]=h4(B1L);JSR2BCC[h4(J2L)]=h4(B2L);
function callerFromRing(){return LAST_RET?LAST_RET.pc:null;}
function onEnt(){
  const X=cpu.x&0xff;
  const sc={x:X,mode:ram[0x422],v:ram[0x359+X],c379:ram[0x379],c4a:ram[0x4a+X]};
  const ringCr=callerFromRing();
  const jr=PENDING_CALLER||"?";
  const caller=MUT==="caller_fixed"?h4(B1L):jr;
  if(ringCr===null||h4(ringCr)===jr){T("caller_ring_same");}
  else if(ringCr===0xec26){T("caller_ring_boundary");}
  else {T("caller_ring_disagree");dump("caller_ring_disagree",{jsr:jr,ringCaller:h4(ringCr),ringPh:LAST_RET?(LAST_RET.ph<0?"ram":h5(LAST_RET.ph)):null,ring:ringSnap(8)});}
  const p=predict(sc);
  DEPTH++;MAXDEPTH=Math.max(MAXDEPTH,DEPTH);
  if(DEPTH>1)T("depth_gt1");
  const ck=JSR2BCC[caller]||caller;
  (PREDQ[ck]=PREDQ[ck]||[]).push(p.c);bump("caller_attr",caller);
  const rec={i:++callSeq,f:CUR,caller,x:X,sc,pred:p,phys:cpu.physOf(0x8507)};
  if(CALLS.length<CALLCAP)CALLS.push(rec);
  CUR_REC=rec;
  bump("ent_mode",h2(sc.mode));bump("ent_v",h2(sc.v));bump("ent_pred",p.why);bump("ent_predc","C"+p.c);
  bump("ent_x",h2(X));
  if(sc.mode===6)T("ent_mode6");
}
let CUR_REC=null;
function onBcc(key){
  const obs=cpu.c?1:0;
  T("obs_"+key);bump("obs_"+key+"_c","C"+obs);T("obs_total");bump("obs_c_total","C"+obs);
  const caller=key==="c1"?h4(B1L):h4(B2L);
  const q=PREDQ[caller]||(PREDQ[caller]=[]);
  const sm=SEQMATCH[caller]||(SEQMATCH[caller]={n:0,mismatch:0,first:[]});
  if(!q.length){ sm.n++;sm.mismatch++; if(sm.first.length<4)sm.first.push({f:CUR,note:"obs 无对应预测（预测队列空）"}); dump("obs_without_pred",{key,obs}); return; }
  const p=q.shift(); sm.n++;
  if(p!==obs){ sm.mismatch++; if(sm.first.length<4)sm.first.push({f:CUR,pred:"C"+p,obs:"C"+obs});
    dump("pred_obs_mismatch",{key,pred:"C"+p,obs:"C"+obs,ring:ringSnap(10)}); }
  DEPTH=Math.max(0,DEPTH-1);CUR_REC=null;
}
/* ── ② 退休环：span 内指令笔数＋分支落向（含抢占单独命名） ────────── */
let lastPc=null,lastPh=-1,RCAP=256;const RING=new Int32Array(RCAP*3);let RP=0,RFILL=0;
function ringSnap(n){const out=[],k=Math.min(RFILL,n);
  for(let j=k-1;j>=0;j--){const i=(RP-1-j+RCAP)%RCAP;const pc=RING[i*3],ph=RING[i*3+1];
    out.push({f:RING[i*3+2],pc:h4(pc),ph:ph<0?"ram":h5(ph),t:(decOf(ph)||{}).text||null,r:routOf(ph)});}return out;}
let INTSEQ=0,INTPC=null,intSeqAtPrev=0;
/* 中断挂起返回址栈：6502 的 RTI 逐层回返 ⇒ 每次中断压一层，真退休命中栈顶同款即弹一层。
 * 只登记，不解释——I19 用"落在 span 内的真回返笔"给环侧多出来的进入笔记账。 */
const PENDQ=[];
function pendHit(rpc,rph){for(let i=PENDQ.length-1;i>=0;i--){const e=PENDQ[i];if(!e.done&&e.pc===rpc&&e.ph===rph)return i;}return -1;}
function installIntSeq(){const orig=cpu.interruptSequence;if(orig.__p127)return;
  const w=function(vector,isBrk){const saved=this.pc,sph=this.physOf(saved);
    INTSEQ++;if(ACTIVE)TOT.intSeq=(TOT.intSeq||0)+1;
    if(INTPC&&!INTPC.done)T("int_second_before_edge");   // 上一笔中断的假退休还没被观察到，又来一声
    INTPC={pc:saved,ph:sph,f:CUR,brk:!!isBrk};
    PENDQ.push({pc:saved,ph:sph,done:false});if(PENDQ.length>256)PENDQ.splice(0,PENDQ.length-128);
    if(inSpan(sph)){T("int_saved_in_span");bump("int_saved_in_span_addr",h4(saved)+"@"+h5(sph));bump("int_saved_in_span_rout",routOf(sph));
      bump("int_saved_ph",h5(sph));dump("int_in_span",{saved:h4(saved),sph:h5(sph),rout:routOf(sph),brk:!!isBrk,vec:h4(vector)});}
    else if(saved>=0x8507&&saved<=0x8557){T("int_saved_logic_otherph");bump("int_saved_logic_otherph",h4(saved)+"@"+(sph<0?"ram":h5(sph)));}
    if(MUT==="no_preempt_split")INT_AT_SPAN_SPLIT_LOGICAL();
    return orig.call(this,vector,isBrk);};
  w.__p127=1;cpu.interruptSequence=w;}
function INT_AT_SPAN_SPLIT_LOGICAL(){/* 突变用：把 phys 口径退回逻辑口径 */T("int_saved_logic_otherph");}
const LOGICAL=ph=>0x8000+(ph&0x1fff);            // phys → 逻辑址（$8000 窗：窗口基 = 逻辑−$8000）
function asBank4(ph){return ph<0?ph:(0x10000+(ph&0x1fff));} // 突变用：把任意 phys 当 bank4 视口（＝只看逻辑址）
function inSpan(ph){return ph>=SPAN_LO&&ph<=SPAN_HI;}
function installEdge(){const prev=cpu.onEnd;
  cpu.onEnd=function(){const p=cpu.pc;
    const rawPh=lastPc>=0x8000?cpu.physOf(lastPc):-1;
    const rph=MUT==="span_logical"&&rawPh>=0?asBank4(rawPh):rawPh;   // 退休指令本体（phys）
    const rpc=lastPc;
    if(lastPc!==null){
      if(HOOKSEEN_ENT||ENT_HOOK_FLAG){HOOKSEEN_ENT=true;ENT_HOOK_FLAG=false;}   // 旗标先落地，再判进入
      const intHere=INTSEQ!==intSeqAtPrev;
      const fake=intHere&&INTPC&&INTPC.pc===rpc&&INTPC.ph===rph&&MUT!=="no_preempt_split";      // 抢占假退休（p5b126 I7 同源）
      if(fake){T("retire_fake");bump("retire_fake_addr",h4(rpc)+"@"+h5(rph));
        if(INTPC)INTPC.done=true;
        /* ★v3-C：假笔＝把"挂起返回址"记成已退休（核在 interruptSequence 处不发 edge，环侧错一格）。
         *   这里只命名不动栈——真正的回返笔稍后还会以真退休出现一次，那时才弹栈并计入 I19。 */
        {const pi=pendHit(rpc,rph);
         if(pi>=0&&inSpan(rph))T("int_in_span_preempt_edge");}
        if(rph===A.lda23)T("jsr85d3_ret_fake");   // 尾 jsr $85d3 的返回笔被抢占吃掉（不计进入）
      }
      else{
        /* ⓪ 真退休命中挂起返回址 ⇒ 这是一次"中断后回返"笔，逐层弹栈（I19 的账腿） */
        {const pi=pendHit(rpc,rph);
         if(pi>=0){if(inSpan(rph)){T(rph===A.ent?"int_in_span_return_entry":"int_in_span_return_other");
             bump("int_in_span_return_addr",h5(rph));}PENDQ.splice(pi,1);}}
        /* ① 挂起分支只在"span 内真退休址"上结算（中断体内指令不参与；假笔已在上游分流） */
        if(PEND_BR!==null&&inSpan(rph)){const B=PEND_BR;let cls;
          if(rph===B.t)cls="taken";else if(rph===B.nx)cls="nt";
          else if(intHere){cls="preempt";T("br_preempt");bump("br_preempt_addr",B.k);}
          else if(rph===A.ent){cls="nested_reentry";dump("br_nested",{br:B.k,ring:ringSnap(12)});}
          else {cls="unexpected";dump("br_unexpected",{br:B.k,ret:h4(rpc),rph:rph<0?"ram":h5(rph),int:intHere,ring:ringSnap(10)});}
          bump("br_"+B.k,cls);PEND_BR=null;}
        /* ② span 内真退休笔数＝漏斗 ── */
        if(inSpan(rph)){T("span_retire");bump("span_instr",h5(rph));
          if(MUT!=="span_logical"&&rpc!==0x8000+(rph&0x1fff)){T("span_logic_skew");bump("span_logic_skew",h5(rph)+"@"+h4(rpc));}}
        /* ③ span 进入（环侧）；挂钩没见过＝异常（抢占假笔已在上面分流） */
        if(inSpan(rph)&&!inSpan(prevPhSeen)){T("span_enter_ring");bump("span_enter_addr",h5(rph));
          if(rph===A.ent){if(HOOKSEEN_ENT){T("span_enter_real");HOOKSEEN_ENT=false;}
            else {T("span_enter_nohook");dump("span_enter_nohook",{ring:ringSnap(12)});}}}
        prevPhSeen=inSpan(rph)?rph:-1;
        /* ④ 同逻辑址异 phys（chimera）登记 */
        if(rpc>=0x8507&&rpc<=0x8557&&!inSpan(rph)){T("gate_logic_otherph");
          bump("gate_logic_otherph",h4(rpc)+"@"+(rph<0?"ram":h5(rph)));bump("gate_otherph_rout",routOf(rph));}
        /* ⑤ 本笔若是分支 → 挂起等下一笔；span 内非分支 → 清空 */
        if(inSpan(rph))PEND_BR=BR[h5(rph)]?{k:h5(rph),t:BR[h5(rph)].t,nx:BR[h5(rph)].nx,iq:INTSEQ,f:CUR}:null;
      }
      if(fake&&MUT==="no_preempt_split"){ /* 突变：假笔混进真退休 */
        if(inSpan(rph)){T("span_retire");bump("span_instr",h5(rph));}
        if(PEND_BR!==null){const B=PEND_BR;bump("br_"+B.k,rph===B.t?"taken":(rph===B.nx?"nt":"unexpected"));PEND_BR=null;}}
      LAST_RET={pc:rpc,ph:rph};
    }
    RING[RP*3]=p;RING[RP*3+1]=cpu.physOf(p);RING[RP*3+2]=CUR;RP=(RP+1)%RCAP;if(RFILL<RCAP)RFILL++;
    lastPc=p;lastPh=cpu.physOf(p);intSeqAtPrev=INTSEQ;
    if(prev)prev();};}
let PEND_BR=null,prevPhSeen=-1;
/* ── 挂钩（幂等 v5f） ────────────────────────────────────────────── */
const MYWRAP=new WeakSet(),CLEAN=new Map();
function wrap(ph,key,pre,post){let orig=cpu.compiled[ph];
  if(MYWRAP.has(orig)){orig=CLEAN.get(ph);}
  if(!orig){T("hook_not_installed_"+key);return false;}
  const w=(c)=>{T(key);if(pre)pre(c);const r=orig(c);if(post)post(c);return r;};
  MYWRAP.add(w);if(!CLEAN.has(ph))CLEAN.set(ph,orig);cpu.compiled[ph]=w;return true;}
const HOOKSITE={};
function boot(){m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  ram=m.bus.mem;cpu=m.cpu;boots++;
  lastPc=null;lastPh=-1;RP=0;RFILL=0;PEND_BR=null;prevPhSeen=-1;DEPTH=0;HOOKSEEN_ENT=false;ENT_HOOK_FLAG=false;LAST_RET=null;PENDING_CALLER=null;
  const inst=(ph,k,pre,post)=>{HOOKSITE[k]=wrap(ph,k,pre,post);};
  inst(JSR1,"jsr_8312",()=>{PENDING_CALLER=h4(J1L);});inst(BCC1,"bcc_8315",()=>onBcc("c1"));
  inst(JSR2,"jsr_100d7",()=>{PENDING_CALLER=h4(J2L);});inst(BCC2,"bcc_100da",()=>onBcc("c2"));
  inst(A.ent,"ent_8507",()=>{ENT_HOOK_FLAG=true;onEnt();});
  inst(A.lda359,"lda_0359",()=>{if(CUR_REC){CUR_REC.v_at_1050e=ram[0x359+(cpu.x&0xff)];}});
  /* ★v3 修：wrap 本身已 T(key) 计一笔，钩体内再 T("armA") 是双计（首跑 armA=2×入口） */
  inst(A.armA,"armA",()=>{bump("armA_v",h2(ram[0x359+(cpu.x&0xff)]));});
  inst(A.armB,"armB",()=>{bump("armB_v",h2(ram[0x359+(cpu.x&0xff)]));});
  inst(A.jsr85d3,"jsr_85d3",null,()=>{T("jsr85d3");});
  inst(A.sta359a,"sta359_a",null,c=>{writeBack("A",c);});
  inst(A.sta359b,"sta359_b",null,c=>{writeBack("B",c);});
  inst(A.bmi4a,"bmi_4a",()=>{const v=ram[0x4a+(cpu.x&0xff)];bump("c4a_at_bmi",h2(v));bump("c4a_sign",v&0x80?"neg":"pos");if(CUR_REC)CUR_REC.c4a_at_10544=v});
  inst(A.sta43,"sta_43",null,()=>{const X=cpu.x&0xff;const post=ram[0x43+X];T("sta43");
    bump("sta43_post",h2(post));if(post!==0x23)dump("sta43_post_ne_23",{post:h2(post)});});
  inst(A.sta361,"sta_0361",null,()=>{const X=cpu.x&0xff;const post=ram[0x361+X];T("sta361");
    bump("sta361_post",h2(post));bump("sta361_eq_23",post===(ram[0x23])?"same":"diff");
    if(CUR_REC)CUR_REC.w361=post;});
  inst(A.sec,"exit_sec_rts",()=>{T(MUT==="exit_swap"?"exit_c0":"exit_c1");DEPTH=Math.max(0,DEPTH-1);
    if(CUR_REC){CUR_REC.exit="sec";bump("exit_sec_pred",CUR_REC.pred.why);}});
  inst(A.clc,"exit_clc_rts",()=>{T(MUT==="exit_swap"?"exit_c1":"exit_c0");DEPTH=Math.max(0,DEPTH-1);
    if(CUR_REC){CUR_REC.exit="clc";bump("exit_clc_pred",CUR_REC.pred.why);}});
  installIntSeq();installEdge();}
function writeBack(arm){
  const X=cpu.x&0xff,post=ram[0x359+X];
  T("sta359_"+arm);bump("sta359_"+arm+"_post",h2(post));
  const p=CUR_REC&&CUR_REC.pred;
  if(!p||p.why!==("arm"+arm)){dump("sta359_unexpected_arm",{arm,post:h2(post),pred:p?p.why:null,ring:ringSnap(8)});T("sta359_unpred");return;}
  bump("sta359_"+arm+"_v",h2(CUR_REC.sc.v));
  if(p.nv!==post){T("sta359_val_mismatch");dump("sta359_val_mismatch",{arm,v:h2(CUR_REC.sc.v),pred:h2(p.nv),post:h2(post)});}
  else T("sta359_val_ok");
}
const resolveTape=t=>{for(const c of [t,path.join(WS,t),path.join(process.cwd(),t)])if(fs.existsSync(c))return path.resolve(c);
  throw new Error("找不到 tape："+t);};
const TAPEP=resolveTape(arg("tape","tapes/tape_play1.json"));
const doc=JSON.parse(fs.readFileSync(TAPEP,"utf8"));
const FR=doc.frames||[],POKES=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes])),RESETS=new Set(doc.resets||[]);
const from=parseInt(arg("from","0"),10),frames=parseInt(arg("frames","6000"),10);
/* ★v3 修（本批首跑红件之一）：老写法 arg(...) 缺省返回空串，""==null 为 false ⇒
 *   不带 --forcestate/--force379 时 FST/F379 = parseInt("",16) = NaN，而 ram 是 Uint8Array，
 *   ram[addr]=NaN 落盘成 0 ⇒ 每帧帧末把 $0359,slot 与 $0379 静默写 0（未经批准的干预写）。
 *   现改成显式空串判定＋取值域校验，并把"本轮强制写了哪些格/写了几笔"记进 meta。 */
const FORCE=arg("forcemode","")===""?null:parseInt(arg("forcemode"),10);
if(FORCE!==null&&(!Number.isInteger(FORCE)||FORCE<0||FORCE>0xff))throw new Error("--forcemode 需要 0..255，得到："+arg("forcemode"));
const hexArg=(k)=>{const a=arg(k,"");if(a==="")return null;const v=parseInt(a,16);
  if(!Number.isInteger(v)||v<0||v>0xff)throw new Error("--"+k+" 需要 00..ff 的十六进制，得到："+a);return v;};
const FST=hexArg("forcestate");
const FSLOT=parseInt(arg("forceslot","0"),10);
const F379=hexArg("force379");
const FORCED=[];if(FORCE!==null)FORCED.push("$0422");if(FST!==null)FORCED.push("$0359+"+FSLOT);if(F379!==null)FORCED.push("$0379");
boot();
for(let f=0;f<from+frames;f++){
  if(RESETS.has(f)){boot();T("boots_in_window");}
  if(f===from){ACTIVE=true;
    for(const k in PREDQ)delete PREDQ[k];for(const k in DQ)delete DQ[k];
    SEQMATCH.length=0;CALLS.length=0;DUMPS.length=0;callSeq=0;DEPTH=0;MAXDEPTH=0;
    INTSEQ=0;intSeqAtPrev=0;INTPC=null;
    for(const e of PENDQ)if(!e.done&&inSpan(e.ph))T(e.ph===A.ent?"int_return_open_at_boundary_entry":"int_return_open_at_boundary_other");
    PENDQ.length=0;}
  CUR=f;
  m.setButtons(1,(f>=from&&arg("mode","passthrough")==="idle")?0:(FR[f]|0));
  m.frame();
  const pk=POKES.has(f)?POKES.get(f):null;if(pk)for(const w of pk)ram[w[0]]=w[1];
  if(FORCE!==null){ram[0x422]=FORCE;T("forced_cell_writes");}
  if(FST!==null){ram[0x359+FSLOT]=FST;T("forced_cell_writes");}
  if(F379!==null){ram[0x379]=F379;T("forced_cell_writes");}
  bump("mode_at_frame_end",h2(ram[0x422]));
}
/* 带尾未了的中断：假退休本该出现在下一条退休边上，但循环到此为止 ⇒ 单列，不让 I15 用"大约相等"糊过去。 */
if(INTPC&&!INTPC.done)T("int_open_at_band_end");
/* ── 恒等式 ──────────────────────────────────────────────────────── */
const n=k=>TOT[k]||0;
const jsrSum=n("jsr_8312")+n("jsr_100d7");
const exitSum=n("exit_c1")+n("exit_c0");
const obsC1=(HIST.obs_c_total||{}).C1||0,obsC0=(HIST.obs_c_total||{}).C0||0;
const smAll=Object.values(SEQMATCH);
const predMismatch=smAll.reduce((a,b)=>a+b.mismatch,0),predN=smAll.reduce((a,b)=>a+b.n,0);
const brKeys=Object.keys(HIST).filter(k=>k.startsWith("br_")).filter(k=>!k.startsWith("br_preempt"));
const brBad=[];for(const k of brKeys){const o=HIST[k];const s=Object.values(o).reduce((a,b)=>a+b,0);
  if((o.taken||0)+(o.nt||0)+(o.preempt||0)+(o.nested_reentry||0)!==s)brBad.push(k);
  if((o.unexpected||0)>0)brBad.push(k+":unexpected");}
const FAIL=[];
const chk=(name,ok,d)=>{if(!ok)FAIL.push({id:name,d:d||{}});};
chk("I1_jsr_sum",jsrSum===n("ent_8507"),{jsrSum,ent:n("ent_8507")});
chk("I2_exit_sum",exitSum===n("ent_8507"),{exitSum,ent:n("ent_8507")});
chk("I3_pred_seq",predMismatch===0,{predN,predMismatch,first:smAll.map(v=>v.first).flat()});
chk("I4_exit_vs_obs",n("exit_c1")===obsC1&&n("exit_c0")===obsC0,
  {exitC1:n("exit_c1"),obsC1,exitC0:n("exit_c0"),obsC0});
/* ★v3 修：caller_attr 的键是 JSR 站（onEnt 里 PENDING_CALLER=h4(JSR 站)），老式子拿 bcc 站比，必红 */
/* ★v3-C：caller_attr 的键是挂钩登记用逻辑址 J1L/J2L（h4 掩到 16 位，phys 0x10312→"$0312" 对不上）*/
chk("I5_caller_attr",histSum("caller_attr")===jsrSum&&((HIST.caller_attr||{})[h4(J1L)]||0)===n("jsr_8312")
   &&((HIST.caller_attr||{})[h4(J2L)]||0)===n("jsr_100d7"),{caller:histSorted("caller_attr",6),jsr1:n("jsr_8312"),jsr2:n("jsr_100d7")});
chk("I6_branch_legs",brBad.length===0,brBad);
chk("I7_no_fallthrough_armA",((HIST["br_"+h5(A.b6)]||{}).nt||0)===0,HIST["br_"+h5(A.b6)]||{});
chk("I8_write_values",n("sta359_val_mismatch")===0&&n("sta359_unpred")===0,{ok:n("sta359_val_ok"),bad:n("sta359_val_mismatch"),unpred:n("sta359_unpred")});
chk("I9_sta43",((HIST.sta43_post||{})["23"]||0)===(TOT.sta43||0),{sta43:TOT.sta43||0,post:histSorted("sta43_post",4)});
chk("I10_sta361",(TOT.sta361||0)===(TOT.exit_c1||0),{sta361:TOT.sta361||0,exitC1:TOT.exit_c1||0});
/* ★v3-D：臂钩装在臂体首指令 cmp $0379 上，"v==$0379 早退"那一判同样要经过这条指令
 *   （eq379 带首跑逼出来的：armA=112 而 pred.armA=31，差 81 恰是 pred.armA_eq379）。
 *   所以臂钩笔数＝pred 的 armA＋armA_eq379；写站笔数才是只算真改写那一支。 */
chk("I11_arms",(TOT.armA||0)===(((HIST.ent_pred||{}).armA||0)+((HIST.ent_pred||{}).armA_eq379||0))
   &&(TOT.armB||0)===(((HIST.ent_pred||{}).armB||0)+((HIST.ent_pred||{}).armB_eq379||0))
   &&(TOT.sta359_A||0)===((HIST.ent_pred||{}).armA||0)&&(TOT.sta359_B||0)===((HIST.ent_pred||{}).armB||0),
  {armA:TOT.armA||0,predA:(HIST.ent_pred||{}).armA||0,predAeq:(HIST.ent_pred||{}).armA_eq379||0,
   armB:TOT.armB||0,predB:(HIST.ent_pred||{}).armB||0,predBeq:(HIST.ent_pred||{}).armB_eq379||0,
   wrA:TOT.sta359_A||0,wrB:TOT.sta359_B||0});
/* ★v3 修：span 不是叶子区——尾里有 jsr $85d3，子程序在 span 外退休若干笔再把返回址指回 ph$1054f，
 *   于是"环侧进入次数"天然多于入口挂钩次数（老式子在带尾的带上必红）。改成按进入地址分项。 */
const ENTADDR=HIST.span_enter_addr||{};
const ENTER_OTHER=Object.keys(ENTADDR).filter(k=>k!==h5(A.ent)&&k!==h5(A.lda23)).reduce((a,k)=>a+ENTADDR[k],0);
chk("I12_cross_channel",(ENTADDR[h5(A.ent)]||0)===(TOT.ent_8507||0)+(TOT.int_return_open_at_boundary_entry||0)&&(TOT.span_enter_nohook||0)===0,
  {ring:n("span_enter_ring"),atEntry:ENTADDR[h5(A.ent)]||0,hook:n("ent_8507"),retEntry:n("int_in_span_return_entry"),
   boundaryEntry:n("int_return_open_at_boundary_entry"),nohook:n("span_enter_nohook"),addr:histSorted("span_enter_addr",8)});
chk("I18_jsr_reentry",(ENTADDR[h5(A.lda23)]||0)+(TOT.jsr85d3_ret_fake||0)===(TOT.jsr85d3||0),
  {reentry:ENTADDR[h5(A.lda23)]||0,fakeRet:n("jsr85d3_ret_fake"),jsr:n("jsr85d3")});
/* ★v3-B：环侧落在"既非入口也非 jsr $85d3 返回址"的进入笔，逐笔对应一次"中断回返落进 span"；
 *   不猜机理，直接拿挂起返回址栈的命中笔入账（含跨窗口边界未了的那笔）。 */
chk("I21_preempt_edge_pairs_save",(TOT.int_in_span_preempt_edge||0)===(TOT.int_saved_in_span||0),
  {preemptEdge:n("int_in_span_preempt_edge"),saved:n("int_saved_in_span")});
chk("I19_enter_other_accounted",ENTER_OTHER===(TOT.int_in_span_return_other||0)+(TOT.int_return_open_at_boundary_other||0),
  {other:ENTER_OTHER,returnedOther:n("int_in_span_return_other"),boundaryOther:n("int_return_open_at_boundary_other"),
   intInSpan:n("int_saved_in_span"),preemptEdge:n("int_in_span_preempt_edge"),
   addr:Object.keys(ENTADDR).filter(k=>k!==h5(A.ent)&&k!==h5(A.lda23)).reduce((a,k)=>(a[k]=ENTADDR[k],a),{})});
/* ★v3-C：两声中断挤在同一条退休边之间时共用一笔假退休 ⇒ 用 int_second_before_edge 补平，不放宽成"大约相等"。 */
chk("I15_fake_pairing",(TOT.retire_fake||0)+(TOT.int_second_before_edge||0)+(TOT.int_open_at_band_end||0)===(TOT.intSeq||0)&&(TOT.span_enter_nohook||0)===0,
  {fake:TOT.retire_fake||0,second:n("int_second_before_edge"),openEnd:n("int_open_at_band_end"),intSeq:TOT.intSeq||0,nohook:TOT.span_enter_nohook||0});
/* ★v3-D：空带（该带没走到门口）时直方图没这个键——用 ||0，否则 0===undefined 假红（smoke 首跑抓到）。 */
chk("I16_funnel_entry",((HIST.span_instr||{})[h5(A.ent)]||0)===(TOT.ent_8507||0),
  {entryRetire:(HIST.span_instr||{})[h5(A.ent)]||0,hook:TOT.ent_8507||0});
chk("I17_caller_ring_clean",(TOT.caller_ring_disagree||0)===0&&((TOT.caller_ring_same||0)+(TOT.caller_ring_boundary||0))===(TOT.ent_8507||0),
  {same:TOT.caller_ring_same||0,boundary:TOT.caller_ring_boundary||0,bad:TOT.caller_ring_disagree||0,ent:TOT.ent_8507||0});
chk("I20_forced_writes",(TOT.forced_cell_writes||0)===(FORCED.length*frames),
  {forcedCells:FORCED,writes:n("forced_cell_writes"),expect:FORCED.length*frames});
chk("I13_depth1",MAXDEPTH<=1,{MAXDEPTH,depth_gt1:TOT.depth_gt1||0});
chk("I14_logic_skew",(TOT.span_logic_skew||0)===0,{skew:TOT.span_logic_skew||0});
const RESULT={schema:"dd2-p127-mode-gate-carry/v1",tape:path.relative(WS,TAPEP),
  srcSha:crypto.createHash("sha256").update(fs.readFileSync(TAPEP)).digest("hex"),
  window:[from,from+frames],from,frames,mode:arg("mode","passthrough"),mutate:MUT,forcedCells:FORCED,forcemode:FORCE,forcestate:FST===null?null:"$"+h2(FST),forceslot:FSLOT,force379:F379===null?null:"$"+h2(F379),boots,
  tbl:{TBL8558,TBL855B},totals:TOT,identities_fail:FAIL,
  counts:{ent:n("ent_8507"),jsr1:n("jsr_8312"),jsr2:n("jsr_100d7"),exitC1:n("exit_c1"),exitC0:n("exit_c0"),
    obsC1,obsC0,obsTotal:n("obs_total"),spanRetire:n("span_retire"),mode6ent:n("ent_mode6"),
    armA:n("armA"),armB:n("armB"),sta359A:n("sta359_A"),sta359B:n("sta359_B"),sta43:n("sta43"),sta361:n("sta361"),
    gateLogicOtherPh:n("gate_logic_otherph"),intSavedInSpan:n("int_saved_in_span"),brPreempt:n("br_preempt"),
    spanEnterAtEntry:(HIST.span_enter_addr||{})[h5(A.ent)]||0,spanEnterAt854f:(HIST.span_enter_addr||{})[h5(A.lda23)]||0,
    spanEnterOther:ENTER_OTHER,intReturnOther:n("int_in_span_return_other"),intReturnEntry:n("int_in_span_return_entry"),
    intPreemptEdge:n("int_in_span_preempt_edge"),intSecondBeforeEdge:n("int_second_before_edge"),intOpenAtEnd:n("int_open_at_band_end"),intReturnOpenBoundary:n("int_return_open_at_boundary_other")+n("int_return_open_at_boundary_entry"),
    jsr85d3:n("jsr85d3"),forcedWrites:n("forced_cell_writes"),bootsWindow:n("boots_in_window")},
  hist:{ent_mode:histSorted("ent_mode"),carry_all:histSorted("obs_c_total"),
    carry_at_8315:histSorted("obs_c1_c"),carry_at_80da:histSorted("obs_c2_c"),
    span_enter_addr:histSorted("span_enter_addr",10),retire_fake_addr:histSorted("retire_fake_addr",6),
    c4a_at_bmi:histSorted("c4a_at_bmi",8),c4a_sign:histSorted("c4a_sign"),ent_v:histSorted("ent_v"),ent_pred:histSorted("ent_pred"),
    ent_predc:histSorted("ent_predc"),ent_x:histSorted("ent_x"),mode_at_frame_end:histSorted("mode_at_frame_end"),
    caller_attr:histSorted("caller_attr"),span_instr:histSorted("span_instr",40),
    gate_logic_otherph:histSorted("gate_logic_otherph"),gate_otherph_rout:histSorted("gate_otherph_rout"),
    int_saved_in_span_addr:histSorted("int_saved_in_span_addr"),int_saved_in_span_bank:histSorted("int_saved_in_span_bank"),
    pred_armA_v:histSorted("armA_v"),pred_armB_v:histSorted("armB_v"),
    sta359A_post:histSorted("sta359_A_post"),sta359B_post:histSorted("sta359_B_post"),
    sta359A_v:histSorted("sta359_A_v"),sta359B_v:histSorted("sta359_B_v"),
    sta43_post:histSorted("sta43_post"),sta361_post:histSorted("sta361_post"),
    exit_sec_pred:histSorted("exit_sec_pred"),exit_clc_pred:histSorted("exit_clc_pred")},
  branch:Object.keys(HIST).filter(k=>k.startsWith("br_")&&k!=="br_preempt_addr").reduce((mm,k)=>(mm[k]=HIST[k],mm),{}),
  seq:{predN,predMismatch,detail:SEQMATCH},maxDepth:MAXDEPTH,
  calls:CALLS.slice(0,60),dumps:DUMPS};
const OUT=arg("out","");if(OUT){fs.mkdirSync(path.dirname(path.resolve(OUT)),{recursive:true});fs.writeFileSync(OUT,JSON.stringify(RESULT));}
console.log(JSON.stringify({tape:RESULT.tape,from,frames,mutate:MUT,counts:RESULT.counts,fail:FAIL,
  ent_mode:RESULT.hist.ent_mode,ent_pred:RESULT.hist.ent_pred,mode_end:RESULT.hist.mode_at_frame_end,branch:RESULT.branch},null,1));
