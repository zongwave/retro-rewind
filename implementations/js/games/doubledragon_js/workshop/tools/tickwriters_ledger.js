"use strict";
/* P5b49 tick 轴状态字段的写手账（取证批，零规则落地）
 * ─────────────────────────────────────────────────────────────────────────────
 * 要回答的四条（领域线 P5c17 需求 A-1..A-4 与 P5b12 §7 的开放项同源）：
 *   A-1 `$04A5`（逻辑 tick 计数）由谁推进、带内是否只有一个写手；
 *   A-2 `$35`（快慢道状态）由谁写、写事件落在哪些帧；
 *   A-3 `$063F` bit7（`$EEE4` 那条 AND 的另一输入）在带内的值与写入次数；
 *   A-4 `$E0` bit4（P5b12 已证是快慢道翻转的充要输入）的**来源**——谁把位写进 `$E0`。
 *   ★「bit4 控制快慢道翻转」（P5b12 已用干预证）与「bit4 从哪里来」（本批）是两条命题，不得合并。
 *
 * 观测带与 P5b10/P5b12 刻意取同一条（tape_play1，仿真 6000 帧，窗 f3227–5999），
 * 好让 787 链圈、`$04A5` 相邻差 `{1:784,201:2}`、5 次 bit4 翻转这些**已发表**读数当外部证人。
 *
 * 口径（沿用已定案的教训，不重开）：
 *  ① 写事件一律以总线观察者为准；post-PC 是「写指令执行完之后的 PC 读数」，
 *     指令起始址由回看 1..4 字节 + ea 复算得出，两者分开记（P5b47 教训）。
 *  ② 这四个地址的写手全在 `$C000` 窗（bank7/14/15），那里的代码被编译成一整个 JS 块，
 *     `cpu.compiled[ph]` 挂点**一次都不触发**（P5b12 §2）⇒ 执行侧只能走 `cpu.onEnd`：
 *     onEnd 里 `cpu.pc` = 下一条待执行指令 ⇒ 当 `pc==起始址` 时本指令尚未执行，
 *     寄存器是**决策前**现场，ea 在此刻复算（与 w0e 的「执行前算 ea」同语义）。
 *     声称数与总线事件数的差＝被中断抢占的声称，如实报出不静默丢弃。
 *  ③ RMW（`inc`/`rol`）一次执行＝两笔总线写＝因子 2（P5b45 实锤）。
 *  ④ 某站本带 0 次＝归属结论，不是失败；样本 0 的判据降 OBS 不占退出码。
 *  ⑤ 带内值域、bit 迁移表、写手 PC 数都由读数导出；写死常数＝构造性空变异（P5b44 教训）。
 *  ⑥ 跨批判据读**已发表工件**（evidence/p5b10_*.md、evidence/p5b12_*.md），不吃本工具自身读数。
 *
 * ★刻意不宣称：不证这四个地址在别的带／盘／窗口没有别的写手；不证 `$E0` bit4 的位序
 *   对应哪个手柄方向键或哪个输入设备锁存（那是 read_pad_bits 静态体的事）；不证
 *   `$063F` bit7 在别的带上恒定；不给任何站做派发／时机结论；不命名 R-MOVE-2、不接 Game::tick()。
 *
 * 用法: node tools/tickwriters_ledger.js [--band 0..3] [--phase discover|verify]
 *       [--dump-snapshot] [--dump-pin] [--json /tmp/p5b49_events.jsonl]
 *   变异开关（只给电池用；标〔摘〕的不计入证据）：
 *   --mv-dropexec    站点声称不推进（链2 失配）
 *   --mv-zerofactor  因子恒 1（RMW 站必失配）
 *   --mv-postx       ea 改到下一条指令的 onEnd 才用现场复算（＝执行后算；机械证人 postxDiff）
 *   --mv-k4wrong     C9a 整字节恒等里第 4 轮改用第 3 轮的读数（造位序失配）
 *   --mv-edgeoff     C9c 的写回公式改成 new^old（丢掉 &new＝丢掉「上升沿」语义）
 *   --mv-tapeprev    C11 把「上一次串行读」的 tape 同时当作这一次与上一次（上升沿恒 0）
 *                  〔首跑勘正：原本取 x.pt＝与 x.tape 同帧同值⇒变异惰性⇒改取 x.ptPrev〕
 *   --mv-badroster   名册不过滤 aligned（启动即抛）
 *   --mv-nowrite     关掉总线观察者〔摘〕
 *   --mv-noresid     反解不跑，未反解恒 0〔摘〕
 *   --mv-dropsnap    从冻结快照的别名站集合里摘掉第一条（该站写事件变成「快照外新写手」）
 *   --mv-bitshift    判定探针改看 bit5 而非 bit4（造 C6 按压帧集合失配）
 *   --mv-wrongtick   C5 对拍改用上游 chain 顶替 entry（造帧间隔/计数失配）
 *   --mv-nocross     跳过跨批对拍〔摘〕*/
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2), arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const MV=(n)=>argv.includes(n);
const ANYMV=argv.some((a)=>a.startsWith("--mv-"));
/* 判定 `and #$10` 读的是 bit4；--mv-bitshift 把判定探针改成看 bit5（造 C6 按压帧集合失配） */
const BIT=MV("--mv-bitshift")?5:4;
/* 观测带：[tape, 帧数, 窗起] —— 带 0 与 P5b10/P5b12 同带同窗，是跨批对拍专用 */
const BANDS=[["tape_play1",6000,3227],["tape_long",6000,0],["tape_advance_p1",12000,0],["tape_bot9",12000,0]];
const BANDNAMES=["xcheck","main","adv","bot"];
const bi=parseInt(arg("--band","0"),10);
if(!(bi>=0&&bi<BANDS.length)) throw new Error("--band 需 0.."+(BANDS.length-1));
const [TAPE,N,S0]=BANDS[bi], BAND=BANDNAMES[bi];
const KEY=TAPE+"|"+N+(S0?"|w"+S0:"");
const S1=N, inWin=(f)=>f>=S0&&f<S1;
const PHASE=arg("--phase","verify");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const DR=require("./decayreach_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const prg=require("./rom_image.js").readRom([]).subarray(16);
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex2=(v)=>"0x"+(v&0xff).toString(16).padStart(2,"0");
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
const srt=(o)=>JSON.stringify(Object.keys(o).sort((a,b)=>Number(a)-Number(b)||(a<b?-1:1)).reduce((k,v)=>{k[v]=o[v];return k;},{}));
const TGT=new Map([[0x04a5,"tick"],[0x00e0,"pad"],[0x0035,"lane"],[0x063f,"flag"]]);
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
const RMW=new Set(["inc","dec","asl","lsr","rol","ror"]);
let frame=0;
/* ── 链1 静态名册（census 已证对齐 ∩ 写形态）＋逐站字节／宿主自检 ─────────────────── */
const SELFERR=[];
const rosterByAddr=new Map();
for(const a of TGT.keys()){
  const list=DR.census(a).filter((s)=>(MV("--mv-badroster")?true:s.aligned)&&WR.has((s.mn||"").toLowerCase()));
  rosterByAddr.set(a,list);
  for(const s of list){ const d=SS.dec(s.ph); const r=SS.routineAt(s.ph);
    if(!r||r.name!==s.routine) SELFERR.push(hex5(s.ph)+" 宿主不符 census="+s.routine+" routineAt="+(r&&r.name));
    if(!d||d.len<=0) SELFERR.push(hex5(s.ph)+" 解码失败");
    else if(d.mn.toLowerCase()!==s.mn.toLowerCase()) SELFERR.push(hex5(s.ph)+" 助记符不符 census="+s.mn+" dec="+d.mn);
    else if(!WR.has(d.mn.toLowerCase())) SELFERR.push(hex5(s.ph)+" 非写形态 "+d.text);
    if(prg[s.ph]===undefined) SELFERR.push(hex5(s.ph)+" 不在 ROM 镜像内"); }
}
const rosterPh=new Map(); for(const [a,l] of rosterByAddr) for(const s of l) rosterPh.set(s.ph,a);
if(SELFERR.length) throw new Error("链1 静态自检失败：\n  "+SELFERR.join("\n  "));
/* 名册外写手＝冻结快照（发现相只登记，不参与判据；校验相要求「快照外新写手=0」） */
const SNAPF=path.join(W,"evidence/p5b49_snapshots.json");
let SNAP=null;
if(fs.existsSync(SNAPF)) SNAP=JSON.parse(fs.readFileSync(SNAPF,"utf8"));
if(PHASE==="verify"){ if(!SNAP) throw new Error("缺冻结快照 "+SNAPF+"（先 --phase discover --dump-snapshot）");
  if(!SNAP.bands||!SNAP.bands[KEY]) throw new Error("快照无本档 "+KEY); }
const aliasDeclared=PHASE==="verify"?new Set(SNAP.bands[KEY].alias.map((x)=>x.ph)):null;
/* 摘掉快照里**真实存在的第一条别名站**（由快照导出，不写死 ph＝避免指向一个本带根本不存在的站） */
if(aliasDeclared&&MV("--mv-dropsnap")&&aliasDeclared.size){
  const first=[...aliasDeclared].sort((a,b)=>a-b)[0]; aliasDeclared.delete(first);
  console.log("〔mv-dropsnap〕从快照别名集合摘掉 "+hex5(first)); }
/* ── ea 复算（口径＝本核 dec 的模式字母；决策前寄存器） ───────────────────────────── */
function eaOf(d,c){ switch(d.md){
  case "z": return d.zp;
  case "X": case "Z": return (d.zp+c.x)&0xff;
  case "Y": return (d.zp+c.y)&0xff;
  case "a": return d.abs;
  case "A": return (d.abs+c.x)&0xffff;
  case "B": return (d.abs+c.y)&0xffff;
  case "J": { const p=(m[d.zp]|(m[(d.zp+1)&0xff]<<8))&0xffff; return (p+c.y)&0xffff; }
  case "K": { const p=(m[d.zp]|(m[(d.zp+1)&0xff]<<8))&0xffff; return (p+c.x)&0xffff; }
  default: return null; } }
const snapNow=()=>({x:cpu.x,y:cpu.y});
function resolveAt(postPh,c){ for(let l=1;l<=4;l++){ const ip=postPh-l; if(ip<0) continue;
  const d=SS.dec(ip); if(!d||d.len<=0||!WR.has((d.mn||"").toLowerCase())) continue;
  const ea=eaOf(d,c); if(ea===null||!TGT.has(ea)) continue;
  return {ph:ip,d,ea,addr:ea}; } return null; }
/* ── 采集容器 ─────────────────────────────────────────────────────────────────────── */
const WRITERS=new Map();
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
/* phys→逻辑 pc 的**自算式**：$8000/$C000 窗都映到 log $8000..$FFFF。SS.p2log 是另一套口径
 * （它把 ph$1fe00 报成 log$be00），挂点比较一律走这个式子，别混用。 */
const logOf=(ph)=>0x8000+(ph&0x7fff);
/* 写手的目标地址**不静态声明**：别名站（`sta $e0,X` 一类 ea 依赖运行时变址的站）的目标
 * 只有在写事件发生时才知道。⇒ addrs/claimByEA 都按实际地址分桶，discover 相不再回头查快照
 * （P5b48 定案的「事件时回填」，替掉首版 `addr:TGT.get(0)` 废值与 aliasAddrOf 的循环依赖）。 */
const countClaim=(w,ea)=>{ if(ea!==null&&TGT.has(ea)){ w.hit++; w.claimByEA[hex4(ea)]=(w.claimByEA[hex4(ea)]||0)+1; } };
const noteWriter=(ph)=>{ if(!WRITERS.has(ph)){ const d=SS.dec(ph);
  WRITERS.set(ph,{ph,claim:0,hit:0,busEv:0,first:null,vals:{},addrs:{},claimByEA:{},rmw:RMW.has(d.mn.toLowerCase()),
    mn:d.mn.toLowerCase(),md:d.md,txt:d.text,log:logOf(ph),
    host:(SS.routineAt(ph)||{}).name||"(未证 spans)",inRoster:rosterPh.has(ph)}); }
  return WRITERS.get(ph); };
const byAddr=new Map([...TGT.keys()].map((a)=>[a,{busEv:0,pcs:new Set()}]));
let busEvTotal=0, residUnres=[], aliasNew={}, cls={};
const busEvByW={};
/* ── 链5 tick 轴事件（决策时刻读数；也是领域线要的 A-1..A-4 事件流） ────────────────── */
const EV=[]; const evOn=()=>inWin(frame)&&PHASE==="verify";
const sched={head:0,chain:0,br_fast:0,tickinc:0,entry:0,scan:0,tb:0,mism:0};
let lastTick4a5=null, tickDelta={}, lastEntryFrame=null, entryGap={}, lap=-1, chainNow=0;
const schedWin={};
/* 跨批对拍的窗口**从已发表档解析**（p5b10 §2.2「帧范围 3227..5599」），不写死；
 * 逐挂点的同窗读数存在 PUBC[tag]（n/gap/delta），全窗读数另存一份。 */
const P10MD=path.join(W,"evidence/p5b10_frame_gate_and_scan_gate.md");
let PUB=null;
if(fs.existsSync(P10MD)){ const mm=fs.readFileSync(P10MD,"utf8").match(/帧范围 (\d+)\.\.(\d+)/);
  if(mm) PUB={lo:parseInt(mm[1],10),hi:parseInt(mm[2],10)}; }
/* 逐挂点的**同窗**读数（与 P5b10 已发表帧范围同口径）：计数、相邻帧间隔、相邻 $04A5 增量 */
const PUBC={};
const pubEvent=(tag,f,a4)=>{ if(!PUB||f<PUB.lo||f>PUB.hi) return;
  const r=PUBC[tag]||(PUBC[tag]={n:0,gap:{},delta:{},lastF:null,lastT:null});
  r.n++; if(r.lastF!==null) bump(r.gap,f-r.lastF); if(r.lastT!==null) bump(r.delta,(a4-r.lastT)&0xff);
  r.lastF=f; r.lastT=a4; };
const pubSpan=()=>(PUB?PUB.hi-PUB.lo:-1);
const pubN=(t)=>((PUBC[t]||{}).n||0), pubGap=(t)=>srt(((PUBC[t]||{}).gap)||{}), pubDelta=(t)=>srt(((PUBC[t]||{}).delta)||{});
/* 直方比较必须吃对象：pubGap/pubDelta 返回的是 srt() 字符串，喂进 same() 会得到假失配（本批自纠） */
const pubGapObj=(t)=>((PUBC[t]||{}).gap)||{}, pubDeltaObj=(t)=>((PUBC[t]||{}).delta)||{};
let bit4Flips=[], padPrev=null, laneW=[], flagW=[], tickWrites=[];
/* entry 来路归属：onEnd 的 pc＝下一条待执行指令 ⇒ 上一个 onEnd 的 (pc,ph) 就是把控制流转进来的那条指令 */
let prevEnd=null, prevEndPh=null, entryFrom={}, entrySurp=[], lastEntry4a5=null;
/* $8000 的 onEnd 到站有两类来路：跳板里的 JSR（真进入）与 `rti`（中断恰好在这条指令边界被取走、
 * 返回后又把同一次进入算一遍）。tick 轴序列必须剔掉后者，否则事件数与帧间隔都不可比。 */
let entryEv=[], entryKind={};
const histOf=(list)=>{ const g={},d={}; let lp=null,lt=null;
  for(const e of list){ if(lp!==null) bump(g,e.f-lp); if(lt!==null) bump(d,(e.a4-lt)&0xff); lp=e.f; lt=e.a4; }
  return {n:list.length,g,d}; };
/* 调度层挂点（log 址；带内 $C000 窗 phys=0x10000+log，P5b10/P5b12 已定案） */
/* entry＝P5b10 §2.1/§2.2 计 787 的那个址（链入口 ph$08000 = `jmp $800e`，opcode 0x4c，phys 无 $10000 偏移）：
 * 跨批对拍必须用**同一个物理址**。scan＝bank2 拷贝的扫描环体 ph$08058（`ldy #$..`，opcode 0xa0），
 * 它在同一次 tick 内会被再次进入（Δ$04A5=0），因此 scan 计数比 entry 多，不能拿来顶替 entry 对拍。
 * chain＝上游圈入口（log$edc0）是第三个口径。
 * tb＝bank7 跳板头 ph$1fc43（`lda $bfff`，opcode 0xad）：P5b10 §2.5 表里计数 787 的正是这一站，
 *      §2.5 明确写它「＝本链进入次数」⇒ 跨批对拍的第一候选。 */
const SCHED=[[0xed88,0xa9,"head"],[0xed94,0x30,"br_fast"],[0xedc0,0x20,"chain"],[0xede9,0xad,"tickinc"],
  [0x8000,0x4c,"entry",0x8000],[0x8058,0xa0,"scan",0x8058],
  [0xfc43,0xad,"tb",0x1fc43]];
const STAG=new Map();
for(const [log,op,tag,phX] of SCHED){ const ph=phX===undefined?0x10000+log:phX;
  if(prg[ph]!==op) throw new Error("调度层挂点 opcode 自检失败 "+hex5(ph)+" (log$"+log.toString(16)+") 期望 "
    +op.toString(16)+" 实为 "+(prg[ph]===undefined?"undefined":prg[ph].toString(16)));
  STAG.set(log,[log,op,tag,ph]); }
/* ── 来源链／决策时刻挂点（log 址＋opcode 逐点自检；口径同 SCHED）────────────────────
 * 静态阅读（本批从 PRG 现解，见证据文 §4）给出这条链：
 *   $fd8b oam_shadow_merge: jsr $fdf0(→read_pad_bits 8 轮串行读) → jsr $fe12($e0|=$4)
 *                          → 边沿检测 $fd93..$fd9f：lda $e0,X / tay / eor $e2,X / and $e0,X / sta $e0,X
 *                            ⇒ 写回值＝new & (new ^ old)＝**本帧新置起**的位（不是「按住」）
 *   $eee4 pad_up_flip_eee4: jsr $fd8b → lda $e0 → and #$10 → beq 出口
 *                          → lda $063f → bpl 出口 → lda $35 / eor #$80 / sta $35
 * ⇒ 判定读到的 bit4 是「上一帧到本帧之间新置起」的那一位，不是原始按键电平。
 *
 * 每轮的位序（由 $fdfc..$fe0f 的字节推导，不靠猜）：
 *   `lda $4016` → `lsr A`（把读回字节的 bit0 送进 C）→ `rol $e0`（C 进 $E0 的 bit0）
 *   → `lsr A`（再送一位）→ `rol $4` → 读 $4017 同样两位进 $e1/$5 → `dex; bne $fdfc`
 * ⇒ 第 i 轮进入 $E0 的位在 8 轮之后落在 bit(8-i)；bit4 对应第 4 轮。
 * ⇒ rol 之后 A 已被移位，`A&1` 是原字节的 bit1 而不是进入 $E0 的位；进入的位只能从
 *   rol 后的 `$E0 bit0` 取（首版在此记 `cpu.a&1`，是量具自身的错，见证据文 §7）。 */
const PROBES=[[0xeee4,0x20,"flipjsr"],[0xeee7,0xa5,"paddec"],[0xeeed,0xad,"f63fdec"],
  [0xfdfa,0xa2,"padinit"],[0xfe00,0x26,"role0"],[0xfe03,0x26,"rol4"],[0xfe11,0x60,"padrts"],
  [0xfe16,0x85,"mergeSta"],[0xfd93,0xb5,"edgeLda"],[0xfd9a,0x95,"edgeSta"]];
const PTAG=new Map();
for(const [log,op,tag] of PROBES){ const ph=0x10000+log;
  if(prg[ph]!==op) throw new Error("来源链挂点 opcode 自检失败 log$"+log.toString(16)+" 期望 "+op.toString(16)
    +" 实为 "+(prg[ph]===undefined?"undefined":prg[ph].toString(16)));
  PTAG.set(log,[log,op,tag]); }
let padIter=0, padTainted=false, padBit={}, padBit1_4=null, padNested=0, padClosed=false;
let padCalls=0, padElig=0, padLast=null, padReadPrev=null, e0Gen=0, edgeLast=null, mergeLast=null;
let padGen0=0, lastE0=null; const padExtHist={}; const c9aSamples=[]; const decSkip={};
const padByteHist={}; let padRevTot=0, padRevMatch=0; const c9e={n:0,bad:0}; const c9f={n:0,bad:0};
/* 第 i 轮的位在 8 轮 rol 之后落在 bit(8-i) ⇒ 整字节＝8 轮读入位的位反序 */
const rev8=(v)=>{ let r=0; for(let k=0;k<8;k++) if((v>>k)&1) r|=1<<(7-k); return r; };
const mergeFour4={}, c9d={n:0,bad:0,fourOnly:0,lost:0};
const c9={a:0,aTot:0,b:0,bTot:0,c:0,cTot:0};
const r4bit1={}, padIterHist={}; let padIterMax=0;
let edgePend=null; const decSamples=[], f63fDec={}; let flipJs=0;
/* 写手声称挂点：目标地址名册站 ∪ 快照别名站（逻辑址→phys 逐点校验，同名异体不进计数） */
const claimByPh=new Map();
for(const [a,l] of rosterByAddr) for(const s of l) claimByPh.set(s.ph,a);
for(const x of (SNAP&&SNAP.bands[KEY]?SNAP.bands[KEY].alias:[])) if(!claimByPh.has(x.ph)) claimByPh.set(x.ph,x.addr);
const claimLog=new Map();
for(const ph of claimByPh.keys()){ const lg=logOf(ph); if(!claimLog.has(lg)) claimLog.set(lg,[]); claimLog.get(lg).push(ph); }
function probe(tag){
  if(!inWin(frame)) return;   /* 与总线通道同窗：跨批对拍、C2 恒等、C9 逐段都在窗内说 */  if(tag==="flipjsr"){ flipJs++; return; }
  if(tag==="padinit"){ /* 正常接续：上一次调用已在 rts 处收口；没收口就重新进＝被抢占的嵌套 */
    if(!padClosed) { padNested++; padTainted=true; }
    padIter=0; padBit={}; padBit1_4=null; padTainted=false; padClosed=false; padGen0=e0Gen; return; }
  if(tag==="role0"){ padIter++;
    /* onEnd 的 pc＝下一条待执行指令 ⇒ 挂在该指令起始址上＝**执行前**现场（本文件头注 ② 的口径，
     * 来源链挂点同样适用）。此处 rol $e0 还没执行：A 已被上一条 lsr 移过位（A&1＝读回字节的 bit1），
     * 真正要进入 $E0 的位在进位里 ⇒ 取 cpu.c。
     * （首版记 cpu.a&1＝恒 0；第二版记 m[0xe0]&1＝上一轮的位，都错在把挂点当成执行后。） */
    padBit[padIter]=cpu.c&1; return; }
  if(tag==="rol4"){ /* 执行前：C＝即将进入 $4 的位（读回字节的 bit1）；$E0 的 rol 已发生 ⇒ 交叉核对 */
    const b=cpu.c&1; bump(r4bit1,String(b)); if(padIter===4) padBit1_4=b;
    c9f.n++; if((m[0xe0]&1)!==padBit[padIter]) c9f.bad++; return; }
  if(tag==="padrts"){ padClosed=true; bump(padIterHist,padIter); if(padIter>padIterMax) padIterMax=padIter;
    /* 干净样本的机器判据：8 轮 rol $e0＝16 笔 $E0 总线写 ⇒ 代际增量恰 16；
     * 增量≠16 ⇒ 循环体内有外人写过 $E0（该样本退出 C9a，进 padExtHist 直方，不静默） */
    const genDelta=e0Gen-padGen0, clean=(padIter===8&&!padTainted&&genDelta===16);
    if(!clean) bump(padExtHist,"iter"+padIter+"_gen"+genDelta);
    padCalls++; padReadPrev=padLast;
    const e4=(m[0xe0]>>BIT)&1;
    let exp=0; for(let i=1;i<=8;i++) if(padBit[i]===1) exp|=1<<(8-i);
    const k4=MV("--mv-k4wrong")?padBit[3]:padBit[4];
    if(clean){ padElig++; c9.aTot++;
      padByteHist[hex2(m[0xe0])]=(padByteHist[hex2(m[0xe0])]||0)+1;
      padRevTot++; if(exp===rev8(tape[frame]|0)) padRevMatch++;
      const badByte=((m[0xe0]&0xff)!==exp), badBit=(e4!==(k4===undefined?-1:k4));
      if(badByte||badBit){ c9.a++; if(c9aSamples.length<4) c9aSamples.push({f:frame,raw:hex2(m[0xe0]),
        exp:hex2(exp),bit4:e4,k4:k4===undefined?"-":k4,genDelta,iter:padIter,
        badByte:badByte?1:0,badBit:badBit?1:0}); } }
    padLast={f:frame,e4,four4:(m[0x04]>>BIT)&1,tape:tape[frame]|0,ok:clean,gen:e0Gen,
      b14:padBit1_4===null?-1:padBit1_4};
    return; }
  if(tag==="mergeSta"){ /* sta $e0 执行前：A 应恰为 (m[$4] | m[$e0])（OR 合并的写回恒等） */
    const old=m[0xe0], four=m[0x04], A=cpu.a&0xff; c9d.n++;
    bump(mergeFour4,String((four>>BIT)&1));
    if(A!==((four|old)&0xff)) c9d.bad++;
    if(((four>>BIT)&1)&&!((old>>BIT)&1)) c9d.fourOnly++;   // $4 单独把 bit 抬起来
    if(((old>>BIT)&1)&&!((A>>BIT)&1)) c9d.lost++;          // 合并把已有的 bit 弄丢（不可能，除非 A 不是 OR 结果）
    mergeLast={f:frame,old,four,A,gen:e0Gen}; return; }
  if(tag==="edgeLda"){ const X=cpu.x; edgePend={X,newX:m[0xe0+X],oldX:m[0xe2+X],
    pred:(m[0xe0+X]&((m[0xe0+X]^m[0xe2+X])&0xff))&0xff}; return; }
  if(tag==="edgeSta"){ if(edgePend&&edgePend.X===cpu.x){ c9.cTot++;
      const pred=MV("--mv-edgeoff")?((edgePend.newX^edgePend.oldX)&0xff):edgePend.pred;
      if((cpu.a&0xff)!==pred) c9.c++;
      if(cpu.x===0) edgeLast={v:cpu.a&0xff,gen:e0Gen,f:frame};
      edgePend=null; } return; }
  if(tag==="paddec"){ const actual=(m[0xe0]>>BIT)&1;
    /* 判定读到的这一字节＝最近一次边沿检测（X=0 那次 sta $e0,X）写进去的、且此后没人再写 $E0 */
    const okc=!!(lastE0&&lastE0.ph===0x1fd9a&&lastE0.gen===e0Gen);
    if(!okc) bump(decSkip,(lastE0&&lastE0.ph!==null)?hex5(lastE0.ph):"(无)");
    /* 双通道交叉：挂点侧（edgeSta 的 cpu.a）与总线侧（写值）必须同一笔 */
    if(okc&&edgeLast){ c9e.n++; if(edgeLast.v!==lastE0.v||edgeLast.f!==lastE0.f) c9e.bad++; }
    if(okc){ c9.bTot++; if(actual!==((lastE0.v>>BIT)&1)) c9.b++; }
    const pt=padLast?padLast.tape:null, ptPrev=padReadPrev?padReadPrev.tape:null;
    decSamples.push({f:frame,a:actual,e0v:m[0xe0],tape:tape[frame]|0,pt,ptPrev,pf:padLast?padLast.f:-1,ok:okc});
    if(evOn()) EV.push({t:"paddec",f:frame,e0:m[0xe0],b4:actual,ptape:pt,ptapePrev:ptPrev,
      pf:padLast?padLast.f:-1,ok:okc});
    return; }
  if(tag==="f63fdec"){ const v=m[0x63f]; bump(f63fDec,hex2(v));
    if(evOn()) EV.push({t:"f63fdec",f:frame,v63f:v,b7:(v>>7)&1}); return; }
}
const postQ=[], preEA=new Map(); let postxDiff=0;
const oe=cpu.onEnd;
cpu.onEnd=()=>{
  const pc=cpu.pc, ph=cpu.physOf(pc);
  /* --mv-postx：把声称的 ea 复算挪到下一条指令的 onEnd（＝执行后现场）；
   * postxDiff 是这条变异自身的机械证人——若它恒为 0，变异就是构造性空变异，必须登记 VACUOUS。 */
  if(postQ.length){ const c=snapNow();
    for(const ph2 of postQ){ const w=WRITERS.get(ph2), ea=eaOf(SS.dec(ph2),c);
      countClaim(w,ea); if(preEA.get(ph2)!==ea) postxDiff++; }
    postQ.length=0; preEA.clear(); }
  if(TGT.size){
    const e=STAG.get(pc);
    if(e&&ph===e[3]){
      sched[e[2]]++; if(evOn()) bump(schedWin,e[2]); pubEvent(e[2],frame,m[0x4a5]);
      if(e[2]==="entry"){ const isRti=prevEndPh!==null&&/^rti$/i.test(((SS.dec(prevEndPh)||{}).mn||""));
        if(inWin(frame)){ bump(entryFrom,prevEnd===null?"(首条)":prevEnd); bump(entryKind,isRti?"rti 复入":"jsr 进入"); }
        if(evOn()) entryEv.push({f:frame,a4:m[0x4a5],rti:isRti?1:0});
        /* 领域线 A-1：tick 轴事件流（kind=jsr＝真进入，rti＝中断在同一处边界返回的复入） */
        if(evOn()) EV.push({t:"tick",f:frame,a4:m[0x4a5],kind:isRti?"rti":"jsr"});
        if(lastEntry4a5!==null&&((m[0x4a5]-lastEntry4a5)&0xff)===0&&evOn())
          entrySurp.push(frame+":$04A5="+hex2(m[0x4a5])+"<-"+prevEnd);
        lastEntry4a5=m[0x4a5]; }
      if(e[2]==="head"){ lap++; chainNow=0; }
      else if(e[2]==="chain") chainNow=1;
      if(e[2]==="head"&&evOn()) EV.push({t:"head",f:frame,lap,a4:m[0x4a5],s35:m[0x35],f63f:m[0x63f],e0:m[0xe0]});
      else if(e[2]==="chain"&&evOn()){ EV.push({t:"chain",f:frame,lap});
        if(lastEntryFrame!==null) bump(entryGap,frame-lastEntryFrame);
        if(lastTick4a5!==null) bump(tickDelta,(m[0x4a5]-lastTick4a5)&0xff);
        lastEntryFrame=frame; lastTick4a5=m[0x4a5]; }
    } else if(e) sched.mism++;
    const pe=PTAG.get(pc);
    if(pe&&ph===0x10000+pe[0]) probe(pe[2]);
    else if(pe) sched.mism++;
    const lst=inWin(frame)?claimLog.get(pc):null;
    if(lst){ for(const ph2 of lst){ if(ph!==ph2) continue;   /* 同名异体（逻辑址相同、phys 不同）不计 */
        const w=noteWriter(ph2);
        if(!MV("--mv-dropexec")) w.claim++;
        const ea=eaOf(SS.dec(ph2),snapNow());
        preEA.set(ph2,ea);
        if(MV("--mv-postx")) postQ.push(ph2); else countClaim(w,ea);
        if(w.first===null) w.first=frame; } }
  }
  prevEnd="ph$"+ph.toString(16)+"/log$"+pc.toString(16); prevEndPh=ph;
  if(oe) oe();
};
/* ── 总线观察者（独立通道）＋ bit 迁移账 ─────────────────────────────────────────── */
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  /* --mv-nowrite：观察者整体旁路（首跑电池 MB05 查出这条开关此前只在注释与消息里、体内没接＝假证人） */
  if(MV("--mv-nowrite")) return ow(addr,value);
  if(TGT.has(addr)&&inWin(frame)){
    busEvTotal++;
    const rec=byAddr.get(addr); rec.busEv++;
    const postPh=cpu.physOf(cpu.pc); const pcFor=postPh<0?cpu.pc:postPh;
    const res=MV("--mv-noresid")?null:resolveAt(pcFor,snapNow());
    let key;
    if(!res){ key="(未反解)@"+hex5(pcFor); if(residUnres.length<10) residUnres.push({f:frame,addr:hex5(addr),postPh:hex5(pcFor)}); }
    else{ const w=noteWriter(res.ph); w.busEv++; rec.pcs.add(res.ph); bump(busEvByW,hex5(res.ph));
      bump(w.addrs,hex4(addr));
      bump(w.vals,hex2(value));
      key=hex5(res.ph)+" "+res.d.text+" "+(rosterPh.has(res.ph)?"[名册]":"[名册外]");
      if(aliasDeclared&&!rosterPh.has(res.ph)&&!aliasDeclared.has(res.ph)) bump(aliasNew,hex5(res.ph)+" "+res.d.text); }
    bump(cls,key);
    /* bit 迁移只在**写事件**上算（决策时刻，不是帧末快照） */
    if(addr===0x00e0){ e0Gen++; lastE0={ph:res?res.ph:null,v:value,gen:e0Gen,f:frame}; const bit=BIT; const now=(value>>bit)&1;
      if(padPrev!==null&&padPrev!==now&&evOn()){ bit4Flips.push({f:frame,ph:res?hex5(res.ph):"?",pc:hex5(pcFor),v:hex2(value),bit}); }
      padPrev=(value>>bit)&1; }
    else if(addr===0x0035&&evOn()){ laneW.push({f:frame,ph:res?hex5(res.ph):"?",v:hex2(value),b7:(value>>7)&1}); }
    else if(addr===0x063f&&evOn()){ flagW.push({f:frame,ph:res?hex5(res.ph):"?",v:hex2(value),b7:(value>>7)&1}); }
    else if(addr===0x04a5&&evOn()&&tickWrites.length<4000){ tickWrites.push({f:frame,ph:res?hex5(res.ph):"?",v:hex2(value)}); } }
  return ow(addr,value); };
/* ── 主循环 ───────────────────────────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk){ for(const kv of pk) m[kv[0]]=kv[1]; }
  ours.frame(); }
/* ── discover：出快照 ─────────────────────────────────────────────────────────────── */
if(PHASE==="discover"){
  const list=[...WRITERS.values()].filter((r)=>r.busEv>0&&!rosterPh.has(r.ph))
    .sort((a,b)=>a.ph-b.ph).map((r)=>({ph:r.ph,txt:r.txt,mn:r.mn,host:r.host,addr:TGTget(r),
      addrs:srt(r.addrs),ev:r.busEv,vals:srt(r.vals)}));
  const out={key:KEY,band:BAND,roster:[...rosterByAddr].map(([a,l])=>({addr:"$"+a.toString(16),n:l.length,
      stations:l.map((s)=>hex5(s.ph)+" "+SS.dec(s.ph).text+"@"+s.routine)})),
    alias:list,total:busEvTotal,sched,pad:{calls:padCalls,elig:padElig,nested:padNested,
      iterHist:srt(padIterHist),r4bit1:srt(r4bit1),mergeFour4:srt(mergeFour4)}};
  console.log("SNAPSHOT "+JSON.stringify(out));
  if(argv.includes("--dump-snapshot")) fs.writeFileSync("/tmp/p5b49_snap_"+BAND+".json",JSON.stringify(out,null,1));
  process.exit(0); }
/* 目标地址一律取**事件时**记下的 addrs；名册站再退回到名册地址（名册站也可能一条总线事件都没有） */
function TGTget(r){ const ks=Object.keys(r.addrs||{}); if(ks.length) return parseInt(ks[0].slice(1),16);
  for(const [a,l] of rosterByAddr) if(l.some((s)=>s.ph===r.ph)) return a; return null; }
/* ── 判据 ─────────────────────────────────────────────────────────────────────────── */
const A=[]; const chk=(id,ok,msg,empty)=>{ A.push({id,ok:empty?null:!!ok,msg,empty:!!empty}); };
const factor=(r)=>MV("--mv-zerofactor")?1:(r.rmw?2:1);
chk("C1 名册与字节自检",SELFERR.length===0,
  "四地址名册站="+[...rosterByAddr].map(([a,l])=>"$"+a.toString(16)+":"+l.length).join(" ")
  +" 快照名册外站="+((aliasDeclared&&[...aliasDeclared].filter((p)=>!rosterPh.has(p)).length)||0)
  +(SELFERR.length?" ★"+SELFERR.slice(0,3).join(" ; "):""));
/* C2 声称⇄总线两通道恒等（RMW 因子 2；ea≠目标的不写该址故不计） */
const c2bad=[]; let c2n=0, c2multi=0;
for(const r of WRITERS.values()){ if(!r.busEv) continue;
  if(r.claim===0){ c2bad.push(hex5(r.ph)+" 有总线事件无声称("+r.busEv+")"); continue; }
  c2n++; if(Object.keys(r.addrs).length>1) c2multi++;
  let want=0; for(const a of Object.keys(r.addrs)) want+=(r.claimByEA[a]||0)*factor(r);
  if(want!==r.busEv) c2bad.push(hex5(r.ph)+" "+r.txt+" 按 ea 分桶声称"+srt(r.claimByEA)+"×因子"+factor(r)
    +"="+want+" vs 总线"+r.busEv+" @"+srt(r.addrs)); }
chk("C2 声称⇄总线两通道恒等",c2bad.length===0&&!(busEvTotal>0&&c2n===0),
  "有样本站="+c2n+" 多目标站="+c2multi+" 失配="+c2bad.length+(c2bad.length?" ★"+c2bad.slice(0,3).join(" ; "):"")
  +(MV("--mv-postx")?"〔ea 延后一条指令复算 postxDiff="+postxDiff+"〕":"")
  +"（写手全在 $C000 窗的整块编译区⇒执行侧只能走 onEnd 声称；抢占差＝Σ声称−Σ命中，本批不据此判红）"+
  " 抢占差="+[...WRITERS.values()].filter((r)=>r.busEv).map((r)=>hex5(r.ph)+":"+(r.claim-r.hit)).join(" ")
  +(busEvTotal>0&&c2n===0?"〔总线有事件但无一写手被归属＝两通道对照断源〕":""),busEvTotal===0);
/* C3 每地址账目闭合 */
const sumCls=Object.values(cls).reduce((a,v)=>a+v,0);
const newAliasN=Object.values(aliasNew).reduce((a,v)=>a+v,0);
chk("C3 四地址全写手账闭合",residUnres.length===0&&sumCls===busEvTotal&&newAliasN===0,
  "总线事件="+busEvTotal+" 分类合计="+sumCls+" 未反解="+residUnres.length+" 快照外新写手事件="+newAliasN
  +(Object.keys(aliasNew).length?" ★"+srt(aliasNew):"")+(residUnres.length?" ★样本="+JSON.stringify(residUnres[0]):"")
  +(MV("--mv-nowrite")?"〔总线观察者摘〕":"")+(MV("--mv-noresid")?"〔反解摘〕":"")+(MV("--mv-dropsnap")?"〔快照校验摘〕":""),
  busEvTotal===0);
/* C4 逐地址写手族（宿主有名） */
const fam={}, unhosted=[];
for(const r of WRITERS.values()){ if(!r.busEv) continue;
  const k="$"+(TGTget(r)||0).toString(16)+" "+r.host+(r.inRoster?"":"(名册外)"); fam[k]=(fam[k]||0)+r.busEv;
  if(r.host==="(未证 spans)") unhosted.push(hex5(r.ph)+" "+r.txt+" ×"+r.busEv); }
chk("C4 逐地址写手族（宿主有名）",unhosted.length===0&&!(busEvTotal>0&&Object.keys(fam).length===0),
  "写手族="+srt(fam)
  +(unhosted.length?" ★未证 spans 写手="+unhosted.slice(0,3).join(" ; "):"")
  +(busEvTotal>0&&Object.keys(fam).length===0?"〔总线有事件但写手族为空＝归属通道断源〕":""),busEvTotal===0);
/* C5 tick 轴对拍（读已发表 p5b10_*.md） */
const P10=path.join(W,"evidence/p5b10_frame_gate_and_scan_gate.md");
let c5msg="",c5ok=false,c5gapOk=false,c5gapMsg="",c5empty=!fs.existsSync(P10)||bi!==0;
if(!c5empty&&!MV("--mv-nocross")){ const txt=fs.readFileSync(P10,"utf8");
  const nChain=(txt.match(/\| 链进入帧数 \| \*\*(\d+)\*\*/)||[])[1];
  const gapLine=(txt.match(/相邻进入的帧间隔 \| `(\{[^`]*\})`/)||[])[1]||"";
  const dLine=(txt.match(/相邻进入之间.*?\*\*：增量分布 `(\{[^`]*\})`/)||txt.match(/增量分布 `(\{[^`]*\})`/)||[])[1]||"";
  const wantGap=gapLine?JSON.parse(gapLine.replace(/(\d+):/g,'"$1":')):null;
  const wantDelta=dLine?JSON.parse(dLine.replace(/(\d+):/g,'"$1":')):null;
  const CLR=histOf(entryEv.filter((x)=>!x.rti));
  const mineGap=MV("--mv-wrongtick")?pubGapObj("chain"):CLR.g;
  const same=(w,g)=>!w||Object.keys(w).every((k)=>(g[k]||0)===w[k])&&Object.keys(g).every((k)=>(w[k]||0)===g[k]);
  const keys=(w,g)=>Object.keys(Object.assign({},w,g)).sort((a,b)=>Number(a)-Number(b));
  const gapDiff=(w,g)=>keys(w,g).reduce((o,k)=>{const d=((g||{})[k]||0)-((w||{})[k]||0);
    if(d!==0)o[k]=d;return o;},{});
  const spanOf=(g)=>keys(g,{}).reduce((a,k)=>a+Number(k)*((g||{})[k]||0),0);
  /* 本批登记读数（不是恒等式，是钉住的跨批差异）：tb 与 P5b10 的事件数与 Δ$04A5 逐字相同，
   * 帧间隔直方只差 {1:-1, 2:+2, 3:-1}（两侧总和都等于窗口跨度）＝同一个事件的帧归属差一帧：
   * 我们记 f+1、P5b10 记 f，于是我们的 2/2 对应他们的 1/3。差值一旦漂移即判红。 */
  const GAPDIFF_REG={"1":-1,"2":2,"3":-1};
  const okN=nChain!==undefined&&parseInt(nChain,10)===CLR.n&&pubN("tb")===CLR.n;
  const okD=!!wantDelta&&same(wantDelta,CLR.d);
  const okG=!!wantGap&&same(wantGap,mineGap);
  const diff=MV("--mv-wrongtick")?{}:gapDiff(wantGap,mineGap);
  const okDiff=okG||(!MV("--mv-wrongtick")&&same(GAPDIFF_REG,diff));
  const spPub=spanOf(wantGap), spMine=spanOf(mineGap), span=pubSpan();
  const okSpan=spPub===span&&spMine===span;
  const detail="净 entry 序列(ph$08000 剔除 rti 复入)＋跳板头 ph$1fc43 同窗(P5b10 帧范围 "+(PUB?PUB.lo+".."+PUB.hi:"未解析到")+")"
    +"｜事件数 P5b10="+nChain+" 本批 净entry="+CLR.n+" tb(独立第二站)="+pubN("tb")
    +"｜$04A5 增量 P5b10="+JSON.stringify(wantDelta)+" 本批 净entry="+srt(CLR.d)+" tb="+pubDelta("tb")
    +"｜帧间隔 P5b10="+JSON.stringify(wantGap)+" 本批 tb="+srt(mineGap)
    +"｜直方差(本批−P5b10)="+srt(diff)+" 登记值="+JSON.stringify(GAPDIFF_REG)
    +"｜直方总和 两侧/PUB 跨度="+spPub+"/"+spMine+"/"+span+(okSpan?"":" ★不符")
    +"｜对照 entry(ph$08000 jmp) n/gap/delta="+pubN("entry")+"/"+pubGap("entry")+"/"+pubDelta("entry")
    +"｜口径阶梯 tb→entry→scan="+pubN("tb")+"→"+pubN("entry")+"→"+pubN("scan")
    +"（entry−tb="+(pubN("entry")-pubN("tb"))+" 笔：来路直方里 ph$1ec26 是 `rti`"
    +"＝中断正好在 $8000 的指令边界被取走、RTI 再回到 $8000 ⇒ onEnd 的 $8000 到站数会把同一次进入计两遍"
    +"（Δ$04A5=0 与之一一对应），跨批对拍只能用跳板头，不能用 $8000 的 onEnd 声称）"
    +"｜entry 来路分类="+srt(entryKind)+"｜entry 来路="+srt(entryFrom)+"｜entry Δ$04A5=0 样本="+JSON.stringify(entrySurp.slice(0,6))
    +"｜同窗逐挂点 n/gap/delta="+["head","br_fast","chain","tickinc","scan","entry","tb"].map((t)=>t+":"+pubN(t)+"/"+pubGap(t)+"/"+pubDelta(t)).join(" ")
    +"｜全带圈头="+sched.head+" 圈入口="+sched.chain+" 判定入口(窗内)="+schedWin.chain
    +" 挂点 bank 不匹配="+sched.mism;
  c5msg=detail;
  c5ok=!!wantDelta&&okN&&okD&&okSpan&&okDiff;
  c5gapOk=!!wantGap&&(okG||(okSpan&&okDiff));
  c5gapMsg=okG?"帧间隔直方与 P5b10 逐字相同":("帧间隔直方与 P5b10 不同，差值与登记值逐字相同（"+srt(diff)
    +"）：事件数相同、Δ$04A5 增量直方逐字相同、两侧直方总和都等于窗口跨度 "+span
    +"，786 个间隔里 784 个逐字相同，只有同一个事件的两侧两个间隔不同"
    +"（本批 2/2 对应 P5b10 的 1/3＝该事件被归到后一帧）；"
    +"根因未闭合（P5b10 只发表了直方，没发表逐事件帧表），登记为开放项，不据此改任何已发表结论"); }
else { c5msg=MV("--mv-nocross")?"〔跨批对拍摘〕":(bi!==0?"非对拍带（带 0 才是 P5b10 同带同窗）"
  :"无 P5b10 已发表档")+"｜链圈(窗内)="+srt(schedWin); c5gapMsg=c5msg; }
chk("C5 与 P5b10 已发表档对拍（tick 轴：事件数＋Δ$04A5 增量直方＋直方总和）",c5ok,c5msg,c5empty||MV("--mv-nocross"));
chk("C5b 帧间隔直方与 P5b10 的关系（恒等或登记差值，二者必居其一）",c5gapOk,c5gapMsg,c5empty||MV("--mv-nocross"));
/* C6 $E0 bit4 翻转集合 vs 已发表（P5b12 §7 五组段边界） */
const P12=path.join(W,"evidence/p5b12_tick_axis_dispatch.md");
const c6empty=!(bi===0&&fs.existsSync(P12));
let c6ok=false,c6msg="";
if(!c6empty&&!MV("--mv-nocross")){ const txt=fs.readFileSync(P12,"utf8");
  /* 段边界**从 §7 表逐行解析**（行形如 `| 慢道 f3225..3999 | 388 | ... |`）：
   * 首行是带的起点，其余每行的起始帧都应当对应一次快慢道切换。 */
  const rows=[...txt.matchAll(/^\|\s*(慢道|暂停)\s+f(\d+)\.\.(\d+)\s*\|/gm)]
    .map((g)=>({kind:g[1],lo:parseInt(g[2],10),hi:parseInt(g[3],10)}));
  const bounds=rows.slice(1).map((r)=>r.lo);
  const press=[...new Set(decSamples.filter((x)=>x.a===1).map((x)=>x.f))].sort((a,b)=>a-b);
  const flipF=[...new Set(bit4Flips.map((x)=>x.f))];
  const laneF=[...new Set(laneW.map((x)=>x.f))].sort((a,b)=>a-b);
  const miss=bounds.filter((b)=>!press.includes(b));
  const extra=press.filter((p)=>!bounds.includes(p));
  const notLane=press.filter((p)=>!laneF.includes(p)).concat(bounds.filter((b)=>!laneF.includes(b)));
  c6ok=rows.length>=2&&bounds.length>0&&miss.length===0&&extra.length===0&&notLane.length===0;
  c6msg="P5b12 §7 段="+rows.map((r)=>r.kind+" f"+r.lo+".."+r.hi).join(" ")
    +"｜切换候选帧(首行除外)="+JSON.stringify(bounds)
    +"｜决策时刻 bit"+BIT+" 置位帧="+JSON.stringify(press)
    +(miss.length?" ★缺="+JSON.stringify(miss):"")+(extra.length?" ★多="+JSON.stringify(extra):"")
    +"｜$35 写帧="+JSON.stringify(laneF)+(notLane.length?" ★不同帧="+JSON.stringify(notLane):"")
    +"｜总线 bit"+BIT+" 迁移帧="+flipF.length+" 处（对照读数：rol 瞬变也算，无决策语义）"
    +"｜$35 值序列="+JSON.stringify(laneW.map((x)=>x.f+":"+x.v))
    +"｜$063F 写="+flagW.length+" 值="+JSON.stringify(flagW.map((x)=>x.v+" b7="+x.b7)); }
else c6msg=c6empty?(bi!==0?"非对拍带":"无 P5b12 已发表档"):"〔跨批对拍摘〕";
chk("C6 $E0 bit4 翻转＝决策时刻事件且与 P5b12 段边界一致",c6ok,c6msg,c6empty||MV("--mv-nocross"));
/* C7 写手唯一性读数（不外推，只报本带） */
const uniq=[...byAddr].map(([a,r])=>({addr:"$"+a.toString(16),pcs:[...r.pcs].map(hex5).join(","),ev:r.busEv}));
chk("C7 逐地址写手 PC 读数（不外推）",uniq.every((u)=>u.ev===0||u.pcs!==""),
  uniq.map((u)=>u.addr+" 写手 PC="+u.pcs+" 事件="+u.ev).join("｜")
  +"｜$E0 值域 bit4 迁移数="+bit4Flips.length+"｜$04A5 写事件="+tickWrites.length+" 值域="+([...WRITERS.values()].filter((r)=>r.ph===0x1edef).map((r)=>srt(r.vals))[0]||"{}"),
  busEvTotal===0);
/* C11 的读数先算：C8 钉值对象要引用它（const 不提升，顺序不能反） */
const ds=decSamples.filter((x)=>x.ok&&x.pt!==null&&x.ptPrev!==null);
const viol=new Array(8).fill(0), nonc=new Array(8).fill(0), predOne=new Array(8).fill(0);
for(const x of ds){ const cur=MV("--mv-tapeprev")?x.ptPrev:x.tape, prev=x.ptPrev;
  for(let k=0;k<8;k++){ const c=(cur>>k)&1, pv=(prev>>k)&1, pr=c&~pv;
    if(pr!==x.a) viol[k]++; if(c!==pv) nonc[k]++; if(pr) predOne[k]++; } }
const ones=ds.filter((x)=>x.a===1).length;
const cand=viol.map((v,k)=>k).filter((k)=>viol[k]===0&&nonc[k]>0);
/* C8 钉值 */
const PINF=path.join(W,"evidence/p5b49_pins.json");
const PINS=fs.existsSync(PINF)?JSON.parse(fs.readFileSync(PINF,"utf8")):{};
if(ANYMV) chk("C8 钉值对拍",true,"变异开关在场，跳过钉比对（钉的是基线世界）",true);
else{ const got={bus:busEvTotal,perAddr:[...byAddr].reduce((o,[a,r])=>{o["$"+a.toString(16)]=r.busEv;return o;},{}),
      sched:srt(sched),tickDelta:srt(tickDelta),entryGap:srt(entryGap),
      entryKind:srt(entryKind),
      entryNet:(()=>{const c=histOf(entryEv.filter((x)=>!x.rti));return c.n+"/"+srt(c.g)+"/"+srt(c.d);})(),
      pubc:["head","br_fast","chain","tickinc","scan","entry","tb"].map((t)=>t+":"+pubN(t)+"/"+pubGap(t)+"/"+pubDelta(t)).join(" "),
      c9f:c9f.bad+"/"+c9f.n,
      padByte:srt(padByteHist),padRev:padRevMatch+"/"+padRevTot,padExt:srt(padExtHist),
      decSkip:srt(decSkip),c9e:c9e.bad+"/"+c9e.n,
      flips:bit4Flips.map((x)=>x.f+":"+x.ph).sort(),lane:laneW.map((x)=>x.f+":"+x.v),flag:flagW.map((x)=>x.f+":"+x.v),
      schedWin:srt(schedWin),c9:srt(c9),c9d:srt(c9d),pad:{calls:padCalls,elig:padElig,nested:padNested,
        iterHist:srt(padIterHist)},r4bit1:srt(r4bit1),mergeFour4:srt(mergeFour4),
      c10extra:c9d.fourOnly+"/"+c9d.lost,
      dec:{n:decSamples.length,ones:decSamples.filter((x)=>x.a===1).length,
        frames:decSamples.filter((x)=>x.a===1).map((x)=>x.f+":"+x.e0v).sort(),
        viol:viol.join(","),nonc:nonc.join(","),cand:srt(cand)}};
  if(!PINS[KEY]){ if(argv.includes("--dump-pin")) fs.writeFileSync("/tmp/p5b49_pin_"+BAND+".json",JSON.stringify(got,null,1));
    chk("C8 钉值对拍",true,"未钉带 "+KEY+"（先 --dump-pin 采集再填表）",true); }
  else{ const want=PINS[KEY]; const diffs=[];
    for(const k of Object.keys(got)) if(JSON.stringify(got[k])!==JSON.stringify(want[k])) diffs.push(k+" 不符");
    chk("C8 钉值对拍",diffs.length===0,"差异="+diffs.length+(diffs.length?" ★"+diffs.slice(0,4).join(" ; "):"")); } }
/* C9 来源链三段逐段闭合：串行读⇒整字节、边沿公式、边沿写⇒判定读 */
chk("C9 $E0 bit"+BIT+" 来源链逐段闭合（串行读⇒整字节 / 边沿公式 / 边沿写⇒判定读）",
  c9.aTot>0&&c9.a===0&&c9.b===0&&c9.c===0,
  "C9a 串行读 8 轮⇒整字节恒等 违例 "+c9.a+"/"+c9.aTot+"（调用 "+padCalls+" 合格 "+padElig
    +" 嵌套 "+padNested+" 轮次直方 "+srt(padIterHist)+"）"
    +"｜C9b 判定读⇔最近一次 X=0 边沿写 违例 "+c9.b+"/"+c9.bTot
    +"（判定样本 "+decSamples.length+"，链未闭合 "+decSamples.filter((x)=>!x.ok).length+"）"
    +"｜C9c new&(new^old) 违例 "+c9.c+"/"+c9.cTot
  +"｜C9a 违例样本="+JSON.stringify(c9aSamples)
  +"｜串行读非干净="+srt(padExtHist)+"｜jsr $fd8b 入口="+flipJs+" $E0 世代="+e0Gen
  +(decSamples.length>0&&c9.bTot===0
    ?"〔C9b 这条腿 0 样本＝边沿写通道断源（观察者/反解被摘），整条不可判〕":""),
  (c9.aTot===0&&c9.bTot===0&&c9.cTot===0)||(decSamples.length>0&&c9.bTot===0));
/* C10 pad_merge 写回恒等：sta $e0 执行前 A ≡ (m[$4] | m[$e0]) */
chk("C10 pad_merge 的 OR 写回恒等（sta $e0 前 A ≡ $4|$e0）",c9d.n>0&&c9d.bad===0,
  "写回采样="+c9d.n+" 违例="+c9d.bad+"｜$4 单独抬起 bit"+BIT+" 的次数="+c9d.fourOnly
  +"｜合并后 bit"+BIT+" 反而丢失="+c9d.lost
  +"｜合并时刻 $4 bit"+BIT+" 直方="+srt(mergeFour4)
  +"｜read_pad_bits 里 rol $4 看到的 A bit1 直方="+srt(r4bit1)
  +"（本核手柄模型 state[]∈{0x40,0x41}⇒读回的 bit1 恒 0⇒$4 这一路在带内全零、"
  +"对 bit"+BIT+" 无贡献；这是**机器模型下**的读数，不外推成真机断言）",
  c9d.n===0);
/* C11 决策 bit ⇔ tape 某一位的上升沿；位序由 8 位扫描导出，不写死 */
chk("C11 决策 bit"+BIT+" ＝ tape 某一位的上升沿（位序由 8 位扫描导出）",
  ds.length>0&&ones>0&&cand.length===1,
  "判定样本="+ds.length+" 置位样本="+ones+"｜逐位违例="+viol.map((v,k)=>"bit"+k+":"+v).join(" ")
  +"｜逐位变化样本="+nonc.map((v,k)=>"bit"+k+":"+v).join(" ")
  +"｜逐位预测置位数="+predOne.map((v,k)=>"bit"+k+":"+v).join(" ")
  +"｜零违例且非常数位="+JSON.stringify(cand)
  +(MV("--mv-tapeprev")?"〔prev 当作 cur：上升沿恒 0〕":""),
  ds.length===0||ones===0);

/* ── 输出 ─────────────────────────────────────────────────────────────────────────── */
console.log("== P5b49 tick 轴写手账 ["+BAND+"] "+KEY+" phase="+PHASE);
console.log("  总线事件总账="+busEvTotal+"；逐地址="+[...byAddr].map(([a,r])=>"$"+a.toString(16)+":"+r.busEv).join(" "));
console.log("  调度层挂点计数="+srt(sched));
console.log("  分类账="+srt(cls));
for(const r of [...WRITERS.values()].filter((r)=>r.busEv).sort((a,b)=>b.busEv-a.busEv))
  console.log("   · "+hex5(r.ph)+" "+r.txt+" @"+r.host+(r.inRoster?"[名册]":"[名册外]")
    +" log="+(r.log>=0?"log$"+r.log.toString(16):"?")+" 声称="+r.claim+" 声称命中="+r.hit+" 因子="+(r.rmw?2:1)
    +" 总线="+r.busEv+" 首帧="+r.first+" 写值="+srt(r.vals));
console.log("  调度层挂点计数(窗内)="+srt(schedWin));
console.log("  串行读：调用="+padCalls+" 合格="+padElig+" 嵌套="+padNested+" 轮次直方="+srt(padIterHist)
  +" 最大轮次="+padIterMax+"｜rol $4 的 A bit1 直方="+srt(r4bit1)+"｜合并时刻 $4 bit"+BIT+" 直方="+srt(mergeFour4));
console.log("  同窗逐挂点(PUB 帧范围)="+["head","br_fast","chain","tickinc","scan","entry","tb"].map((t)=>t+":"+pubN(t)).join(" ")
  +"｜串行读非干净样本直方="+srt(padExtHist)+"｜整字节直方="+srt(padByteHist)
  +" 与 tape 位反序相符="+padRevMatch+"/"+padRevTot+"｜判定跳过直方="+srt(decSkip)
  +"｜边沿双通道交叉违例="+c9e.bad+"/"+c9e.n
  +"｜rol 前 C ⇔ rol 后 $E0 bit0 违例="+c9f.bad+"/"+c9f.n);
console.log("  entry 来路分类="+srt(entryKind)+" 净 entry 序列 n/gap/delta="+(()=>{const c=histOf(entryEv.filter((x)=>!x.rti));
    return c.n+"/"+srt(c.g)+"/"+srt(c.d);})());
console.log("  entry 来路直方="+srt(entryFrom)+" entry Δ$04A5=0 样本="+JSON.stringify(entrySurp.slice(0,6))
  +"｜tb(跳板 ph$1fc43) 同窗 n/gap/delta="+pubN("tb")+"/"+pubGap("tb")+"/"+pubDelta("tb"));
console.log("  entry 帧间隔="+pubGap("entry")+" entry $04A5 增量="+pubDelta("entry")
  +"| scan 帧间隔="+pubGap("scan")+" scan $04A5 增量="+pubDelta("scan"));
console.log("  边沿检测 new&(new^old) 采样="+c9.cTot+" 违例="+c9.c+"｜串行读⇒整字节采样="+c9.aTot+" 违例="+c9.a
  +"｜边沿写⇒判定读采样="+c9.bTot+" 违例="+c9.b);
console.log("  判定时刻样本="+decSamples.length+" bit"+BIT+" 置位帧="+JSON.stringify(decSamples.filter((x)=>x.a===1).map((x)=>x.f))
  +"｜$063F 判定时刻直方="+srt(f63fDec));
console.log("  $04A5 增量分布="+srt(tickDelta)+" 圈间隔帧="+srt(entryGap));
console.log("  bit4 翻转="+JSON.stringify(bit4Flips.map((x)=>x.f+":"+x.ph)));
console.log("  $35 写="+JSON.stringify(laneW.map((x)=>x.f+":"+x.v))+"  $063F 写="+JSON.stringify(flagW.map((x)=>x.f+":"+x.v)));
const out=arg("--json",null); if(out) fs.writeFileSync(out,EV.map((l)=>JSON.stringify(l)).join("\n")+"\n");
if(out) console.log("  事件流已写 "+out+"（"+EV.length+" 条：head/chain 决策时刻现场 a4/s35/f63f/e0）");
let rc=0;
for(const a of A){ console.log("  ["+(a.ok===null?"OBS":a.ok?"PASS":"FAIL")+"] "+a.id+" — "+a.msg); if(a.ok===false) rc=1; }
console.log("  总计 PASS="+A.filter((a)=>a.ok===true).length+" FAIL="+A.filter((a)=>a.ok===false).length
  +" OBS="+A.filter((a)=>a.ok===null).length);
process.exit(rc);
