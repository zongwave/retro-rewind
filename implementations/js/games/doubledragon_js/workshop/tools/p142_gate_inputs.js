"use strict";
/* P5b142 —— p141_bootclean_writer.js 的 stage_gate 输入侧探针（p141/p140/p139/p138/p137/p136/p13 旧件一字不动）。
 * 问题：p5b139/140 证到「全合」支路五带全窗零样本、而 l12 有 $c1==$11 真样本窗（f9096..9328）；
 *   判侧四个合取格 $3e/$4c/$0420 与尾支格 $0643 的写手/取值/语义未归属，$a073 副作用未采样（p139 §3 在册）。
 * 差量（其余逐字同 p141）：
 *   ① 新钩 tag=gate@ph$0800e（门体首＝BMI $8062 之前，判据值＝$a073 之前）与 tag=gate2@ph$08013
 *     （JSR $a073 返回后、首条 LDA $c1 之前＝判定时刻本体）。两者同字段采样（gc1/g3e/g4c/g0420/g0643/gE8/g04a5/gE0），
 *     gate 另记 n=c.n（BMI $8062 取支时 gate2 缺行＝天然证人）。$800e 静态重解码：80 52 BMI；20 73 A0 JSR $a073；
 *     A5 C1 C9 11 D0 41（$c1==#$11 否→$8058）；A5 3E 10 3D（$3e BPL→$8058）；A5 4C 29 C0 C9 C0（$4c&$c0==#$c0 否→$8058）。
 *   ② bus.write 新盯四格 0x003e/0x004c/0x0420/0x0643 → 事件 W3e/W4c/W0420/W0643，
 *     行形={f,lap,pre,post,ph(写后PC),x,y,a,boot}，与 Wc1 同构；每(档,帧)300 条封顶+越限 flood 标记（先例＝p140c³ 限流）。
 *     口径同 p140：bus.write 含 RMW 双笔（P5c75 ②），idiom 编译壳直写 mem 盲区在册（P5b134 ②）——
 *     四格候选站全集见 tools/p142_static_wshapes.js 产出，分析器做「观测写站 ⊆ 静态候选∪已册间接站」核对。
 *   ③ frame 行加列 e3/c4/g20/g43（四格逐帧值，值域用）。
 *   ④ ring caller 读法扩到 gate 行（$8000 跳板表第 1 项 JMP $800E；全 PRG 唯一 JSR $800E 在 entities——
 *     ra 读法对 JMP 进入读到旧栈值，归属存疑规则同 p138）。
 * 用法同 p141：node tools/p142_gate_inputs.js --tape 带 --frames N --win A-B [--resetok 1] --json 出
 * ——以下为 P5b141 原文——
/* P5b141 = p140 fork with boot-clean fix (see comment at boot()). Originals untouched.
/* P5b140 —— p139_gate_probe.js 的 $00C1 写探针版（p139/p138/p137/p136/p13 旧件一字不动）。
 * 动机：p5b139 §④ 只登记了 $c1 写手的 ROM 字节形候选（未复核、值未证）。本 fork 加一条
 * 动态证据链：bus.write 上盯 addr===0x00c1（NES 零页无镜像别名，bus.write 口径含 RMW 双笔写，
 * 先例＝P5c75 ②），每笔记 {f,lap,pre,post,ph(post-PC),x,y,a,boot}。
 * 读法：① 写站 ph 直方 ⇄ 字节形候选（STA $c1,x/$4c,x 系 3 字节 ⇒ 期望观测 ph＝候选+3；
 * STX $c1 3 字节 ⇒ 期望 ph$1b56d）；② 值时间线（frame 事件加 c1 列）；③ 带内是否出现 #$11
 * （stage_gate 第一判定的门槛值）。
 * 口径钉：pokes 通道直接 m[a]=v 不经 bus.write——本批四带 pokes 无 0xc1 写（evidence md 预检在案），
 * 故 Wc1 覆盖带内全部 $c1 写。观测类名＝执行观测写站集合，不是 ROM 全部可能写站。
 * ——以下为 P5b139 原文——
 —— p138_paramlife_caller.js 的 stage_gate 判侧探针版（p138/p137/p136/p13 旧件一字不动）。
 * 差量（其余逐字同 p138）：
 *   ① ring 事件加判据采样字段 g0643/gE8/gc1/g3e/g4c/g0420/g04a5/gE0（$8058 入口时刻＝$a073 之后的判据值）；
 *   ② 钩 stage_gate_e8bit_800e 的支路代表格：g8048（$0643≥$F 条件道：清 e8bit0→$04a5&3==3 才扫）
 *     g802f（全合且 $0643<$F：置 e8bit0→inc→rts，本圈不扫）g803c（同上但 $0643==0：先双 jsr $c006）；
 *     不在册格（无 compiled）会落 NEG no_compiled_shell，可自辨。
 *   读法：ring 数 vs g8048 数 ⇒ 扫描走「门不合直落」还是「条件道」的比例；g802f/g803c＝不扫圈的证人。
 * ——以下为 P5b138 原文——
/* P5b138 —— p137_paramlife_boot.js 的 caller 探针版（p137/p136/p13 旧件一字不动）。
 * 差量（其余逐字同 p137）：ring/scan 入口事件加 caller 字段（栈上返回址＋该返回址+1 的 phys），
 * 动机＝p5b137 §4 读数：boot→title 的 115 圈 ring 有 scan 无 chain（不经 bank7 tick 链）——
 * 静态全 PRG 只有环内 ph$8065 jsr $80ad，$8058/$805a 的进入者必是动态（JSR 未在册或 JMP 间接）。
 * 用 K 钩同款栈读法（ra=m[sp+1..2]）拿"谁进的 ring/scan"。JMP 进入则 ra 为 caller 帧上的旧值，
 * 归属存疑的行以 raPh=-1 或 ra 落非代码段自辨；本件只加读数，不改任何口径。
 * ——以下为 P5b137 原文——
/* P5b137 —— p136_paramlife_band.js 的多 boot 版（p136/p13 旧件一字不动）。
 * 动机：p5b136 段⑤登记「多 boot 带未跑（p136 fork 对窗内复位 throw）」。本 fork 实现跨 boot 重挂，
 * 三类钩分别处理（口径差异如实登记）：
 *   ① cpu.onEnd（调度层 lap）与 bus.write（W/W43）＝实例级钩：每次 boot 新建 Machine，
 *     在各自实例上包一层，天然无叠层；oe/ow 各自链到本 boot 原件。
 *   ② cpu.compiled[ph]（运动层＋全部 handler 入口）＝跨 Machine 共享表：复位重 boot 后槽里
 *     可能仍是上一 boot 的 wrapper。重挂用 p135/p126b 的 MYW WeakSet＋CLEANF Map 幂等挂法
 *     （识别自家 wrapper⇒剥回 CLEANF 原件再包，绝不叠层），并计数 REHOOK（重挂时刻槽内
 *     正是自家 wrapper＝护栏起效的正读数；若 enableCompiled 重置了表则 REHOOK=0，也是读数）。
 *   ③ 叠层自证：wrapper 若在同 ph 内被重入，记 NEG hook_reentry 一条（幂等挂法下叠层不该出现；
 *     出现即真重入或护栏失守，两种都是要上报的事实，不改变执行——照常 orig(c)）。
 * lap 全局单调（跨 boot 不清零）；boot 时刻发 {t:"boot",f,lap,b} 事件，
 * 离带分析器 motion_paramlife3.js 在 boot 事件处闭合当前段（跨 boot 不串段）。
 * 前提钉：带内（f<N 全域）含复位必须显式 --resetok=1，否则 throw。
 * ——以下为 P5b136/P5b13 原文（量具本体口径不变）——
 * P5b13 参数生命周期事件流（R-MOVE-2 取证；纯取证，零规则落地）。
 * 把三条独立证据链放进同一条事件流，好让离带分析器能把「谁写参数 / 值从哪来 / 谁消费」对上：
 *   ① 调度层(bank7) cpu.onEnd → 逻辑 tick 号 lap（口径同 P5b12：编译块内每条指令末尾触发）；
 *   ② 运动层(bank2) cpu.compiled[ph] 派发口径 → ring/scan/route/**全部 128 个 handler 入口**
 *      (入口取自 $80CA 向量表，索引=$43,x 低 7 位、×2 定标)/K/K0/四臂；
 *      注意 $80AD 分派是 LDA 向量 + JMP($29) 间接跳，不是 JSR ⇒ handler 的 RTS 直接回到
 *      扫描环，所以分派器内部没有"handler 返回点"可挂；本工具用「本槽 scan 事件 → 下一次
 *      scan 事件」当作该槽 handler 的执行区间。
 *   ③ $0316,x（运动距离参数 d）与 $43,x（handler 选择子+bit7 一次性闸门）的 bus.write 事件，
 *      每写一条都带：写手指令 phys、静态层判出的值来源类、以及**按该来源当场算出的预测值**。
 *      预测值与实写值逐例相等 = 「值从哪里来」的逐例证据；不等就是反证，一律进 NEG 列表。
 * 用法: node tools/p137_paramlife_boot.js --tape=... --frames N --win A-B --json out.jsonl [--resetok=1] */

const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2);
/* P5b140d arg() 严格化：本工具族 arg 只认空格形（--win A-B），而旧注释/习惯写 --x=y；
   `--tape=x` 会被静默忽略回落默认带（p140 首轮四带全变 play1 的实锤坑）⇒ 见到
   未识别的 `--名=值` 形直接抛错，不许静默降级。 */
const arg=(n,d)=>{ const i=argv.indexOf(n);
  if(i<0&&argv.some(a=>a.startsWith(n+"=")))
    throw new Error("arg 严格化：参数必须空格形 \""+n+" 值\"，不接受 \""+n+"=\" 形（argv 里出现了 "+argv.find(a=>a.startsWith(n+"="))+"）");
  return i>=0?argv[i+1]:d;};
const N=parseInt(arg("--frames","6000"),10);
const [S0,S1]=arg("--win","3227-6000").split("-").map(v=>parseInt(v,10));
const inWin=f=>f>=S0&&f<S1;
const TAPE=arg("--tape","tapes/tape_play1.json");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,TAPE),"utf8"));
const tape=tapeDoc.frames;
const RESETS=(tapeDoc.resets||[]).filter(f=>f<N).sort((a,b)=>a-b);
if(RESETS.length&&arg("--resetok","0")!=="1")
  throw new Error("带内含复位（f<N 全域）："+RESETS.join(",")+"——多 boot 带须显式 --resetok=1");
const pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,(p.writes||[]).map(w=>Array.isArray(w)?[w[0]&0xffff,w[1]&0xff]:[w.addr&0xffff,w.value&0xff])]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ST=require("./paramlife_static.js");
const STAG=new Map();
{ const SCHED=[[0xed88,0xa9,"head"],[0xed94,0x30,"br_fast"],[0xedc0,0x20,"chain"],[0xede9,0xad,"tickinc"]];
  for(const [log,op,tag] of SCHED){ const ph=0x10000+log;
    if(ST.prg[ph]!==op) throw new Error("调度层挂点自检失败 log$"+log.toString(16)); STAG.set(log,op); } }
const prg=ST.prg;
/* P5b140 流式落盘：全带事件量（l12 100000f≈70万行）超堆上限（两跑 OOM core dump 在案），
   push 即写 JSONL、不在内存留全量。口径不变：行内容与 p139 逐字同构，仅落盘方式不同。 */
const JOUT=arg("--json","/tmp/c140.jsonl");
const LEAN=arg("--lean","0")==="1";
/* P5b140d --nohook：只留实例级钩（bus.write Wc1＋cpu.onEnd lap＋frame/boot 事件），
   跳过全部 compiled 表钩（MOT＋128 handler 入口）。动机＝p137 家族跨 boot 缺陷：
   compiled 表是 module-cache 共享表，boot2 的 applyIdioms 会把 boot1 时代仍挂在
   入口上的自家 wrapper 当成"原件"收进 mod.gen（我方 wrapper 无 __idioShell 标记），
   idiom 重入回退落到旧机器闭包 ⇒ busy 秒回/pc 冻结（machine.js:133-140 注释＝12-05 同型事故）。
   无钩＝不污染共享表，多 boot 带可安全跑全窗。LEAN 隐式生效（W/W43 全通道累加不需要）。 */
const NOHOOK=arg("--nohook","0")==="1"; /* P5b140d：并隐式含 LEAN 语义——W/W43 全通道不发（见 ③ 的 !LEAN&&!NOHOOK 闸）。\n   P5b140b 原注：pokes 带全窗 W 通道累加 OOM（两跑在案），lean 档只留 Wc1/frame/调度/handler 事件 */
/* P5b140c 同步写：createWriteStream 在含 boot 重建的带上 open 永不完成（fd 表无 jsonl＝实锤；
   writeFileSync 能落盘为对侧证据），全部数据堆在流缓冲⇒堆爆。改 openSync+writeSync（1MB 批块）。 */
const FDFLG=fs.openSync(JOUT,"w"); let WBUF="";
const cs={};
const logs={push:(l)=>{ cs[l.t]=(cs[l.t]||0)+1; WBUF+=JSON.stringify(l)+"\n";
  if(WBUF.length>=1048576){ fs.writeSync(FDFLG,WBUF); WBUF=""; }} };
const NEGP=JOUT+".neg.jsonl"; const FDN=fs.openSync(NEGP,"w"); let NBUF="";
const neg={push:(o)=>{ NBUF+=JSON.stringify(o)+"\n"; cs["_neg_"+o.neg]=(cs["_neg_"+o.neg]||0)+1;
  if(NBUF.length>=1048576){ fs.writeSync(FDN,NBUF); NBUF=""; }} };
const cnt={};
const bump=(k)=>{cnt[k]=(cnt[k]||0)+1;};
let machine=null,m=null,cpu=null,bus=null,cc=null;
let frame=0, lap=-1, boots=0, REHOOK=0, REHOOK_IN=0;
const DEP={}; const REX={};
const readByte=(log)=>{ if(log<0x8000) return m[log];
  const ph=cpu.physOf(log); if(ph>=0&&cc&&cc[ph]>=0) return cc[ph]; return m[log]; };
/* ── ② compiled 表：幂等挂法（p135/p126b 同形）＋重入自证 ─────────────────── */
const MYW=new WeakSet(),CLEANF=new Map();
const hook=(ph,tag,fn)=>{ let orig=cpu.compiled[ph];
  if(!orig){ neg.push({neg:"no_compiled_shell",ph:ph.toString(16),tag}); return; }
  if(MYW.has(orig)){ if(!CLEANF.has(ph)) throw new Error("hook: wrapper without clean memo @ph$"+ph.toString(16));
    orig=CLEANF.get(ph); REHOOK++; if(inWin(frame)){ REHOOK_IN++; logs.push({t:"rehook",f:frame,ph,tag}); } }
  else CLEANF.set(ph,orig); /* P5b141 leg2: non-own shell = this generation's clean fn, always refresh memo */
  const w=(c)=>{ if(DEP[ph]){ /* P5b140c：重入去重——同(帧,ph)只发一行、总次数进 cs。
      无界重入＝复位后带面失控（advL2 f29385 起 CPU 每帧满周期卡 ph$8370 环，25G 垃圾实证）；
      执行不受影响（照常 orig(c)），只是取证输出不淹没其余证据。 */
    const rk=ph+":"+frame; if(REX.last!==rk){ REX.last=rk;
      neg.push({neg:"hook_reentry",f:frame,ph:ph.toString(16),tag}); }
    REX.n=(REX.n||0)+1;
    /* P5b140c²：同 ph 连续重入>1000 次＝调度器 jmp 尾派发环（失控带面，ph$8370 自环实证：
       逐次再入 orig 会 JS 栈递归爆死）。拆钩回原件（该 ph 本帧起不再计事件），发一次性 disarm 事件。
       执行不受影响（原件语义＝无钩原样）。 */
    REX.per=REX.per||{}; REX.per[ph]=(REX.per[ph]||0)+1;
    if(REX.per[ph]>1000&&CLEANF.has(ph)&&cpu.compiled[ph]!==CLEANF.get(ph)){
      cpu.compiled[ph]=CLEANF.get(ph);
      neg.push({neg:"runaway_disarm",f:frame,ph:ph.toString(16),tag,n:REX.per[ph]}); }
    orig(c); return; }
    DEP[ph]=1;
    if(inWin(frame)){ /* P5b140c³ 限流：失控段（advL2 f29385 起 CPU 卡 ph$8370 自环，54M 行事件实证）
      每帧上万派发；正常段单站/帧≤数十（scan 7、K 数十上限）⇒ 300/帧/站封顶零误伤；
      越限瞬间发一条 flood_suppress 标记（失控事实保留为证据），其余只计数不淹没。 */
      if(w._f!==frame){ w._f=frame; w._n=0; }
      w._n++;
      if(w._n<=300){ const L={t:tag,f:frame,lap}; fn(L,c); logs.push(L); }
      else { if(w._n===301) logs.push({t:"flood_suppress",f:frame,tag,ph:ph.toString(16)}); bump("flood_"+tag); } }
    bump(tag); orig(c); DEP[ph]=0; };
  MYW.add(w); cpu.compiled[ph]=w; };
const MOT=[[0x0800e,"gate"],[0x08013,"gate2"],[0x8058,"ring"],[0x8048,"g8048"],[0x802f,"g802f"],[0x803c,"g803c"],[0x805a,"scan"],[0x80ad,"enter"],[0x80b7,"route"],
  [0x9e38,"K"],[0x9e3f,"K0"],[0x9ecb,"A0"],[0x9ed2,"A1"],[0x9ed9,"A2"],[0x9ee0,"A3"],
  [0x9f30,"Xadd"],[0x9f64,"Xsub"],[0x9f4a,"Yadd"],[0x9f7e,"Ysub"],[0x9fd9,"M2"]];
const WCAP={t:-1,n:0}; /* P5b142 ② per-frame flood cap（四格共用同一计时器＝保守下限口径，明细见分析器） */
const siteByPost=new Map([...ST.siteByPh.keys()].map(ph=>[ph+3,ph]));
/* P5b141 fix: break both legs of cross-boot poisoning (p140 --nohook was the bypass; this forks the hook itself right).
   leg1 = before each boot, restore my wrappers in the shared module-cache table back to CLEANF originals:
   machine.js enableCompiled uses M=require(genPath) shared across Machines; boot2's applyIdioms sees my
   wrapper (no __idioShell) at M[entry] and stores it as the "original" into mod.gen (machine.js:133-140
   = 12-05 same-shape incident). Restoring the table first makes applyIdioms load from the true original.
   leg2 = hook() refreshes CLEANF whenever orig is not my own wrapper: boot2's applyIdioms installs a fresh
   generation of idiom fns; a stale CLEANF would make REHOOK peel back to boot1-era references. */
function boot(){
  /* leg1: restore shared table (first boot: CLEANF empty = no-op) */
  { const M0=require(path.join(W,"game/gen/dd2.prg.gen.js"));
    let n=0; for(const [ph,orig] of CLEANF) if(MYW.has(M0[ph])){ M0[ph]=orig; n++; }
    if(n) logs.push({t:"bootclean",n,f:frame}); }
  machine=new Machine(require("./rom_image.js").readRom([]));
  machine.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
    codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
    idiom:require(path.join(WD,"idiom/index.js")),erase:true});
  m=machine.bus.mem; cpu=machine.cpu; bus=machine.bus; cc=bus.codeConst; boots++;
  /* ① 调度层 lap：实例级钩，新实例上包，链本 boot 原件 */
  const oe=cpu.onEnd;
  cpu.onEnd=()=>{ const e=STAG.get(cpu.pc);
    if(e&&cpu.physOf(cpu.pc)===0x10000+cpu.pc){ if(cpu.pc===0xed88) lap++;
      if(inWin(frame)&&cpu.pc===0xedc0) logs.push({t:"chain",f:frame,lap}); }
    if(oe) oe(); };
  /* ② 运动层（--nohook 时整段跳过：不碰跨 boot 共享的 compiled 表） */
  if(!NOHOOK){
  for(const [ph,tag] of MOT){ if(!prg[ph]) continue;
    hook(ph,tag,(L,c)=>{ const sl=(tag==="enter")?c.a:m[0x19];
      if(tag==="ring"){ L.g0643=m[0x0643]; L.gE8=m[0xe8]; L.gc1=m[0xc1]; L.g3e=m[0x3e]; L.g4c=m[0x4c];
        L.g0420=m[0x0420]; L.g04a5=m[0x04a5]; L.gE0=m[0xe0]; }
      if(tag==="gate"||tag==="gate2"){ L.g0643=m[0x0643]; L.gE8=m[0xe8]; L.gc1=m[0xc1]; L.g3e=m[0x3e];
        L.g4c=m[0x4c]; L.g0420=m[0x0420]; L.g04a5=m[0x04a5]; L.gE0=m[0xe0]; }
      if(tag==="gate"){ L.n=c.n; }
      if(tag==="g8048"){ L.g0643=m[0x0643]; L.g04a5=m[0x04a5]; L.gE8=m[0xe8]; }
      if(tag==="g802f"||tag==="g803c"){ L.g0643=m[0x0643]; L.gE8=m[0xe8]; }
      if(tag==="scan"||tag==="ring"||tag==="gate"){ const ra=(m[0x100|((c.sp+2)&0xFF)]<<8)|m[0x100|((c.sp+1)&0xFF)];
        L.caller="ret$"+ra.toString(16)+"@ph$"+(cpu.physOf((ra+1)&0xFFFF)||-1).toString(16); }
      if(tag==="scan"){ L.s=c.y; L.v=m[0x003c+c.y]; L.d=m[0x0316+c.y]; }
      else if(tag==="enter"){ L.s=c.a; L.d=m[0x0316+c.a]; L.h=m[0x0043+c.a]; }
      else if(tag==="route"){ L.s=m[0x19]; L.d=m[0x0316+sl]; L.h=m[0x0043+sl]&0x7f;
        L.b7=(m[0x0043+sl]&0x80)?1:0; L.scan=m[0x003c+sl]; L.ang=m[0x030f+sl]; L.st=m[0x6c+sl]; }
      else if(tag==="K"){ L.s=sl; L.d=m[0x0316+sl]; L.ang=m[0x030f+sl];
        const ra=(m[0x100|((c.sp+2)&0xFF)]<<8)|m[0x100|((c.sp+1)&0xFF)];
        L.caller="ret$"+ra.toString(16)+"@ph$"+(cpu.physOf((ra+1)&0xFFFF)||-1).toString(16); }
      else if(tag[0]==="A"){ L.s=sl; L.xa=m[0x2f]|(m[0x30]<<8); L.ya=m[0x2b]|(m[0x2c]<<8); }
      else if(tag==="Xadd"||tag==="Xsub"||tag==="Yadd"||tag==="Ysub"){ L.s=sl; L.d=m[0x0316+sl]; }
      else if(tag==="M2"){ L.s=m[0x19]; L.xreg=c.x; L.yreg=c.y; L.dx=m[0x29]; L.dy=m[0x2a]; } }); }
  const seen=new Set();
  for(let h=0;h<128;h++){ const ph=ST.handlers[h];
    if(ph<0x8000||ph>=0xa000||seen.has(ph)) continue; seen.add(ph);
    hook(ph,"H"+h,(L,c)=>{ const sl=c.x; L.s=sl; L.h=h; L.d=m[0x0316+sl]; L.b7=(m[0x0043+sl]&0x80)?1:0;
      L.bf=m[0xbf+sl]; L.t55=m[0x55+sl]; L.t5c=m[0x5c+sl]; L.st=m[0x6c+sl]; }); }
  } /* !NOHOOK */
  /* ③ 参数写入：实例级钩 */
  const ow=bus.write.bind(bus);
  bus.write=function(addr,value){
    if(inWin(frame)){
      /* P5b142 ②：stage_gate 输入侧四格写事件（行形与 Wc1 同构；ph＝写后 PC） */
      const WT=(addr===0x003e)?"W3e":(addr===0x004c)?"W4c":(addr===0x0420)?"W0420":(addr===0x0643)?"W0643":null;
      if(WT){ const wcn=(WCAP.t===frame?++WCAP.n:(WCAP.t=frame,WCAP.n=1));
        if(wcn<=300){ logs.push({t:WT,f:frame,lap,pre:m[addr],post:value,ph:cpu.physOf(cpu.pc),
          x:cpu.x,y:cpu.y,a:cpu.a,boot:boots}); bump(WT); }
        else { if(wcn===301){ logs.push({t:"flood_suppress",f:frame,tag:WT,ph:addr.toString(16)}); } bump("flood_"+WT); } }
      if(addr===0x00c1){
        logs.push({t:"Wc1",f:frame,lap,pre:m[0xc1],post:value,ph:cpu.physOf(cpu.pc),
          x:cpu.x,y:cpu.y,a:cpu.a,boot:boots}); bump("Wc1");
      }
      if(!LEAN&&!NOHOOK&&addr>=0x0316&&addr<0x031d){
        const slot=addr-0x0316, ph=cpu.physOf(cpu.pc), pre=m[addr], post=value;
        const sp=siteByPost.get(ph), s=sp!==undefined?ST.siteByPh.get(sp):null;
        const L={t:"W",f:frame,lap,slot,pre,post,x:cpu.x,a:cpu.a,y:cpu.y,ph,
          site:s?("ph$"+s.ph.toString(16)):"?",op:s?s.op:"?",h:s?s.owner:null,gated:s?(s.gated===null?"n/a":(s.gated?1:0)):"?",
          kind:s?s.src.kind:"?",expr:s?(s.src.expr||""):"",boot:boots};
        let pred=null;
        if(s){ const k=s.src.kind;
          if(k==="CONST") pred=s.src.val;
          else if(k==="TABLE_Y") pred=readByte(s.src.abs+cpu.y);
          else if(k==="TABLE_X") pred=readByte(s.src.abs+cpu.x);
          else if(k==="VAR") pred=(s.src.mode==="X")?m[s.src.zp+cpu.x]:m[s.src.zp];
          else if(k==="FROM_Y") pred=cpu.y;
          else if(k==="FROM_X") pred=cpu.x;
          else if(k==="SELF_OP") pred=(s.src.pred==="pre>>1")?(pre>>1):(s.src.self==="INC"?pre+1:s.src.self==="DEC"?(pre-1)&0xff:(s.src.self==="LSR"?(pre>>1):null)); }
        L.pred=pred; L.ok=(pred===null)?null:(pred===post?1:0);
        if(L.ok===0) neg.push({neg:"pred_mismatch",f:frame,lap,slot,site:L.site,kind:L.kind,expr:L.expr,pred,post,pre});
        if(L.site==="?"&&pre!==post) neg.push({neg:"write_from_unknown_site",f:frame,slot,pre,post,ph:ph.toString(16),boot:boots});
        if(post!==cpu.a&&pre!==post) L.aNePost=1;
        logs.push(L); bump("W"+(L.ok===null?"_np":(L.ok?"_ok":"_bad")));
      } else if(!LEAN&&!NOHOOK&&addr>=0x43&&addr<0x4a){
        const pre=m[addr];
        logs.push({t:"W43",f:frame,lap,slot:addr-0x43,pre,post:value,x:cpu.x,a:cpu.a,
          ph:cpu.physOf(cpu.pc),b7pre:(pre&0x80)?1:0,b7post:(value&0x80)?1:0,boot:boots}); bump("W43");
      }
    }
    return ow(addr,value); };
}
boot();
for(let f=0;f<N;f++){ frame=f;
  if(RESETS.includes(f)){ if(inWin(f)) logs.push({t:"boot",f,lap,b:boots+1}); boot(); }
  if(f<tape.length) bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  machine.frame();
  if(inWin(f)) logs.push({t:"frame",f,lap,a4:m[0x4a5],s35:m[0x35],st0:m[0x6c],d0:m[0x0316],h0:m[0x0043],c0:m[0x003c],c1:m[0xc1],
        e3:m[0x3e],c4:m[0x4c],g20:m[0x0420],g43:m[0x0643]}); }
logs.push({t:"band",tape:TAPE,win:[S0,S1],frames:N,resetFrames:RESETS,pokesIn:[...pokes.keys()].filter(f=>f>=S0&&f<S1).length});
logs.push({t:"tail",boots,REHOOK,REHOOK_IN,reentry:REX.n||0,nohook:NOHOOK?1:0});
if(WBUF){fs.writeSync(FDFLG,WBUF);WBUF="";} fs.closeSync(FDFLG); if(NBUF){fs.writeSync(FDN,NBUF);NBUF="";} fs.closeSync(FDN);
const evTotal=Object.values(cs).reduce((a,b)=>a+b,0);
console.log("帧窗 "+S0+".."+(S1-1)+" 事件="+evTotal+" lap="+lap+" boots="+boots+" REHOOK="+REHOOK+"(窗内 "+REHOOK_IN+") 挂点计数="+JSON.stringify(cs)
  +"\n  写入预测统计="+JSON.stringify(Object.fromEntries(Object.entries(cnt).filter(([k])=>k.startsWith("W"))))
  +"\n  NEG 条数="+(Object.keys(cs).filter(k=>k.startsWith("_neg_")).reduce((a,k)=>a+cs[k],0))+"（明细见 "+NEGP+"）");
