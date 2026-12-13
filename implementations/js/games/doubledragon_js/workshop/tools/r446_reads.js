"use strict";
/* P5b64 动态层：`$0446..$044c`（七槽表）的**读站级**捕获。
 * 为什么要换口径（P5b63 §读侧的已知缺口）：那批读侧是**根入口级**快照，实测四带 579 次
 *   根入口的 X 恒等于 0 ⇒「守卫读到 bit7 全 0」只覆盖 `$0446` 那一字节；而置位窗口发生在
 *   槽 2/3/6。要回答"门开的时候到底有没有任何读手读到过 1"，必须把口径升到读站级：
 *   逐条静态读站（tools/r446_static.js 名册）＋逐站钩子＋执行前算有效地址。
 * ★为什么不能挂总线：编译模式下 `bus.read` 看不见指令取数（实测 1200 帧 tape_play1 只命中
 *   7 次，全是 init 的 ph$1fd7d 读-改-写）⇒ 读侧只有逐站钩 `cpu.compiled[ph]` 这一条路。
 * 地址不第二处手写：ea 由名册里的 `md`/`abs`/`zp` 现算（模式字母见 selector_static 头注）：
 *   a=abs A=abs,X B=abs,Y J=(zp),Y I=(zp,X)；遇到名册里没有的模式＝当场抛（fail-closed）。
 * 三条独立读数，各自单独可复核：
 *   R-A 站级执行/命中计数：每站窗内执行次数（含 ea 出界的）＋ea 落进区间的读事件；
 *   R-B 读事件流：f/ip/text/cls/ea/slot/x/y/v/bit7（位侧只记"读到的值"，不推断含义）；
 *   R-C 与 P5b63 写侧置位窗口做重叠：同址＋f∈[setF,clrF] ⇒ 门开期间有没有读手、读到的是不是 1。
 * 纪律：不命名 R-MOVE-2／R-MOVE-3、不连 Game::tick()、不改已发表件（名册只读引用）、
 *   golden／采集器／idiom 一字未动、不碰 implementations/rust/**、sabotage 零改动。
 * 用法: node tools/r446_reads.js --band 0 [--jsonl /tmp/p64_reads.jsonl]
 *        [--pin /tmp/p64_pin.json] [--dump-pin] [--from N] [--frames N]
 *        [--roster evidence/p5b64_r446_static_core.json]
 *        [--wpin evidence/p5b63_ledger_core_b0_pin.json] */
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
const SLOTMAX=NUM(arg("--slotmax","6"));
const PROF_BY_RANGE={"0446..044c":"core","0446..044f":"adj","0446..0458":"edge"};
const ROSTER=require(arg("--roster",path.join(W,"evidence/p5b64_r446_static_core.json")));
/* 区间口径**由名册决定**（读站级不许换区间还沿用旧名册）：名册 range 即本跑的捕获区间。 */
const LO=parseInt(ROSTER.range[0].slice(1),16), HI=parseInt(ROSTER.range[1].slice(1),16);
const SLOTM=ROSTER.slotMax; if(SLOTM!==SLOTMAX) throw new Error("名册槽域 "+SLOTM+" 与 --slotmax "+SLOTMAX+" 不合");
const PROFILE=PROF_BY_RANGE[H4P(LO)+".."+H4P(HI)]||("custom:"+H4P(LO)+".."+H4P(HI));
const SS=require("./selector_static.js");
/* ── 名册自检：站字节必须仍与解码器一致，且解码出的模式与名册记录一致 ───────── */
const rosterBad=[];
for(const s of ROSTER.stations){ const d=SS.dec(s.ph);
  if(!d||d.len!==s.len||(d.text||"").replace(/\s+/g," ").toLowerCase()!==String(s.text).toLowerCase())
    rosterBad.push({ph:H5(s.ph),want:s.text,got:d?d.text:"解码失败"});
  else if(d.md!==s.md||d.zp!==s.zp||(d.abs||undefined)!==(s.abs===undefined?undefined:s.abs))
    rosterBad.push({ph:H5(s.ph),want:s.md+"/abs="+s.abs+"/zp="+s.zp,got:d.md+"/abs="+d.abs+"/zp="+d.zp}); }
if(rosterBad.length) throw new Error("名册与 ROM 解码不一致："+JSON.stringify(rosterBad.slice(0,4)));
/* ── ea 求值器：按模式分派；未知模式＝抛 ─────────────────────────────── */
const EAF={
  a:(s)=>()=>s.abs&0xffff,
  A:(s)=>(c)=>(s.abs+c.x)&0xffff,
  B:(s)=>(c,m)=>(s.abs+c.y)&0xffff,
  J:(s)=>(c,m)=>((m[s.zp]|(m[(s.zp+1)&0xff]<<8))+c.y)&0xffff,
  I:(s)=>(c,m)=>{ const b=(s.zp+c.x)&0xff; return m[b]|(m[(b+1)&0xff]<<8); }};
const sites=[];
for(const s of ROSTER.stations){ const f=EAF[s.md];
  if(!f) throw new Error("名册含未登记的模式 md="+s.md+" @ "+H5(s.ph)+"（ea 无法求值＝fail-closed）");
  sites.push({...s,ea:f(s),guard:/^lda \$0446,X$/i.test(s.text)}); }
/* ── P5b63 写侧置位窗口（读侧重叠的对照组；只读引用，不修改） ──────────── */
const WPIN=JSON.parse(fs.readFileSync(arg("--wpin",path.join(W,"evidence/p5b63_ledger_core_b"+bi+"_pin.json")),"utf8"));
if(WPIN.band!==bi||WPIN.profile!==PROFILE||WPIN.window!=="published")
  throw new Error("窗口钉档与本跑口径不合："+JSON.stringify({want:{band:bi,profile:PROFILE,window:"published"},
    got:{band:WPIN.band,profile:WPIN.profile,window:WPIN.window}}));
if(WPIN.range[0]!==LO||WPIN.range[1]!==HI)
  throw new Error("窗口钉档区间 "+WPIN.range.join("..")+" 与名册区间 "+LO.toString(16)+".."+HI.toString(16)+" 不合");
const WINDOWS=WPIN.windowList.map((w)=>({addr:w.addr,slot:w.slot,setF:w.setF,clrF:w.clrF,dur:w.dur,
  setV:w.setV,setIp:w.setIp,setRoutine:w.setRoutine,clrIp:w.clrIp,clrRoutine:w.clrRoutine}));
for(const w of WINDOWS) if(!(w.addr>=LO&&w.addr<=HI)) throw new Error("窗口钉档含区间外地址 "+w.addr);
/* ── 机器 ─────────────────────────────────────────────────────────────── */
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
const m=ours.bus.mem, cpu=ours.cpu;
ours.enableCompiled(path.join(DD,"gen/dd2.prg.gen.js"),{
  codeConst:path.join(DD,"gen/dd2.codeconst.gen.js"),ranges:path.join(DD,"gen/dd2.code.ranges.json"),
  idiom:require(path.join(DD,"idiom/index.js")),erase:true});
const bootSnap={}; for(let a=LO;a<=HI;a++) bootSnap[a.toString(16)]=m[a];
let frame=0, seq=0; const events=[]; const missHook=[];
const inWin=(f)=>f>=FROM&&f<TOTAL;
const exec={}, hitSt={}, xhist={}, slotHits={}, guardX={}, guardExec={};
let execTotal=0, hitSlotOut=0;
const pokesAt=(f)=>{ const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v; };
for(const s of sites){ const ph=s.ph, orig=cpu.compiled[ph];
  if(typeof orig!=="function"){ missHook.push(H5(ph)); continue; }
  const key=H5(ph)+":"+s.text+"@"+s.routine;
  const eaF=s.ea, isG=s.guard;
  cpu.compiled[ph]=(c)=>{
    if(inWin(frame)){
      execTotal++; exec[key]=(exec[key]||0)+1;
      const ea=eaF(c,m);
      if(ea>=LO&&ea<=HI){
        const v=m[ea], b7=(v>>7)&1, slot=ea-LO, x=c.x&0xff;
        hitSt[key]=(hitSt[key]||0)+1; xhist[x]=(xhist[x]||0)+1; slotHits[slot]=(slotHits[slot]||0)+1;
        if(x>SLOTMAX) hitSlotOut++;
        events.push({t:"R",s:seq++,f:frame,ip:H5(ph),log:s.log,text:s.text,cls:s.cls,rmw:s.rmw,
          ea,slot,x,y:c.y&0xff,v,bit7:b7,routine:s.routine,bank:s.bank});
        if(isG){ const g=guardX[key]||(guardX[key]={}); g[x]=(g[x]||0)+1; }
      } else if(isG){ const g=guardX[key]||(guardX[key]={}); const k="out:"+((ea>>>8)<<8); g[k]=(g[k]||0)+1; }
      if(isG) guardExec[key]=(guardExec[key]||0)+1;
    }
    orig(c); }; }
if(missHook.length) throw new Error("名册站缺编译函数（读侧没有证人）："+JSON.stringify(missHook.slice(0,8))
  +"（共 "+missHook.length+" 条）");
/* ── 跑带（机器恒从 f=0 冷启动；FROM 只是观测窗起点，见 P5b63 自纠①） ────── */
for(let f=0;f<TOTAL;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  pokesAt(f);
  ours.frame(); }
/* ── 与写侧置位窗口做重叠 ─────────────────────────────────────────────── */
const wread=WINDOWS.map((w)=>({...w,reads:0,readsBit7:0,readerSites:{}}));
for(const e of events){ for(const w of wread){ if(w.addr===e.ea&&e.f>=w.setF&&e.f<=w.clrF){
  w.reads++; if(e.bit7) w.readsBit7++; const k=e.ip+":"+e.text; w.readerSites[k]=(w.readerSites[k]||0)+1; } } }
/* ── 统计与产物 ───────────────────────────────────────────────────────── */
const cnt=(arr,f)=>{ const o={}; for(const e of arr){ const k=f(e); o[k]=(o[k]||0)+1; } return o; };
const guardList=sites.filter((s)=>s.guard).map((s)=>{ const key=H5(s.ph)+":"+s.text+"@"+s.routine;
  return {ip:H5(s.ph),log:s.log,routine:s.routine,text:s.text,exec:guardExec[key]||0,
    hits:Object.keys(hitSt).includes(key)?hitSt[key]:0,xHist:guardX[key]||{},
    hitsBit7:events.filter((e)=>e.ip===H5(s.ph)&&e.bit7).length}; });
const pin={band:bi,tape:TAPE,from:FROM,frames:TOTAL,window:WINDOW,range:[LO,HI],profile:PROFILE,slotMax:SLOTM,
  rosterStations:ROSTER.stations.length,rosterByCls:ROSTER.counts.byCls,
  hookStations:sites.length,execStations:Object.keys(exec).length,execTotal,
  hitStations:Object.keys(hitSt).length,hits:events.length,
  hitsByCls:cnt(events,(e)=>e.cls),hitsBySlot:slotHits,hitsByX:xhist,hitsSlotOut:hitSlotOut,
  hitsBit7:events.filter((e)=>e.bit7).length,
  hitsByRmw:cnt(events,(e)=>e.rmw?"rmw":"plain"),
  hitsByRoutine:cnt(events,(e)=>e.routine),
  hitByStation:hitSt,execByStation:exec,
  guardSites:guardList.length,guardExecTotal:guardList.reduce((a,g)=>a+g.exec,0),
  guardHitsTotal:guardList.reduce((a,g)=>a+g.hits,0),
  guardReadsBit7:guardList.reduce((a,g)=>a+g.hitsBit7,0),guardList,
  windowsTotal:WINDOWS.length,windowsWithAnyReads:wread.filter((w)=>w.reads>0).length,
  windowsWithBit7Reads:wread.filter((w)=>w.readsBit7>0).length,
  windowReads:wread,
  bit7Samples:events.filter((e)=>e.bit7).slice(0,40),
  slotNonZeroSamples:events.filter((e)=>e.slot!==0).slice(0,40),
  bootSnap,
  note:{mechanism:"逐站钩 cpu.compiled[ph]＋执行前按名册 md/abs/zp 算 ea（编译模式下 bus.read 看不见指令取数）",
    xOutLabel:"守卫站里 out:$0N＝该站执行但 ea 落在观测区间外（守卫的 X 越出 $446..$44c）"}};
if(arg("--pin")) fs.writeFileSync(arg("--pin"),JSON.stringify(pin,null,1));
if(arg("--jsonl")) fs.writeFileSync(arg("--jsonl"),events.map((e)=>JSON.stringify(e)).join("\n")+(events.length?"\n":""));
const sortk=(o)=>{ if(Array.isArray(o)) return o.map(sortk);
  if(o&&typeof o==="object"){ const r={}; for(const k of Object.keys(o).sort()) r[k]=sortk(o[k]); return r; } return o; };
console.log("READS band="+bi+" profile="+PROFILE+" tape="+TAPE+" window="+WINDOW
  +" stations="+sites.length+" execStations="+pin.execStations+" exec="+execTotal
  +" hitStations="+pin.hitStations+" hits="+events.length+" hitsBit7="+pin.hitsBit7
  +" guardExec="+pin.guardExecTotal+" guardHits="+pin.guardHitsTotal+" guardBit7="+pin.guardReadsBit7
  +" win="+WINDOWS.length+" winWithReads="+pin.windowsWithAnyReads+" winWithBit7Reads="+pin.windowsWithBit7Reads);
if(arg("--dump-pin")) console.log(JSON.stringify(sortk(pin)));
