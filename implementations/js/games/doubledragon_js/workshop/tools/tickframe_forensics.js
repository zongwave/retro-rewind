"use strict";
/* P5b50 同一次逻辑 tick 在各观测站的帧归属（取证批，零规则落地）
 * ─────────────────────────────────────────────────────────────────────────────
 * 要回答的（P5b49 §9 开放项 1＝C5b 那个「帧间隔直方差一个事件」）：
 *   P5b10 发表 链进入帧数 787、帧间隔 {1:111,2:562,3:111,402:2}（挂 ph$0800e）；
 *   P5b49 发表 净 entry(ph$08000 剔 rti) 787、帧间隔 {1:110,2:564,3:110,402:2}（挂 pc=$8000）。
 *   两者事件数同为 787、Δ$04A5 逐字相同，只有帧间隔不同 ⇒ 差的不是节律，是**帧归属口径**。
 *
 * 同一次运行、同一个帧计数器、同一个 cpu.onEnd 通道里记六个站＋每帧结束落点：
 *   tb    = ph$1fc43（log$fc43）bank7 跳板头 `lda $bfff`
 *   tbjsr = ph$1fc4c（log$fc4c）跳板体内 `jsr $8000`
 *   jmp   = ph$08000（log$8000）跳表 `jmp $800e` 的到站（rti 复入出现在这一站）
 *   entry = ph$0800e（log$800e）链入口 `jsr $a073` 的到站（P5b10 的址）
 *   scan  = ph$08058（log$8058）扫描环体首指令
 *   pf34  = ph$1fc34（log$fc34）另一条跳板 `jsr $8003`——**反向对照**：它若混进本链，
 *           配对恒等与状态机会立刻失配（本批不假设它为零）
 *
 * 帧归属机理（本批要证的对象，不是假设）：
 *   onEnd 的 cpu.pc＝下一条待执行的指令；frame() 也在指令边界返回 ⇒ 帧 f 的最后一个边界把 pc
 *   停在 P，则「pc 变成 P」记在 f，P 上的指令在 f+1 执行。⇒ 同一次 tick 里位于 P 之前的站到 f，
 *   位于 P 之后的站到 f+1。
 *   跳板体（$fc43 lda $bfff / $fc46 pha / $fc47 lda #2 / $fc49 jsr $ff2d / $fc4c jsr $8000 /
 *   $fc4f jmp $fc2f）与 $ff2d 换体例程都在 tb 与 entry 之间，都可能被帧边界从中间切断。
 *
 * 证据结构（不用静态地址区间猜「间隙」，改用**执行序状态机**）：
 *   每个 tick 开一个窗口：tb 事件开窗 → tbjsr → jmp → entry 事件关窗。
 *   帧结束时若窗口开着，就记一笔「落点＋相位」（相位 0＝jsr $8000 尚未执行；
 *   1＝在 jsr $ff2d 的子树里；2＝jsr $8000 已执行、jmp $800e 尚未执行）。于是
 *     Σ(entry.f − tb.f) ＝ 开窗期间的帧结束笔数            （逐 tick 的每道边界恰计一次）
 *     Σ(entry.f − jmp.f) ＝ 相位 2 的帧结束笔数             （$8000 只有一条指令边界）
 *   两条恒等（C4a）＋相位⇒落点的闭集检验（C4b：相位 0 的落点必须是跳板体内那四个指令边界
 *   之一；相位 2 必须恰是 $8000；相位 1 的闭集只有 $fc49 自身那条边界——帧边界就坐在刚记完
 *   站点的这条边界上，栈深相同；$ff2d 的子树栈更深，走异栈深登记支路）。
 *   C4b 只在**有同栈深正样本**的带上判：带 0 开窗落点 12 笔全异栈深 ⇒ 判空降 OBS。
 *
 * 刻意不宣称：跨批对拍只在带 0 做（P5b10/P5b49 只发表了那条带）；不证 frame() 的 break 条件与
 *   真机 PPU/NMI 时序一致（那是本核 boards/dd2/machine.js 的口径）；不给任何站做派发／时机结论；
 *   不命名 R-MOVE-2；不接 Game::tick()；golden／idiom／契约／通道／trace 采集器一字不动。
 *
 * 用法: node tools/tickframe_forensics.js [--band 0..3] [--dump-pin] [--json /tmp/p5b50.jsonl]
 *   变异开关（只给电池用；每条都必须真的接线，未接线＝假证人）：
 *   --mv-badbyte    站点表首字节改成与 ROM 不符（启动即抛）
 *   --mv-badlog     tb 的 logical 址换成镜像址 $bc43（站点静默零事件＝本批首轮真踩过的坑）
 *   --mv-tbfall     entry/jmp 直方口径全按 tb 算（造跨批对拍失配）
 *   --mv-boundoff   不记帧结束落点（覆盖判据必须变红，相位判据无判可下→OBS）
 *   --mv-dropscan   丢掉 scan 站事件（造 scan≥entry 失配）
 *   --mv-dropentry  每 64 条丢一条 entry 事件（造配对恒等与两条恒等失配）
 *   --mv-rtonly     rti 复入不再剔除（造净口径失配）
 *   --mv-noends2    丢相位 2 的帧结束笔（专门拆 jmp 那条恒等）
 *   --mv-stopshift  落点整体前移一帧（造相位⇒落点闭区间失配）
 *   --mv-pcfree     摘掉相位⇒落点的闭区间/排除检验〔摘判据〕
 *   --mv-nocross    跳过跨批对拍〔摘判据〕*/
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2), arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const MV=(n)=>argv.includes(n);
const ANYMV=argv.some((a)=>a.startsWith("--mv-"));
const BANDS=[["tape_play1",6000,3227],["tape_long",6000,0],["tape_advance_p1",12000,0],["tape_bot9",12000,0]];
const BANDNAMES=["xcheck","main","adv","bot"];
const bi=parseInt(arg("--band","0"),10);
if(!(bi>=0&&bi<BANDS.length)) throw new Error("--band 需 0.."+(BANDS.length-1));
const [TAPE,N,S0]=BANDS[bi], BAND=BANDNAMES[bi];
const KEY=TAPE+"|"+N+(S0?"|w"+S0:"");
const inWin=(f)=>f>=S0&&f<N;
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu;
const prg=require("./rom_image.js").readRom([]).subarray(16);
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+n.toString(16).padStart(4,"0");
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
const srt=(o)=>JSON.stringify(Object.keys(o).sort((a,b)=>Number(a)-Number(b)||(a<b?-1:1)).reduce((k,v)=>{k[v]=o[v];return k;},{}));
const sum=(a)=>a.reduce((x,y)=>x+y,0);
/* ── 站点表 [tag, logical pc, ph（防同名异体）, opcode, 助记符] ─────────────────────
 * log 址口径与 tools/tickwriters_ledger.js 的 SCHED 同源：$C000 窗 phys=0x10000+log。 */
const STA=[["tb",0xfc43,0x1fc43,0xad,"lda"],["tbff2d",0xfc49,0x1fc49,0x20,"jsr"],
  ["tbjsr",0xfc4c,0x1fc4c,0x20,"jsr"],
  ["jmp",0x8000,0x08000,0x4c,"jmp"],["entry",0x800e,0x0800e,0x20,"jsr"],
  ["scan",0x8058,0x08058,0xa0,"ldy"],["pf34",0xfc34,0x1fc34,0xad,"lda"]];
if(MV("--mv-badbyte")) STA[0][3]^=0xff;
if(MV("--mv-badlog")) STA[0][1]=0xbc43;
for(const s of STA){ const [tag,log,ph,op,mn]=s;
  if(prg[ph]===undefined) throw new Error("站点不在 ROM 镜像内 "+hex5(ph));
  if(prg[ph]!==op) throw new Error("站点首字节自检失败 "+tag+"@"+hex5(ph)+" 期望 "+op.toString(16)
    +" 实为 "+prg[ph].toString(16)+"（挂点表与 ROM 漂移）");
  const d=SS.dec(ph); if(!d||d.mn.toLowerCase()!==mn) throw new Error("站点助记符自检失败 "+tag
    +"@"+hex5(ph)+" 期望 "+mn+" 实为 "+(d&&d.mn)+"（"+(d&&d.text)+"）"); }
const STA_BY_PC=new Map(STA.map((s)=>[s[1],s]));
/* 相位⇒落点：相位＝这条 tick 上最后一个站点。同一栈深（sp 与最后站点相同）⇒ 一定坐在链上
 * 某条指令边界，此时期望落点是闭集；栈更深⇒在子调用（jsr $ff2d 的子树）或被中断服务程序抢占，
 * 那本子树不受本批静态阅读定界，只登记不判（$ff2d 的慢路径会 jmp 到 $eb50/$eb6e/$eb9b）。 */
/* 相位 p 的闭集＝同栈深落点允许的指令边界。每条指令边界都是 frame() 能停下的地方，
 * 所以「落点恰在记这个相位的站点自身那条边界上」是合法且必然的一种（帧边界就坐在
 * 我们刚看到的那条边界上，栈深与站点记录相同）：$ff2d 子树本身栈更深，走异栈深登记支路。
 * 带 3 实测 f5050 落 ph$1fc49/同栈深 一笔，首版把它误判成违例＝闭集漏了站点自身。 */
const PH_EXP={tb:{pcs:[0xfc43,0xfc46,0xfc47,0xfc49],lo:0x1fc43,hi:0x1fc4b,nm:"跳板体"},
  tbff2d:{pcs:[0xfc49],lo:0x1fc49,hi:0x1fc49,nm:"$fc49 边界或 jsr $ff2d 子树"},
  tbjsr:{pcs:[0xfc4c],lo:0x1fc4c,hi:0x1fc4c,nm:"jsr $8000 之前"},
  jmp:{pcs:[0x8000],lo:0x8000,hi:0x8002,nm:"jmp $800e 之前"}};
const PHASES=["tb","tbff2d","tbjsr","jmp"];
const PH_STATION={tb:0xfc43,tbff2d:0xfc49,tbjsr:0xfc4c,jmp:0x8000};   // 记这个相位的站点自身边界
const phExp=(k,pc,ph)=>{ const e=PH_EXP[k]; return e.pcs.indexOf(pc)>=0&&ph>=e.lo&&ph<=e.hi; };
const chainAddr=(pc)=>(pc>=0x8000&&pc<=0x800e)||(pc>=0xfc43&&pc<=0xfc51);
/* ── 采样：站点事件 + 执行序状态机 ──────────────────────────────────────────────── */
let frame=0, seq=0, entrySeq=0, stationMiss=0;
const EV=[], STOP=[], TICK=[];
let prevEndPh=null, prevEndPc=null;
let open=null;
const stray={tbff2d:0,tbjsr:0,jmp:0,entry:0,nestedTb:0,dupJmp:0,rtiNoWin:0};
const rtiDup={};   // 逐站 rti 复入计数
const rawRti={};   // 纯计数站（scan/pf34）上的 rti 复入
let lastClosedTag="";   // 上一个关窗站点（entry 复入发生在关窗之后，属合法）
const strayEv=[];   // 每条杂散留现场＋前后各 3 条事件，供人工定案
const oe=cpu.onEnd;
cpu.onEnd=()=>{
  const pc=cpu.pc, ph=cpu.physOf(pc);
  const s=STA_BY_PC.get(pc);
  if(s){ if(ph===s[2]){
      const tag=s[0];
      if(tag==="entry") entrySeq++;   // dropentry 的节拍按 entry 自己的序号算：
                                      // 首版用全局 seq ⇒ 903 条里只丢 2 条且都在窗外＝计数侧没牙
      const drop=(tag==="scan"&&MV("--mv-dropscan"))
        ||(tag==="entry"&&MV("--mv-dropentry")&&(entrySeq%64===0));
      if(!drop){ const e={t:tag,f:frame,seq:seq++,a4:m[0x04a5],sp:cpu.sp,
          prevPh:prevEndPh,prevPc:prevEndPc};
        /* 来路指令是 rti ⇒ 中断恰好取在本指令边界、服务程序返回后又把同一次到站算一遍。
         * 这是每个站点都会发生的通用现象（实测在 tbff2d/tbjsr/jmp 三站都出现），
         * 不是 $8000 独有；净事件必须按站剔除复入后再比。 */
        e.rti=prevEndPh===null?0:(/^rti$/i.test((SS.dec(prevEndPh)||{}).mn||"")?1:0);
        EV.push(e);
        /* 状态机（与事件投递同一顺序，摘事件时状态机跟着摘——变异只改世界，不单独改判据） */
        const MACH=(tag==="tb"||tag==="tbff2d"||tag==="tbjsr"||tag==="jmp"||tag==="entry");
        if(e.rti&&MACH){ /* 复入落在哪个站都可能：窗口开着＝本 tick 的复入；
                    * 站点是 entry＝复入发生在刚关窗之后（合法，另计）；其余＝真杂散 */
          if(open) bump(rtiDup,tag);
          else if(tag==="entry"&&lastClosedTag==="entry") bump(rtiDup,"entry(关窗后)");
          else{ stray.rtiNoWin++; strayEv.push({why:"rtiNoWin/"+tag,e,ctx:EV.slice(-4).slice(0,3)}); } }
        else if(tag==="tb"){ if(open) stray.nestedTb++;
          open={tbF:frame,tbSeq:e.seq,jmpF:null,ends:[],last:"tb",sp:e.sp}; }
        else if(tag==="tbff2d"){ if(open&&open.last==="tb"){ open.last="tbff2d"; open.sp=e.sp; }
          else{ stray.tbff2d++; strayEv.push({why:"tbff2d",e,ctx:EV.slice(-4).slice(0,3)}); } }
        else if(tag==="tbjsr"){ if(open&&open.last==="tbff2d"){ open.last="tbjsr"; open.sp=e.sp; }
          else{ stray.tbjsr++; strayEv.push({why:"tbjsr",e,ctx:EV.slice(-4).slice(0,3)}); } }
        else if(tag==="jmp"){ if(open&&open.jmpF===null){ open.jmpF=frame; open.last="jmp"; open.sp=e.sp; }
          else if(open){ stray.dupJmp++; strayEv.push({why:"dupJmp",e,ctx:EV.slice(-4).slice(0,3)}); }
          else{ stray.jmp++; strayEv.push({why:"jmp",e,ctx:EV.slice(-4).slice(0,3)}); } }
        else if(tag==="scan"||tag==="pf34"){ if(e.rti) bump(rawRti,tag); }
        else if(tag==="entry"){ lastClosedTag="entry"; if(open){ TICK.push({tbF:open.tbF,jmpF:open.jmpF,entF:frame,
              d:frame-open.tbF,dj:open.jmpF===null?null:frame-open.jmpF,ends:open.ends});
            open=null; } else stray.entry++; } } }
    else stationMiss++; }   // logical 址撞上但 phys 不同＝同名异体（bank6 拷贝），只记账不判红
  prevEndPc=pc; prevEndPh=ph;
  if(oe) oe();
};
/* ── 主循环：每帧结束落点 + 开窗期间的帧结束笔 ──────────────────────────────────── */
const pending=()=>((cpu.pendingNmi?1:0)<<1)|(cpu.pendingIrq?1:0);
let lastLand=null;
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk){ for(const kv of pk) m[kv[0]]=kv[1]; }
  ours.frame();
  if(MV("--mv-boundoff")) continue;
  const pc=cpu.pc, ph=cpu.physOf(pc);
  const d=SS.dec(ph); const host=SS.routineAt(ph);
  let L={pc,ph,mn:d?d.mn:"?",host:host?host.name:"(未证 spans)",pend:pending()};
  if(MV("--mv-stopshift")&&lastLand) L=Object.assign({},L,{pc:lastLand.pc,ph:lastLand.ph,mn:lastLand.mn});
  lastLand={pc:L.pc,ph:L.ph,mn:L.mn};
  STOP[f]=L;
  if(open){ const phase=open.last;
    if(!(MV("--mv-noends2")&&phase==="jmp"))
      open.ends.push({f,pc:L.pc,ph:L.ph,mn:L.mn,pend:L.pend,phase,sp:cpu.sp,spRef:open.sp}); } }
if(open) stray.entry++;   // 带尾未关窗（截断）：计入 stray，不允许静默
/* ── 序列与直方 ─────────────────────────────────────────────────────────────────── */
const byTag=(t)=>EV.filter((e)=>e.t===t);
const netTag=(t)=>byTag(t).filter((e)=>!e.rti);
const inW=(a)=>a.filter((e)=>inWin(e.f));
const histOf=(arr)=>{ const g={},d={}; let n=0;
  for(let i=0;i<arr.length;i++){ if(i>0){ bump(g,arr[i].f-arr[i-1].f); bump(d,(arr[i].a4-arr[i-1].a4)&0xff); } n++; }
  return {n,g,d}; };
const tbs=netTag("tb"), ents=netTag("entry"), jmps=netTag("jmp");
/* P5b10 已发表窗口（只用于带 0）：取样窗口 lo 必须与本工具 S0 相同；帧范围另作第二口径 */
const P10=path.join(W,"evidence/p5b10_frame_gate_and_scan_gate.md");
let PUB=null,PUBRNG=null,pub10=null;
if(fs.existsSync(P10)){ const t=fs.readFileSync(P10,"utf8");
  const lo=parseInt((t.match(/取样窗口 \*\*f(\d+)/)||[])[1],10);
  const rng=t.match(/帧范围 (\d+)\.\.(\d+)/);
  const g=(t.match(/相邻进入的帧间隔 \| `\{([^`]*)\}`/)||[])[1]||"";
  const n=parseInt((t.match(/链进入帧数 \| \*\*(\d+)\*\*/)||[])[1],10);
  if(Number.isFinite(lo)) PUB=lo;
  if(rng) PUBRNG={lo:parseInt(rng[1],10),hi:parseInt(rng[2],10)};
  if(Number.isFinite(n)&&g) pub10={n,g:JSON.parse("{"+g.replace(/(\d+):/g,'"$1":')+"}")}; }
const inRng=(a)=>PUBRNG?a.filter((e)=>e.f>=PUBRNG.lo&&e.f<=PUBRNG.hi):[];
/* Δ$04A5：净序列（剔 rti）相邻增量；rti 复入对它前面那条净事件的增量必须为 0 */
const net=jmps.filter((e)=>!e.rti);
net.forEach((e,i)=>{ e.dNet=i>0?((e.a4-net[i-1].a4)&0xff):null; });
const jmpAll=byTag("jmp");
jmpAll.forEach((e,i)=>{ let p=null; for(let k=i-1;k>=0;k--){ if(!jmpAll[k].rti){ p=jmpAll[k]; break; } }
  e.dNetPrev=p===null?null:((e.a4-p.a4)&0xff); });
const rttiAll=byTag("jmp").filter((e)=>e.rti);
const rtiNonZero=rttiAll.filter((e)=>e.dNetPrev!==0);
const netZeroWin=net.filter((e)=>inWin(e.f)&&e.dNet===0);
const netZeroOut=net.filter((e)=>!inWin(e.f)&&e.dNet===0);
const netZeroAll=net.filter((e)=>e.dNet===0);
const nzRange=netZeroAll.length===0?"(无)"
  :(netZeroAll[0].f+".."+netZeroAll[netZeroAll.length-1].f);
/* jmp 来路归属 */
const jmpFrom={}; for(const e of jmpAll) if(inWin(e.f))
  bump(jmpFrom,(e.prevPh===null?"(首条)":hex5(e.prevPh))+(e.rti?"/rti":"/"));
/* 两条恒等 + 相位⇒落点检验 */
const ENDS=[]; for(const t of TICK) for(const x of t.ends) ENDS.push(x);
const ends2=ENDS.filter((x)=>x.phase==="jmp");
const sumD=sum(TICK.map((t)=>t.d)), sumDj=sum(TICK.map((t)=>t.dj||0));
const dHist={}; for(const t of TICK) bump(dHist,t.d);
const badD=TICK.filter((t)=>t.d<0);
const endsNoTick=ENDS.filter((x)=>false);   // 结构上每笔 ends 必属某 tick；保留为口径说明
/* 同栈深＝一定在链上：落点必须是该相位的闭集边界。异栈深＝在 $ff2d 子树或被中断抢占，
 * 只登记（并有一条独立证人：链址上的落点必须同时同栈深，否则相位机与现场不符）。 */
const phaseBad=[],deepReg={},chainButDeep=[];
let sameSp=0,sameSpAtStation=0;
for(const x of ENDS){ const sameSp_=(x.sp===x.spRef);
  if(sameSp_){ sameSp++; if(x.pc===PH_STATION[x.phase]) sameSpAtStation++;
    if(!phExp(x.phase,x.pc,x.ph))
    phaseBad.push(x.f+":"+hex4(x.pc)+"/"+hex5(x.ph)+"/"+x.mn+"@"+PH_EXP[x.phase].nm); }
  else{ bump(deepReg,x.phase+" "+hex4(x.pc)+" "+x.mn);
    if(chainAddr(x.pc)) chainButDeep.push(x.f+":"+hex4(x.pc)+"/"+hex5(x.ph)); } }
if(MV("--mv-pcfree")){ phaseBad.length=0; chainButDeep.length=0; }
/* 落点分类账 */
const cls={}; let stopCover=0;
for(let f=0;f<N;f++){ const st=STOP[f]; if(!st) continue; stopCover++;
  const k=(st.pc>=0xfc43&&st.pc<=0xfc4c)
    ?("跳板体 "+hex4(st.pc)+" "+st.mn)
    :((st.pc>=0xff2d&&st.pc<=0xff84)
      ?("$ff2d 换体区 "+hex4(st.pc)+" "+st.mn)
      :((st.pc>=0x8000&&st.pc<=0x800d)
        ?("跳表内 "+hex4(st.pc)+" "+st.mn):(st.host||"(未证 spans)")));
  if(inWin(f)) bump(cls,k); }
const endsCls={}; for(const x of ENDS) bump(endsCls,PH_EXP[x.phase].nm+" "+hex4(x.pc)+" "+x.mn
  +(x.sp===x.spRef?"/同栈深":"/异栈深"));
/* 直方 */
const H={};
H.tb=histOf(inW(tbs)); H.jmpAll=histOf(inW(jmpAll));
H.jmpNet=histOf(inW(net)); H.entry=histOf(inW(ents)); H.scan=histOf(inW(byTag("scan")));
const HR={entryR:histOf(inRng(ents)),tbR:histOf(inRng(tbs)),jmpNetR:histOf(inRng(net))};
/* 窗内**原始**计数（不剔 rti）——P5b49 的 schedWin 就是这个口径 */
const RAWWIN={tb:inW(byTag("tb")).length,jmp:inW(byTag("jmp")).length,
  scan:inW(byTag("scan")).length,entry:inW(byTag("entry")).length};
if(MV("--mv-tbfall")){ const t=inW(tbs); H.jmpNet=histOf(t); H.entry=histOf(t); }
if(MV("--mv-rtonly")){ H.jmpNet=histOf(inW(jmpAll)); }
/* ── 跨批已发表读数 ───────────────────────────────────────────────────────────────── */
const P49P=path.join(W,"evidence/p5b49_pins.json");
const same=(a,b)=>!!a&&!!b&&JSON.stringify(a)===JSON.stringify(b);
let pub49net=null,pub49tb=null,pub49entry=null,p49win=null;
if(fs.existsSync(P49P)){ const p=JSON.parse(fs.readFileSync(P49P,"utf8"))[KEY];
  if(p){ const parse=(s)=>{ const mm=/^(\d+)\/(\{[^}]*\})\/(\{[^}]*\})$/.exec(s);
      return mm?{n:+mm[1],g:JSON.parse(mm[2]),d:JSON.parse(mm[3])}:null; };
    pub49net=parse(p.entryNet);
    const grab=(re)=>{ const mt=re.exec(p.pubc||""); return mt?{n:+mt[1],g:JSON.parse(mt[2])}:null; };
    pub49tb=grab(/\btb:(\d+)\/(\{[^}]*\})\/\{[^}]*\}/);
    pub49entry=grab(/\bentry:(\d+)\/(\{[^}]*\})\/\{[^}]*\}/);
    try{ p49win=JSON.parse(p.schedWin||"{}"); }catch(e){ p49win=null; } } }
/* ── 判据 ─────────────────────────────────────────────────────────────────────────── */
const A=[]; const chk=(id,ok,msg,empty)=>{ A.push({id,ok:empty?null:!!ok,msg,empty:!!empty}); };
const CHAIN=["tb","tbff2d","tbjsr","jmp","entry","scan"];
chk("C0 站点自检（首字节＋助记符）＋链上五站都活着（各自全带>0；同名异体只记账）",
  CHAIN.every((t)=>byTag(t).length>0),
  STA.map((s)=>s[0]+"@"+hex5(s[2])+"/log"+hex4(s[1])+")."+(byTag(s[0]).length)).join(" ")
  +"｜log 撞而 phys 不撞（bank6 等同名拷贝，只记账）="+stationMiss
  +"｜窗内 "+STA.map((s)=>s[0]+":"+inW(byTag(s[0])).length).join(" ")
  +"｜pf34 反向对照（另一条跳板 jsr $8003）全带="+byTag("pf34").length
  +(MV("--mv-badlog")?"〔tb log 换成镜像址 $bc43〕":""));
chk("C1 窗口口径一致（P5b10 取样窗口 lo＝本工具 S0；链三站在两窗内读数相同）",
  PUB===S0&&HR.entryR.n===H.entry.n&&HR.tbR.n===H.tb.n&&HR.jmpNetR.n===H.jmpNet.n,
  "取样窗口 lo="+(PUB===null?"未解析到":PUB)+" vs S0="+S0
  +"｜帧范围="+(PUBRNG?PUBRNG.lo+".."+PUBRNG.hi:"未解析到")
  +"｜两窗计数 entry "+H.entry.n+"/"+HR.entryR.n+" tb "+H.tb.n+"/"+HR.tbR.n
  +" jmpNet "+H.jmpNet.n+"/"+HR.jmpNetR.n,MV("--mv-nocross")||bi!==0||PUB===null||PUBRNG===null);
chk("C2 执行序配对恒等：一个 tb 开一个窗、恰一个 entry 关窗；杂散事件 0",
  stray.tbff2d===0&&stray.tbjsr===0&&stray.jmp===0&&stray.entry===0
  &&stray.nestedTb===0&&stray.dupJmp===0
  &&TICK.length===tbs.length&&TICK.length===ents.length
  &&netTag("tbff2d").length===tbs.length&&netTag("tbjsr").length===tbs.length
  &&jmps.length===tbs.length,
  "净事件 tb="+tbs.length+" tbff2d="+netTag("tbff2d").length+" tbjsr="+netTag("tbjsr").length
  +" jmp="+jmps.length+" entry="+ents.length+" 关窗="+TICK.length
  +"（跳板体直线段＋一次调用一次返回⇒五站逐笔相等）"
  +"｜逐站 rti 复入="+srt(rtiDup)+" 全带复入合计="+sum(Object.values(rtiDup))
  +"｜杂散：tbff2d="+stray.tbff2d+" tbjsr="+stray.tbjsr+" jmp(无窗)="+stray.jmp
  +" entry(无窗/带尾)="+stray.entry
  +" 嵌套 tb="+stray.nestedTb+" 同窗第二个非 rti jmp="+stray.dupJmp
  +" rti 无窗可复入="+stray.rtiNoWin
  +(MV("--mv-dropentry")?"〔每 64 条丢一条 entry〕":""));
chk("C3 rti 复入对它前面那条净事件的 Δ$04A5 恒为 0",
  rtiNonZero.length===0,
  "rti 复入(jmp 站)="+rttiAll.length+"（Δ$04A5≠0 违例="+rtiNonZero.length+"）逐站="+srt(rtiDup)
  +"｜jmp 来路账(窗内)="+srt(jmpFrom)+(MV("--mv-rtonly")?"〔rti 不再剔除〕":""),false);
/* 「净序列窗内 Δ=0 为 0」是带 0 的窗口事实，不是普适命题：首版把它挂在 C3 上，
 * 带 1..3（窗口＝整带）全部红。四条带的读数都是 114 笔且都落在已发表取样窗口之前
 * ⇒ 这是开机/标题前缀里那条不推进 tick 的到站路径（P5b49 开放项），与窗口起点无关。 */
chk("C3b 带内 Δ$04A5=0 的相邻 jmp 净对全部落在已发表取样窗口之前（f<PUB）",
  PUB!==null&&netZeroAll.every((e)=>e.f<PUB),
  "Δ$04A5=0 相邻对="+netZeroAll.length+" 笔 帧号范围="+nzRange
  +"｜f>="+PUB+" 的有 "+netZeroAll.filter((e)=>e.f>=PUB).length+" 笔"
  +"｜窗内="+netZeroWin.length+" 窗外="+netZeroOut.length+" 窗口="+S0+".."+N
  +"（＝P5b49 开放项「第二条到站路径」：本批只钉位置，不解释它是什么）"
  +(MV("--mv-nocross")?"〔跨批读数摘〕":""),
  PUB===null||MV("--mv-nocross"));
chk("C4a 帧归属恒等：Σ(entry.f−tb.f)＝开窗期间帧结束笔数；Σ(entry.f−jmp.f)＝相位 jmp 笔数",
  endsNoTick.length===0&&sumD===ENDS.length&&sumDj===ends2.length&&badD.length===0,
  "tick="+TICK.length+" Σd="+sumD+" 开窗期帧结束="+ENDS.length+"（差="+(sumD-ENDS.length)+"）"
  +"｜Σdj="+sumDj+" 相位 jmp 笔数="+ends2.length+"（差="+(sumDj-ends2.length)+"）"
  +"｜d 直方="+srt(dHist)+" d<0 的 tick="+badD.length
  +"｜相位计数="+srt(ENDS.reduce((o,x)=>{bump(o,x.phase);return o;},{}))
  +(MV("--mv-boundoff")?"〔落点不记＝证人通道摘除，无判可下〕":"")
  +(MV("--mv-noends2")?"〔丢相位 jmp 笔〕":""),
  MV("--mv-boundoff")||TICK.length===0);
/* 闭集这条腿只在**有同栈深正样本**时才判：带 0 的开窗落点 12 笔全部异栈深（都在
 * jsr $ff2d 的子树里或被中断抢占），该腿在带 0 无判可下 ⇒ 判空降 OBS，不记 PASS。 */
chk("C4b 相位⇒落点闭集：同栈深落点必在该相位的指令边界闭集内；异栈深只登记（另独立查链址）",
  phaseBad.length===0&&chainButDeep.length===0,
  "同栈深落点="+sameSp+"（其中恰在站点自身边界="+sameSpAtStation+"）"
  +"｜不在该相位闭集="+phaseBad.length+(phaseBad.length?" ★"+JSON.stringify(phaseBad.slice(0,4)):"")
  +"｜异栈深（子调用／中断抢占，只登记）="+sum(Object.values(deepReg))
  +"；其中落点在链址上（相位机与现场不符）="+chainButDeep.length
  +(chainButDeep.length?" ★"+JSON.stringify(chainButDeep.slice(0,4)):"")
  +"｜落点分类="+srt(endsCls)
  +(sameSp===0?"〔本带无同栈深正样本＝该腿未被激活，判空〕":"")
  +(MV("--mv-stopshift")?"〔落点前移一帧〕":"")
  +(MV("--mv-pcfree")?"〔相位⇒落点检验摘〕":""),
  sameSp===0);
chk("C5a 四套直方各自复现已发表读数（差＝观测站位置，不是节律；只在带 0 的已发表窗口口径下可比）",
  same(H.entry.g,pub10&&pub10.g)&&H.entry.n===pub10.n
  &&same(H.jmpNet.g,pub49net&&pub49net.g)&&H.jmpNet.n===pub49net.n&&same(H.jmpNet.d,pub49net&&pub49net.d)
  &&same(H.tb.g,pub49tb&&pub49tb.g)&&H.tb.n===pub49tb.n
  &&same(H.jmpAll.g,pub49entry&&pub49entry.g)&&H.jmpAll.n===pub49entry.n,
  /* schedWin 那条腿原来也挂在 C5a 的布尔式里：与 C5b 重复，害得一次 dropscan 同时点亮两条、
   * 归因变糊。现在 C5a 只管直方，计数对照全交给 C5b（消息行照打，基线判据字节不变）。 */
  "entry n/g="+H.entry.n+"/"+srt(H.entry.g)+" vs P5b10 "+(pub10?pub10.n+"/"+srt(pub10.g):"无")
  +"｜jmp 净="+H.jmpNet.n+"/"+srt(H.jmpNet.g)+"/"+srt(H.jmpNet.d)+" vs P5b49 entryNet "
    +(pub49net?pub49net.n+"/"+srt(pub49net.g)+"/"+srt(pub49net.d):"无")
  +"｜tb="+H.tb.n+"/"+srt(H.tb.g)+" vs P5b49 pubc.tb "+(pub49tb?pub49tb.n+"/"+srt(pub49tb.g):"无")
  +"｜jmp 全(含 rti)="+H.jmpAll.n+"/"+srt(H.jmpAll.g)+" vs P5b49 pubc.entry "
    +(pub49entry?pub49entry.n+"/"+srt(pub49entry.g):"无")
  +(MV("--mv-nocross")?"〔摘〕":MV("--mv-tbfall")?"〔直方全按 tb〕":MV("--mv-rtonly")?"〔rti 不剔〕":""),
  bi!==0||MV("--mv-nocross")||!pub10||!pub49net||!pub49tb||!pub49entry);
/* 站点**原始**计数（不剔 rti）与 P5b49 已发表的 schedWin 同径，四带都可比 ⇒ 带 1..3
 * 不再只是「跨批读数 OBS」：这条腿在每条带上都真判。 */
chk("C5b 窗内站点原始计数复现 P5b49 schedWin（tb/jmp/scan 均 raw，不剔 rti）",
  !!p49win&&p49win.tb===RAWWIN.tb&&p49win.entry===RAWWIN.jmp&&p49win.scan===RAWWIN.scan,
  "窗内 raw tb/jmp/scan="+RAWWIN.tb+"/"+RAWWIN.jmp+"/"+RAWWIN.scan
  +" vs schedWin "+(p49win?p49win.tb+"/"+p49win.entry+"/"+p49win.scan:"无")
  +"（窗内 entry raw="+RAWWIN.entry+"）"
  +(MV("--mv-nocross")?"〔摘〕":""),
  !p49win||MV("--mv-nocross"));
chk("C6 落点账覆盖每一帧（含窗内分类账非空）",
  stopCover===N&&Object.keys(cls).length>0&&sum(Object.values(cls))===N-S0,
  "落点覆盖="+stopCover+"/"+N+" 窗内帧数="+(N-S0)+" 窗内分类计数和="+sum(Object.values(cls))
  +" 分类数="+Object.keys(cls).length
  +"｜前 8 类="+srt(Object.keys(cls).slice(0,8).reduce((o,k)=>{o[k]=cls[k];return o;},{})));
chk("C7 scan 站不少于链入口（P5b10：787/787 到达扫描环；多出＝同一次 tick 内再次进入，只登记不解释）",
  H.scan.n>=H.entry.n&&netTag("scan").length>=netTag("entry").length,
  "窗内 entry="+H.entry.n+" scan="+H.scan.n+"｜全带净 entry="+netTag("entry").length
  +" scan="+netTag("scan").length
  +"（raw entry="+byTag("entry").length+" scan="+byTag("scan").length
  +"：raw 不同径＝entry 站上的 rti 复入多算一次，故全带这条腿用净事件）");
/* ── 输出 ─────────────────────────────────────────────────────────────────────────── */
const JF=arg("--json","");
if(JF) fs.writeFileSync(JF, EV.map((e)=>JSON.stringify(e)).join("\n")+"\n");
console.log("== P5b50 tick 帧归属 ["+BAND+"] "+KEY+" 窗口="+S0+".."+N
  +(PUBRNG?" PUB帧范围="+PUBRNG.lo+".."+PUBRNG.hi:""));
console.log("  站点计数 全带="+STA.map((s)=>s[0]+":"+byTag(s[0]).length).join(" ")
  +" 窗内="+STA.map((s)=>s[0]+":"+inW(byTag(s[0])).length).join(" ")
  +" 同名异体记账="+stationMiss);
console.log("  帧间隔直方 tb="+srt(H.tb.g)+"｜jmpAll="+srt(H.jmpAll.g)+"｜jmpNet="+srt(H.jmpNet.g)
  +"｜entry="+srt(H.entry.g)+"｜scan="+srt(H.scan.g));
console.log("  Δ$04A5 tb="+srt(H.tb.d)+" jmpNet="+srt(H.jmpNet.d)+" entry="+srt(H.entry.d));
console.log("  状态机 tick="+TICK.length+" 杂散 ff2d/jsr/jmp/entry="+stray.tbff2d+"/"+stray.tbjsr+"/"+stray.jmp+"/"+stray.entry
  +" 嵌套="+stray.nestedTb+" rti 无窗="+stray.rtiNoWin+" 逐站复入="+srt(rtiDup)
  +" 计数站(scan/pf34)复入="+srt(rawRti)
  +" d直方="+srt(dHist)+" d<0="+badD.length);
console.log("  恒等 Σd="+sumD+" vs 开窗期帧结束="+ENDS.length+"｜Σdj="+sumDj+" vs 相位 jmp="+ends2.length
  +" 相位计数="+srt(ENDS.reduce((o,x)=>{bump(o,x.phase);return o;},{}))
  +" 同栈深违例="+phaseBad.length+" 异栈深登记="+sum(Object.values(deepReg))+" 链址异栈深="+chainButDeep.length);
console.log("  杂散现场（前 3 条）="+JSON.stringify(strayEv.slice(0,3)));
console.log("  开窗期落点分类="+srt(endsCls));
console.log("  分歧样本 d>1 的 tick="+JSON.stringify(TICK.filter((t)=>t.d>1).slice(0,8).map((t)=>t.tbF+"→"+t.entF)));
console.log("  落点覆盖="+stopCover+"/"+N+" 窗内分类数="+Object.keys(cls).length);
console.log("  窗内落点分类前 8="+srt(Object.keys(cls).slice(0,8).reduce((o,k)=>{o[k]=cls[k];return o;},{})));
for(const a of A){ const tag=a.ok===null?"OBS":(a.ok?"PASS":"FAIL");
  console.log("  ["+tag+"] "+a.id+" — "+a.msg); }
const nf=A.filter((a)=>a.ok===false).length, no=A.filter((a)=>a.ok===null).length;
console.log("  总计 PASS="+(A.length-nf-no)+" FAIL="+nf+" OBS="+no);
if(!ANYMV){ const PINF=path.join(W,"evidence/p5b50_pins.json");
  const PINS=fs.existsSync(PINF)?JSON.parse(fs.readFileSync(PINF,"utf8")):{};
  const got={countsFull:STA.map((s)=>s[0]+":"+byTag(s[0]).length).join(" "),
    countsWin:STA.map((s)=>s[0]+":"+inW(byTag(s[0])).length).join(" "),stationMiss,
    hTb:H.tb.n+"/"+srt(H.tb.g)+"/"+srt(H.tb.d),
    hJmpAll:H.jmpAll.n+"/"+srt(H.jmpAll.g),
    hJmpNet:H.jmpNet.n+"/"+srt(H.jmpNet.g)+"/"+srt(H.jmpNet.d),
    hEntry:H.entry.n+"/"+srt(H.entry.g)+"/"+srt(H.entry.d),
    hScan:H.scan.n+"/"+srt(H.scan.g),
    ticks:TICK.length,sumD,ends:ENDS.length,sumDj,ends2:ends2.length,
    dHist:srt(dHist),badD:badD.length,
    phase:srt(ENDS.reduce((o,x)=>{bump(o,x.phase);return o;},{})),
    phaseBad:phaseBad.length,deepReg:srt(deepReg),chainButDeep:chainButDeep.length,
    strayEv:JSON.stringify(strayEv.slice(0,3)),
    endsCls:srt(endsCls),stray:stray,rti:rttiAll.map((e)=>e.f+":"+hex5(e.prevPh)),rtiDup:srt(rtiDup),rawRti:srt(rawRti),
    rtiNonZero:rtiNonZero.length,netZeroWin:netZeroWin.length,netZeroOut:netZeroOut.length,
    nzAll:netZeroAll.length,nzRange,nzFrom:srt(netZeroAll.map((e)=>e.f).reduce((o,f)=>{bump(o,Math.floor(f/1000));return o;},{})),
    rawWin:RAWWIN,sameSp,sameSpAtStation,
    jmpFrom:srt(jmpFrom),stopCover,clsN:Object.keys(cls).length,
    topCls:srt(Object.keys(cls).slice(0,8).reduce((o,k)=>{o[k]=cls[k];return o;},{}))};
  if(!PINS[KEY]){ if(argv.includes("--dump-pin")) fs.writeFileSync("/tmp/p5b50_pin_"+BAND+".json",JSON.stringify(got,null,1));
    console.log("  〔钉值未录〕"+KEY); }
  else{ const want=PINS[KEY], diffs=[];
    for(const k of Object.keys(got)) if(JSON.stringify(got[k])!==JSON.stringify(want[k])) diffs.push(k);
    console.log("  钉值对拍 差异="+diffs.length+(diffs.length?" ★"+diffs.join(","):"")); } }
process.exit(nf?1:0);
