"use strict";
/* P5b68 取证（一）：`$43,x` 低 7 **装载事件的直接调用者归属**（纯取证，零规则落地：
 * 不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，implementations/rust/** 零改动，
 * golden／idiom／契约／已发表判据工具一字未动，sabotage 区零改动零 stage）。
 *
 * 本批只答一条问题：P5b67 交了「低 7 由哪些站、以什么生成形态装进来」，留下一句
 * 「`ph$184af` 的两个候选生产者各执行 0 次、装载却发生 233 次 ⇒ 窗口外还有第三条路径」。
 * 本批把**每笔装载发生时的栈顶第 0 层返回址**取下来，按已发表的 `ret$xxxx` 记法给每笔
 * 装载挂上直接调用者，于是「谁把值送到这个站」变成可数的表，不再靠反汇编猜。
 *
 * ★返回址口径（先钉死，否则与已发表表永远差 1）：6502 的 JSR 压的是 **JSR 址+2**，
 *  RTS 取回后再 +1 才落到 JSR 址+3。本核与编译产物都是这个形状：
 *   core/cpu/mos6502.js:279  `case "jsr": { const lo=this.fetch(); … const r=this.pc; push(r>>8); push(r&0xFF);`
 *   game/gen/dd2.prg.gen.js  `const slo=c.fetchConst(0xA0); … const sr=c.pc; c.push(sr>>8); c.push(sr&0xFF);`
 *  fetch 完低字节后 pc 正好停在 JSR 址+2 ⇒ 栈上字＝JSR 址+2。
 *  所以 **JSR 逻辑址 = ra−2**，与 P5b12／callerparam2 的恒等式
 *  「K 的栈顶返回址＝JSR 址+2」「site=phys(ra−2)」一致；
 *  ★不要与 motion_paramlife／motion_tick_k 的 `@ph$physOf(ra+1)`（那印的是 RTS 续跑址）混用，
 *  本批键里 `@ph$` 一律指**造这一帧的那条指令自己的 phys**。
 *
 * ★为什么第 0 层返回址在这台机器上是硬证据：编译产物 jsr 压的是真返回址（见上），
 *  地道层 shell 只按 pc 逐条派发 c.compiled[ph]（idiom/shell.js makeShell），不接管栈语义。
 *  ★但只统计第 0 层（外加桥帧情形下的第 1 层，且第 1 层同样要过机器级判据）：
 *  往上数会撞上残留槽位读出假返回址（P5b10 motion_gate 血泪教训
 *  「错位一格读出假 ret$c206，而 ph$1c204 真实指令是 INY」），更深帧只登记不当证人。
 *
 * 五条通道：
 *  ① 写流（口径与 P5b66／P5b67 一致）：bus.write 捕 `$43..$49`，写指令起始 PC 按
 *    「已证指令边界＋长度＋SPEC 写形态」三件事同时成立回解；unres／ambig 必须为 0。
 *  ② ★栈通道（本批新增）：写事件当场读 sp+1/sp+2 得第 0 层字 ra，当场算它由什么造出来：
 *      · `jsr*`  ra−2 当前映射页操作码＝$20 ⇒ 真 JSR 帧；再判 JSR 目标例程与写手例程的关系
 *        sameRoutine／targetInSite（目标在写手例程体内＝内部 JSR）／siteInTarget（写手在目标
 *        例程体内＝子入口或共享尾）／toTrampoline（目标是含 jmp/jmpi 的跳板例程，真正的领域
 *        入口在跳板之后，须配 ⑤ 的 ambient route 才读得出含义）／other（残余，逐站有样本）；
 *      · `bridge` ra−2 是 jmp／jmpi 且**下一条正好是 rts** ⇒ 人造帧（DD2 的远转跳板：
 *        先把 ra 压栈再 JMPI，被跳转方的 RTS 落回跳板后面那条 RTS，于是看起来像 JSR 进来的）；
 *        这一档的**真实调用者要看第 1 层**，本批对第 1 层同样跑一遍机器级判据后登记 key1；
 *      · `bankDrift` 当前映射页不是 JSR、但别的 8K 页在同一逻辑址是 JSR；
 *      · `noFrame` 哪种都解释不了（中断把被抢占的 pc 压在栈顶时会落这里，逐笔单列）。
 *  ③ ★JSR 通道（独立于栈的第二条观测）：**全部**「已证指令边界上的 JSR」装
 *    cpu.compiled[ph]，每次执行登记 {ra=p2log(ph)+2, 序号线读数, X}。栈通道说是 JSR 帧的，
 *    这条通道必须有执行记录，且写手当场 X 与记录 X 的分布要能对齐；对不上就是假归属。
 *    挂不上钩的已知机理只有一种：该 JSR 正好是某条 idiom 例程的**入口指令**——shell 对入口
 *    pc 走 gen(c) 不查 c.compiled[entry]（P5b67 §4.3 同一件事），所以装钩前把
 *    `__idioShell` 的站挑出来标 hookable=false，不用它当反证。
 *  ④ ★影子栈（第三条通道，只登记不当硬闸）：给全部「已证边界上的 JSR／RTS／RTI」装钩，
 *    JSR 压 ra、RTS 弹、RTI 清空（中断现场跟不到就承认跟不到）。写事件当场比
 *    「影子栈顶 vs 机器栈顶」：一致＝这帧确实由一条尚未返回的 JSR 拥有；不一致单列，
 *    配合 ② 的桥帧／中断判据看是哪种机理。
 *  ⑤ ★ambient route：ph$080b0 首读／ph$080c7 落点两站（站位同 P5b66 勘正后、P5b67 通道③），
 *    写事件当场登记「同槽最近一次派发读到的 raw7 与落点 handler」——第 0 层帧经常属于跳板
 *    例程（JSR 进 slot_animator_jmpi_80ad 之类，handler 本身是 JMP($29) 进来的），
 *    光有 JSR 址读不出领域含义，必须配上「当时正派发哪个 handler」。
 *
 * ★口径：站点键一律 phys；写流全带从 f=0 记，统计按发布窗（四带定义同 P5b67）。
 *  调用者归属只回答「控制流从哪条指令进来」，**不回答「谁决定要走这条路」**——
 *  后者是 P5b9／P5b10 路由与干预的事。全部读数一律共现，不给因果。 */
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
const RA4=(n)=>"ret$"+Number(n).toString(16).padStart(4,"0");
/* ── 机器 ─────────────────────────────────────────────────────────────────── */
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(DD,"gen/dd2.prg.gen.js"),{
  codeConst:path.join(DD,"gen/dd2.codeconst.gen.js"),ranges:path.join(DD,"gen/dd2.code.ranges.json"),
  idiom:require(path.join(DD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const prg=require("./rom_image.js").readRom([]).subarray(16);   // ★ROM 平面（phys＝8K 页主序）
const SS=require("./selector_static.js");
const PAGES=16;                                                 // 16 个 8K 页＝0x20000 平面
const p2log=(ph)=>{const b=ph>>13,o=ph&0x1FFF;return (b&1)?0xA000+o:0x8000+o;};   // 已发表的缺省窗口口径（只覆盖 $8000/$A000 两槽）
/* ★槽敏感反解（P5b68 勘正）：MMC3 有四个 8K 槽 $8000/$A000/$C000/$E000，奇偶快捷式把
 *  第 15 页（映射在 $E000 槽）的 JSR 键到 $A000 槽 ⇒ 通道③的记录挂错键，
 *  带 1/2 启动段那 30 笔（写站 ph$1d7fb／ph$1ef62，ra−2＝$ED39／$ED70）就被读成「无记录」。
 *  执行现场的反解只能问当前映射：phys＝prg[slot]*0x2000+off，逐个槽反查即可。 */
const logNow=(ph)=>{ const pg=ph>>13, off=ph&0x1FFF, pr=ours.mmc3.prg;
  for(let sl=0;sl<4;sl++) if(pr[sl]===pg) return 0x8000+sl*0x2000+off; return -1; };
/* 逻辑址→phys 候选：**全 16 页都枚举**（偶页→$8000／奇页→$A000 是已发表的缺省窗口口径，
 *  但候选集合只做「这笔返回址能否被某条真指令解释」的存在性判断，宁宽勿窄；
 *  机器级断言用当前映射那一页 cpu.physOf(…) 的操作码）。 */
const logCands=(log)=>{ if(log<0x8000||log>=0xC000) return [];
  const off=log&0x1FFF, out=[]; for(let b=0;b<PAGES;b++) out.push(b*0x2000+off); return out; };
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
/* 站点例程标签：两种已发表口径都算，交叉登记
 *  · lab67＝P5b67 的 routineOf（按 idiom 模块顺序取第一条命中 span）⇒ 跨批标签可比对；
 *  · labSS＝selector_static.routineAt（先宽后窄逐段盖章，窄段胜出）⇒ 本批关系判定用它。 */
const idiomAll=require(path.join(DD,"idiom/index.js")).flatMap(d=>d.routines||[]);
const lab67=(ph)=>{ for(const r of idiomAll) if((r.spans||[]).some(([lo,hi])=>ph>=lo&&ph<hi)) return r.name; return null; };
const labSS=(ph)=>{ if(ph===null||ph===undefined||ph<0) return null; const r=SS.routineAt(ph); return r?r.name:null; };
const spansOf=(name)=>{ const r=name?SS.routineByName.get(name):null; return r?(r.spans||[]):[]; };
const inSpans=(ph,spans)=>spans.some(([lo,hi])=>ph>=lo&&ph<hi);
/* 已证指令边界图（同 P5b67：span 内线性反汇编） */
const INSN=new Map();
for(const r of SS.routines) for(const [lo,hi] of (r.spans||[])){ let a=lo, g=0;
  while(a<hi && g++<8000){ let d; try{ d=SS.dec(a); }catch(e){ a++; continue; }
    const ln=d.len||1; if(ln<1||ln>4){ a++; continue; } if(!INSN.has(a)) INSN.set(a,ln); a+=ln; } }
/* 跳板例程名册：例程体内是否含 jmp／jmpi（含＝「JSR 进跳板」，真正的领域入口在跳板之后） */
const trampolineCache=new Map();
function trampList(name){ if(trampolineCache.has(name)) return trampolineCache.get(name);
  const out=[]; for(const [lo,hi] of spansOf(name)){ let a=lo,g=0;
    while(a<hi&&g++<4000){ let d; try{ d=SS.dec(a); }catch(e){ break; }
      const mn=(d.mn||"").toLowerCase(); if(mn==="jmp"||mn==="jmpi") out.push({ph:H5(a),mn});
      a+=(d.len||1); } }
  trampolineCache.set(name,out); return out; }
const isTramp=(name)=>trampList(name).length>0;
/* 目标逻辑址→例程标签：多 bank 拷贝可能给出不同标签，逐页收集，不假装只有一个 */
const labelsOfLog=(log)=>{ const s=new Set(); for(const c of logCands(log)){ const n=labSS(c); if(n) s.add(n); }
  return [...s].sort(); };
/* ── 静态写站名册（比动态现身集合宽；用于「带内没现身的站所属例程」也在名册里）── */
const staticSites=new Set(); const routineNames=new Set();
for(const a of INSN.keys()){ const op=prg[a&0x3ffff]; if(!STORE[op]) continue; let d; try{ d=SS.dec(a); }catch(e){ continue; }
  let ea=null;
  if(["z","X","Y","I","J"].includes(d.md)) ea=d.zp; else if(["a","A","B"].includes(d.md)) ea=d.abs;
  if(typeof ea!=="number"||ea<0x43||ea>0x49) continue;
  staticSites.add(a); const nm=labSS(a); if(nm) routineNames.add(nm); }
/* ── 通道③④名册：全部「已证指令边界上的 JSR／RTS／RTI」 ────────────────────── */
const jsrRoster=new Map();  // ph → entry
const ctrlRoster=[];        // RTS／RTI 站
let rawJsr=0, rawRts=0;
for(const a of INSN.keys()){ const mn=SPEC_MN[prg[a&0x3ffff]];
  if(mn==="jsr"){ rawJsr++;
    const log=p2log(a), tgt=prg[(a+1)&0x3ffff]|(prg[(a+2)&0x3ffff]<<8);
    jsrRoster.set(a,{ph:a,log,ra:(log+2)&0xffff,tgt,hookable:true,runs:0,raSeen:{},labels:labelsOfLog(tgt)}); }
  else if(mn==="rts"||mn==="rti"){ rawRts++; ctrlRoster.push({ph:a,mn}); } }
/* ── 装钩：JSR（通道③＋影子栈压栈）／RTS·RTI（影子栈弹栈·清空）──────────────── */
const chanRec=new Map();   // ra(logical) → {n,last:{s,f,x},xHist:{}}
const shadow=[];           // ★影子栈：只装 JSR 造的帧
let seq=0, frame=0, chanRuns=0, chanHookOk=0, chanSkipShell=0, chanSkipNoFn=0;
let shPop=0, shPopEmpty=0, shRtiClear=0, ctrlHookOk=0, ctrlSkipShell=0, ctrlSkipNoFn=0, chanRaSlotHi=0;
/* 按返回址找名册里的 JSR：先由当前映射把 ra−2 落到 phys，再查名册（phys 唯一，逻辑址不唯一）*/
const rosterOfRa=(ra)=>{ if(ra<0x8002) return []; const ph=cpu.physOf((ra-2)&0xffff);
  const e=(ph>=0)?jsrRoster.get(ph):null; return e?[e]:[]; };
const hookableTag=(ph)=>{ const fn=cpu.compiled[ph];
  if(typeof fn!=="function") return "noFn"; if(fn.__idioShell) return "shell"; return "ok"; };
for(const e of jsrRoster.values()){ const tag=hookableTag(e.ph);
  if(tag!=="ok"){ e.hookable=false; if(tag==="shell") chanSkipShell++; else chanSkipNoFn++; continue; }
  const orig=cpu.compiled[e.ph];
  cpu.compiled[e.ph]=(c)=>{ orig(c); chanRuns++; e.runs++;
    /* 记账键用**现场槽位**算出的真返回址（＝栈上那两个字），不是奇偶快捷式 */
    const lg=logNow(e.ph), raN=lg>=0?(lg+2)&0xffff:e.ra;
    if(raN!==e.ra) chanRaSlotHi++;
    e.raSeen[raN]=(e.raSeen[raN]||0)+1;
    const r=chanRec.get(raN)||{n:0,last:null,xHist:{}};
    r.n++; r.last={s:seq,f:frame,x:c.x&0xff}; r.xHist[c.x&0xff]=(r.xHist[c.x&0xff]||0)+1; chanRec.set(raN,r);
    shadow.push(raN); if(shadow.length>64) shadow.shift(); };
  chanHookOk++; }
for(const e of ctrlRoster){ const tag=hookableTag(e.ph);
  e.hookable=(tag==="ok"); if(!e.hookable){ if(tag==="shell") ctrlSkipShell++; else ctrlSkipNoFn++; continue; }
  const orig=cpu.compiled[e.ph];
  if(e.mn==="rts") cpu.compiled[e.ph]=(c)=>{ orig(c); if(shadow.length){ shadow.pop(); shPop++; } else shPopEmpty++; };
  else cpu.compiled[e.ph]=(c)=>{ orig(c); if(shadow.length) shRtiClear++; shadow.length=0; };
  ctrlHookOk++; }
/* ── 通道⑤：ambient route（站位同 P5b66 勘正后／P5b67 通道③）───────────────── */
const routes=[]; let pendRoute=null, pendMissing=0, pendUnclosed=0, vecMismatch=0;
const lastRoute=new Map();  // slot → {s,f,raw7,tgt,handler}
const hook2=(ph,on)=>{ const orig=cpu.compiled[ph];
  if(typeof orig!=="function") throw new Error("route 站缺编译函数 "+H5(ph));
  cpu.compiled[ph]=(c)=>{ if(inWin(frame)) on(c); orig(c); }; };
hook2(0x080b0,(c)=>{ const x=c.x&0xff;
  pendRoute={s:seq++,x,raw:m[(0x43+x)&0xff],slot:m[0x19],f:frame}; });
hook2(0x080c7,()=>{ if(!pendRoute){ pendMissing++; return; }
  const p=pendRoute; pendRoute=null;
  const lo=m[0x0029], hi=m[0x002a], tgt=lo|(hi<<8);
  const y=((m[(0x43+p.x)&0xff]&0x7f)<<1)&0xff, tb=(cpu.physOf(0x80ca)+y)&0x3ffff;
  const etgt=prg[tb]|(prg[(tb+1)&0x3ffff]<<8);
  if(tgt!==etgt) vecMismatch++;
  const rec={s:p.s,f:p.f,slot:p.slot,x:p.x,raw7:m[(0x43+p.x)&0xff],tgt,
    handler:lab67(cpu.physOf(tgt)),tgtLab:labSS(cpu.physOf(tgt))};
  routes.push(rec); lastRoute.set(p.x,rec); });
/* ── 帧归属判定（第 0 层与第 1 层共用同一段口径）───────────────────────────── */
function frameOf(ra,siteLab,start){
  if(ra<0x8002) return {ra,kind:"noRa",key:"(noRa)",cur:-1,curOp:-1,cands:[],tgt:-1,tgtPh:-1,tgtLab:null};
  const jsrLog=(ra-2)&0xffff;
  const cur=cpu.physOf(jsrLog);
  const curOp=(cur>=0)?prg[cur&0x3ffff]:-1;
  const cands=logCands(jsrLog).filter((p)=>prg[p&0x3ffff]===0x20);
  const jmpMn=(cur>=0)?SPEC_MN[curOp]:null;
  let keyTail=(cur>=0)?H5(cur):(cands.length===1?H5(cands[0])+"?":(cands.length?"multi":"ram"));
  const base={ra,jsrLog,cur,curOp,cands:cands.slice(),key:RA4(ra)+"@"+keyTail};
  if(curOp===0x20){
    const tgt=prg[(cur+1)&0x3ffff]|(prg[(cur+2)&0x3ffff]<<8);
    const tgtPh=(tgt>=0x8000)?cpu.physOf(tgt):-1;
    const tgtLab=tgtPh>=0?labSS(tgtPh):null;
    const sS=spansOf(siteLab), tS=spansOf(tgtLab);
    let sub="other";
    if(siteLab&&tgtLab&&siteLab===tgtLab) sub="sameRoutine";
    else if(start!==null&&tS.length&&inSpans(start,tS)) sub="siteInTarget";
    else if(tgtPh>=0&&sS.length&&inSpans(tgtPh,sS)) sub="targetInSite";
    else if(tgtLab&&isTramp(tgtLab)) sub="toTrampoline";
    return {...base,kind:"jsr",sub,tgt,tgtPh,tgtLab,tgtLabels:labelsOfLog(tgt)};
  }
  if(jmpMn==="jmp"||jmpMn==="jmpi"){
    /* 人造帧判据：ra−2 是 jmp／jmpi，且它的下一条正好是 rts（被跳转方 RTS 落回这里再 RTS） */
    const len=(MDLEN[(SPEC_TOK[curOp]||"x,m").split(",")[1]]||3);
    const nxt=(cur+len)&0x3ffff;
    const nxtMn=SPEC_MN[prg[nxt]];
    const tgtL=(jmpMn==="jmp")?(prg[(cur+1)&0x3ffff]|(prg[(cur+2)&0x3ffff]<<8)):-1;
    return {...base,kind:(nxtMn==="rts"?"bridge":"jmpNoRts"),sub:nxtMn==="rts"?"rtsNext":"noRts",
      jmpMn,nxtMn,nextPh:H5((cur+len)),tgt:tgtL,tgtPh:-1,tgtLab:null,tgtLabels:tgtL>=0x8000?labelsOfLog(tgtL):[]};
  }
  if(cands.length) return {...base,kind:"bankDrift",sub:"otherPageJsr",candLabels:cands.map((p)=>labSS(p)),
    tgt:-1,tgtPh:-1,tgtLab:null};
  return {...base,kind:"noFrame",sub:"none",tgt:-1,tgtPh:-1,tgtLab:null};
}
/* ── 通道①：写流 ─────────────────────────────────────────────────────────── */
let unresEv=0, ambigEv=0;
const writes=[]; const sites=new Map(); const callers=new Map();
const relHist={}, relWinHist={}, relLow7Hist={};
const ex={noRa:[],noFrame:[],bankDrift:[],bridge:[],jmpNoRts:[],relOther:[],chanMiss:[],chanDis:[],shadowNe:[],shadowNil:[]};
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(addr>=0x43&&addr<=0x49){
    const slot=addr-0x43, ea=addr, ph=cpu.physOf(cpu.pc);
    let start=null,op=null,cand=0;
    for(const len of [3,2,1]){ const st=ph-len; if(INSN.get(st)!==len) continue;
      const o=prg[st&0x3ffff]; if(STORE[o]===len){ cand++; start=st; op=o; } }
    if(cand===0){ start=null; unresEv++; } else if(cand>1){ start=null; ambigEv++; }
    const sp=cpu.sp&0xff;
    const ra=(m[0x100+((sp+1)&0xff)]|(m[0x100+((sp+2)&0xff)]<<8))&0xffff;
    const ra1=(m[0x100+((sp+3)&0xff)]|(m[0x100+((sp+4)&0xff)]<<8))&0xffff;
    const siteKey=start===null?H5(ph)+"?":H5(start);
    const siteLab=start===null?null:labSS(start);
    const F=frameOf(ra,siteLab,start);
    let F1=null;
    if(F.kind==="bridge") F1=frameOf(ra1,siteLab,start);
    const rec=chanRec.get(ra)||null;
    const rec1=(F1&&F1.kind==="jsr")?(chanRec.get(F1.ra)||null):null;
    /* ★名册判定必须在**写事件当场**做：rosterOfRa 要问当时的映射（cpu.physOf），
     *  留到收尾再算就会用带末的 bank 状态反解，得出假「查无此边界」（P5b68 自查）。*/
    const ros=(F.kind==="jsr")?rosterOfRa(ra):[];
    const rosN=ros.length, rosHook=ros.some((e)=>e.hookable), rosRun=ros.some((e)=>e.hookable&&e.runs>0);
    const xNow=cpu.x&0xff;
    const shTop=shadow.length?shadow[shadow.length-1]:-1;
    const sh=(shTop<0)?"nil":(shTop===ra?"eq":"ne");
    const rt=lastRoute.get(slot)||null;
    const ev={t:"W",s:seq++,f:frame,win:inWin(frame)?1:0,slot,ea,pre:m[ea],post:value,
      start,op,ph,site:siteKey,labSS:siteLab,lab67:lab67(start===null?ph:start),
      sp,ra,ra1,F,F1,shTop,sh,xNow,
      chanRec:rec?1:0,chanX:rec&&rec.last?rec.last.x:null,rosN,rosHook,rosRun,
      rt:rt?{s:rt.s,f:rt.f,slot:rt.slot,raw7:rt.raw7,tgt:rt.tgt,handler:rt.handler,tgtLab:rt.tgtLab}:null,
      st6c:m[0x6c+slot],st3c:m[0x3c+slot],dist:m[0x316+slot],ang:m[0x30f+slot]};
    ev.rmw=!!RMWMN[SPEC_MN[op]]; ev.rmwRead=(ev.rmw&&value===ev.pre)?1:0;
    ev.low7=((ev.pre^value)&0x7f)?1:0;
    ev.key=(F.kind==="bridge"&&F1)?(F1.key+"+bridge@"+H5(F.cur)):F.key;
    const rel=F.kind==="jsr"?("jsr:"+F.sub):(F.kind==="bridge"?("bridge:"+(F1?F1.kind:"noF1")):F.kind);
    ev.rel=rel; bump(relHist,rel);
    if(ev.win&&!ev.rmwRead){ bump(relWinHist,rel); if(ev.low7) bump(relLow7Hist,rel);
      const cap=(k)=>{ if(ex[k].length<10) ex[k].push({f:frame,slot,site:siteKey,ra:H4(ra),ra1:H4(ra1),sp,
        cur:F.cur<0?null:H5(F.cur),curOp:F.curOp<0?null:H2(F.curOp),cands:F.cands.length,
        kind:F.kind,sub:F.sub,tgtLab:F.tgtLab,key:ev.key,lab67:ev.lab67,
        f1:F1?{key:F1.key,kind:F1.kind,sub:F1.sub,tgtLab:F1.tgtLab}:null}); };
      if(F.kind==="noRa") cap("noRa");
      else if(F.kind==="noFrame") cap("noFrame");
      else if(F.kind==="bankDrift") cap("bankDrift");
      else if(F.kind==="bridge") cap("bridge");
      else if(F.kind==="jmpNoRts") cap("jmpNoRts");
      else if(F.kind==="jsr"&&F.sub==="other") cap("relOther");
      if(F.kind==="jsr"&&F.sub==="other"&&F.tgtLab&&isTramp(F.tgtLab)) { /* 已归到 toTrampoline，不该到这 */ }
      if(F.kind==="jsr"&&!rec&&ex.chanMiss.length<10)
        ex.chanMiss.push({f:frame,slot,site:siteKey,key:ev.key,
          roster:rosterOfRa(ra).map((e)=>({ph:H5(e.ph),hookable:e.hookable,raSeen:e.raSeen}))});
      if(F.kind==="jsr"&&rec&&rec.last&&rec.last.x!==xNow&&ex.chanDis.length<10)
        ex.chanDis.push({f:frame,slot,site:siteKey,key:ev.key,chanX:rec.last.x,xNow,pre:H2(ev.pre),post:H2(value),
          chanN:rec.n});
      if(sh==="ne"&&ex.shadowNe.length<10) ex.shadowNe.push({f:frame,slot,site:siteKey,key:ev.key,
        shTop:H4(shTop),kind:F.kind,lab67:ev.lab67});
      if(sh==="nil"&&ex.shadowNil.length<10) ex.shadowNil.push({f:frame,slot,site:siteKey,key:ev.key,kind:F.kind});
    }
    writes.push(ev);
    if(!sites.has(siteKey)){ sites.set(siteKey,{site:siteKey,start,ph,labSS:siteLab,lab67:ev.lab67,
      mn:SPEC_MN[op]||null,rmwForm:!!RMWMN[SPEC_MN[op]],n:0,win:0,winLd:0,low7:0,rmwRead:0,
      callers:new Map(),relHist:{},chanRec:0,chanNone:0,chanXBad:0,shEq:0,shNe:0,shNil:0,rmwSkip:0}); }
    const S=sites.get(siteKey); S.n++; if(ev.win) S.win++;
    if(ev.rmwRead) S.rmwRead++; else if(ev.win) S.winLd++;
    if(ev.win&&ev.low7&&!ev.rmwRead) S.low7++;
    bump(S.relHist,rel);
    if(!ev.rmwRead){ if(F.kind==="jsr"){ if(rec){ S.chanRec++; if(rec.last&&rec.last.x!==xNow) S.chanXBad++; } else S.chanNone++; }
      if(sh==="eq") S.shEq++; else if(sh==="ne") S.shNe++; else S.shNil++; }
    /* ★口径：RMW 读回写不是一次装载（P5b47 已证「RMW 形站一次执行在总线留两笔写、第一笔 post==pre」），
     *  所以调用者表只收**有效装载**；否则 inc 站的值直方图会把空写那一笔也算成一次取值。
     *  站级 n/win/winLd/rmwRead 四栏仍按原始写事件记，保持与 P5b66／P5b67 普查可比。 */
    if(ev.rmwRead){ S.rmwSkip=(S.rmwSkip||0)+1; return ow(addr,value); }
    let C=S.callers.get(ev.key);
    if(!C){ C={key:ev.key,rel,kind:F.kind,sub:F.sub,jsrCur:F.cur,tgt:F.tgt,tgtLab:F.tgtLab,
        f1key:F1?F1.key:null,f1Kind:F1?F1.kind:null,n:0,win:0,low7:0,vals:{},slots:{},hdl:{},
        chanRec:0,chanNone:0,chanXBad:0,candN:F.cands.length,
        hookable:rosterOfRa(ra).some((e)=>e.hookable)};
      S.callers.set(ev.key,C); }
    C.n++; if(ev.win) C.win++; if(ev.win&&ev.low7&&!ev.rmwRead) C.low7++;
    C.vals[value]=(C.vals[value]||0)+1; C.slots[slot]=(C.slots[slot]||0)+1;
    if(ev.rt&&ev.rt.slot===slot) C.hdl[ev.rt.handler||"未归属"]=(C.hdl[ev.rt.handler||"未归属"]||0)+1;
    if(!ev.rmwRead&&F.kind==="jsr"){ if(rec){ C.chanRec++; if(rec.last&&rec.last.x!==xNow) C.chanXBad++; } else C.chanNone++; }
    let G=callers.get(ev.key);
    if(!G){ G={key:ev.key,rel,kind:F.kind,sub:F.sub,jsrCur:F.cur,jsrOp:F.curOp,tgt:F.tgt,tgtPh:F.tgtPh,
        tgtLab:F.tgtLab,f1key:F1?F1.key:null,f1Kind:F1?F1.kind:null,n:0,win:0,low7:0,
        sites:new Map(),vals:{},slots:{},hdl:{},relHist:{},chanRec:0,chanNone:0,chanXBad:0,
        candPh:F.cands.slice(0,10),ra1Hist:{},shHist:{},
        hookable:rosterOfRa(ra).some((e)=>e.hookable)};
      callers.set(ev.key,G); }
    G.n++; if(ev.win) G.win++; if(ev.win&&ev.low7&&!ev.rmwRead) G.low7++;
    G.sites.set(siteKey,(G.sites.get(siteKey)||0)+1);
    G.vals[value]=(G.vals[value]||0)+1; G.slots[slot]=(G.slots[slot]||0)+1;
    if(ev.rt&&ev.rt.slot===slot) G.hdl[ev.rt.handler||"未归属"]=(G.hdl[ev.rt.handler||"未归属"]||0)+1;
    bump(G.relHist,rel); bump(G.ra1Hist,H4(ra1)); bump(G.shHist,sh);
    if(!ev.rmwRead&&F.kind==="jsr"){ if(rec){ G.chanRec++; if(rec.last&&rec.last.x!==xNow) G.chanXBad++; } else G.chanNone++; }
  }
  return ow(addr,value);
};
/* ── 跑带 ─────────────────────────────────────────────────────────────────── */
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
for(let f=0;f<TOTAL;f++){ frame=f;
  ours.bus.setButtons(1,(f<tapeDoc.frames.length?tapeDoc.frames[f]:0)|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
if(pendRoute) pendUnclosed++;
/* ── 汇总 ─────────────────────────────────────────────────────────────────── */
const winEv=writes.filter((e)=>e.win&&!e.rmwRead);
const winLow7=winEv.filter((e)=>e.low7);
const jsrVals=[...jsrRoster.values()];
const pin={band:bi,tape:TAPE,from:S0,frames:TOTAL,window:WINDOW,seqMax:seq,seqWrites:writes.length,
  startAttrib:{insn:INSN.size,unres:unresEv,ambig:ambigEv},
  staticRoster:{staticSites:staticSites.size,routines:routineNames.size,
    jsrBound:jsrVals.length,jsrRaw:rawJsr,ctrlBound:ctrlRoster.length,ctrlRaw:rawRts,
    jsrHookOk:chanHookOk,jsrSkipShell:chanSkipShell,jsrSkipNoFn:chanSkipNoFn,
    ctrlHookOk,ctrlSkipShell,ctrlSkipNoFn,
    jsrWithRuns:jsrVals.filter((e)=>e.runs>0).length,jsrRuns:chanRuns,raKeys:chanRec.size},
  writes:{all:writes.length,win:writes.filter((e)=>e.win).length,sites:sites.size,
    winLd:winEv.length,low7:winLow7.length,winSites:[...sites.values()].filter((S)=>S.win>0).length},
  routes:{n:routes.length,pendMissing,pendUnclosed,vecMismatch},
  shadow:{pop:shPop,popEmpty:shPopEmpty,rtiClear:shRtiClear,
    eq:winEv.filter((e)=>e.sh==="eq").length,ne:winEv.filter((e)=>e.sh==="ne").length,
    nil:winEv.filter((e)=>e.sh==="nil").length},
  rel:relHist,relWin:relWinHist,relLow7:relLow7Hist,
  chan:{jsrFrames:winEv.filter((e)=>e.F.kind==="jsr").length,
    rec:winEv.filter((e)=>e.F.kind==="jsr"&&e.chanRec).length,
    none:winEv.filter((e)=>e.F.kind==="jsr"&&!e.chanRec).length,
    noneHookable:winEv.filter((e)=>e.F.kind==="jsr"&&!e.chanRec&&e.rosRun).length,
    raSlotHi:chanRaSlotHi,
    noneShell:winEv.filter((e)=>e.F.kind==="jsr"&&!e.chanRec&&e.rosN&&!e.rosHook).length,
    noneRuns0:winEv.filter((e)=>e.F.kind==="jsr"&&!e.chanRec&&e.rosHook&&!e.rosRun).length,
    noneNoRoster:winEv.filter((e)=>e.F.kind==="jsr"&&!e.chanRec&&!e.rosN).length,
    xBad:winEv.filter((e)=>e.F.kind==="jsr"&&e.chanRec&&e.chanX!==null&&e.chanX!==e.xNow).length},
  bridge:{n:winEv.filter((e)=>e.F.kind==="bridge").length,
    low7:winLow7.filter((e)=>e.F.kind==="bridge").length,
    f1Kind:{...(()=>{ const o={}; for(const e of winEv) if(e.F.kind==="bridge") bump(o,e.F1?e.F1.kind:"noF1"); return o; })()},
    sites:[...new Set(winEv.filter((e)=>e.F.kind==="bridge").map((e)=>e.site))].sort()},
  callerKeys:callers.size,
  siteRows:[...sites.values()].filter((S)=>S.n>0).sort((a,b)=>b.n-a.n).map((S)=>({site:S.site,
    labSS:S.labSS,lab67:S.lab67,mn:S.mn,rmwForm:S.rmwForm,n:S.n,win:S.win,winLd:S.winLd,
    low7:S.low7,rmwRead:S.rmwRead,rmwSkip:S.rmwSkip,relHist:S.relHist,chanRec:S.chanRec,chanNone:S.chanNone,
    chanXBad:S.chanXBad,shEq:S.shEq,shNe:S.shNe,shNil:S.shNil,
    callers:[...S.callers.values()].sort((a,b)=>b.n-a.n).map((C)=>({key:C.key,rel:C.rel,kind:C.kind,sub:C.sub,
      tgtLab:C.tgtLab,f1key:C.f1key,f1Kind:C.f1Kind,n:C.n,win:C.win,low7:C.low7,vals:C.vals,slots:C.slots,
      hdl:C.hdl,chanRec:C.chanRec,chanNone:C.chanNone,chanXBad:C.chanXBad,candN:C.candN,hookable:C.hookable}))})),
  callerRows:[...callers.values()].sort((a,b)=>b.n-a.n).map((G)=>({key:G.key,rel:G.rel,kind:G.kind,sub:G.sub,
    jsrCur:G.jsrCur<0?null:H5(G.jsrCur),jsrOp:G.jsrOp<0?null:H2(G.jsrOp),tgt:H4(G.tgt),tgtLab:G.tgtLab,
    f1key:G.f1key,f1Kind:G.f1Kind,n:G.n,win:G.win,low7:G.low7,
    sites:[...G.sites.entries()].sort((a,b)=>b[1]-a[1]),vals:G.vals,slots:G.slots,hdl:G.hdl,
    relHist:G.relHist,chanRec:G.chanRec,chanNone:G.chanNone,chanXBad:G.chanXBad,hookable:G.hookable,
    shHist:G.shHist,candPh:G.candPh.map(H5),
    ra1:[...Object.entries(G.ra1Hist).sort((a,b)=>b[1]-a[1]).slice(0,4)],
    chanRuns:(chanRec.get(parseInt(G.key.slice(4,8),16))||{n:0}).n,
    roster:jsrVals.filter((e)=>e.ph===G.jsrCur).map((e)=>({ph:H5(e.ph),hookable:e.hookable,runs:e.runs,labels:e.labels}))})),
  ex,
  jsrRoster:jsrVals.map((e)=>({ph:H5(e.ph),log:H4(e.log),ra:H4(e.ra),tgt:H4(e.tgt),
    hookable:e.hookable,runs:e.runs,labels:e.labels,
    raSeen:Object.keys(e.raSeen).length?e.raSeen:undefined}))};
console.log(JSON.stringify({tape:TAPE,band:bi,window:WINDOW,writes:pin.writes,
  startAttrib:pin.startAttrib,staticRoster:pin.staticRoster,routes:pin.routes,shadow:pin.shadow,
  relWin:pin.relWin,relLow7:pin.relLow7,chan:pin.chan,bridge:pin.bridge,
  callerKeys:pin.callerKeys,top:pin.callerRows.slice(0,8).map((G)=>[G.key,G.n,G.low7,G.rel,G.tgtLab])},null,1));
if(arg("--json")) fs.writeFileSync(arg("--json"),JSON.stringify(pin,null,1));
if(arg("--jsonl")){ const L=[...writes.map((e)=>JSON.stringify({t:"W",s:e.s,f:e.f,win:e.win,slot:e.slot,ea:e.ea,
    pre:e.pre,post:e.post,low7:e.low7,rmwRead:e.rmwRead,site:e.site,ph:e.ph,labSS:e.labSS,lab67:e.lab67,
    key:e.key,rel:e.rel,kind:e.F.kind,sub:e.F.sub,ra:e.ra,ra1:e.ra1,jsrLog:e.F.jsrLog,cur:e.F.cur,
    curOp:e.F.curOp,cands:e.F.cands,tgt:e.F.tgt,tgtLab:e.F.tgtLab,
    rosN:e.rosN,rosHook:e.rosHook,rosRun:e.rosRun,
    nextPh:e.F.nextPh,nxtMn:e.F.nxtMn,jmpMn:e.F.jmpMn,f1:e.F1?{key:e.F1.key,kind:e.F1.kind,
      sub:e.F1.sub,ra:e.F1.ra,cur:e.F1.cur,tgtLab:e.F1.tgtLab}:null,
    sh:e.sh,shTop:e.shTop,chanRec:e.chanRec,chanX:e.chanX,x:e.xNow,sp:e.sp,rt:e.rt,
    st6c:e.st6c,st3c:e.st3c,dist:e.dist,ang:e.ang})),
    ...routes.map((r)=>JSON.stringify({t:"R",s:r.s,f:r.f,slot:r.slot,x:r.x,raw7:r.raw7,tgt:r.tgt,
      handler:r.handler,tgtLab:r.tgtLab}))];
  L.sort((a,b)=>JSON.parse(a).s-JSON.parse(b).s);
  fs.writeFileSync(arg("--jsonl"),L.join("\n")+"\n"); }
if(unresEv||ambigEv) console.log("★起始 PC 回解不干净 unres="+unresEv+" ambig="+ambigEv+" ⇒ 本批读数作废");
