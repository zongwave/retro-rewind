"use strict";
/* P5c15 add18 · 长带 io 读数普查：add17 那个"三条规则并列"到底被什么撑住
 *    带长由 --frames 决定（默认 12,000 帧＝越过两盘输入分岔帧 2604，并覆盖 tape_advL4 全部 12 次 poke）。
 *    标题不许超过样本：带长占该盘多长由读数里那行现算，短带不许自称整盘普查。
 * ────────────────────────────────────────────────────────────────────────────────
 * add17 说"本带鉴别不了 io 读回值是哪条规则给的"，但它整带只有 8 次读，全在 $4000..$4005，
 * 读回值全是 $40。留下的问题是：**那不是程序一共只有这么多 io 读，而是那条通道（14,212 个点全是
 * 同族代码路径）恰好只路过这一段。**
 * 长带回放里 CPU 每帧都要摸 PPU／手柄口——那些址上的读回值要还能被"上一条事务值"或"地址高字节"
 * 解释，这条规则才站得住；解释不了，就说明它只管
 * "没有设备应答的那段窗口"，写进通道必须写成**带条件**的规则，不是一条万能公式。
 *
 * 本件不判定、不进闸门表、不碰通道：拿参照机（真 ROM，解释执行＝总线逐次可见）跑输入带，
 * 把 io 带 [$2000,$4017] 里每一次读聚一条：址、实际读回值、上一条事务（写也算，值取调用**之后**
 * 的 dataBus——与 G19／add14 同一口径）、址的高/低字节、当时 PC。规则吻合全部由这张聚合表算；
 * "哪些址是设备在应答"不硬编码清单，由读数自己长出来（actual≠上一条事务值的那些址）。
 * 一次跑**多盘**带（--tape a,b）：一盘带的读数可以被那盘的运气撑住。
 *
 * ★两盘不许只是"两个文件名"：30 帧自测时两盘读数一模一样——因为这两盘带的输入在第 2604 帧之前
 *   逐字节相同，短带里第二盘等于把第一盘又跑了一遍。所以"多盘覆盖"本件自己判：
 *   (a) 两盘输入必须在带内真的分岔（现读两盘 frames/pokes 求首个差异帧，N 必须越过它）；
 *   (b) 两盘的 io 事件流（逐帧 次数＋(址,值) 滚动哈希）必须在带内真的不同。
 *   任一不成立 ⇒ 本件 FAIL，短带不许冒充多盘覆盖。
 * ★记账与帧数解耦：第一版把每条读数塞进一个数组。两点标定它的代价（同一台机、/usr/bin/time -v）：
 *   66MB@1 帧 → 122MB@1200 帧 ＝ 约 0.07KB/条，外推到 12,000 帧两盘约 760 万条 ⇒ 常驻约 0.6GB
 *   （这是外推值，不是实测）。而 v1 真正崩掉的地方不是内存：**它把磁带 poke 写进 m.cpu.mem——那个
 *   对象根本不存在**。advL4 第一根 poke 在第 6334 帧，30/600 帧自测一路绿，正式帧数上才抛；抛完之后
 *   两遍输出都是空文件，cmp 照样报"逐字节相同"。⇒ 两条新纪律：自测带必须覆盖被声称的那条路径；
 *   cmp 之前先核输出非空。现版边跑边聚合（按址直方图／规则总分／分手样本只留前 8 条／逐帧签名），
 *   常驻不随 io 读次数增长（退出时把 rss 打到 stderr，不进可复现的 stdout）。
 *
 * 用法：node tools/io_band_survey.js [--tape tapes/tape_bot10.json,tapes/tape_advL4.json]
 *       [--frames 12000]   读数自行重定向到 evidence/p5c15_add18_survey.txt*/
const fs=require("fs"), path=require("path");
const W=path.join(__dirname,"..");
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const romBuf=require("./rom_image.js").readRom([]);
const TAPES=arg("--tape",path.join(W,"tapes/tape_bot10.json")+","+path.join(W,"tapes/tape_advL4.json"))
  .split(",").map((x)=>x.trim()).filter((x)=>x);
const N=parseInt(arg("--frames","12000"),10);
const hex=(v,n)=>("0000"+(v>>>0).toString(16)).slice(-(n||2));
const hex4=(v)=>hex(v,4);
const RULES=["prev","addrHi","addrLo","zero","pull","oracle"];
/* ★每条规则的预测值都必须**现取自它声称的那个来源**。第一版把 addrHi/addrLo 放进一张只有
 *   zero/pull 两个常数的表里查，取到 undefined ⇒ 两条规则恒不命中，读数印成"址高字节 0/105,485、
 *   全程能被址高字节解释的址：（无）"——一个假的否证。缺陷形状与 add17 那条 (prev.value>>8)&0xff
 *   恒 0 是同一个：**退化表达式会反过来造证人**。所以规则口径由下面的 ruleSelfCheck 用合成行核。*/
const PRED={prev:(r)=>r.prev,addrHi:(r)=>r.addrHi,addrLo:(r)=>r.addrLo,
  zero:()=>0x00,pull:()=>0xff,oracle:(r)=>r.actual};
const RULE_PAIRS=[]; for(let i=0;i<RULES.length;i++) for(let j=i+1;j<RULES.length;j++) RULE_PAIRS.push([RULES[i],RULES[j]]);
function ruleSelfCheck(){
  const cases=[{name:"实读＝上一条事务值",row:{actual:0x5a,prev:0x5a,addrHi:0x12,addrLo:0x34},want:"prev,oracle"},
    {name:"实读＝址高字节",row:{actual:0x12,prev:0x5a,addrHi:0x12,addrLo:0x34},want:"addrHi,oracle"},
    {name:"实读＝址低字节",row:{actual:0x34,prev:0x5a,addrHi:0x12,addrLo:0x34},want:"addrLo,oracle"},
    {name:"实读＝$00",row:{actual:0x00,prev:0x5a,addrHi:0x12,addrLo:0x34},want:"zero,oracle"},
    {name:"实读＝$ff",row:{actual:0xff,prev:0x5a,addrHi:0x12,addrLo:0x34},want:"pull,oracle"},
    {name:"实读谁都不等于",row:{actual:0x77,prev:0x5a,addrHi:0x12,addrLo:0x34},want:"oracle"}];
  const bad=[];
  for(const c of cases){ const got=RULES.filter((k)=>PRED[k](c.row)===c.row.actual).join(",");
    if(got!==c.want) bad.push(c.name+"：期望命中 ["+c.want+"]，实测 ["+(got||"无")+"]"); }
  return bad; }
const RSC=ruleSelfCheck();
const newTally=()=>{const t={n:0};for(const k of RULES)t[k]=0;return t;};
const topN=(map,lim)=>Array.from(map.entries()).sort((a,b)=>(b[1]-a[1])||(a[0]<b[0]?-1:a[0]>b[0]?1:0)).slice(0,lim);
function survey(tapePath){
  const doc=JSON.parse(fs.readFileSync(tapePath,"utf8"));
  const tape=doc.frames||[];
  const pokes=new Map((doc.pokes||[]).map((p)=>[p.frame,p.writes]));
  if(N>tape.length) throw new Error("--frames "+N+" 超过带长 "+tape.length+"（别拿空帧充数）");
  const m=new Machine(Buffer.from(romBuf));
  const bus=m.bus;
  let LASTTX={kind:"none",addr:0,value:0};
  const CNT={write:0,read:0,io:0};
  const byAddr=new Map();
  const ALL=newTally(), SEG40=newTally();
  const sepPrev=[]; const sepHi=[]; let sepPrevN=0, sepHiN=0, opHiFetch=0;
  const srcVals=new Map(RULES.map((k)=>[k,new Set()]));
  const pairDiff=new Map(RULE_PAIRS.map(([x,y])=>[x+"|"+y,0]));
  const frameSig=new Array(N); let FRAME=-1;
  let fCnt=0, fHash=0;
  const mem=bus.mem;
  let pokeApplied=0, pokeInBand=0, pokeOutOfRange=0;
  const oR=bus.read, oW=bus.write;
  bus.write=function(a,v){ const r=oW.call(this,a,v);
    LASTTX={kind:"write",addr:a,value:this.dataBus&0xff}; CNT.write++; return r; };
  bus.read=function(a,cv){
    if(a<0x2000||a>0x4017){ const v=oR.call(this,a,cv);
      LASTTX={kind:"read",addr:a,value:this.dataBus&0xff}; CNT.read++; return v; }
    const prev=LASTTX, pc=m.cpu.pc;
    const v=oR.call(this,a,cv);
    CNT.read++; CNT.io++;
    const row={addr:a,actual:v,prev:prev.value,prevKind:prev.kind,prevAddr:prev.addr,
      addrHi:(a>>8)&0xff,addrLo:a&0xff};
    const pred={}; for(const k of RULES) pred[k]=PRED[k](row);
    const match=(k)=>pred[k]===row.actual;
    const rec=(t)=>{ t.n++; for(const k of RULES) if(match(k)) t[k]++; };
    rec(ALL);
    /* ★RULE_PAIRS 是**扁平的 15 项**，不能拿 RULES 的下标 i 去索引它——第一版写成
     *   RULE_PAIRS[i]，内层 j 全落到同一批键上累加，于是"不同 46865/12431"这种分母比分子小的
     *   读数就印出来了。键名由 (i,j) 现拼；键不存在就抛，不用 ||0 静默补零。*/
    for(let i=0;i<RULES.length;i++){ srcVals.get(RULES[i]).add(pred[RULES[i]]);
      for(let j=i+1;j<RULES.length;j++) if(pred[RULES[i]]!==pred[RULES[j]]){
        const key=RULES[i]+"|"+RULES[j];
        if(!pairDiff.has(key)) throw new Error("规则对键拼错："+key);
        pairDiff.set(key,pairDiff.get(key)+1); } }
    if(a>=0x4000&&a<=0x4005) rec(SEG40);
    let e=byAddr.get(a);
    if(!e){ e={addr:a,n:0,prev:0,hi:0,vals:new Map(),pcs:new Map()}; byAddr.set(a,e); }
    e.n++; if(match("prev")) e.prev++; if(match("addrHi")) e.hi++;
    e.vals.set(hex(v),(e.vals.get(hex(v))||0)+1);
    e.pcs.set(hex4(pc),(e.pcs.get(hex4(pc))||0)+1);
    if(prev.kind==="read"&&prev.addr===((pc-1)&0xffff)&&prev.value===row.addrHi) opHiFetch++;
    if(row.actual!==row.prev){ sepPrevN++; if(sepPrev.length<8) sepPrev.push({f:FRAME,pc:pc,...row}); }
    if(row.actual!==row.addrHi){ sepHiN++; if(sepHi.length<8) sepHi.push({f:FRAME,pc:pc,...row}); }
    fCnt++; fHash=(Math.imul(fHash,31)+((a<<8)|v))>>>0;
    LASTTX={kind:"read",addr:a,value:this.dataBus&0xff};
    return v; };
  const t0=Date.now();
  for(let f=0;f<N;f++){ FRAME=f; fCnt=0; fHash=0;
    if(f<tape.length) bus.setButtons(1,tape[f]|0);
    const pk=pokes.get(f);
    if(pk) for(const [a,v] of pk){ pokeInBand++;
      if(a<0||a>=mem.length){ pokeOutOfRange++; continue; }
      mem[a]=v; pokeApplied++; }   /* poke 不经 bus.write ⇒ 不构成总线事务（口径同 bit4a_life／advtail） */
    m.frame();
    frameSig[f]=fCnt+":"+fHash.toString(16); }
  let pokeOut=0; for(const fr of pokes.keys()) if(fr>=N) pokeOut++;
  const addrs=Array.from(byAddr.values()).sort((x,y)=>y.n-x.n||x.addr-y.addr);
  return {tape:tapePath,tag:path.basename(tapePath),secs:((Date.now()-t0)/1000).toFixed(1),
    doc:doc,CNT:CNT,framesRun:FRAME+1,addrs:addrs,all:ALL,seg40:SEG40,
    sepPrev:sepPrev,sepPrevN:sepPrevN,sepHi:sepHi,sepHiN:sepHiN,opHiFetch:opHiFetch,frameSig:frameSig,
    srcVals:new Map(RULES.map((k)=>[k,srcVals.get(k).size])),pairDiff:pairDiff,
    pokeInBand:pokeInBand,pokeApplied:pokeApplied,pokeOutOfRange:pokeOutOfRange,pokeOut:pokeOut,
    pokeTotal:(doc.pokes||[]).length}; }
/* poke 落点自检：第一版把 poke 写进 m.cpu.mem（那个对象不存在），30/600 帧自测一路绿——
 * advL4 第一根 poke 在第 6334 帧，短带根本走不到；正式帧数上才崩，而且两遍输出都是**空文件**，
 * cmp 照样给"逐字节相同"。所以这里用同一条总线读路核"写进去的那张表就是 CPU 读到的那张表"。*/
function pokeSelfCheck(){
  const m=new Machine(Buffer.from(romBuf));
  const bus=m.bus, oR=bus.read;
  const ok=!!bus.mem && typeof bus.mem.length==="number";
  let landed=false, got=null;
  if(ok){ bus.mem[0x0034]=0x5a; got=oR.call(bus,0x0034)&0xff; landed=(got===0x5a); }
  return {ok:ok,landed:landed,got:got,len:ok?bus.mem.length:0}; }
const SC=pokeSelfCheck();
/* 两盘输入是否真的在带内分岔：现读两盘的 frames 与 pokes，逐帧比，返回首个差异帧 */
function inputDiffFrame(p,q){
  const a=JSON.parse(fs.readFileSync(p,"utf8")), b=JSON.parse(fs.readFileSync(q,"utf8"));
  const fa=a.frames||[], fb=b.frames||[];
  const pk=(d)=>new Map((d.pokes||[]).map((x)=>[x.frame,JSON.stringify(x.writes)]));
  const pa=pk(a), pb=pk(b);
  for(let f=0;f<N;f++){
    const va=f<fa.length?fa[f]:null, vb=f<fb.length?fb[f]:null;
    if(va!==vb || (pa.get(f)||"")!==(pb.get(f)||"")) return f; }
  return null; }
function sigDiffFrames(x,y){
  const n=Math.min(x.length,y.length); let first=null, cnt=0;
  for(let f=0;f<n;f++) if(x[f]!==y[f]){ if(first===null) first=f; cnt++; }
  return {first:first,cnt:cnt,n:n}; }
const RUNS=TAPES.map((t)=>survey(t));
const PAIRS=[];
for(let k=1;k<RUNS.length;k++)
  PAIRS.push({pair:RUNS[0].tag+" vs "+RUNS[k].tag,
    inputDiff:inputDiffFrame(TAPES[0],TAPES[k]),
    sig:sigDiffFrames(RUNS[0].frameSig,RUNS[k].frameSig)});
const A=[]; const bad=[]; const ck=(c,mm)=>{ A.push({ok:!!c,msg:mm}); if(!c) bad.push(mm); };
for(const S of RUNS){
  ck(S.framesRun===N&&S.all.n>0,"["+S.tag+"] 带必须真跑满 "+N+" 帧（实测跑到第 "+(S.framesRun-1)
    +" 帧，io 读数 "+S.all.n+" 条）＝跑不满，后面所有普查都是残缺样本");
  for(const k of RULES) if(k!=="oracle")
    ck(S.pairDiff.get(k+"|oracle")===S.all.n-S.all[k],"["+S.tag+"] 两条计数路径要撞上：规则 "+k
      +" 与 oracle 预测不同 "+S.pairDiff.get(k+"|oracle")+" 条，而总分表说它不吻合 "
      +(S.all.n-S.all[k])+" 条（总分 "+S.all[k]+"/"+S.all.n+"）＝对不上说明区分力表与总分表数的不是同一批记录");
  ck(S.all.n===S.CNT.io,"["+S.tag+"] 仪器自核：聚合条数必须＝挂钩自计的 io 读次数（"
    +S.all.n+" vs "+S.CNT.io+"）＝多记漏记会让下面那张表整体失真");
  ck(S.all.oracle===S.all.n&&S.all.n>0,"["+S.tag+"] 正对照 oracle 必须 "+S.all.n+"/"+S.all.n
    +"（实测 "+S.all.oracle+"）＝这条不成立说明\"吻合\"这个动作本身是坏的");
  ck(S.all.zero<S.all.n&&S.all.pull<S.all.n,"["+S.tag+"] 两条负对照不许全对（zero "+S.all.zero
    +"/"+S.all.n+"，pull "+S.all.pull+"/"+S.all.n+"）＝全对＝这张表在什么都能解释的时候宣布胜利");
  ck(S.seg40.n===0||(S.seg40.prev===S.seg40.n&&S.seg40.addrHi===S.seg40.n),
    "["+S.tag+"] 与 add17 交叉核对：$4000..$4005 子集（本次 "+S.seg40.n+" 条）上必须仍是三条并列——"
    +"prev "+S.seg40.prev+"/"+S.seg40.n+"、addrHi "+S.seg40.addrHi+"/"+S.seg40.n
    +"；对不上说明两批看的不是同一件事（这条子集为空时视为不适用，不算证据也不算反证）"); }
ck(RUNS.length>1,"普查必须覆盖不止一盘带（实测 "+RUNS.length+" 盘）＝一盘带的读数可以被那盘的运气撑住");
ck(RSC.length===0,"规则口径自检（合成行）：每条规则只许命中它声称的那个来源（实测 "
  +(RSC.length?RSC.join("；"):"六例全部符合")+"）＝取错来源会让某条规则恒不命中或恒命中，"
  +"而读数照样印得像一句结论（本件第一版就是这么错的）");
for(const S of RUNS) for(const k of RULES)
  if(k!=="zero"&&k!=="pull") ck(S.srcVals.get(k)>1,"["+S.tag+"] 规则 "+k+" 的预测值本带只有 "
    +S.srcVals.get(k)+" 种＝这条规则在这条带上是常数，它给出的任何『全对/全错』都不构成证据"
    +"（zero/pull 两条本来就是故意摆的常数负对照，不参与这条自检）");
ck(SC.ok&&SC.landed,"poke 落点自检：bus.mem 必须存在，且 poke 写进去的值要能被总线读路读回（实测 bus.mem "
  +(SC.ok?"在，长度 "+SC.len:"缺席")+"，写 $5a 读回 "+(SC.got===null?"—":"$"+hex(SC.got))
  +"）＝写进了没人读的那张表 ⇒ 带里那些 poke 全是空的，两盘差异也就只剩手柄差异");
for(const S of RUNS){
  ck(S.pokeApplied+S.pokeOutOfRange===S.pokeInBand,"["+S.tag+"] poke 记账要闭合：带内 "+S.pokeInBand
    +" 根＝应用 "+S.pokeApplied+"＋越界 "+S.pokeOutOfRange+"）＝对不上说明有 poke 被静默丢掉");
  ck(S.pokeOutOfRange===0,"["+S.tag+"] poke 址越出总线内存（0..$"+hex4(SC.len-1)+"）的次数必须为 0（实测 "
    +S.pokeOutOfRange+"）＝越界 poke 落进 JS 对象属性，机器永远读不到"); }
for(const P of PAIRS){
  ck(P.inputDiff!==null,"["+P.pair+"] 两盘输入在带内必须真的分岔（首差帧 "+P.inputDiff
    +"，N="+N+"）＝输入逐帧相同 ⇒ 第二盘只是把第一盘又跑了一遍，\"多盘覆盖\"是虚的；加大 --frames 越过两盘分岔点");
  ck(P.sig.first!==null,"["+P.pair+"] 两盘 io 事件流在带内必须真的不同（输入首差帧 "+P.inputDiff
    +"，但逐帧签名不同 "+P.sig.cnt+"/"+P.sig.n+" 帧）＝输入已分岔而 io 事件流仍逐条相同 ⇒ 本带的第二盘没提供任何独立覆盖，只能算单盘读数"); }
ck(RUNS.every((S)=>S.sepPrevN>0)||RUNS.every((S)=>S.sepPrevN===0),
  "各盘对\"上一条事务值到底有没有对手\"必须同向答复（实测 "
  +RUNS.map((S)=>S.tag+" 分手 "+S.sepPrevN+" 条").join(" / ")
  +"）＝一盘有一盘没有，得先弄清是哪盘的路径不同，不能急着下结论");
/* ── 读数 ───────────────────────────────────────────────────────────────────── */
const out=[];
out.push("# P5c15 add18 · 长带 io 读数普查（重跑：node tools/io_band_survey.js --tape "
  +TAPES.map((t)=>path.relative(W,t)).join(",")+" --frames "+N+"）");
out.push("# 参照机＝真 ROM 解释执行（总线逐次可见）；不加判据、不进闸门表、不写 tapes/。事务口径＝G19／add14 那一条。");
out.push("# ★问题不是\"这条规则对不对\"，而是\"它在哪些址上有对手\"：设备应答的址不硬编码清单，由读数自己长出来。");
out.push("");
out.push("[带长] 本次带长 "+N+" 帧／带最长 "+Math.max.apply(null,RUNS.map((S)=>S.doc.frames.length))
  +" 帧＝"+(100*N/Math.max.apply(null,RUNS.map((S)=>S.doc.frames.length))).toFixed(1)+"%（\"整盘\"只在 N＝带长时才许说）");
out.push("");
out.push("");
out.push("[磁带 poke]（poke 不经 bus.write ⇒ 不算总线事务；带外根数＝这盘还有多少变化没进本带）")
for(const S of RUNS) out.push("  "+S.tag+"  poke 总 "+S.pokeTotal+" 根：带内应用 "+S.pokeApplied
  +"／带外 "+S.pokeOut+"／越界丢弃 "+S.pokeOutOfRange
  +"（自检：poke 写 $34=$5a 经总线读回 "+(SC.got===null?"—":"$"+hex(SC.got))+"）");
out.push("");
out.push("[规则口径自检]（合成行：让实读分别等于各来源，只有对应那条规则允许命中）");
if(!RSC.length) out.push("  六例全部符合——每条规则只命中它自己声称的那个来源");
for(const x of RSC) out.push("  × "+x);out.push("[两盘独立性]（先证第二盘确实是第二盘，再谈多盘覆盖）");
for(const P of PAIRS) out.push("  "+P.pair+"  输入首个差异帧 "+(P.inputDiff===null?"带内无":P.inputDiff)
  +"    io 事件流（逐帧 次数＋(址,值) 滚动哈希）不同帧数 "
  +(P.sig.first===null?"带内无":("首帧 "+P.sig.first))+"／共 "+P.sig.cnt+" 帧（分母 "+P.sig.n+"）");
out.push("  两盘输入前缀相同的帧数＝上面那个首差帧号：它之前的帧两盘逐字节相同，所以短带的\"两盘一样\"是输入相同，不是读数巧合。");
for(const S of RUNS){
  out.push("");
  out.push("════ 带 "+S.tag+" ════");
  out.push("[普查规模] 帧 "+N+"/"+S.doc.frames.length+"（带内 poke "+S.pokeApplied+"/"+S.pokeInBand+" 根，带外 "+S.pokeOut+" 根）  总线事务 写 "+S.CNT.write+" / 读 "+S.CNT.read
    +"  其中 io 带 [$2000,$4017] 读 "+S.CNT.io+" 次，唯一址 "+S.addrs.length+" 个");
  out.push("");
  out.push("[按址直方图]（址／次数／＝上一条事务值的次数／＝址高字节的次数／读回值分布／读它的 PC）");
  for(const a of S.addrs.slice(0,18)) out.push("  $"+hex4(a.addr)+"  n="+String(a.n).padStart(7)
    +"  prev "+String(a.prev).padStart(7)+"  addrHi "+String(a.hi).padStart(7)
    +"  值 "+topN(a.vals,6).map(([k,c])=>"$"+k+"×"+c).join(" ")
    +"  PC "+topN(a.pcs,4).map(([k,c])=>"$"+k+"×"+c).join(" "));
  if(S.addrs.length>18) out.push("  …另有 "+(S.addrs.length-18)+" 个址未列（按次数排序）");
  out.push("");
  out.push("[规则总分]（分母＝"+S.all.n+"）");
  for(const k of RULES) out.push("  "+k.padEnd(8)+" 吻合 "+String(S.all[k]).padStart(7)+"/"+S.all.n);
  out.push("");  out.push("");
  out.push("[规则取值与区分力]（左＝该规则本带预测过多少种值；右＝两条规则预测不同的记录数，0＝本带分不开它们）");
  out.push("  "+RULES.map((k)=>k.padEnd(7)+"="+String(S.srcVals.get(k))).join("  "));
  for(const [x,y] of RULE_PAIRS) out.push("  "+(x+"|"+y).padEnd(17)+" 不同 "+String(S.pairDiff.get(x+"|"+y)).padStart(7)+"/"+S.all.n
    +(S.pairDiff.get(x+"|"+y)===0?"   ← 本带不可分辨":""));
  out.push("");
  out.push("[分手样本] 读回值≠上一条事务值："+S.sepPrevN+" 条；≠址高字节："+S.sepHiN+" 条（样本只留前 8 条）");
  for(const r of S.sepPrev) out.push("  f="+r.f+" pc=$"+hex4(r.pc)+" 读 $"+hex4(r.addr)
    +" 实读 $"+hex(r.actual)+"  上一条事务 "+r.prevKind+" $"+hex4(r.prevAddr)+"=$"+hex(r.prev)
    +"  址高字节 $"+hex(r.addrHi));
  out.push("  ——以下为「读回值≠址高字节」样本（前 4 条）：");
  for(const r of S.sepHi.slice(0,4)) out.push("  f="+r.f+" pc=$"+hex4(r.pc)+" 读 $"+hex4(r.addr)
    +" 实读 $"+hex(r.actual)+"  上一条事务 "+r.prevKind+" $"+hex4(r.prevAddr)+"=$"+hex(r.prev)
    +"  址高字节 $"+hex(r.addrHi));
  out.push("");
  out.push("[与 add17 交叉核对] 本盘在 $4000..$4005 上共读 "+S.seg40.n+" 次"
    +(S.seg40.n?"：prev "+S.seg40.prev+"/"+S.seg40.n+"，addrHi "+S.seg40.addrHi+"/"+S.seg40.n
      +(S.seg40.prev===S.seg40.n&&S.seg40.addrHi===S.seg40.n?" ⇒ 这段仍三条并列（与 add17 同）":" ⇒ 这段不再并列")
      :"：本盘没路过这段（交叉核对不适用，既不当证据也不算反证）"));
  out.push("");
  out.push("[判读]（由上面几张表现算，不写死）");
  const dev=S.addrs.filter((a)=>a.prev<a.n);
  out.push("  全程能被\"上一条事务值\"解释的址："+(S.addrs.filter((a)=>a.prev===a.n).map((a)=>"$"+hex4(a.addr)).join(" ")||"（无）"));
  out.push("  解释不了的址（＝有设备应答／另有来源）："+(dev.length?dev.slice(0,12).map((a)=>"$"+hex4(a.addr)).join(" ")+(dev.length>12?" …共"+dev.length+"个":""):"（无）")
    +"  这些址合计 "+dev.reduce((n,a)=>n+a.n,0)+" 次读，占本盘 io 读 "+(100*dev.reduce((n,a)=>n+a.n,0)/S.all.n).toFixed(1)+"%");
  out.push("  全程能被\"址高字节\"解释的址："+(S.addrs.filter((a)=>a.hi===a.n).map((a)=>"$"+hex4(a.addr)).join(" ")||"（无）")
    +"；解释不了的址数："+S.addrs.filter((a)=>a.hi<a.n).length);
  const pd=S.pairDiff.get("prev|addrHi");
  out.push("  ⇒ 来源之辨（add17 那个问题）：prev 与 addrHi 在这条 "+N+" 帧带上预测不同的记录数＝"+pd
    +(pd===0||pd===S.all.n?"　←两派在这条自然回放带上"+(pd===0?"逐条同预测":"逐条相反")
      +"，add17 那句\"分不清来源\"到这里仍然没解决"
      :"　←这条带能把两派分开（"+pd+"/"+S.all.n+" 条分手），值得单独取证"));
  out.push("  ⇒ 为什么分不开（实测，不是推断）：紧邻前一笔正是 pc−1 处那次取指、取回的又正是本址高字节"
    +" 的 io 读＝"+S.opHiFetch+"/"+S.all.n+" 条（"+(100*S.opHiFetch/S.all.n).toFixed(1)+"%）"
    +(S.opHiFetch===S.all.n?"　⇒ 本带**没有一条例外**：prev＝addrHi 是\"绝对寻址 io 读\"的结构后果，"
      +"不是巧合。要让两派分手，得让前一笔不是那次取指——写后立即读、变址跨页、或读被 IRQ 插在两条指令之间"
      :"；其余 "+(S.all.n-S.opHiFetch)+" 条的前一笔是别的交易 ⇒ 两派并非恒等，只是这条带没让它们全部分手"));
  out.push("  ⇒ 规则之辨（通道里那句话）：把\"读回值＝上一条事务值\"当无条件规则，本带有 "+S.sepPrevN
    +" 条反例（占 "+(100*S.sepPrevN/S.all.n).toFixed(1)+"%）"
    +(S.sepPrevN?"　⇒ 只能写成带条件的（设备应答时算设备的），不能写成一条万能公式"
      :"　＝零反例，那就不是\"验证过\"，而是\"没被试过\""));
  out.push("  ⇒ 反例都落在哪些址："+(S.addrs.filter((a)=>a.prev<a.n).map((a)=>"$"+hex4(a.addr)
    +"（"+(a.n-a.prev)+" 条反例／共 "+a.n+" 读）").join("　")||"（无）")); }
out.push("");
out.push("[断言]");
for(const a of A) out.push("  "+(a.ok?"PASS":"FAIL")+"  "+a.msg);
out.push("");
if(bad.length){ out.push("本件 FAIL："); for(const x of bad) out.push("  · "+x); }
else out.push("本件 PASS：普查与判读都由这张表算出；通道、golden、闸门文本一字未动。");
process.stderr.write("[耗时] "+RUNS.map((S)=>S.tag+" "+S.secs+"s").join(" / ")
  +"  退出时 rss "+(process.memoryUsage().rss/1048576).toFixed(0)+"MB"
  +"（计时与 rss 不进 stdout：stdout 要逐字节可复现）\n");
process.stdout.write(out.join("\n")+"\n");
if(bad.length) process.exitCode=1;
