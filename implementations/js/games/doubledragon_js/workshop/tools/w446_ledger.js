"use strict";
/* P5b63 动态层：`$0446..$044F`（lo/mid 分类根守卫的判定输入表）的**写入台账**＋**读侧对照**。
 * 三条独立证据链，各自单独可复核（纪律：写手是谁／写入值从哪来／读时刻能否看见，是三件事）：
 *   L-A 写侧台账：bus.write 按**有效地址**捕获（与指令形态无关 ⇒ 间址别名一类也被迫现形），
 *       每笔回指到 tools/w446_static.js 的名册站（自己的反解器＝用项目解码器 SS.dec 按
 *       post-PC 回退 2/3 字节复解码，不用 selector_static 的 CAND 表；理由见静态层头注①）。
 *       ★未归属＝硬失败（抛），不允许"归属不明"混进统计。
 *   L-B 复位口径：power-on/reset 的 RAM 值来自 boards/dd2/memory.js 的 mem.fill(0xff,0,0x2000)
 *       ＝**模拟器口径**，不是原程序写手。台账把"复位值"与"程序写入"分开记，
 *       因此 bit7=1 的最初来源不会被误记成某条 6502 指令。
 *   L-C 读侧对照：四条分类根入口（armcond_sub_spec.SPEC.roots，地址不第二处手写）挂快照，
 *       记 f/slot/`$0446,X` 读值/bit7；再与 L-A 的 **bit7 置位窗口**做重叠：
 *       窗口＝同一字节从 bit7 0→1 到下一次 1→0 之间；重叠＝窗口内该槽出现过根入口。
 *       只有"窗口内读到的 bit7"才是守卫真正看见的门状态；窗口计数本身不是。
 * 口径带：--band 0..3 与已发表层同带同窗（BANDS 表同源），--from/--frames 可显式放宽，
 *   放宽档在产物里标 window="wide"，不与钉档混记。
 * 纪律：不命名 R-MOVE-2／R-MOVE-3、不连 Game::tick()、golden／采集器／已发表工具一字未动、
 *   不碰 implementations/rust/**。
 * 用法: node tools/w446_ledger.js --band 0 [--jsonl /tmp/p63_ledger.jsonl]
 *        [--pin /tmp/p63_ledger_pin.json] [--dump-pin] [--from N] [--frames N]
 *        [--lo 0x446] [--hi 0x44f] */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), DD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const H5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
const BANDS=[["tape_play1",6000,3227],["tape_long",6000,0],["tape_advance_p1",12000,0],["tape_bot9",12000,0]];
const bi=NUM(arg("--band","0")); if(!(bi>=0&&bi<BANDS.length)) throw new Error("--band 需 0..3");
const [TAPE,N0,S0]=BANDS[bi];
const FROM=NUM(arg("--from",String(S0)));      /* 观测窗起点（机器一律从 f=0 冷启动，与已发表层同口径） */
const TOTAL=NUM(arg("--frames",String(N0)));    /* 跑到第几帧为止＝已发表层的 N */
/* 区间口径（跑前写死，且必须与名册的 range 一致，见下面的 fail-closed）：
 *   core（缺省）＝$0446..$044C＝守卫 `lda $0446,X` 在**七槽扫描**（P5b10：每 tick 扫 7 槽）
 *     下能读到的全部字节 ⇒ 这是"守卫判定输入"的定义域，不是随手取的十字节窗口。
 *   adj 档＝$0446..$044F：邻域加宽，用来检查 core 的 0 读数不是被区间切出来的。
 *   edge 档＝$0446..$0458：再往外一档，实测写入量暴增（带 0 放宽窗 17→6335 笔）
 *     ⇒ 本批名册**不**声称覆盖整张表，边界外非空这件事本身要留档。 */
const LO=NUM(arg("--lo","0x446")), HI=NUM(arg("--hi","0x44c"));
const H4P=(n)=>n.toString(16).padStart(4,"0");   /* 档名由区间推导，与 w446_static.js 同表 */
const PROF_BY_RANGE={"0446..044c":"core","0446..044f":"adj","0446..0458":"edge"};
const PROFILE=PROF_BY_RANGE[H4P(LO)+".."+H4P(HI)]||("custom:"+H4P(LO)+".."+H4P(HI));
const SLOTMAX=NUM(arg("--slotmax","6"));      /* 七槽扫描：X∈[0,6] */
const WINDOW=(FROM===S0&&TOTAL===N0)?"published":"wide";
const SS=require("./selector_static.js");
const {SPEC,log2ph}=require("./armcond_sub_spec.js");
const ROSTER=require(arg("--roster",path.join(W,"evidence/p5b63_w446_static_core.json")));
const RMAP=new Map(ROSTER.stations.map((s)=>[s.ph,s]));
/* ── 名册自检：名册站的字节必须仍与解码器一致（名册与 ROM 版本对不上＝立刻抛） */
const rosterBad=[];
for(const s of ROSTER.stations){ const d=SS.dec(s.ph);
  if(!d||d.len!==s.len||(d.text||"").replace(/\s+/g," ").toLowerCase()!==String(s.text).toLowerCase())
    rosterBad.push({ph:H5(s.ph),want:s.text,got:d?d.text:"解码失败"}); }
{ const rlo=parseInt(ROSTER.range[0].slice(1),16), rhi=parseInt(ROSTER.range[1].slice(1),16);
  if(rlo!==LO||rhi!==HI) throw new Error("名册区间 "+ROSTER.range.join("..")
    +" 与本次 --lo/--hi "+LO.toString(16)+".."+HI.toString(16)+" 不合 ⇒ 换了区间必须换名册（不同档不许混用）"); }
if(rosterBad.length) throw new Error("名册与 ROM 解码不一致："+JSON.stringify(rosterBad.slice(0,4)));
/* ── 机器（与 P5b62 iv 层同一套挂法；地址全由 SPEC 推导） ─────────────────── */
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const pokeInRange=(()=>{ let n=0,list=[]; for(const [f,ws] of pokes) for(const [a,v] of ws)
  { const aa=typeof a==="string"?parseInt(a,16):a; if(aa>=LO&&aa<=HI){ n++; list.push({f,a:aa,v}); } }
  return {n,list}; })();
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
/* 复位口径（L-B）：reset 之后、跑带之前的 RAM 现场。谁写的全 0xFF？＝memory.js 的 fill。 */
const RESET_SRC=path.join(W,"boards/dd2/memory.js");
const resetFact=fs.readFileSync(RESET_SRC,"utf8").split("\n").map((l,i)=>[i+1,l])
  .filter(([,l])=>/fill\s*\(\s*0xff/i.test(l)).map(([n,l])=>n+":"+l.trim());
ours.enableCompiled(path.join(DD,"gen/dd2.prg.gen.js"),{
  codeConst:path.join(DD,"gen/dd2.codeconst.gen.js"),ranges:path.join(DD,"gen/dd2.code.ranges.json"),
  idiom:require(path.join(DD,"idiom/index.js")),erase:true});
const bootSnap={}; for(let a=LO;a<=HI;a++) bootSnap[a.toString(16)]=m[a];
let frame=0, seq=0; const events=[]; const missHook=[];
const inWin=(f)=>f>=FROM&&f<TOTAL;
/* ── L-A 写侧台账 ──────────────────────────────────────────────────────── */
const WRITE_MN=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
const resolveStore=(postPh,addr,x,y,mem)=>{ /* 反解：post-PC 回退 2/3 字节复解码 */
  for(const len of [2,3]){ const ip=postPh-len; if(ip<0||ip>=SS.P.length) continue;
    let d; try{ d=SS.dec(ip); }catch(e){ continue; }
    if(!d||d.len!==len||!WRITE_MN.has((d.mn||"").toLowerCase())) continue;
    let t=null;
    if(d.md==="a") t=d.abs;
    else if(d.md==="A") t=(d.abs+x)&0xffff;
    else if(d.md==="z") t=d.abs!==undefined?d.abs:SS.P[ip+1];
    else if(d.md==="X"){ const b=SS.P[ip+1]; t=(b+x)&0xff; }
    else if(d.md==="Y"){ const b=SS.P[ip+1]; t=(b+y)&0xff; }
    else if(d.md==="J"){ const pz=SS.P[ip+1]; t=((mem[pz]|(mem[(pz+1)&0xff]<<8))+y)&0xffff; }
    if(t===addr) return {ip,d};
  } return null; };
const unresolved=[];
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(inWin(frame)&&addr>=LO&&addr<=HI){
    const post=cpu.physOf(cpu.pc); const pre=m[addr];
    const r=resolveStore(post,addr,cpu.x,cpu.y,m);
    if(!r){ unresolved.push({f:frame,addr,post:H5(post),x:cpu.x,y:cpu.y,pre,v:value&0xff}); }
    else{ const rs=RMAP.get(r.ip);
      events.push({t:"W",s:seq++,f:frame,addr,slot:addr-LO,ip:H5(r.ip),text:r.d.text,
        post:H5(post),pre,post_v:value&0xff,x:cpu.x,y:cpu.y,
        cls:rs?rs.cls:"ROSTERMISS",routine:rs?rs.routine:(SS.routineAt(r.ip)||{name:"UNOWNED"}).name,
        bank:r.ip>>13}); } }
  return ow(addr,value); };
/* ── L-C 读侧：四条根入口快照 ──────────────────────────────────────────── */
const LO_MID_ROOTS=["log$84c6","log$853c"];  /* 守卫的真读时刻只在这两根（另两根静态不读 $446,X，p5b62 §表） */
const ROOTS=SPEC.roots.map((r)=>({lg:parseInt(r.log.slice(4),16),ph:log2ph(parseInt(r.log.slice(4),16)),name:r.name}));
const reads=[]; let readBit7=0, readOutOfRange=0, readSlotOut=0;
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ missHook.push(H5(ph)); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
for(const rt of ROOTS){ hook(rt.ph,(c,orig)=>{
  if(inWin(frame)){ const ea=LO+(c.x&0xff);
    if((c.x&0xff)>SLOTMAX){ readSlotOut++; }     /* X 越出七槽扫描域：显式计数，不静默丢 */
    else if(ea>HI){ readOutOfRange++; }          /* 越出观测区间：显式计数，不静默丢 */
    else{ const v=m[ea]; const rec={t:"R",s:seq++,f:frame,root:"log$"+rt.lg.toString(16),
      slot:c.x&0xff,v,bit7:(v>>7)&1};
      if(rec.bit7) readBit7++; reads.push(rec); } }
  orig(c); }); }
/* ── 跑带 ─────────────────────────────────────────────────────────────── */
/* ★口径（本批第一版踩的坑，写死在码里防复发）：机器必须从 f=0 冷启动，观测窗只决定
 *   "从哪一帧开始记"。首版把主循环写成 for(f=FROM;...)＝在第 FROM 帧上冷启动一台新机器，
 *   手柄序列从中间切进去，状态与已发表层完全不同源（band 0 实测：这样跑 writes=22 全是
 *   冷启动产物、reads=0 一条根入口都没有）。已发表层的 S0 是**观测窗**，不是起跑帧。 */
for(let f=0;f<TOTAL;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
if(missHook.length) throw new Error("根入口挂点缺编译函数（读侧没有证人）："+JSON.stringify(missHook));
if(unresolved.length) throw new Error("写侧未归属 "+unresolved.length+" 笔（名册需加宽）："+JSON.stringify(unresolved.slice(0,4)));
/* ── bit7 置位窗口与读侧重叠 ───────────────────────────────────────────── */
const open=new Map(); const windows=[];
for(const e of events){ const wasB7=(e.pre>>7)&1, isB7=(e.post_v>>7)&1;
  if(!wasB7&&isB7){ if(open.has(e.addr)) throw new Error("窗口重叠（同一字节两次置位无清零）："+e.addr);
    open.set(e.addr,{setF:e.f,setIp:e.ip,setRoutine:e.routine,setV:e.post_v}); }
  else if(wasB7&&!isB7){ const o=open.get(e.addr); if(!o) continue;  /* 复位值带 bit7＝无置位事件，另计 */
    windows.push({addr:o.addr||e.addr,...o,clrF:e.f,clrIp:e.ip,clrRoutine:e.routine});
    open.delete(e.addr); } }
const openAtEnd=[...open.entries()].map(([a,o])=>({addr:a,...o}));
for(const w of windows){ if(w.setF===undefined) continue; }
const overlap=[]; let overlapLm=0;   /* 窗口内『真读时刻』（lo/mid 两根）入口计数 */
for(const w of windows){ const slot=w.addr-LO;
  const inW=reads.filter((r)=>r.slot===slot&&r.f>=w.setF&&r.f<=w.clrF);
  const inWlm = inW.filter((r)=>LO_MID_ROOTS.includes(r.root)).length;
  overlapLm += inWlm;
  overlap.push({addr:w.addr,slot,setF:w.setF,clrF:w.clrF,dur:w.clrF-w.setF,setV:w.setV,setIp:w.setIp,
    setRoutine:w.setRoutine,clrIp:w.clrIp,clrRoutine:w.clrRoutine,
    entries:inW.length,entriesBit7:inW.filter((r)=>r.bit7).length,entriesLm:inWlm}); }
/* ── 统计与产物 ────────────────────────────────────────────────────────── */
const cnt=(arr,f)=>{ const o={}; for(const e of arr){ const k=f(e); o[k]=(o[k]||0)+1; } return o; };
const byStation=cnt(events,(e)=>e.ip+":"+e.text+"@"+e.routine);
const bySlot=cnt(events,(e)=>e.slot);
const byCls=cnt(events,(e)=>e.cls);
const trans=cnt(events,(e)=>((e.pre>>7)&1)+"->"+((e.post_v>>7)&1));
const inWindowWrites=events.length;
const pin={band:bi,tape:TAPE,from:FROM,frames:TOTAL,window:WINDOW,range:[LO,HI],
  writes:events.length,byStation,bySlot,byCls,bit7trans:trans,
  b7set:trans["0->1"]||0,b7clr:trans["1->0"]||0,
  reads:reads.length,readsBit7:readBit7,readsByRoot:cnt(reads,(e)=>e.root),readsBySlot:cnt(reads,(e)=>e.slot),
  readsOutOfRange:readOutOfRange,readsSlotOut:readSlotOut,profile:PROFILE,slotMax:SLOTMAX,
  bit7windows:windows.length,windowsWithReads:overlap.filter((o)=>o.entries>0).length,
  windowsWithBit7Reads:overlap.filter((o)=>o.entriesBit7>0).length,
  windowsWithLmReads:overlapLm,windowList:overlap,
  openAtEnd:openAtEnd.length,resetFillLines:resetFact,pokeInRange:pokeInRange.n,
  bootSnap,rosterStations:ROSTER.stations.length,
  valueHist:(()=>{ const o={}; for(const e of events) o[e.post_v.toString(16)]=(o[e.post_v.toString(16)]||0)+1; return o; })()};
if(arg("--pin")) fs.writeFileSync(arg("--pin"),JSON.stringify(pin,null,1));
if(arg("--jsonl")) fs.writeFileSync(arg("--jsonl"),events.map((e)=>JSON.stringify(e)).join("\n")+"\n"
  +reads.map((e)=>JSON.stringify(e)).join("\n")+(reads.length?"\n":""));
const sortk=(o)=>{ if(Array.isArray(o)) return o.map(sortk);
  if(o&&typeof o==="object"){ const r={}; for(const k of Object.keys(o).sort()) r[k]=sortk(o[k]); return r; } return o; };
console.log("LEDGER band="+bi+" profile="+PROFILE+" tape="+TAPE+" window="+WINDOW+" writes="+events.length
  +" b7set="+pin.b7set+" b7clr="+pin.b7clr+" reads="+reads.length+" readsBit7="+readBit7
  +" win="+windows.length+" winWithReads="+pin.windowsWithReads+" winWithBit7Reads="+pin.windowsWithBit7Reads
  +" openAtEnd="+openAtEnd.length);
if(arg("--dump-pin")) console.log(JSON.stringify(sortk(pin)));
