"use strict";
/* P5b25 参数生命周期分析器（纯离带分析，不跑机器）。输入＝paramleg.js 的 jsonl。
 *   [Q0] 影子重放完整性：按 seq 施加 [W]/[U]/[R]/[PK] 重放三张数组，与每个 [S]/[E] 现场、
 *        每个 [F] 帧末快照逐槽比较 ⇒ 漏一个写手必然在下一个观察点暴露（完备性主证）
 *   [Q1] 分站四路恒等：决策前 $43 bit7=0 ⇔ 闸门 bmi 落空 ⇔ 站内 $4A 掩码写手 ⇔ **站内 $0316 写手**
 *        并分三层：执行（写手跑了）／生效（真清掉一个活参数）／空写（pre 已是 0）
 *   [Q2] 参数三层对拍：A 只由路由现场＋静态腿表预测 ／ B 只由总线写手 ／ C 只由帧末快照净变化
 *   [Q3] 段生命周期：d 从被装载成非零到被清 0 的段——装载站/值/段长/段内内核消费次数/清零站
 *   [Q4] 正格内共存纯度与其它字段区分力（负面证据要显式打出来）
 *   [Q5] 与 dd2-trace/v3 golden 独立通道对拍：帧末 dist ＋ 内核事件流 mev（K/T）
 *   [Q6] 与 P5b8 已发表数对拍（只对全带文件有意义，--p5b8 打开）
 *   [L3]/[L3b] 干预对照：剥 IV 行后逐行比较＋关键计数表＋首个帧末分叉
 * 用法: node tools/paramleg2.js /tmp/p5b25/p_play1.jsonl [--golden tapes/trace_play1_v3.jsonl]
 *       [--p5b8] [--base B.jsonl --iv I.jsonl] */
const fs=require("fs");
const SS=require("./selector_static.js");
const PL=require("./paramleg_static.js");
const CL=require("./bit4a_clear_static.js");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const hex2=(h,i)=>parseInt(h.substr(i*2,2),16);
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const rd=(p)=>fs.readFileSync(p,"utf8").trim().split("\n").filter(Boolean).map(JSON.parse);
const L=(s="")=>console.log(s);
const NSLOT=7;
/* 静态腿表：每个 handler 索引在 init 腿上的参数动作（装载值/清零/自操作） */
const DOC=new Map(PL.SITES.map((s)=>["ph$"+s.ph.toString(16),s]));
const PRED_MODES=new Set(["both","init","tail"]);
const ACT=new Map(); const OUTDOM=[];
for(const s of PL.SITES){ for(const i of s.hidx){
  if(!PRED_MODES.has(s.mode)){ if(!OUTDOM.some((o)=>o.ph===s.ph))
      OUTDOM.push({ph:s.ph,mode:s.mode,routine:s.routine,txt:s.txt,hidx:s.hidx}); continue; }
  const a={ip:s.ph,mn:s.mn,kind:s.src.kind,val:s.src.kind==="CONST"?s.src.val:null,
    pred:s.src.pred,txt:s.txt,routine:s.routine,mode:s.mode};
  if(!ACT.has(i)) ACT.set(i,[]); ACT.get(i).push(a); } }
/* 6502 的读-改-写在总线上是**两条写**（读→把读回的原值假写回去→写终值），
 * 所以「总线写次数」不等于「写站执行次数」。全表 60 条写站里只有 ph$09959 的
 * lsr $0316,X 是 RMW 形态，advL3 带内 434 条总线写＝217 次执行×2，
 * 直接拿总线计数当执行次数会把它翻倍（也翻倍段统计里的折半次数）。
 * 折叠签名（两条必须同时成立，否则不折叠并报「未配对」）：
 *   ① 两条相邻（seq 相差 1）且同站／同槽／同帧／同 pc；
 *   ② 第一条写回的值＝它自己读到的原值（假写），第二条读到的原值与前两条一致。
 * 首版把②写成「第二条的写值＝第一条的原值」，于是 d=0 的对子巧合成对、
 * d≠0 的四次全判「未配对」，看起来像「ph$09959 多执行了 4 次」的假反证。*/
function foldRMW(W){ const list=W.slice().sort((a,b)=>a.s-b.s); const out=[]; let pairs=0,broken=0;
  for(let i=0;i<list.length;i++){ const w=list[i], st=DOC.get(w.ip);
    if(st&&st.rmw){ const b=list[i+1];
      if(b&&b.ip===w.ip&&b.slot===w.slot&&b.f===w.f&&b.pc===w.pc&&b.s===w.s+1&&
         w.v===w.vpre&&b.vpre===w.vpre){ out.push({...w,v:b.v,folded:2}); pairs++; i++; continue; }
      broken++; }
    out.push(w); }
  return {out,pairs,broken}; }
/* 键一律用 hex5 字符串：[W] 事件里的 ip 是 "ph$xxxxx"，首版用数字 ph 做键 ⇒
 * 查表恒为 undefined，衰减尾的自操作全被记成 other，「段内恒值/是否折半」两条统计整片失真。*/
/* 「自有 init 腿」与「共用尾段」的判据下沉在静态层（PL.callersOf／站字段 shared），
 * 分析器只查表。本批踩到的量具坑：这段判据原先在分析器里现算，且写成了
 * SHARED[SS.routineAt(ip)||{}].name —— SHARED 以**例程名**为键、这里却拿**例程对象**去索引，
 * 取到 undefined 直接 TypeError（首版根本没跑过 [Q2]）。*/
const SELF=new Map(PL.SITES.filter((s)=>s.src.kind==="SELF_OP").map((s)=>["ph$"+s.ph.toString(16),s.src.pred]));
const STN=CL.CLEAR_STATIONS.filter((s)=>s.shape==="mask").map((s)=>({tag:s.tag,nm:s.nm,gate:s.gate,
  w4a:s.writer,d316:PL.SITES.filter((x)=>x.routine===s.nm).map((x)=>x.ph)}));
function analyze(pathJson,opts={}){
  const ev=rd(pathJson);
  const F=ev.filter((e)=>e.t==="F"), S=ev.filter((e)=>e.t==="S"), E=ev.filter((e)=>e.t==="E"),
        B=ev.filter((e)=>e.t==="B"), Lv=ev.filter((e)=>e.t==="L"), W=ev.filter((e)=>e.t==="W"),
        U=ev.filter((e)=>e.t==="U"), R=ev.filter((e)=>e.t==="R"), PK=ev.filter((e)=>e.t==="PK"),
        K=ev.filter((e)=>e.t==="K"), A=ev.filter((e)=>e.t==="A"), IV=ev.filter((e)=>e.t==="IV");
  const F0=F[0]; const win=[F0.f,F[F.length-1].f+1];
  L("== P5b25 参数生命周期分析  "+pathJson+"  窗口 f"+win[0]+"-"+F.length+" 帧 ==");
  /* ── [Q0] 影子重放 ───────────────────────────────────────────────────── */
  { const q={}; for(const k of ["316","4a","43"]) q[k]=F[0]["q"+k].slice();
    const base={ "316":0x0316, "4a":0x4a, "43":0x43 };
    let cmp=0, bad=[], seen=new Set();
    /* 量具勘误：重放的初值取自**第一个帧末快照**，于是同一帧里 seq 在该快照之前的 [S]/[E]
     * 现场必须跳过——它们发生在初值之前，比较它们等于拿帧末值去对帧中值。
     * 首版没跳，f3227 报了 6 个假失配（且恰好全在窗口第一帧，一眼可辨是边界不是漏写手）。*/
    const evs=ev.filter((e)=>["W","U","R","PK","S","E","F"].includes(e.t)&&e.s>F[0].s);
    const arr=(e)=>e.t==="W"?"316":(e.t==="U"?"4a":(e.t==="R"?"43":e.arr));
    for(const e of evs){ const a=arr(e);
      if(e.t==="W"||e.t==="U"||e.t==="R"||e.t==="PK"){ q[a][e.slot]=(e.t==="PK"?e.v:e.v); continue; }
      if(e.t==="F"){ for(let i=0;i<NSLOT;i++) for(const k of ["316","4a","43"]){
          const want=e["q"+k][i]; cmp++; if(want!==q[k][i]&&bad.length<8) bad.push({f:e.f,arr:k,slot:i,golden:want,replay:q[k][i]}); }
        continue; }
      for(const k of ["316","4a","43"]){ const want=e["v"+k]; if(want===undefined) continue;
        cmp++; if(want!==q[k][e.slot]&&bad.length<8) bad.push({f:e.f,t:e.t,arr:k,slot:e.slot,seen:want,replay:q[k][e.slot]}); } }
    L("[Q0] 影子重放：比较 "+cmp+" 个(观察点,数组,槽)值，失配 "+bad.length+(bad.length?" "+JSON.stringify(bad.slice(0,4)):"")
      +"  ⇒ 写手普查完备性"+(bad.length?"未闭合":"通过"));
  }
  /* ── [Q1] 分站四路恒等 ───────────────────────────────────────────────── */
  L("[Q1] 分站四路恒等（决策前 b7=0 ⇔ bmi 落空 ⇔ $4A 写手 ⇔ $0316 写手）");
  for(const st of STN){
    const es=E.filter((e)=>e.st===st.tag);
    const bySlot=new Map(); for(const e of es){ const k=e.slot;
      if(!bySlot.has(k)) bySlot.set(k,[]); bySlot.get(k).push(e); }
    let fp=0,fn=0,nGate=0,n316m=0,n4am=0,nOther4a=0,gateN=0,exec316=0,eff316=0,empty316=0,exec4a=0,eff4a=0,empty4a=0,
        multi316=0,multi4a=0,multiGate=0,noGate=0,reach=0,arr=0,ivE=0;
    const win=[];
    for(const [slot,list] of bySlot){ list.sort((a,b)=>a.s-b.s);
      for(let i=0;i<list.length;i++){ const e=list[i];
        const next=(list[i+1]&&list[i+1].f===e.f&&list[i+1].s===e.s+1)?list[i+1].s+1:list[i+1]?list[i+1].s:Infinity;
        /* 量具勘误（本批最阴的一条）：[B] 事件记的是寄存器 x，没有 slot 字段。
         * 首版按 x.slot===slot 过滤 ⇒ 闸门分支**一条也匹配不上**，于是「bmi 落空」退化成
         * 「入口数」，四路恒等打印出 FP=7/FN=0 这种看着像结论的假数。现在按 (x??slot) 取，
         * 并把「闸门分支缺失==入口数」这条不可能的组合显式当成自检反例打出来。*/
        const slotOf=(x)=>(x.slot!==undefined?x.slot:x.x);
        /* 第二处归属勘误：窗口过滤必须**先按站**。[L] 事件是三站共用的流水，
         * 首版只按 (seq 区间,槽) 过滤 ⇒ 邻居站的写手被记进本站的账上，
         * 于是 b7=1 的入口旁边凭空多出「本站写手也跑了」的假事件（play1 每站各 7 次）。*/
        const inW=(x)=>x.st===st.tag&&x.s>e.s&&x.s<next&&slotOf(x)===slot;
        if(e.iv) ivE++;
        const gb=B.filter((x)=>inW(x)&&x.ph==="ph$"+st.gate.toString(16));
        if(gb.length>1) multiGate++; if(gb.length===0) noGate++;
        const w316=Lv.filter((x)=>inW(x)&&x.arr==="316");
        const w4a=Lv.filter((x)=>inW(x)&&x.arr==="4a"&&x.ip==="ph$"+st.w4a.toString(16));
        /* 同一例程里第二条掩码写（c26 的 $55,x 倒计数到期腿 ph$87b9）不是本站 init 写手，
         * 单独记账：P5b24 已证它「执行过但从没关掉过活窗口」，混进四路恒等会污染判据。*/
        const other4a=Lv.filter((x)=>inW(x)&&x.arr==="4a"&&x.ip!=="ph$"+st.w4a.toString(16));
        if(w316.length>1) multi316++; if(w4a.length>1) multi4a++;
        const pred=(e.b7===0), gateFall=(gb.length===1&&gb[0].tkn===0);
        arr++; if(pred) reach++; if(gateFall) gateN++;
        if(pred!==gateFall){ if(pred) fp++; else fn++; }
        if(gateFall){ exec316+=w316.length?1:0; exec4a+=w4a.length?1:0; }
        for(const x of w316){ if(x.pre!==0&&x.post===0) eff316++; else if(x.pre===0&&x.post===0) empty316++; }
        for(const x of w4a){ if(((x.pre>>7)&1)===1&&((x.post>>7)&1)===0) eff4a++; else empty4a++; }
        n316m+=w316.length; n4am+=w4a.length; nOther4a+=other4a.length;
        win.push({f:e.f,slot,pred,gateFall,g:gb.length,w316:w316.length,w4a:w4a.length,
          b7:e.b7,v316:e.v316,tag:st.tag});
      } }
    // 落空==写手（每个方向）
    let miss316=0,miss4a=0,extra316=0,extra4a=0;
    for(const w of win){ if(w.gateFall){ if(!w.w316) miss316++; if(!w.w4a) miss4a++; }
      else { if(w.w316) extra316++; if(w.w4a) extra4a++; } }
    /* $0316 侧的预期由写站的**静态子类**给，不是一律等于落空次数：
     * both＝每次入口都执行（写在位门读点之前或被两条腿共同到达）；init＝只在落空腿上。
     * cs6065 就是前者——把它的 217 次执行当「四路恒等破缺 213」是分析器的错，不是程序的。*/
    const d316modes=[...new Set(st.d316.map((ph)=>((DOC.get("ph$"+ph.toString(16))||{}).mode)||"?"))];
    let want316=null, why316="";
    if(d316modes.length===1&&d316modes[0]==="both"){ want316=arr; why316="both⇒预期＝入口数"; }
    else if(d316modes.length===1&&d316modes[0]==="init"){ want316=gateN; why316="init⇒预期＝落空次数"; }
    else if(d316modes.length===1&&d316modes[0]==="tail"){ want316=arr-gateN; why316="tail⇒预期＝b7=1 入口数"; }
    else { want316=null; why316="子类不单一("+JSON.stringify(d316modes)+")⇒不给单一预期"; }
    L("  · "+st.tag+" 入口="+arr+" 预测到达(b7=0)="+reach+" bmi 落空="+gateN+" "+
      "bit7↔分支差额 FP="+fp+" FN="+fn+"｜$4A 侧 落空↔写手 缺="+miss4a+" 多="+extra4a+
      "｜$0316 侧按落空口径 缺="+miss316+" 多="+extra316+
      "（只有写站属 init 类时这两条该同时为 0）");
    L("      执行层：$0316 写手 "+n316m+" 次、$4A 写手 "+n4am+" 次；一次入口内多写手 $0316="+multi316+" $4A="+multi4a+
      "；同例程第二条掩码写(倒计数腿)="+nOther4a+"；闸门分支缺失="+noGate+" 重复="+multiGate+
      (noGate===arr&&arr>0?"  ⚠ 缺失==入口数＝分析器归属失效（不是程序行为）":""));
    L("      $0316 写站静态子类="+JSON.stringify(d316modes)+" "+why316+" ⇒ 预期执行="+(want316===null?"?":want316)+
      "，实测（指令级 [L]）="+n316m+(want316===null?"":" ⇒ "+(want316===n316m?"相符":"不符 ← 需要解释"))+
      "；该站全带总线写 "+W.filter((x)=>st.d316.map((ph)=>"ph$"+ph.toString(16)).includes(x.ip)).length+" 条"+
        (st.d316.some((ph)=>(DOC.get("ph$"+ph.toString(16))||{}).rmw)?"（该站是 RMW 形态⇒总线数是执行数的两倍，比较一律用 [L]）":""))
    L("      生效层：$0316 真清掉活参数="+eff316+"、空写(pre 已 0)="+empty316+
      "；$4A 真关窗口="+eff4a+"、空掩码写="+empty4a+(ivE?"  [含干预入口 "+ivE+" 次]":""));
  }
  /* ── [Q2] 参数三层对拍：A 路由预测 ／ B 写手实测 ／ C 帧末净变化 ────────
   * 配对一律按**执行流顺序**，不按帧桶（P5b24 勘误③同源：入口在 f、写在 f+1 的跨 VBlank
   * 长链会把一次事件拆成一行 FP 一行 FN）。首版就是按 (帧,槽) 分桶，报了 7 条假 A∖B。
   * A 通道的预测由**站级预测子类**决定（本批的核心修正，见 paramleg_static 的 predMode）：
   *   both＝该 handler 每次被路由都写（写在位门读点之前／两条腿共同到达）；
   *   init＝只有决策前 b7=0（落空腿）才写；tail＝只有 b7=1 才写；
   *   other／nogate＝预测域外（还要表门／倒计数等第三条件，或根本不由扫描环路由），单独记账。
   * 首版把全部 init 腿站一律当「b7=0 才写」，play1 带内因此少预测 646 次——差额恰好全落在
   * 衰减尾 ph$081ce 一个站上，而它写在自己的位门读点之前。*/
  { const Wf=foldRMW(W);
    const isPred=(w)=>!!(w.ip&&DOC.has(w.ip)&&PRED_MODES.has(DOC.get(w.ip).mode));
    const Bit=Wf.out.filter(isPred), Bout=Wf.out.filter((w)=>!isPred(w));
    const Ait=[]; let predSkipMode=0;
    for(const e of S){ const acts=ACT.get(e.l7); if(!acts||!acts.length) continue;
      for(const a of acts){ if(a.mode==="init"&&e.b7!==0){ continue; } if(a.mode==="tail"&&e.b7!==1){ continue; }
        if(a.mode!=="both"&&a.mode!=="init"&&a.mode!=="tail"){ predSkipMode++; continue; }
        Ait.push({slot:e.slot,seq:e.s,f:e.f,ip:"ph$"+a.ip.toString(16),mode:a.mode,
          pre:e.v316,post:a.kind==="CONST"?a.val:(a.pred==="pre>>1"?e.v316>>1:null),kind:a.kind,l7:e.l7}); } }
    const pa={},pb={};
    for(const x of Ait) pa[x.ip]=(pa[x.ip]||0)+1;
    for(const x of Bit) pb[x.ip]=(pb[x.ip]||0)+1;
    const stBad=[]; for(const k of new Set([...Object.keys(pa),...Object.keys(pb)])){
      if((pa[k]||0)!==(pb[k]||0)) stBad.push(k+"[@"+((DOC.get(k)||{}).routine||"?")+"] 预测"+(pa[k]||0)+"/实测"+(pb[k]||0)); }
    const seqBad=[]; const shift={}; let paired=0, vTot=0, vBad=0, preBad=0;
    for(let sl=0;sl<NSLOT;sl++){ const aa=Ait.filter((x)=>x.slot===sl).sort((x,y)=>x.seq-y.seq);
      const bb=Bit.filter((x)=>x.slot===sl).sort((x,y)=>x.seq-y.seq);
      if(aa.length!==bb.length){ seqBad.push("s"+sl+" 预测 "+aa.length+" 条 vs 预测域内实测 "+bb.length+" 条"); continue; }
      for(let i=0;i<aa.length;i++){ paired++;
        if(aa[i].ip!==bb[i].ip){ seqBad.push("s"+sl+" 第 "+i+" 条预测站="+aa[i].ip+"(idx "+aa[i].l7+") 实测="+bb[i].ip); continue; }
        const d=bb[i].f-aa[i].f; shift[d]=(shift[d]||0)+1;
        if(aa[i].pre!==bb[i].vpre) preBad++;
        if(aa[i].post!==null&&aa[i].pre===bb[i].vpre){ vTot++;
          if(aa[i].post!==bb[i].v){ vBad++;
            if(vBad<=6) seqBad.push("s"+sl+" f"+aa[i].f+" "+aa[i].ip+" 预测值="+aa[i].post+" 实测="+bb[i].v+
              "（现场 pre="+aa[i].pre+"，kind="+aa[i].kind+"）"); } } } }
    L("[Q2] 参数三层对拍（执行流序配对）：A 路由预测="+Ait.length+
      "（站级子类 both/init/tail 三档）  B 预测域内实测="+Bit.length+"  B 预测域外="+Bout.length+
      "；总线写原始 "+W.length+" 条，折 RMW 假写 "+Wf.pairs+" 对（未配对="+Wf.broken+"）");
    L("      分站计数恒等（预测↔实测逐站相等）："+(stBad.length?"不破的站 "+stBad.length+" 个 明细 "+JSON.stringify(stBad.slice(0,8)):"全部 "+Object.keys(pb).length+" 站逐站相等"));
    L("      逐槽序列与站身份："+(seqBad.length?"不一致 "+seqBad.length+" 条 明细 "+JSON.stringify(seqBad.slice(0,6)):"全部一致（槽序列与写站身份逐一相同）"));
    L("      配对="+paired+" 条，写手帧 − 路由现场帧 的分布="+JSON.stringify(shift)+
      "（非 0 项＝跨 VBlank 长链，同 P5b9/P5b24 的 RTS 帧归属同源）");
    L("      值可判定项（路由现场 v316 与写手 pre 一致才判）="+vTot+"，预测值失配="+vBad+
      "；现场不一致（同一次入口内先有别的写手改过参数）="+preBad);
    const bd={}; for(const w of Bout){ const stt=w.ip?DOC.get(w.ip):null;
      const k=w.ip?(w.ip+"@"+(w.own||"?")+"["+(stt?("静态子类="+stt.mode+(stt.hidx.length?"":"＋无 handler 索引")):"静态不可判定（间接写 sta (zp),Y）")+"]")
        :"无 ip（间接写，落点由指针决定）";
      bd[k]=(bd[k]||0)+1; }
    L("      B 预测域外分解（逐站给静态理由，不混进恒等）="+JSON.stringify(Object.entries(bd).sort((x,y)=>y[1]-x[1])));
    L("      静态预测域外的站（在册但本批不给预测）="+JSON.stringify(OUTDOM.map((o)=>"ph$"+o.ph.toString(16)+"/"+o.mode+"@"+o.routine)));
    /* 预测域外但有**已证第三条件**的站：借用 P5b23 的 state72 第二道表门补一条预测。
     * 这是独立的一档，不并进上面的分站恒等——表门在当前观测带内恒为 0（32/32），
     * 真正起作用的是落空腿条件，所以这一档只证明「补上第三条件后本站也能算平」，
     * 不证明表门本身有区分力（P5b23 §7 已记它自然带内不可检验）。*/
    const TBL72=0x09ae1;
    for(const o of OUTDOM){ if(!o.hidx||!o.hidx.length) continue; const ip="ph$"+o.ph.toString(16);
      let p=0, legOnly=0; for(const e of S){ if(!o.hidx.includes(e.l7)||e.b7!==0) continue; legOnly++;
        if(o.routine==="state72_table_9a9e"&&SS.P[TBL72+((e.vbf-0x12)&0xff)]!==0) continue; p++; }
      const obsv=Wf.out.filter((w)=>w.ip===ip).length;
      L("      第三条件站补预测："+ip+"@"+o.routine+" 落空腿路由现场="+legOnly+
        "，过第二道表门后预测="+p+"，实测="+obsv+" ⇒ "+(p===obsv?"算平":"不算平（差额 "+(obsv-p)+"）")+"（表门在本带内不构成区分）"); }
    const Cc=new Map(); let prev=F[0].q316.slice();
    for(const f of F.slice(1)){ for(let i=0;i<NSLOT;i++) if(f.q316[i]!==prev[i]) Cc.set(f.f+"#"+i,{from:prev[i],to:f.q316[i]});
      prev=f.q316.slice(); }
    const Bnet=new Map(); for(const w of Wf.out){ const k=w.f+"#"+w.slot;
      if(!Bnet.has(k)) Bnet.set(k,{from:w.vpre,to:w.v}); else Bnet.get(k).to=w.v; }
    let cBad=0; const cDet=[];
    for(const [k,v] of Cc){ const b=Bnet.get(k);
      if(!b||b.from===b.to){ cBad++; if(cDet.length<5) cDet.push(k+" 帧末 "+v.from+"→"+v.to+" 但带内写手净变化="+(b?(b.from+"→"+b.to):"无写手")); } }
    let bNet=0; for(const [k,v] of Bnet) if(v.from!==v.to) bNet++;
    L("      C 帧末净变化="+Cc.size+" 条，其中找不到写手净变化支撑的="+cBad+(cDet.length?" 明细 "+JSON.stringify(cDet):"")
      +"；B 的帧内净变化="+bNet+" 条（差额＝一帧内多次写互相抵消，不是漏写手）");
  }
  /* ── [Q3] 段生命周期 ─────────────────────────────────────────────────── */
  const Wf=foldRMW(W); const Wc=Wf.out;
  L("[Q3] 口径：段生命周期用折叠后的写事件（原始总线 "+W.length+" 条 → "+Wc.length+" 条执行）");
  { const open=new Array(NSLOT).fill(null), segs=[];
    const KbySlotFrame=new Map();
    for(const k of K){ if(k.d===0) continue; const key=k.f+"#"+k.slot;
      KbySlotFrame.set(key,(KbySlotFrame.get(key)||0)+1); }
    /* 段必须从**窗口起点帧末快照**起算：某槽在窗口开始时 d 已经非零（装载发生在窗口之前），
     * 若不播种就永远不开段，它贡献的内核消费会凭空消失——advL3 首版 949 vs [A]1585 的差额
     * 全在这里。播种段标 loader=窗口起点前，和真正观测到的装载站分开计。*/
    for(let sl=0;sl<NSLOT;sl++){ const v0=F[0].q316[sl]; if(v0===0) continue;
      open[sl]={slot:sl,f0:F[0].f,f1:F[0].f,loader:{ip:null,own:"（窗口起点前已装载）",v:v0},curVal:v0,
        decay:0,other:0,same:0,kCons:0,kFrames:0,seeded:1}; }
    for(const w of Wc){ const s=w.slot, cur=open[s];
      if(w.v!==0){ if(!cur){ open[s]={slot:s,f0:w.f,f1:w.f,loader:w,curVal:w.v,decay:0,other:0,same:0,
          kCons:0,kFrames:0}; }
        else { if(w.v===cur.curVal) cur.same++;
            else if(SELF.get(w.ip)) cur.decay++; else cur.other++;
          cur.curVal=w.v; cur.f1=w.f; cur.last=w; } }
      else if(cur){ open[s]=null; cur.fEnd=w.f; cur.closer=w; segs.push(cur); } }
    for(let sl=0;sl<NSLOT;sl++){ const cur=open[sl]; if(!cur) continue;
      cur.fEnd=F[F.length-1].f; cur.unclosed=1; segs.push(cur); }
    const loadD={},closeD={};
    for(const s of segs){ const lk=(s.loader.ip?("ph$"+s.loader.ip.slice(3)):"（窗口起点前）")+":"+(s.loader.own||"?")+"→"+s.loader.v.toString(16);
      const ck=s.unclosed?"（窗口末仍未清零）":("ph$"+(s.closer.ip||"?").slice(3)+":"+(s.closer.own||"?"));
      loadD[lk]=(loadD[lk]||0)+1; closeD[ck]=(closeD[ck]||0)+1; }
    let segK=0, segKz=0, constSeg=0, decaySeg=0;
    for(const s of segs){ let c=0; for(let f=s.f0;f<=(s.fEnd||s.f1);f++){ const n=KbySlotFrame.get(f+"#"+s.slot);
        if(n){ c+=n; } } s.kCons=c; segK+=c; if(!c) segKz++; if(s.other===0&&s.decay===0) constSeg++; if(s.decay) decaySeg++; }
    L("[Q3] 段生命周期：共 "+segs.length+" 个非零 d 段（含窗口起点播种 "+segs.filter((s)=>s.seeded).length+
      " 段、窗口末未闭合 "+segs.filter((s)=>s.unclosed).length+" 段）；段内恒值(只被同值重写)="+constSeg+
      "；段内出现过自操作折半="+decaySeg+"；段内零内核消费="+segKz+
      "；段内核消费合计="+segK+" 对照 [A] 四臂="+A.length+(segK===A.length?" ⇒ 逐臂对齐":""));
    /* 零内核消费段单独列明细：这是「参数有效但从未被运动内核消费」的**自然带**样本，
     * 与 §9 的写手冻结干预（ivP1/ivP5）同一条命题，一个是自然发生、一个是人为造出来的。
     * 段内路由次数与路由到的 handler 索引一并列出，用来区分「根本没被路由」与
     * 「被路由进了不含运动尾的 handler」——两者的领域含义不同。*/
    const Ssf=new Map(); for(const e of S){ const k=e.f+"#"+e.slot; const g=Ssf.get(k)||{n:0,l7:new Set()};
      g.n++; g.l7.add(e.l7); Ssf.set(k,g); }
    const zSegs=segs.filter((x)=>!x.kCons); let zRoute=0;
    for(const sg of zSegs){ let n=0; const idx=new Set();
      for(let f=sg.f0;f<=(sg.fEnd||sg.f1);f++){ const g=Ssf.get(f+"#"+sg.slot); if(g){ n+=g.n; for(const q of g.l7) idx.add(q); } }
      if(n) zRoute++;
      if(zSegs.length<=8||zRoute<=6) L("      · 零消费段 s"+sg.slot+" d="+(sg.curVal||sg.loader.v).toString(16)+
        " f"+sg.f0+"-"+(sg.fEnd||sg.f1)+"（"+((sg.fEnd||sg.f1)-sg.f0)+"帧）装载="+(sg.loader.ip?("ph$"+sg.loader.ip.slice(3)):"窗口起点前")+
        "/"+(sg.loader.own||"?")+" 清零="+(sg.unclosed?"窗口末未闭合":("ph$"+(sg.closer.ip||"?").slice(3)+"/"+(sg.closer.own||"?")))+
        " 段内路由="+n+" 次 路由到的 idx="+JSON.stringify([...idx].sort((a,b)=>a-b))); }
    L("      零内核消费段共 "+zSegs.length+" 个，其中「段内确实被路由过（但那次路由没进含运动尾的 handler）」="+zRoute+
      " 个，「段内一次都没被路由」="+(zSegs.length-zRoute)+" 个");
    L("      装载站分布="+JSON.stringify(Object.entries(loadD).sort((a,b)=>b[1]-a[1])));
    L("      清零站分布="+JSON.stringify(Object.entries(closeD).sort((a,b)=>b[1]-a[1])));
    L("      段长分布(帧)="+JSON.stringify(segs.map((s)=>(s.fEnd||s.f1)-s.f0).sort((a,b)=>a-b).reduce((a,b)=>{a[b]=(a[b]||0)+1;return a;},{})));
    L("      带内写手站计数(折叠后)="+JSON.stringify(Wc.reduce((a,w)=>{const k="ph$"+(w.ip||"?").slice(3)+":"+(w.own||"?");a[k]=(a[k]||0)+1;return a;},{})));
    L("      内核消费：入口 [K]="+K.length+" 早退(d=0)="+(K.length-A.length)+" 四臂 [A]="+A.length);
    return {segs,W,K,A}; }
}
function analyze2(pathJson,goldenPath,doP5b8){
  const ev=rd(pathJson); const Wfold=foldRMW(ev.filter((e)=>e.t==="W")).out;
  const F=ev.filter((e)=>e.t==="F"), S=ev.filter((e)=>e.t==="S"),
        E=ev.filter((e)=>e.t==="E"), W=ev.filter((e)=>e.t==="W"), K=ev.filter((e)=>e.t==="K"),
        A=ev.filter((e)=>e.t==="A"), Lv=ev.filter((e)=>e.t==="L"), B=ev.filter((e)=>e.t==="B");
  /* [Q4] 正格内共存纯度＋字段区分力（负面证据）
     * 共存判据允许 ±1 帧：写手帧 − 路由现场帧 的分布由 [Q2] 直接量到（play1 是 856/13），
     * 非 0 项是跨 VBlank 长链（P5b9/P5b24 的 RTS 帧归属同源），不是规则失配。
     * 首版只认同帧，把 13 条长链读成「正格里有 13 个不共存样本」，
     * 又拿这 13 条当负样本去比字段取值集合，等于用归属噪声评区分力。*/
  L("[Q4] 正格内共存纯度：以「路由现场 l7∈静态有参数动作的索引集 ∧ 站级子类允许」为格子，看该帧该槽（含 ±1 帧）是否真的出现 $0316 写");
  { const Wf=new Set(Wfold.map((w)=>w.f+"#"+w.slot));
    const hitAt=(f,sl)=>(Wf.has(f+"#"+sl)?0:(Wf.has((f+1)+"#"+sl)?1:(Wf.has((f-1)+"#"+sl)?-1:null)));
    const cells={}; let posN=0,posHit=0,posMiss=0,lagN=0; const byMode={};
    for(const e of S){ const acts=(ACT.get(e.l7)||[]).filter((a)=>!(a.mode==="init"&&e.b7!==0)&&!(a.mode==="tail"&&e.b7!==1));
      if(!acts.length) continue;
      const h=hitAt(e.f,e.slot); const hit=h!==null; if(h) lagN++;
      posN++; if(hit) posHit++; else posMiss++;
      const mk=acts[0].mode+(hit?"/命中":"/未命中"); byMode[mk]=(byMode[mk]||0)+1;
      const kk="idx="+e.l7+" 命中="+(hit?1:0); cells[kk]=(cells[kk]||0)+1; }
    L("      正格样本（按站级子类分档，共存判据含 ±1 帧归属容差）="+posN+" 共存="+posHit+
      "（其中延后/提前一帧="+lagN+"）不共存="+posMiss+" 分档="+JSON.stringify(byMode));
    L("      逐 idx 命中="+JSON.stringify(Object.entries(cells).filter(([k])=>/^idx=/.test(k)).sort((a,b)=>Number(a[0].slice(4))-Number(b[0].slice(4))).slice(0,14)));
    const Sf=new Set(S.map((e)=>e.f+"#"+e.slot));
    const orph=Wfold.reduce((a,w)=>{ const h=hitAt(w.f,w.slot); if(h===null&&!(Sf.has(w.f+"#"+w.slot)))
      a[(w.own||"?")]=(a[(w.own||"?")]||0)+1; return a; },{});
    L("      带内 $0316 写手里 ±1 帧内也没有路由现场的（别的派发家族／开机填充／预测域外站）="+JSON.stringify(orph));
    const fields=["v3c","v55","vc7","v6c","vbf","v30f","v041e","v369","v4a"];
    const g1=[],g0=[];
    for(const e of S){ const acts=(ACT.get(e.l7)||[]).filter((a)=>!(a.mode==="init"&&e.b7!==0)&&!(a.mode==="tail"&&e.b7!==1));
      if(!acts.length) continue;
      (hitAt(e.f,e.slot)!==null?g1:g0).push(e); }
    L("      字段区分力（正格内 共存 vs 不共存）："+fields.map((k)=>{
      if(!g0.length) return k+"=负样本为 0 ⇒ 无从比较";
      const s1=new Set(g1.map((e)=>e[k])), s0=new Set(g0.map((e)=>e[k]));
      const diff=[...new Set([...s1].concat([...s0]))].filter((v)=>s1.has(v)!==s0.has(v));
      return k+"="+(g0.length<10?"样本过小("+(g0.length<1?0:g0.length)+"<10) 不评区分力"
        :(diff.length?"有区分力("+diff.length+")":"集合恒等(零区分力)")); }).join("  "));
    L("      （口径同 P5b24 勘误⑨：空组/极小组一律不得报「有区分力」；负样本组数="+g0.length+"）");
  }
  /* [Q5] 与 dd2-trace/v3 golden 独立通道对拍
     * K/T 一律按**执行流顺序**配，不按帧桶：mev 里一条 K(d≠0) 的两条坐标写回可能落在
     * 下一帧（跨 VBlank 长链，P5b9 的 RTS 帧归属同源）。首版按帧桶配，把 29 条
     * 「golden 记在 f、本机记在 f∓1」读成不一致，还差点把它当成数值失配。
     * T→K 的归属：沿 mev 顺序给该槽「最近一条还没配满两条轴」的 K，跨帧不丢。*/
  if(goldenPath){ const rows=rd(goldenPath);
    let n=0,bad=[];
    for(const f of F){ const g=rows[f.f]; if(!g) continue;
      for(let i=0;i<NSLOT;i++){ n++; const want=hex2(g.dist,i);
        if(want!==f.q316[i]&&bad.length<6) bad.push("f"+f.f+" s"+i+" golden="+want+" 快照="+f.q316[i]); } }
    L("[Q5] v3 golden 帧末 dist 对拍：比较 "+n+" 个(帧,槽)，失配 "+bad.length+(bad.length?" "+JSON.stringify(bad):""));
    /* ── golden mev → 每槽有序事件流 ───────────────────────────── */
    const gK=Array.from({length:NSLOT},()=>[]), gT=Array.from({length:NSLOT},()=>[]);
    const fLo=F[0].f, fHi=F[F.length-1].f;
    /* golden 文件是全带的，本机采集只开了一个窗口：先把 golden 也裁到同一窗口，
     * 否则「golden 条数多」是采集范围差，不是行为差（首版就是这么读出 446 vs 400 的）。*/
    /* pend 必须**跨帧保留**：一条 K 的两条坐标写回可能落在下一帧（跨 VBlank），
     * 每帧新建 pend 会把这 46 条 T 判成孤儿并当成额外一条 K，凭空造出「golden 比本机多」。*/
    const pend={};
    for(const g of rows){ if(!g.mev||g.f<fLo||g.f>fHi) continue;
      for(const p of g.mev.split(";").filter(Boolean)){
        let m=p.match(/^K(\d+):([0-9a-f]{2})([0-9a-f]{2})$/);
        if(m){ const sl=+m[1]; const e={f:g.f,th:parseInt(m[2],16),d:parseInt(m[3],16),t:0};
          gK[sl].push(e); pend[sl]=e; continue; }
        m=p.match(/^T(\d+):([XYZ][+-]):([0-9a-f]{2})([0-9a-f]{2}):(-?\d+)$/);
        if(m){ const sl=+m[1], th=parseInt(m[3],16), d=parseInt(m[4],16), dl=parseInt(m[5],10);
          const host=pend[sl]; if(host&&host.t<2&&(host.th&0x3f)===(th&0x3f)&&host.d===d) host.t++;
          else gK[sl].push({f:g.f,th,d,t:1,orphan:1});
          gT[sl].push({f:g.f,th,d,dl,arm:m[2]}); continue; }
        L("      ⚠ mev 出现未识别的段（量具需要扩展）："+p); } }
    const mK=Array.from({length:NSLOT},()=>[]), mA=Array.from({length:NSLOT},()=>[]);
    for(const k of K) if(k.f>=F[0].f&&k.f<F[F.length-1].f+1) mK[k.slot].push(k);
    for(const a of A) if(a.f>=F[0].f&&a.f<F[F.length-1].f+1) mA[a.slot].push(a);
    const dk={},da={}; let kTot=0,kBad=0,aTot=0,aBad=0,armAxes={},orphanK=0;
    for(let sl=0;sl<NSLOT;sl++){
      const gg=gK[sl].filter((x)=>x.f>=F[0].f&&x.f<=F[F.length-1].f), mm=mK[sl];
      if(gg.length!==mm.length){ dk["s"+sl]="条数 golden="+gg.length+" 本机="+mm.length; continue; }
      for(let i=0;i<gg.length;i++){ kTot++; const df=gg[i].f-mm[i].f; dk[df]=(dk[df]||0)+1;
        if((gg[i].th&0x3f)!==(mm[i].th&0x3f)||gg[i].d!==mm[i].d){ kBad++;
          if(kBad<=5) dk["s"+sl+"#"+i]="golden θ="+gg[i].th.toString(16)+" d="+gg[i].d+" 本机 θ="+mm[i].th.toString(16)+" d="+mm[i].d; }
        armAxes[gg[i].t]=(armAxes[gg[i].t]||0)+1; if(gg[i].orphan) orphanK++;
      }
      const gaA=mA[sl], ga=gT[sl]; const gArm=[]; /* 从 gT 复原臂序列 */
      if(ga.length%2) da["s"+sl+"#轴奇数"]="golden 轴写="+ga.length;
      { let i2=0; while(i2<ga.length){ const e=ga[i2]; let t=1;
          if(ga[i2+1]&&ga[i2+1].d===e.d&&(ga[i2+1].th&0x3f)===(e.th&0x3f)&&ga[i2+1].arm!==e.arm){ t=2; i2++; }
          i2++; gArm.push({f:e.f,th:e.th,d:e.d,t}); } }
      if(gArm.length!==gaA.length){ da["s"+sl]="臂数 golden="+gArm.length+" 本机 [A]="+gaA.length; continue; }
      for(let i=0;i<gArm.length;i++){ aTot++; const df=gArm[i].f-gaA[i].f; da[df]=(da[df]||0)+1;
        if((gArm[i].th&0x3f)!==(gaA[i].th&0x3f)||gArm[i].d!==gaA[i].d){ aBad++;
          if(aBad<=5) da["s"+sl+"#"+i]="golden θ="+gArm[i].th.toString(16)+" d="+gArm[i].d+
            " 本机 "+(gaA[i]?("θ="+gaA[i].th.toString(16)+" d="+gaA[i].d):("第 "+i+" 条不存在（本机臂数="+gaA.length+"）")); } } }
    const gtAll=gT.reduce((a,x)=>a+x.length,0);
    /* 量具勘误：`"前文"+x+JSON.stringify(..) ? " 明细 " : ""` 里 + 比 ?: 绑得紧，
     * 整个前文成了条件（恒真），print 出来只剩尾巴——差点把「golden 与本机逐条对齐」
     * 这条主证读成空行。条件必须整体加括号。*/
    const detOf=(o)=>{ const d=Object.entries(o).filter(([k])=>/^[s#]/.test(k));
      return d.length?" 明细 "+JSON.stringify(d.slice(0,6)):""; };
    const distOf=(o)=>JSON.stringify(Object.entries(o).filter(([k])=>!/^[s#]/.test(k)).map(([k,v])=>k+"帧:"+v));
    L("      golden K 多重集对拍（执行流序）：比较 "+kTot+" 条，θ+d 失配="+kBad+
      "，帧归属差分布="+distOf(dk)+detOf(dk));
    L("      golden 每条 K 带走的坐标轴数分布="+JSON.stringify(armAxes)+"（2＝X/Y 两轴齐全，0＝d=0 早退；"+
      "配不上 K 的孤儿 T="+orphanK+"）");
    L("      臂级（四臂 [A]）多重集对拍：比较 "+aTot+" 条，θ+d 失配="+aBad+
      "，帧归属差分布="+distOf(da)+detOf(da)+
      "；golden T 轴写事件总数="+gtAll+"（臂数×2）");
  }
  /* [Q6] P5b8 已发表数对拍 */
  if(doP5b8){ const P5B8W=879;
    /* 勘误⑫：站点键有两套写法——采集器/静态表给「不补零」的 ph$81ce，P5b8 已发表表用
     * 「五位补零」的 ph$081ce。直接 join 会让两边各说各话，18 个站同时报「本批=0」和
     * 「表里没有」，凭空造出 37 站假失配。对拍前两侧一律规范成五位补零；
     * 无 ip 的间接写不是地址，单独进一个非地址桶，不参与地址比较。*/
    const KEY=(ip)=>(typeof ip==="string"&&/^ph\$[0-9a-f]+$/.test(ip))
      ?("ph$"+parseInt(ip.slice(3),16).toString(16).padStart(5,"0"))
      :"（无 ip＝间接写，落点由指针决定）";
    const cs={};
    for(const w of W){ const k=KEY(w.ip); cs[k]=(cs[k]||0)+1; }
    const PUB={"ph$081ce":724,"ph$08204":69,"ph$08c94":13,"ph$08674":12,"ph$0826e":10,"ph$08774":7,
      "ph$08749":6,"ph$08d9d":5,"ph$087ce":4,"ph$08e5a":4,"ph$086e0":3,"ph$08726":3,"ph$08703":3,
      "ph$086bb":3,"ph$08812":3,"ph$083b9":1,"ph$083db":1,"ph$09250":1};
    L("[Q6] 与 P5b8 全带表对拍（本文件必须也是全带 --win 0-6000）：本文件 [W]="+W.length+" 已发表=879（+间接站 7 次开机填充）");
    let diff=0; for(const k of new Set([...Object.keys(PUB),...Object.keys(cs)])){
      const a=cs[KEY(k)]||0,b=PUB[k]; if(a!==b){ diff++; L("      · "+k+" 本批="+a+" P5b8="+(b===undefined?"（表里没有）":b)); } }
    const sum=Object.values(cs).reduce((x,y)=>x+y,0);
    L("      计数不一致的站="+diff+"（0＝两批写手普查逐站同数）；本批逐站合计="+sum+" 已发表="+P5B8W+(sum===P5B8W?" ⇒ 相符":" ⇒ 不符"));
  }
}
function l3(basePath,ivPath){
  /* 剥掉的东西分两类，别混：
   * ① IV 行／s／ic／lap 是采集器自身的时间戳与计数器（IV 行占一个 seq，会把之后的 seq 整体推一格）；
   * ② 被干预那条事件上的 iv:1 标记——它只是「这一条被动过手」的记号，值本身没变时不构成状态差。
   * 假手术（--or 0）首版虚报 1 行差异，查出来正是这条 iv:1。两类都剥完，假手术才该是 0。*/
  const strip=(p)=>{ const e=rd(p); const nIv=e.filter((x)=>x.t==="IV").length;
    const nMark=e.filter((x)=>x.iv).length;
    return {rows:e.filter((x)=>x.t!=="IV").map((x)=>{const o={...x}; delete o.s; delete o.ic; delete o.lap; delete o.iv; return JSON.stringify(o);}),
      nIv,nMark}; };
  const A=strip(basePath), B=strip(ivPath); const a=A.rows, b=B.rows;
  let first=-1, n=0;
  for(let i=0;i<Math.max(a.length,b.length);i++){ if(a[i]!==b[i]){ if(first<0){ first=i; } n++; } }
  const stat=(p)=>{ const e=rd(p); const c=(t)=>e.filter((x)=>x.t===t).length;
    const eff=e.filter((x)=>x.t==="L"&&x.arr==="316"&&x.pre!==0&&x.post===0).length;
    const kf=e.filter((x)=>x.t==="K"&&x.d!==0).length;
    const ivc=e.filter((x)=>x.t==="IV"); const chan={};
    for(const x of ivc) chan[x.chan||"?"]=(chan[x.chan||"?"]||0)+1;
    const fold=foldRMW(e.filter((x)=>x.t==="W"));
    return "[S]"+c("S")+" [E]"+c("E")+" [B]"+c("B")+" [L]"+c("L")+" [W]"+c("W")+"(执行 "+fold.out.length+
      ") [U]"+c("U")+" [R]"+c("R")+" [K]"+c("K")+"(d>0 "+kf+") [A]"+c("A")+" 真清参数="+eff+
      (ivc.length?"  IV="+ivc.length+" "+JSON.stringify(chan):""); };
  /* 单变量口径只到「首个帧末分叉恰在被干预槽」为止：同帧其它六槽必须逐字节相同。
   * 其后的计数差含合法级联（参数留着会改变后续状态），不作因果结论。*/
  const fa=(()=>{ const e=rd(basePath).filter((x)=>x.t==="F"), g=rd(ivPath).filter((x)=>x.t==="F");
    const m=new Map(g.map((x)=>[x.f,x]));
    for(const f of e){ const h=m.get(f.f); if(!h) continue;
      const diff=[]; for(let i=0;i<NSLOT;i++) if(f.q316[i]!==h.q316[i]) diff.push({slot:i,base:f.q316[i],iv:h.q316[i]});
      if(diff.length) return {f:f.f,diff,other4a:f.q4a.filter((v,i)=>v!==h.q4a[i]).length,
        other43:f.q43.filter((v,i)=>v!==h.q43[i]).length}; }
    return null; })();
  let nF=0; { const e=rd(basePath).filter((x)=>x.t==="F"), g=rd(ivPath).filter((x)=>x.t==="F");
    const m=new Map(g.map((x)=>[x.f,x]));
    for(const f of e){ const h=m.get(f.f); if(!h) continue;
      if(f.q316.some((v,i)=>v!==h.q316[i])) nF++; } }
  L("[L3] 干预对照  base="+basePath+"  iv="+ivPath);
  L("      剥 IV 行／seq／ic／lap／iv 标记后整带逐行差异="+n+" 行（假手术应为 0）；首个差异行号="+(first<0?"无":first)+
    "；注入行 base="+A.nIv+"/iv="+B.nIv+"，被标记事件 base="+A.nMark+"/iv="+B.nMark);
  if(first>=0){ const d=(a[first]||"").slice(0,220), e2=(b[first]||"").slice(0,220);
    if(d!==e2) L("      首个差异行 base="+d+"\n                   iv   ="+e2); }
  L("      base "+stat(basePath));
  L("      iv   "+stat(ivPath));
  L("      帧末分叉帧数="+nF+"；首个帧末分叉="+(fa?("f"+fa.f+" 分叉槽="+JSON.stringify(fa.diff)+
    "（同帧 $4A 差异 "+fa.other4a+" 槽、$43 差异 "+fa.other43+" 槽）"):"整带无帧末分叉"));
  L("      读数口径：干预的因果结论只取「该次事件翻转」＋「首个帧末分叉恰在被干预槽且同帧其它六槽相同」；"+
    "其后计数＝合法级联（参数留在身上会改后续状态），不据此下结论");
}
const main=arg(null,null);
if(argv.includes("--base")&&argv.includes("--iv")){ l3(arg("--base"),arg("--iv")); }
else { const p=main||argv[0]; analyze(p); analyze2(p,arg("--golden",null),argv.includes("--p5b8")); }
