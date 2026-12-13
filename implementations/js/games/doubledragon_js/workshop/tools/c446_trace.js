"use strict";
/* P5b65 动态层：读站取到值**之后实际执行了哪几条指令**（指令级执行流取证）。
 * 为什么不能只靠静态层（tools/c446_static.js）：静态只能列出"可能的消费形态"，
 *   分支有两条腿、jsr 之后不透明、别名读手目标在运行期——所以"低 7 位到底被拿去查表还是比较"
 *   必须看**真跑起来那 12 条指令**。本层就是干这个的记录仪，不做任何判断（判断在证人层现算）。
 * 三层挂法（顺序有讲究，外层包内层）：
 *   ① 读站钩：与 P5b64 同式——逐站钩 cpu.compiled[ph]＋执行前按名册 md/abs/zp 算 ea。
 *      ★编译模式下 bus.read 看不见指令取数（P5b64 §2 实测），读侧只有这一条路。
 *   ② 写站钩：只挂 P5b63 钉档里出现过的那几个置位/清零站，逐笔记 pre／post（执行后读回），
 *      用来判"清零是不是保留低 7 位"。
 *   ③ 全局逐指令钩：把 cpu.compiled 的每条指令函数再包一层，trace 开着时记
 *      [ph,a,x,y,s,frame]。编译产物是**一条指令一个函数**（gen/dd2.prg.gen.js 头注），
 *      所以这一层给出真指令流；不在 trace 窗口里时只多一次空判。
 * 采样口径（写死，可复算）：bit7=1 的读笔**全 trace**；bit7=0 的读笔按站计数每 SAMPLE0 笔取一笔
 *   作对照组。一次最多记 TRACE 条指令；trace 期间又撞到新的读事件⇒旧 trace 标 truncated 并计数。
 * 纪律：不命名 R-MOVE-2／R-MOVE-3、不连 Game::tick()、不改已发表件（名册/窗口钉档只读引用）、
 *   不碰 implementations/rust/**、sabotage 零改动。
 * 用法: node tools/c446_trace.js --band 2 [--trace 12] [--sample0 64]
 *        [--roster evidence/p5b64_r446_static_core.json]
 *        [--wpin evidence/p5b63_ledger_core_b2_pin.json]
 *        [--jsonl /tmp/p65_tr.jsonl] [--pin /tmp/p65_tr.json] [--dump-pin] [--from N] [--frames N]
 *        [--evjsonl /tmp/p65_ev.jsonl]   全部读事件流（证人层据此独立复算采样口径，不抄计数） */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), DD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const H4P=(n)=>n.toString(16).padStart(4,"0"), H5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
const BANDS=[["tape_play1",6000,3227],["tape_long",6000,0],["tape_advance_p1",12000,0],["tape_bot9",12000,0]];
const bi=NUM(arg("--band","0")); if(!(bi>=0&&bi<BANDS.length)) throw new Error("--band 需 0..3");
const [TAPE,N0,S0]=BANDS[bi];
const FROM=NUM(arg("--from",String(S0)));
const TOTAL=NUM(arg("--frames",String(N0)));
const WINDOW=(FROM===S0&&TOTAL===N0)?"published":"wide";
const TRACE=NUM(arg("--trace","12")), SAMPLE0=NUM(arg("--sample0","64"));
if(!(TRACE>0&&TRACE<=64)) throw new Error("--trace 需 1..64");
if(!(SAMPLE0>0)) throw new Error("--sample0 需 ≥1");
const PROF_BY_RANGE={"0446..044c":"core","0446..044f":"adj","0446..0458":"edge"};
const ROSTER=require(arg("--roster",path.join(W,"evidence/p5b64_r446_static_core.json")));
const SS=require("./selector_static.js");
const P=SS.P;
/* ── 名册自检（沿用 P5b64 口径：站字节与模式必须仍与解码器一致） ─────────── */
const rosterBad=[];
for(const s of ROSTER.stations){ const d=SS.dec(s.ph);
  if(!d||d.len!==s.len||(d.text||"").replace(/\s+/g," ").toLowerCase()!==String(s.text).toLowerCase())
    rosterBad.push({ph:H5(s.ph),want:s.text,got:d?d.text:"解码失败"});
  else if(d.md!==s.md||d.zp!==s.zp||(d.abs||undefined)!==(s.abs===undefined?undefined:s.abs))
    rosterBad.push({ph:H5(s.ph),want:s.md+"/abs="+s.abs+"/zp="+s.zp,got:d.md+"/abs="+d.abs+"/zp="+d.zp}); }
if(rosterBad.length) throw new Error("名册与 ROM 解码不一致："+JSON.stringify(rosterBad.slice(0,4)));
const LO=parseInt(ROSTER.range[0].slice(1),16), HI=parseInt(ROSTER.range[1].slice(1),16);
const SLOTM=ROSTER.slotMax;
const PROFILE=PROF_BY_RANGE[H4P(LO)+".."+H4P(HI)]||("custom:"+H4P(LO)+".."+H4P(HI));
/* ── ea 求值器（与 P5b64 同式；★工厂必须先拿名册站实例化，忘了就会拿到函数本身） ── */
const EAF={a:(s)=>()=>s.abs&0xffff, A:(s)=>(c)=>(s.abs+c.x)&0xffff, B:(s)=>(c,m)=>(s.abs+c.y)&0xffff,
  J:(s)=>(c,m)=>((m[s.zp]|(m[(s.zp+1)&0xff]<<8))+c.y)&0xffff,
  I:(s)=>(c,m)=>{const b=(s.zp+c.x)&0xff;return m[b]|(m[(b+1)&0xff]<<8);}};
const mk=(s)=>{ const f=EAF[s.md]; if(!f) throw new Error("名册含未登记模式 md="+s.md+" @ "+H5(s.ph)); return f(s); };
const sites=[]; for(const s of ROSTER.stations) sites.push({...s,ea:mk(s),guard:/^lda \$0446,X$/i.test(s.text)});
/* ── 写站：P5b63 钉档里出现过的置位/清零站（pre/post 取证对象） ───────────── */
const WPIN=JSON.parse(fs.readFileSync(arg("--wpin",path.join(W,"evidence/p5b63_ledger_core_b"+bi+"_pin.json")),"utf8"));
if(WPIN.band!==bi||WPIN.profile!==PROFILE||WPIN.window!=="published")
  throw new Error("窗口钉档与本跑口径不合："+JSON.stringify({want:{band:bi,profile:PROFILE,window:"published"},
    got:{band:WPIN.band,profile:WPIN.profile,window:WPIN.window}}));
if(WPIN.range[0]!==LO||WPIN.range[1]!==HI)
  throw new Error("窗口钉档区间与名册区间不合");
const WINDOWS=WPIN.windowList.map((w)=>({addr:w.addr,slot:w.slot,setF:w.setF,clrF:w.clrF,dur:w.dur,setV:w.setV,
  setIp:w.setIp,setRoutine:w.setRoutine,clrIp:w.clrIp,clrRoutine:w.clrRoutine}));
const WSITES=new Map();
for(const w of WINDOWS){ for(const ip of [w.setIp,w.clrIp]){ if(!ip) continue;
  if(!WSITES.has(ip)) WSITES.set(ip,{ip,role:{set:0,clr:0},routines:new Set()});
  WSITES.get(ip).role[w.clrIp===ip&&w.setIp!==ip?"clr":"set"]++;
  WSITES.get(ip).routines.add(w.clrIp===ip&&w.setIp!==ip?w.clrRoutine:w.setRoutine); } }
const wSites=[];
for(const rec of [...WSITES.values()].sort((a,b)=>a.ip.localeCompare(b.ip))){
  const ph=parseInt(rec.ip.slice(3),16); const d=SS.dec(ph);
  if(!d||!["sta","stx","sty","inc","dec","asl","lsr","rol","ror"].includes(d.mn))
    throw new Error("P5b63 记录的写站 "+rec.ip+" 解码不是存储/RMW："+(d?d.text:"失败"));
  if(!["a","A","z","X","Y","B"].includes(d.md))
    throw new Error("写站 "+rec.ip+" 的寻址模式 "+d.md+" 不在写侧 ea 表里（fail-closed）");
  wSites.push({ph,rec,ea:mk({md:d.md,abs:d.abs,zp:d.zp}),text:d.text,role:rec.role,routines:[...rec.routines].sort()}); }
/* ── 机器 ─────────────────────────────────────────────────────────────────── */
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
const m=ours.bus.mem, cpu=ours.cpu;
ours.enableCompiled(path.join(DD,"gen/dd2.prg.gen.js"),{
  codeConst:path.join(DD,"gen/dd2.codeconst.gen.js"),ranges:path.join(DD,"gen/dd2.code.ranges.json"),
  idiom:require(path.join(DD,"idiom/index.js")),erase:true});
const bootSnap={}; for(let a=LO;a<=HI;a++) bootSnap[a.toString(16)]=m[a];
let frame=0, seq=0;
const CAP=NUM(arg("--cap","400000")); if(!(CAP>0)) throw new Error("--cap 需 ≥1");
const events=[], writeEvents=[], traces=[];
const open=[]; let truncated=0, execTotal=0, hitSlotOut=0;
const exec={}, hitSt={}, slotHits={}, xhist={}, perStationCnt={};
const inWin=(f)=>f>=FROM&&f<TOTAL;
/* ① 读站钩 */
for(const s of sites){ const ph=s.ph, orig=cpu.compiled[ph], eaF=s.ea, isG=s.guard;
  if(typeof orig!=="function") throw new Error("名册站缺编译函数："+H5(ph));
  const key=H5(ph)+":"+s.text+"@"+s.routine;
  cpu.compiled[ph]=(c)=>{ if(inWin(frame)){ execTotal++; exec[key]=(exec[key]||0)+1;
    const ea=eaF(c,m);
    if(ea>=LO&&ea<=HI){ const v=m[ea], b7=(v>>7)&1, slot=ea-LO, x=c.x&0xff;
      hitSt[key]=(hitSt[key]||0)+1; xhist[x]=(xhist[x]||0)+1; slotHits[slot]=(slotHits[slot]||0)+1;
      if(x>SLOTM) hitSlotOut++;
      const ev={t:"R",s:seq++,f:frame,ip:H5(ph),log:s.log,text:s.text,cls:s.cls,ea,slot,x,y:c.y&0xff,v,bit7:b7,
        routine:s.routine,bank:s.bank};
      events.push(ev);
      /* 归属封口：本笔读之后又撞到新的读事件，旧 trace 的剩余指令流就不能再算作**上一笔**
       * 读数的消费（两笔读数的消费混在一条流里）。就地封口并计 truncated。
       * 首版只在注释里声明了这条政策却没实现（truncated 恒 0），P5b65 自查补上。 */
      for(const t of open){ if(t.left>0){ t.cut=1; truncated++; } } open.length=0;
      perStationCnt[key]=(perStationCnt[key]||0)+1;
      const want=b7?true:(perStationCnt[key]%SAMPLE0===0);
      if(want&&traces.length<CAP){ const t={kind:b7?"b7":"ctrl",ev,tr:[],left:TRACE,cut:0};
        traces.push(t); open.push(t); } }
    else if(isG){ } }
    orig(c); }; }
/* ② 写站钩（pre→执行→post） */
for(const ws of wSites){ const ph=ws.ph, orig=cpu.compiled[ph], eaF=ws.ea;
  if(typeof orig!=="function") throw new Error("写站缺编译函数："+H5(ph));
  cpu.compiled[ph]=(c)=>{ let ran=false;
    if(inWin(frame)){ const ea=eaF(c,m);
      if(ea>=LO&&ea<=HI){ const pre=m[ea]; orig(c); ran=true; const post=m[ea];
        writeEvents.push({t:"W",s:seq++,f:frame,ip:H5(ph),ea,slot:ea-LO,pre,post_v:post,
          text:ws.text,routines:ws.routines});
      } }
    if(!ran) orig(c); }; }
/* ③ 全局逐指令钩（最后装⇒包在最外层） */
const M=cpu.compiled; let wrapped=0;
for(const k of Object.keys(M)){ const orig=M[k]; if(typeof orig!=="function") continue;
  const ph=Number(k);
  M[k]=function(c){ if(open.length){ for(let i=open.length-1;i>=0;i--){ const t=open[i];
      if(t.left>0){ t.left--; t.tr.push([ph,c.a,c.x,c.y,c.s,frame]); }
      if(t.left<=0) open.splice(i,1); } }
    orig(c); }; wrapped++; }
/* ── 跑带（机器恒从 f=0 冷启动） ─────────────────────────────────────────── */
for(let f=0;f<TOTAL;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
/* ── 统计 ─────────────────────────────────────────────────────────────────── */
const cnt=(arr,f)=>{ const o={}; for(const e of arr){ const k=f(e); o[k]=(o[k]||0)+1; } return o; };
const traceByStation={},traceByKind={b7:0,ctrl:0};
for(const t of traces){ const k=t.ev.ip+":"+t.ev.text+"@"+t.ev.routine;
  traceByStation[k]=(traceByStation[k]||0)+1; traceByKind[t.kind]++; }
const pin={band:bi,tape:TAPE,from:FROM,frames:TOTAL,window:WINDOW,range:[LO,HI],profile:PROFILE,slotMax:SLOTM,
  rosterStations:ROSTER.stations.length,hookStations:sites.length,execStations:Object.keys(exec).length,execTotal,
  hitStations:Object.keys(hitSt).length,hits:events.length,hitsBit7:events.filter((e)=>e.bit7).length,
  hitByStation:hitSt,execByStation:exec,hitsBySlot:slotHits,hitsByX:xhist,hitsSlotOut:hitSlotOut,
  wrapped,traceBudget:TRACE,sample0:SAMPLE0,
  traces:traces.length,tracesB7:traceByKind.b7,tracesCtrl:traceByKind.ctrl,truncated,
  traceByStation,traceTrInstr:traces.reduce((a,t)=>a+t.tr.length,0),
  traceLens:cnt(traces,(t)=>t.tr.length),
  writesAtSites:writeEvents.length,writeSites:wSites.map((w)=>({ip:H5(w.ph),text:w.text,role:w.role,routines:w.routines})),
  writeEvents,
  windowList:WINDOWS,bootSnap,
  note:{policy:"bit7=1 全 trace；bit7=0 每站第 n 笔且 n%"+SAMPLE0+"==0 作对照；一次最多 "+TRACE+" 条指令；trace 期间撞到新读事件⇒旧 trace 标 truncated",
    instrGranularity:"gen/dd2.prg.gen.js 一条指令一个函数 ⇒ cpu.compiled 逐地址包裹＝指令级执行流"}};
/* ── 证人层需要的旁证件：① 已证段清单（trace 的 pc 必须落在已证段内）
 *    ② 每个出现过的 trace pc 的 ROM 字节＋长度（证人自带小操作码表独立解码，不共用本层解码）*/
const pcSet=new Set(); for(const t of traces) for(const r of t.tr) pcSet.add(r[0]);
const byteMap={}; for(const ph of [...pcSet].sort((a,b)=>a-b)){ const d=SS.dec(ph);
  const n=(d&&d.len>0)?d.len:1; const bs=[]; for(let i=0;i<n;i++) bs.push(P[ph+i].toString(16).padStart(2,"0"));
  byteMap[H5(ph)]={bytes:bs.join(" "),len:n,dec:(d&&d.text)||null}; }
const spanList=[]; for(const r of SS.routines) for(const [lo,hi] of r.spans) spanList.push([lo,hi,r.name]);
spanList.sort((a,b)=>a[0]-b[0]||a[1]-b[1]);
const aux={band:bi,profile:PROFILE,range:[LO,HI],
  stations:ROSTER.stations.map((s)=>({ph:H5(s.ph),len:s.len,text:s.text})),pcs:byteMap,spans:spanList};
if(arg("--aux")) fs.writeFileSync(arg("--aux"),JSON.stringify(aux));
/* ── 人读解码：每站每种 kind 取前 N 条 trace，指令流按 ROM 现解码 ─────────── */
const PER=NUM(arg("--per","12")); const seenBy={}; const picks=[];
for(const t of traces){ const k=t.kind+"|"+t.ev.ip; seenBy[k]=(seenBy[k]||0)+1; if(seenBy[k]<=PER) picks.push(t); }
const tmd=["# P5b65 动态层：读笔之后的真指令流（带 "+bi+" "+TAPE+"；档 "+PROFILE+"）\n",
  "\n采样口径 "+pin.note.policy+"。下面每站每类最多 "+PER+" 条，指令按 ROM 现解码（dec 失败标 ?）。\n"];
for(const t of picks){ const e=t.ev;
  tmd.push("\n### "+e.ip+" `"+e.text+"` @"+e.routine+"  f="+e.f+" 读到 $"+e.v.toString(16)
    +(e.bit7?"（bit7=1）":"（bit7=0 对照）")+"  X="+e.x+" Y="+e.y+" slot="+e.slot+"\n\n```\n");
  for(const r of t.tr){ let d; try{ d=SS.dec(r[0]); }catch(err){ d=null; }
    tmd.push("  "+H5(r[0])+"  "+((d&&d.text)||"?").padEnd(18)+"  A=$"+r[1].toString(16).padStart(2,"0")
      +" X="+r[2]+" Y="+r[3]+" f="+r[5]+"\n"); }
  tmd.push("```\n"); }
if(arg("--tracemd")) fs.writeFileSync(arg("--tracemd"),tmd.join(""));
if(arg("--pin")) fs.writeFileSync(arg("--pin"),JSON.stringify(pin,null,1));
if(arg("--jsonl")) fs.writeFileSync(arg("--jsonl"),traces.map((t)=>JSON.stringify(t)).join("\n")+(traces.length?"\n":""));
if(arg("--evjsonl")) fs.writeFileSync(arg("--evjsonl"),events.map((e)=>JSON.stringify(e)).join("\n")+(events.length?"\n":""));
if(arg("--wevjsonl")) fs.writeFileSync(arg("--wevjsonl"),writeEvents.map((e)=>JSON.stringify(e)).join("\n")+(writeEvents.length?"\n":""));
const sortk=(o)=>{ if(Array.isArray(o)) return o.map(sortk);
  if(o&&typeof o==="object"){ const r={}; for(const k of Object.keys(o).sort()) r[k]=sortk(o[k]); return r; } return o; };
console.log("TRACE band="+bi+" profile="+PROFILE+" tape="+TAPE+" window="+WINDOW
  +" exec="+execTotal+" hits="+events.length+" hitsBit7="+pin.hitsBit7
  +" traces="+traces.length+" b7="+pin.tracesB7+" ctrl="+pin.tracesCtrl+" truncated="+truncated
  +" instrs="+pin.traceTrInstr+" writes="+writeEvents.length+" wrapped="+wrapped);
if(arg("--dump-pin")) console.log(JSON.stringify(sortk(pin)));
