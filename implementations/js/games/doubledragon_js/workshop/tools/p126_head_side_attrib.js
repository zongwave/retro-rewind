"use strict";
/* P5b126 诊断量具：$8318/$8332 两侧的"逻辑址≠例程"归属＋fine_no_head 前驱取证。零规则：只读数。
 *   问①（chimera 过身）：head_edge_otherph（fuzz6000 内 537 笔，全 ph$18318、X≡0）——退休 PC 落逻辑 $8318
 *     但 phys≠ph$10318。假设＝bank12 slot_left_probe_8312 的 `bne $830c`（idiom 已登 span [0x18312,0x1831a]）
 *     正常执行＝"同逻辑址被不同 bank 的不同例程占用"，不是错位窗幻影。本件用前驱环逐笔核退休指令与上游流。
 *   问②（fine_no_head）：细判 $8332 退休未经 cpu.compiled[ph$10332] 挂钩的那些笔的前驱归属——
 *     静态四腿 $831d/$8324/$832a/$8330 都在 script_state_switch_8318 同一 span 内（无 span 内回边），
 *     所以问题精确化为：这些笔是"壳直调旁路了表派发"还是"外部跳进 $8332"？前驱 phys＋环尾＝证人。
 *   ★p122c 勘正入册：其 fine 侧腿条件 `p===FINE && prevPh===0x10332` 要求"下一条=细判 且 退休指令=细判"自相矛盾
 *     ⇒ 死腿（fuzz6000 现算 fine_edge=0 vs p122 侧 18 笔）。本件退休判据一律用退休地址（prevPost），不用 next-pc。
 *   ★v2（本批现算加）：中断抢占假笔。`cpu.interruptSequence()` 不调 `edge()`/`onEnd`（mos6502.js:128-153），
 *     于是"边界上刚挂起的下一条 pc"若在派发前被中断抢走，退休环会把它记成一笔已退休——细判侧表现为
 *     fine8 多一笔且没经挂钩。p126b 定点实锤（fuzz_long f1404）：那笔"bypass"的 next pc＝$ff62＝中断向量落点，
 *     1711 拍之后 RTI 才来真的一笔（挂钩命中、next=$8335）。故本件包 `interruptSequence` 记入栈 pc，
 *     把这类笔从 bypass 里分出来命名 preempt，并钉配对恒等 I7：preempt 笔数 == 入栈 pc 恰为该址的中断次数。
 *     剩下的 bypass 才是"真旁路"——出现即挂 dump（牙）。
 *   ★v3（首跑现算逼出来的量具勘正）：play1 首跑 I7 红＝preempt=0 而 intAtFine=1。
 *     根因是**口径不同尺**：INT_AT_FINE 按"入栈的**逻辑** pc==$8332"计，而假退休笔要求
 *     phys==ph$10332（否则那笔退休落进 fine_other）。play1 带里逻辑 $8332 有 700 笔退休属别的 bank
 *     （fine_other），一声中断的入栈 pc 落在其中＝记进逻辑计数却不产生 ph$10332 的假退休 ⇒ I7 必红。
 *     修法：中断侧按 phys 拆计数器（intAtFine8＝phys==ph$10332；intAtFineOther＝同逻辑址其它 phys），
 *     I7 改比 phys 口径，另加 I10/I11（拆分数＋直方图全额归属）、I12（head 侧同口径）、
 *     I13（同一拍内多声中断＝0）；每声命中逻辑 $8332 的中断都 dump saved/phys/bank/例程/环尾。
 *     顺带修同类洞一处：中断计数器原在 boot() 清零，而 TOT.* 跨 boot 累计
 *     ⇒ 多 boot 带（l12 boots=3／bossinj boots=2）里 I7 是"累计 vs 末段"的错比，两边恰为零才没暴露。
 * 用法: node tools/p126_head_side_attrib.js --tape=... [--from=] [--frames=] [--mode=idle] [--dump=4] [--out=]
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
const HEAD=0x8318,FINE=0x8332,HEAD8=0x10318,FINE8=0x10332;
const FINE_IN=new Set([0x1031d,0x10324,0x1032a,0x10330]);   // 静态四腿（P5b122 §1b；$8330＝BCC 不落穿腿）
let ram=null,cpu=null,m=null,CUR=0,boots=0;
const TOT={};const T=k=>TOT[k]=(TOT[k]||0)+1;
const HIST={};const bump=(g,k)=>{const o=HIST[g]=HIST[g]||{};o[k]=(o[k]||0)+1;};
const histSorted=g=>{const o=HIST[g]||{};return Object.keys(o).sort((a,b)=>o[b]-o[a]||a.localeCompare(b)).reduce((m,k)=>(m[k]=o[k],m),{});};
const DC=new Map();
function decOf(ph){ if(ph===null||ph===undefined||ph<0) return null; let d=DC.get(ph);
  if(d===undefined){ d=SS.dec(ph)||null; DC.set(ph,d); } return d; }
function routOf(ph){ const r=SS.routineAt(ph)||{}; return r.name||"?"; }
/* ── 边侧真值：退休环（每条 ROM 指令一次 onEnd） ───────────────────────────── */
let lastPc=null,lastPh=-1,SEQ=0;
const RCAP=512,RING=new Int32Array(RCAP*3),RINGX=new Int32Array(RCAP); let RP=0,RFILL=0;
function ringSnap(n){ const out=[],k=Math.min(RFILL,n);
  for(let j=k-1;j>=0;j--){ const i=((RP-1-j+RCAP)%RCAP); const pc=RING[i*3],ph=RING[i*3+1];
    out.push({f:RING[i*3+2],pc:h4(pc),ph:ph<0?"ram":h5(ph),x:h2(RINGX[i]),t:(decOf(ph)||{}).text||null,r:routOf(ph)}); } return out; }
/* 挂钩侧（幂等 v5f）＋"本笔细判是否走了表"旗标 */
const MYWRAP=new WeakSet(),CLEANF=new Map();
let HOOKSEEN_FINE=false,HOOKSEEN_HEAD=false;
let INTSEQ=0,INTPC=null,INT_AT_FINE=0,INT_AT_HEAD=0,intSeqAtPrev=0;
let INT_AT_FINE8=0,INT_AT_FINE_OTHER=0,INT_AT_HEAD8=0,INT_AT_HEAD_OTHER=0;  // v3：入栈 pc 的 phys 口径拆分
function wrap(ph,key,cb){ let orig=cpu.compiled[ph];
  if(MYWRAP.has(orig)){ if(!CLEANF.has(ph)) throw new Error("wrap: wrapper without clean memo @"+h5(ph)); orig=CLEANF.get(ph); }
  if(!orig){ T("hook_not_installed_"+key); return false; }
  const w=(c)=>{ T(key); if(cb)cb(c); return orig(c); };
  MYWRAP.add(w); if(!CLEANF.has(ph)) CLEANF.set(ph,orig);
  cpu.compiled[ph]=w; return true; }
const NDUMP=parseInt(arg("dump","4"),10);
/* 突变电池（每条都是"往量具里人为灌一个错"，跑红才算判据有牙；见 ledger §8）
 *   nointwrap    不包 interruptSequence ⇒ 抢占笔没人名分 ⇒ R2_true_bypass 必须红
 *   hookalways   细判挂钩假装总是命中 ⇒ 抢占笔被算成 via ⇒ I9/N_no_head 必须红
 *   pairall      配对口径改用"全部中断次数" ⇒ R_preempt_pair/I7 必须红（钉的是逐笔相等，不是数量级）
 *   routrename   head_other 的例程名换成假名 ⇒ H_rout 必须红（钉 H_rout 真在筛例程）
 *   intlogical   中断计数退回"只看逻辑址 $8332"（＝v3 之前的口径）⇒ play1 的 I7/B_base 必须红
 *                （这条钉 v3 那次勘正自己有牙：不拆 phys 就把"别的 bank 的中断"当成假退休欠账） */
const MUT=arg("mutate","");
if(MUT&&!["nointwrap","hookalways","pairall","routrename","intlogical"].includes(MUT)) throw new Error("未知 --mutate="+MUT);
const DUMPS=[],DQ={},dump=(why,o)=>{ DQ[why]=(DQ[why]||0)+1; if(DQ[why]<=4) DUMPS.push(Object.assign({why,f:CUR,boot:boots,dq:DQ[why]},o)); };
function installIntSeq(){ const orig=cpu.interruptSequence;
  if(orig.__p126) return;
  const w=function(vector,isBrk){ const saved=this.pc,sph=this.physOf(saved);
    INTSEQ++; INTPC={pc:saved,ph:sph,f:CUR,brk:!!isBrk};
    if(saved===FINE){ INT_AT_FINE++; bump("int_at_fine_bank",sph<0?"ram":h5(sph));
      if(sph===FINE8||MUT==="intlogical") INT_AT_FINE8++; else INT_AT_FINE_OTHER++;
      dump("int_at_fine",{saved:h4(saved),sph:sph<0?"ram":h5(sph),bank:sph>>13,rout:routOf(sph),
        t:(decOf(sph)||{}).text||null,vec:h4(vector),brk:!!isBrk,ring:ringSnap(6)}); }
    if(saved===HEAD){ INT_AT_HEAD++; bump("int_at_head_bank",sph<0?"ram":h5(sph));
      if(sph===HEAD8) INT_AT_HEAD8++; else INT_AT_HEAD_OTHER++;
      dump("int_at_head",{saved:h4(saved),sph:sph<0?"ram":h5(sph),rout:routOf(sph),ring:ringSnap(6)}); }
    return orig.call(this,vector,isBrk); };
  w.__p126=1; cpu.interruptSequence=w; }
function installEdge(){ const prev=cpu.onEnd;
  cpu.onEnd=function(){ const p=cpu.pc;
    if(lastPc!==null){
      const rpc=lastPc,rph=lastPh,x=cpu.x&0xff;
      if(rpc===HEAD){
        if(rph===HEAD8){ T("head8");
          if(HOOKSEEN_HEAD){T("head8_hooked");HOOKSEEN_HEAD=false;}
          else if(INTSEQ!==intSeqAtPrev&&INTPC&&INTPC.ph===HEAD8){T("head8_preempt");}
          else {T("head8_no_hook");dump("head8_no_hook",{ring:ringSnap(20)});} }
        else { T("head_other"); bump("head_other_ph",rph<0?"ram":h5(rph)); bump("head_other_x",h2(x));
          bump("head_other_rout",MUT==="routrename"?"fake_routine_zz":routOf(rph)); bump("head_other_pred",(rph>>13)+"|"+routOf(RING[((RP-2+RCAP)%RCAP)*3+1]));
          if((TOT.head_other%200)===1) dump("head_other_first",{ph:rph<0?"ram":h5(rph),x:h2(x),pred:ringSnap(1)[0]||null,ring:ringSnap(NDUMP===0?1:8)}); } }
      if(rpc===FINE){
        if(rph===FINE8){ T("fine8");
          const pi=(RP-2+RCAP)%RCAP; const ppc=RING[pi*3],pph=RING[pi*3+1];
          let cls;
          if(HOOKSEEN_FINE||MUT==="hookalways") cls=FINE_IN.has(pph)?"via_hook_leg_"+h5(pph):"via_hook_other";
          else if(INTSEQ!==intSeqAtPrev&&INTPC&&INTPC.ph===FINE8) cls="preempt";
          else cls=FINE_IN.has(pph)?"bypass_leg_"+h5(pph):"bypass_other";
          if(cls==="preempt") T("fine8_preempt");
          T("fine8_cls"); bump("fine8_cls",cls.split("_")[0]); bump("fine8_pred",cls+"→"+h4(ppc)+"@"+(pph<0?"ram":h5(pph)));
          HOOKSEEN_FINE=false;
          if(cls.startsWith("bypass")) dump("fine_bypass_"+(cls.includes("_leg_")?"leg":"other"),/* 真旁路才走到这里 */{x:h2(x),pred:{pc:h4(ppc),ph:pph<0?"ram":h5(pph),t:(decOf(pph)||{}).text||null,r:routOf(pph)},ring:ringSnap(14)}); }
        else { T("fine_other"); bump("fine_other_ph",rph<0?"ram":h5(rph)); bump("fine_other_rout",routOf(rph));
          bump("fine_other_x",h2(cpu.x&0xff));
          const pph=RING[((RP-2+RCAP)%RCAP)*3+1]; bump("fine_other_pred_bank",(pph<0?"ram":((pph>>13)+"")));
          if((TOT.fine_other%200)===1) dump("fine_other_first",{ph:rph<0?"ram":h5(rph),ring:ringSnap(8)}); } }
    }
    { const dI=INTSEQ-intSeqAtPrev; if(dI>=2){ T("int_multi_per_edge"); bump("int_multi_per_edge_d",String(dI)); } }
    intSeqAtPrev=INTSEQ;   // v3：本拍内的中断笔数（I13 盯"同一拍多声"，那会打乱 INTPC 一一配对）
    RING[RP*3]=p; RING[RP*3+1]=cpu.physOf(p); RING[RP*3+2]=CUR; RINGX[RP]=cpu.x&0xff;
    RP=(RP+1)%RCAP; if(RFILL<RCAP) RFILL++;
    lastPc=p; lastPh=cpu.physOf(p); SEQ++;
    if(prev) prev(); }; }
function boot(){ m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  ram=m.bus.mem; cpu=m.cpu; boots++;
  lastPc=null; lastPh=-1; RP=0; RFILL=0; SEQ=0; HOOKSEEN_FINE=false; HOOKSEEN_HEAD=false;
  /* v3 勘正：中断计数器**不在这里清零**——TOT.* 跨 boot 累计，清零后 INT_AT_* 只剩最后一段，
     多 boot 带的 I7 就成了"累计 vs 末段"的错比（l12 boots=3／bossinj boots=2 两边恰为零，掩盖过）。*/
  wrap(HEAD8,"head_hook",()=>{HOOKSEEN_HEAD=true;});
  wrap(FINE8,"fine_hook",()=>{HOOKSEEN_FINE=true;});
  if(MUT!=="nointwrap") installIntSeq(); installEdge(); }
const resolveTape=t=>{for(const c of [t,path.join(WS,t),path.join(process.cwd(),t)]) if(fs.existsSync(c)) return path.resolve(c);
  throw new Error("找不到 tape："+t);};
const TAPEP=resolveTape(arg("tape","tapes/tape_play1.json"));
const RESULT={schema:"dd2-p126-head-side-attrib/v1",tape:path.relative(WS,TAPEP),
  srcSha:crypto.createHash("sha256").update(fs.readFileSync(TAPEP)).digest("hex"),
  from:parseInt(arg("from","0"),10),frames:parseInt(arg("frames","6000"),10),mode:arg("mode","passthrough"),mutate:arg("mutate","")||null};
const doc=JSON.parse(fs.readFileSync(TAPEP,"utf8"));
const FR=doc.frames||[],POKES=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes])),RESETS=new Set(doc.resets||[]);
boot();
for(let f=0;f<RESULT.from+RESULT.frames;f++){ if(RESETS.has(f)){ boot(); T("boots"); }
  CUR=f; m.setButtons(1,(f>=RESULT.from&&RESULT.mode==="idle")?0:(FR[f]|0)); m.frame();
  const pk=POKES.has(f)?POKES.get(f):null; if(pk) for(const [a,v] of pk) ram[a]=v; }
RESULT.boots=boots; RESULT.totals=TOT;
RESULT.intr={intSeq:INTSEQ,intAtFine:INT_AT_FINE,intAtFine8:INT_AT_FINE8,intAtFineOther:INT_AT_FINE_OTHER,
  intAtHead:INT_AT_HEAD,intAtHead8:INT_AT_HEAD8,intAtHeadOther:INT_AT_HEAD_OTHER,mutate:MUT||null};
/* 恒等（FAIL 非空＝量具有洞）*/
const ID={};
function via(p){ let s=0; for(const [k,v] of Object.entries(HIST.fine8_cls||{})) if(k.startsWith(p)) s+=v; return s; }
ID.I1_head8_eq_hook=[TOT.head8||0,TOT.head8_hooked||0];
ID.I2_fine8_eq_cls_sum=[TOT.fine8||0,via("via")+via("preempt")+via("bypass")];
ID.I3_fine8_predsum=[TOT.fine8||0,Object.values(HIST.fine8_pred||{}).reduce((a,b)=>a+b,0)];
ID.I4_head_other_routsum=[TOT.head_other||0,Object.values(HIST.head_other_rout||{}).reduce((a,b)=>a+b,0)];
ID.I5_fine_other_routsum=[TOT.fine_other||0,Object.values(HIST.fine_other_rout||{}).reduce((a,b)=>a+b,0)];
/* v2 新牙：抢占假笔配对＋挂钩与真退休对齐。I7 红＝有 preempt 笔配不到"入栈 pc 恰为细判"的中断；
   I8 红＝体首侧分裂不闭合；I9 红＝挂钩笔数≠真退休笔数（细判这条指令被派发了几次＝它退休了几次）。*/
ID.I7_preempt_eq_int_at_fine=[TOT.fine8_preempt||0,MUT==="pairall"?INTSEQ:INT_AT_FINE8];
ID.I10_int_fine_split=[INT_AT_FINE,INT_AT_FINE8+INT_AT_FINE_OTHER];
ID.I11_int_fine_hist=[INT_AT_FINE,Object.values(HIST.int_at_fine_bank||{}).reduce((a,b)=>a+b,0)];
ID.I12_head_preempt_eq_int=[TOT.head8_preempt||0,INT_AT_HEAD8];
ID.I13_int_per_edge_single=[TOT.int_multi_per_edge||0,0];
ID.I8_head8_split=[TOT.head8||0,(TOT.head8_hooked||0)+(TOT.head8_preempt||0)+(TOT.head8_no_hook||0)];
ID.I9_fine_hook_eq_real=[TOT.fine_hook||0,via("via")+via("bypass")];
const FAIL=Object.entries(ID).filter(([,v])=>new Set(v.map(String)).size!==1).map(([k])=>k);
RESULT.identities=ID; RESULT.identities_fail=FAIL;
RESULT.hist={head_other_ph:histSorted("head_other_ph"),head_other_x:histSorted("head_other_x"),
  head_other_rout:histSorted("head_other_rout"),head_other_pred:histSorted("head_other_pred"),
  fine8_cls:histSorted("fine8_cls"),fine8_pred:histSorted("fine8_pred"),
  fine_other_ph:histSorted("fine_other_ph"),fine_other_rout:histSorted("fine_other_rout"),
  fine_other_x:histSorted("fine_other_x"),fine_other_pred_bank:histSorted("fine_other_pred_bank"),
  int_at_fine_bank:histSorted("int_at_fine_bank"),int_at_head_bank:histSorted("int_at_head_bank")};
RESULT.dumps=DUMPS;
const OUTF=arg("out",""); const txt=JSON.stringify(RESULT,null,1);
if(OUTF){ fs.mkdirSync(path.dirname(OUTF),{recursive:true}); fs.writeFileSync(OUTF,txt); }
console.log(JSON.stringify({tape:RESULT.tape,from:RESULT.from,frames:RESULT.frames,mode:RESULT.mode,boots:boots,
  totals:{head8:TOT.head8||0,head8_hooked:TOT.head8_hooked||0,head8_no_hook:TOT.head8_no_hook||0,
    head_other:TOT.head_other||0,fine8:TOT.fine8||0,fine_hook:TOT.fine_hook||0,fine_other:TOT.fine_other||0},
  identities_fail:FAIL,head_other_ph:RESULT.hist.head_other_ph,head_other_rout:RESULT.hist.head_other_rout,
  fine8_cls:RESULT.hist.fine8_cls,fine8_pred:Object.keys(RESULT.hist.fine8_pred).slice(0,12),
  intr:RESULT.intr,
  fine_other_ph:RESULT.hist.fine_other_ph,fine_other_rout:RESULT.hist.fine_other_rout},null,1));
if(DUMPS.length) console.log("DUMPS:",JSON.stringify(DUMPS,null,1).slice(0,3000));
