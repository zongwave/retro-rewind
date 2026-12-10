"use strict";
/* P5c1 · dd2-kernel-grid/v1 生成器：把运动内核 $9E38 的**整个输入定义域**
 * (θ,d)∈[0,255]² 在真 6502 解释器上逐点执行，产出 Rust R-MOVE-1 的机器级 golden。
 *
 * 与 dd2-trace 的分工（不要混用口径）：
 *   dd2-trace/v3 = 零 ROM 复刻运行时的**领域轨迹**（PRG 抹除，实战带逐帧采样）；
 *   本通道 = **纯解释器机器**（未 enableCompiled 的 Machine + 完整 ROM 图）上的
 *   例程入口差分：同一初始机器状态、注入 (θ,d)、执行到例程出口，读回坐标。
 *   参照核的可信度由 _tests/_klaus6502.js（全集功能测试）与 machine_xcheck
 *   （逐帧 0px 对 oracle）承担，与 trace 通道同源不同用。
 *
 * 内核口径出处：workshop/evidence/p5b6_rmove1_kernel_events.md（逐字节反汇编）
 *   入口 $9E38：LDY $19（槽号）；d=$0316,Y==0 → $9E3F 立即 RTS（不写坐标）。
 *   出口只有五个：$9E3F(早返) 与四条臂尾 $9ED1/$9ED8/$9EDF/$9EE6。
 *   坐标 24 位：X=$80:$77:$A4、Y=$9B:$92:$89（LSB 在 $A4/$89）。
 *
 * 闸门：
 *   G1 主盘（槽 0，256×256 全点）→ tapes/dd2_kernel_grid_v1.jsonl（入库 golden）
 *   G2 槽无关性（槽 1..6 全点 × 逐点与槽 0 比）
 *   G3 起始坐标无关性（抽样 512 点 × 16 组起始值；主盘本身也按 d/θ 轮换 16 组起始值，
 *       因此 golden 里含**回绕样本**：低位起始 + 大减法、高位起始 + 大加法）
 *   G4 入口标志无关性（全点 × C=1/V=1/N=1/Z=1；另抽样探 D=1 的行为，只登记）
 *   G5 零页垃圾无关性（抽样 512 点 × 8 个垃圾种子）
 *   G6 与 dd2-trace/v3 实战带 T 事件交叉验证（机器网格 ↔ 现场观测两路独立）
 *   G7 地道层候选机 vs 纯解释器：同一网格逐点整机快照（例程级等价在整个定义域上）
 *
 * 用法: node tools/kernel_grid.js [--out tapes/dd2_kernel_grid_v1.jsonl]
 *                                 [--trace tapes/trace_play1_v3.jsonl] [--quick]
 */
const fs=require("fs"), path=require("path"), crypto=require("crypto");
const W=path.join(__dirname,"..");                       // workshop/
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const QUICK=argv.includes("--quick");

const romBuf=require("./rom_image.js").readRom([]);
const ENTRY_PHYS=0x09e38, ENTRY=0x9e38, SPAN_LO=0x9e38, SPAN_HI=0x9f98;
const EARLY=0x9e3f, ARMS=[0x9ed1,0x9ed8,0x9edf,0x9ee6];       // 四条臂尾 RTS
const EXITS=new Set([EARLY,...ARMS]);
const OUT=arg("--out",path.join(W,"tapes/dd2_kernel_grid_v1.jsonl"));
const TRACE=arg("--trace",path.join(W,"tapes/trace_play1_v3.jsonl"));
// 16 组起始坐标：覆盖 0、跨字节、跨页、$800000 符号位、回绕边界等样式。主盘按
// xstart=starts[d&15] / ystart=starts[(θ+7)&15] 轮换 ⇒ golden 里既有无回绕的点，
// 也有「起始 0x10 减 0x20 → 回绕成 0xFFFFF0」这类必须靠 24 位进位链才对的点。
const STARTS=[0x000000,0x000001,0x000010,0x0000ff,0x000100,0x007fff,0x008000,0x00fff8,
              0x010000,0x7fffff,0x800000,0xff0003,0xffff00,0xfffff0,0x5aa55a,0xffffff];
const xstartOf=d=>STARTS[d&15];
const ystartOf=th=>STARTS[(th+7)&15];
const X0=xstartOf(1), Y0=ystartOf(1);          // 抽样闸门用的基准起始值
const JUNK_SEED=0x5eed01, STATUS0=0x24;                   // I=1，C/V/N/Z/D=0

function mulberry32(a){return function(){a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(a^a>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296;};}
function newMachine(){
  const m=new Machine(Buffer.from(romBuf));
  m.cpu.resetPending=false;
  m.mmc3.prgSel=0; m.mmc3.prg[0]=ENTRY_PHYS>>13; m.mmc3.prg[1]=(ENTRY_PHYS>>13)+1;
  m.mmc3.reloadPrg();
  return m;
}
const REF=newMachine();
function prep(m,slot,th,d,X0v,Y0v,seed,status){
  const mem=m.bus.mem,cpu=m.cpu,rnd=mulberry32(seed);
  for(let i=0;i<0x800;i++) mem[i]=(rnd()*256)|0;      // 整页零页垃圾：谁依赖无关字节就会被抓出来
  mem[0x19]=slot; mem[0x030f+slot]=th; mem[0x0316+slot]=d;
  mem[0xa4+slot]=X0v&255; mem[0x77+slot]=(X0v>>8)&255; mem[0x80+slot]=(X0v>>16)&255;
  mem[0x89+slot]=Y0v&255; mem[0x92+slot]=(Y0v>>8)&255; mem[0x9b+slot]=(Y0v>>16)&255;
  cpu.a=0; cpu.x=0; cpu.y=0; cpu.sp=0xfd; cpu.status=status; cpu.crashed=false;
  cpu.pendingNmi=cpu.pendingIrq=cpu.postInterrupt=false;
  const b=m.bus; b.needNmi=b.prevNeedNmi=false; b.runIrq=b.prevRunIrq=false; b.irqFlags=0;
  b.cycles=0;
  cpu.pc=ENTRY;
}
function readX(m,s){const b=m.bus.mem;return b[0x80+s]*65536+b[0x77+s]*256+b[0xa4+s];}
function readY(m,s){const b=m.bus.mem;return b[0x9b+s]*65536+b[0x92+s]*256+b[0x89+s];}
// watch（可选）＝{pc, at}：在指定 pc 上、该指令执行**之前**取一次现场。
// 唯一用途是系数证人（COEF_WATCH，见下）——那是例程外部唯一能看到 $1A/$1B 的时刻。
// strictExit：只有**逐指令**观察的机器（纯解释器）才谈得上「出口 = 最后一条指令的站点」。
// 编译/地道层按块派发：一次 cpu.step() 可以把整段例程连同末尾 RTS 一起走完，观察方看到的
// prev 就停在入口 $9e38 —— 那是派发粒度，不是分歧。对候选机因此只断言「在预算内离开 span」
// + 整机快照与参照机逐字节相等（快照含 pc/sp/寄存器/status/周期/12 个零页量，粒度更细）。
function run(m,watch,strictExit=true){
  const cpu=m.cpu; let steps=0,prev=cpu.pc,hits=0,frames=0;
  for(;;){
    if(cpu.pc<SPAN_LO||cpu.pc>=SPAN_HI){
      if(strictExit&&!EXITS.has(prev)) throw new Error(`exit from unknown pc$${prev.toString(16)} to $${cpu.pc.toString(16)}`);
      return {exit:prev, steps, cyc:m.bus.cycles, hits, frames};
    }
    if(++steps>4000||cpu.crashed) throw new Error(`runaway steps=${steps} pc=$${cpu.pc.toString(16)} crashed=${cpu.crashed}`);
    // 帧边界：本量具不建模帧，但编译/地道层的块在帧尾会主动收口（cpu.blockStop＝
    // ppu.frameEnded）。不在这里接着走，pc 就冻结在原地空转（活锁）；两台机器同一条
    // 规则，因此不构成偏向。真挂起中断=环境侵入了例程执行，直接停表报错，不静默比对。
    if(m.ppu&&m.ppu.frameEnded){
      if(cpu.pendingNmi||cpu.pendingIrq)
        throw new Error(`pending interrupt at frame end: pc=$${cpu.pc.toString(16)} nmi=${cpu.pendingNmi} irq=${cpu.pendingIrq}`);
      m.ppu.frameEnded=false; frames++;
    }
    prev=cpu.pc;
    if(watch&&cpu.pc===watch.pc){hits++; watch.at(m);}
    cpu.step();
  }
}
// 系数证人取样点：$9E67。为什么必须是这里——$9E58-$9E65 是「按 θ bit6 决定是否对调
// $1A/$1B」的折叠块，BNE 与落穿两条路都汇到 $9E67；此后 8 轮移位乘法把 $1A/$1B 当
// 被乘数一路右移消耗成 0，所以**例程结束时读到的 $1A/$1B 恒为 00/00，不是证人**
// （P5c1 自我纠错：首版在出口读，256/256 个角度全部与模型不符）。d>0 的每次执行
// 恰好经过 $9E67 一次；d==0 在 $9E3F 就 RTS，一次也不经过 —— 这两条都由闸门断言。
const COEF_WATCH=0x9e67;
// 一次例程执行：注入 (slot,θ,d) 与起始坐标，返回坐标增量与例程留在零页的中间量
function exec(m,slot,th,d,X0v,Y0v,seed,status,guard=true){
  prep(m,slot,th,d,X0v,Y0v,seed,status);
  const x0=readX(m,slot), y0=readY(m,slot);
  let coef=null;   // 数值对 [\$1A,\$1B]，序列化才用 hex（见 G1 处的 radix 教训）
  const r=run(m,{pc:COEF_WATCH, at:mm=>{coef=[mm.bus.mem[0x1a],mm.bus.mem[0x1b]];}});
  const mem=m.bus.mem;
  const s24=v=>((v&0xffffff)<<8)>>8;            // 24 位回绕后的有符号差值
  const dx=s24(readX(m,slot)-x0), dy=s24(readY(m,slot)-y0);
  // 量级护栏：分量 = (系数×d)>>1 ≤ $FF×$FF>>1 = 32512，越界说明内核口径变了。
  // 十进制模式探针例外（D=1 本就产出非法二进制分量），调用处显式关护栏。
  const fit=(v,what)=>{ if(guard&&(v<-32768||v>32767))
    throw new Error(`${what}=${v} 超出分量上界 32512（θ=${th} d=${d} slot=${slot} 起始 ${x0}/${y0}）`); return v; };
  return {exit:r.exit,steps:r.steps,cyc:r.cyc,dx:fit(dx,"dx"),dy:fit(dy,"dy"),
          px:readX(m,slot),py:readY(m,slot),coef,hits:r.hits,
          a1aPost:mem[0x1a],a1bPost:mem[0x1b]};
}
const b24hex=v=>[v&255,(v>>8)&255,(v>>16)&255].map(x=>x.toString(16).padStart(2,"0")).join("");
const hex2=v=>(v&255).toString(16).padStart(2,"0");
const nibbleOf=exit=>exit===EARLY?"e":String(ARMS.indexOf(exit));
// 24 位 LE hex run 的第 k 个点（golden 存的是机器写回后的**原值**，不是差值）
const p24=(run,k)=>{const b=run.slice(k*6,k*6+6);
  return parseInt(b.slice(4,6),16)*65536+parseInt(b.slice(2,4),16)*256+parseInt(b.slice(0,2),16);};

let total=0, fails=0;
function gate(name,ok,detail){ total++; if(!ok)fails++;
  console.log(`${ok?"✓":"✗"} ${name}${detail?" — "+detail:""}`); }

/* ---------- G1 主盘：槽 0，θ×d 全定义域 ---------- */
const lines=[];
let maxSteps=0, cycMin=1e9, cycMax=0;
const armSeen={}, coefByTheta=new Map();
let watchBad=0, coefMovesWithD=0, postNonZero=0, coefVsTable=[];   // 证人纪律三项，全部入 G1d
let t0=Date.now();
for(let th=0;th<256;th++){
  let xs="",ys="",arms="";
  for(let d=0;d<256;d++){
    const r=exec(REF,0,th,d,xstartOf(d),ystartOf(th),JUNK_SEED,STATUS0);
    maxSteps=Math.max(maxSteps,r.steps); cycMin=Math.min(cycMin,r.cyc); cycMax=Math.max(cycMax,r.cyc);
    armSeen[r.exit]=(armSeen[r.exit]||0)+1;
    xs+=b24hex(r.px); ys+=b24hex(r.py); arms+=nibbleOf(r.exit);
    // 证人纪律：d>0 必须恰好在 $9E67 取到一次；d==0 必须一次也取不到（早返在取样点之前）。
    if((d>0)!==(r.hits>0)||(d>0&&r.hits!==1)) watchBad++;
    if(d>0){ const cur=r.coef.join(",");
      if(!coefByTheta.has(th)) coefByTheta.set(th,r.coef);
      else if(coefByTheta.get(th).join(",")!==cur) coefMovesWithD++;
      // 出口处的 $1A/$1B 已被 8 轮移位消耗成 0 —— 登记成事实，正是它证明"出口值不能当证人"。
      if(r.a1aPost!==0||r.a1bPost!==0) postNonZero++; }
  }
  const c=coefByTheta.get(th);
  lines.push(JSON.stringify({rec:"grid",th:hex2(th),x:xs,y:ys,arm:arms,
    a1a:c?hex2(c[0]):"", a1b:c?hex2(c[1]):""}));
  // 证人必须等于**程序镜像里的表**按折叠规则算出的那一对：把动态证人与静态表绑死。
  if(c){ const phi=th&0x3f, tPhi=REF.bus.mem[0x9eef+phi], tComp=REF.bus.mem[0x9eef+(0x40-phi)];
    const want=(th&0x40)===0?[tComp,tPhi]:[tPhi,tComp];
    if(want.join(",")!==c.join(",")) coefVsTable.push(`θ=${hex2(th)} 证人=${c} 镜像表=${want}`); }
}
const head=JSON.stringify({rec:"head",contract:"dd2-kernel-grid/v1",routine:"$9e38",
  entryPhys:"0x9e38",slot:0,starts:STARTS,xstartSel:"starts[d & 15]",ystartSel:"starts[(theta + 7) & 15]",
  zeroPageSeed:JUNK_SEED,status:STATUS0,coefAt:"0x"+COEF_WATCH.toString(16),
  ref:"pure interpreter Machine (no enableCompiled), full ROM image from tools/rom_image.js",
  fields:"x/y＝每个 d 一个 3 字节 LE 的机器写回原值（X=$80:$77:$A4、Y=$9B:$92:$89）；"
    +"增量由消费方按 xstartOf/ystartOf 注入值相减并按 24 位符号化",
  arm:"每 d 一个 nibble：e=$9e3f 早返，0..3=$9ed1/$9ed8/$9edf/$9ee6 四臂尾",
  coefFields:"a1a/a1b＝$1A/$1B 在 $9e67（折叠/对调块之后、8 轮移位乘法之前）的取值，"
    +"按 θ 折回（θ bit6=0 才对调），与 d 无关；出口处的 $1A/$1B 已被移位消耗成 00/00，"
    +"因此只有这个取样点能让系数折叠被机器检验。全文件数值一律两位 hex——首版把这一对"
    +"按十进制写出去，消费方按 hex 读，256/256 角度全判失配（radix 陷阱，见证据文件）",
  romMd5:crypto.createHash("md5").update(romBuf).digest("hex")});
fs.writeFileSync(OUT,[head,...lines].join("\n")+"\n");
const sha=crypto.createHash("sha256").update(fs.readFileSync(OUT)).digest("hex");
gate("G1 主盘 256×256 全点执行并落 golden",true,
  `${OUT.split("/").pop()} sha256=${sha.slice(0,16)}… 步数≤${maxSteps} 周期${cycMin}..${cycMax} ${Date.now()-t0}ms`);
gate("G1b 出口只落在五个已知 RTS",Object.keys(armSeen).every(k=>EXITS.has(+k)),
  Object.entries(armSeen).map(([k,v])=>`$${(+k).toString(16)}:${v}`).join(" "));
// 早返必须恰好是 d==0 那一列
let earlyBad=0;
for(let th=0;th<256;th++){const o=JSON.parse(lines[th]);
  if(o.arm[0]!=="e")earlyBad++;
  else{ if(p24(o.x,0)!==xstartOf(0)||p24(o.y,0)!==ystartOf(th)) earlyBad++; }   // 早返必须一个字节都不写
  for(let d=1;d<256;d++) if(o.arm[d]==="e") earlyBad++; }
gate("G1c 早返恰好且仅是 d==0",earlyBad===0,`违例=${earlyBad}`);
gate(`G1d 系数证人的取样纪律与镜像表一致（d>0 恰好一次、d==0 一次不取、与 d 无关、等于 $9EEF 表折叠值）`,
  watchBad===0&&coefMovesWithD===0&&coefVsTable.length===0,
  `取样纪律违例=${watchBad} 随d漂移=${coefMovesWithD} 与镜像表不符=${coefVsTable.length}`
  +(coefVsTable.length?` 首条: ${coefVsTable[0]}`:""));
console.log(`  · 登记（不作判据）：出口处 $1A/$1B 非零的 d>0 样本 ${postNonZero}/65280 —— 移位乘法把被乘数消耗成 0，`
  +`所以出口值不能当系数证人（P5c1 自我纠错）`);

if(QUICK){ console.log(`\n(quick) gates ${total-fails}/${total}`); process.exit(fails?1:0); }

/* ---------- G2 槽无关性：槽 1..6 全点 ---------- */
let slotDiff=0,slotPts=0;
for(let slot=1;slot<7;slot++){
  for(let th=0;th<256;th++){ const base=JSON.parse(lines[th]);
    for(let d=0;d<256;d++){
      const r=exec(REF,slot,th,d,xstartOf(d),ystartOf(th),JUNK_SEED,STATUS0); slotPts++;
      if(r.px!==p24(base.x,d)||r.py!==p24(base.y,d)||nibbleOf(r.exit)!==base.arm[d]) slotDiff++;
    }
  }
}
gate(`G2 槽 1..6 全点与槽 0 逐点相同（${slotPts} 次）`,slotDiff===0,`差异=${slotDiff}`);

/* ---------- G3 起始坐标无关性 ---------- */
let startDiff=0,samples=0;   // 起始值表用文件头的 STARTS（主盘也按它轮换）
for(let i=0;i<256;i++) for(let j=0;j<16;j++){
  const th=(i*131+j*17)&255, d=(i*7+j*61+1)&255;
  const base=exec(REF,0,th,d,X0,Y0,JUNK_SEED,STATUS0);
  for(const s of STARTS){ const r=exec(REF,0,th,d,s,s,JUNK_SEED,STATUS0); samples++;
    if(r.dx!==base.dx||r.dy!==base.dy) startDiff++; }
}
gate("G3 起始坐标（含跨页/回绕样式）不改变增量",startDiff===0,`样本=${samples} 差异=${startDiff}`);

/* ---------- G4 入口标志无关性 ---------- */
let flagDiff=0,flagPts=0;
for(const st of [0x25,0x64,0x65,0x26,0xa4,0xe5]){          // C/V/N/Z 的组合（I 恒 1，D 恒 0）
  for(let th=0;th<256;th++){ const o=JSON.parse(lines[th]);
    for(let d=0;d<256;d++){ const r=exec(REF,0,th,d,xstartOf(d),ystartOf(th),JUNK_SEED,st); flagPts++;
      if(r.px!==p24(o.x,d)||r.py!==p24(o.y,d)) flagDiff++; } }
}
gate(`G4 入口 C/V/N/Z 不改变增量（${flagPts} 次）`,flagDiff===0,`差异=${flagDiff}`);
let dModeDiff=0;
for(let i=0;i<512;i++){ const th=(i*131)&255,d=(i*17+1)&255;
  const base=exec(REF,0,th,d,X0,Y0,JUNK_SEED,STATUS0);
  const r=exec(REF,0,th,d,X0,Y0,JUNK_SEED,STATUS0|8,false);   // D=1 十进制模式（护栏不适用）
  if(r.dx!==base.dx||r.dy!==base.dy) dModeDiff++; }
console.log(`  · 登记（不作判据）：入口 D=1 十进制模式下增量改变的样本 ${dModeDiff}/512 —— 本 golden 声明二进制模式域（实战带恒为二进制模式）`);

/* ---------- G5 零页垃圾无关性 ---------- */
let seedDiff=0;
for(let i=0;i<512;i++){ const th=(i*101+7)&255,d=(i*211+3)&255;
  const base=exec(REF,0,th,d,X0,Y0,JUNK_SEED,STATUS0);
  for(const s of [1,2,3,4,5,6,7,8]){ const r=exec(REF,0,th,d,X0,Y0,s*104729,STATUS0);
    if(r.dx!==base.dx||r.dy!==base.dy) seedDiff++; } }
gate("G5 零页其它字节（垃圾种子 8 组）不改变增量",seedDiff===0,`差异=${seedDiff}`);

/* ---------- G6 与实战带 v3 的 T 事件交叉验证 ---------- */
const s24=v=>((v&0xffffff)<<8)>>8;
const grid=new Map();
for(let th=0;th<256;th++){ const o=JSON.parse(lines[th]);
  grid.set(th,{dx:Array.from({length:256},(_,d)=>s24(p24(o.x,d)-xstartOf(d))),
               dy:Array.from({length:256},(_,d)=>s24(p24(o.y,d)-ystartOf(th)))}); }
let tapeT=0,tapeBad=[],tokBad=[];
if(fs.existsSync(TRACE)){
  for(const line of fs.readFileSync(TRACE,"utf8").trim().split("\n")){
    const o=JSON.parse(line); if(!o.mev) continue;
    for(const tok of o.mev.split(";")){
      if(!tok||tok[0]!=="T") continue;                 // K/其它事件不属于本判据
      const m2=/^T(\d+):([XY])([+-]):([0-9a-f]{2})([0-9a-f]{2}):(-?\d+)$/.exec(tok);
      if(!m2){ tokBad.push(`f${o.f} ${tok}`); continue; }   // T 事件解析失败必须计成违例，不许静默跳过
      const th=parseInt(m2[4],16),d=parseInt(m2[5],16),axis=m2[2],obs=+m2[6];
      tapeT++;
      const pred=grid.get(th)[axis==="X"?"dx":"dy"][d];
      if(pred!==obs) tapeBad.push(`f${o.f} s${m2[1]} ${axis}${m2[3]} θ=${m2[4]} d=${m2[5]} 机器网格=${pred} 实战带=${obs}`);
    }
  }
  gate("G6 机器网格 == 实战带 v3 全部 T 事件（两条独立观测通道）",
    tapeBad.length===0&&tokBad.length===0,
    `T=${tapeT} 差异=${tapeBad.length}${tapeBad.length?" 首条: "+tapeBad[0]:""}${tokBad.length?` 解析失败=${tokBad.length} 首条: ${tokBad[0]}`:""}`);
}else gate("G6 实战带缺失，跳过",false,"trace 文件不存在");

/* ---------- G7 地道层候选机 vs 纯解释器：整定义域 ---------- */
const idiomIndex=path.join(W,"..","idiom","index.js");
if(fs.existsSync(idiomIndex)){
  const mods=require(idiomIndex);
  const CAND=newMachine();
  CAND.enableCompiled(require(path.join(W,"game/gen/dd2.prg.gen.js")),
    {codeConst:require(path.join(W,"game/gen/dd2.codeconst.gen.js")),
     ranges:require(path.join(W,"game/gen/dd2.code.ranges.json")),erase:false,idiom:mods});
  const snap=(m)=>{const c=m.cpu,mem=m.bus.mem;
    return [readX(m,0),readY(m,0),mem[0x1a],mem[0x1b],mem[0x29],mem[0x2a],mem[0x2b],mem[0x2c],
      mem[0x2d],mem[0x2e],mem[0x2f],mem[0x30],mem[0x19],c.pc,c.sp,c.a,c.x,c.y,c.status,m.bus.cycles].join("|");};
  // 两边走**同一个** run()：同一个 span、同一组出口断言。首版把候选的停机条件写成
  // idiom 成员 fixed_point_mul_dispatch 自己的 span 尾 $9ecb，于是候选在四臂派发
  // 的 JMP 上就停了（坐标一位没写），拿"半条例程"去比"整条例程" —— 那不是差异，是量具。
  let g7=0,g7diff=0,g7bad=[],framesRef=0,framesCand=0;
  for(let th=0;th<256;th++) for(let d=0;d<256;d++){
    prep(REF,0,th,d,X0,Y0,JUNK_SEED,STATUS0);
    framesRef+=run(REF).frames; const sr=snap(REF);
    prep(CAND,0,th,d,X0,Y0,JUNK_SEED,STATUS0);
    framesCand+=run(CAND,null,false).frames; const sc=snap(CAND);
    g7++;
    if(sr!==sc){ g7diff++; if(g7bad.length<4) g7bad.push(`θ=${hex2(th)} d=${d}\n    ref=${sr}\n    cand=${sc}`); }
  }
  gate("G7 地道层例程与纯解释器在整定义域逐点整机快照相同",g7diff===0,
    `点=${g7} 差异=${g7diff}${g7bad.length?"\n"+g7bad.join("\n"):""}`);
  console.log(`  · 登记（不作判据）：单点执行途中跨过的帧边界数 —— 参照机 ${framesRef}、地道层 ${framesCand}`
    +`（两边都在指令边界收口后继续，未建模中断；PPU 的 NMI 输出在本量具里从未开过）`);
}else gate("G7 idiom 注册表缺失，跳过",false,idiomIndex);

console.log(`\nsha256(${path.basename(OUT)})=${sha}`);
console.log(fails?`KERNEL GRID GATE FAIL: ${fails}/${total}`:`KERNEL GRID GATE PASS: ${total}/${total} gates`);
process.exit(fails?1:0);
