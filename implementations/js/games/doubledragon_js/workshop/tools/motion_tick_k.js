"use strict";
/* P5b12 把「调度层(tick)」与「运动层(扫描环/路由/内核)」合到同一条事件流上，
 * 使每个运动事件都自带它所属的**逻辑 tick 号(lap)** —— P5b9/P5b10 的 L1 集合恒等是**按帧桶**
 * 做的，而 P5b11 已证「一次逻辑 tick = 等两次 NMI = 2 视频帧，帧相位浮动」⇒ 谈派发节拍
 * 必须以 tick 为轴。本工具就是那条 tick 轴上的事件流。
 *
 * 两层用**不同**的挂点通道（口径依据见证据文档 p5b12_tick_axis_dispatch.md §2）：
 *   · 调度层（bank7）走 cpu.onEnd —— bank7 主循环被编译成一整个 JS 块，块内指令不回 step()，
 *     compiled[ph] 挂点一次都不触发，只能靠 onEnd（它在编译块内每条指令末尾都触发）；
 *   · 运动层（bank2）走 cpu.compiled[ph] 派发 —— onEnd 报的是「刚执行完那条指令的后继 pc」，
 *     对例程入口只是**声称**：JSR 执行完先声称一次，若此刻被 NMI 抢占就与实际执行分离，
 *     实测本带因此虚高 3 例（三口径对拍见 tools/motion_tick_kx.js）。compiled 表按 **phys**
 *     索引，bank 同名异体（bank6 的 log$8000 区、ph$100b7…）天然不进计数，与 motion_probe
 *     的 route 通道同口径 ⇒ --xcheck 做 K/route 多重集互校（本批实测双向缺失 0）。
 * 两通道在同一进程共享同一个 lap 计数器，事件里都带 f(帧) 与 lap(圈)。
 *   · 逻辑址不区分 bank 拷贝 ⇒ onEnd 侧逐挂点校验 cpu.physOf(pc)（c 段期望 0x10000+log，
 *     带内 $C000 窗固定 bank14/15 才成立），不等进 mismatch 计数当负面证据；
 *   · 挂点装载时逐个与 ROM 实字节自检，漂移即抛错（宁可不出数）。
 * 用法: node tools/motion_tick_k.js --frames 6000 --win 3227-6000 --json /tmp/tk.jsonl */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const N=parseInt(arg("--frames","6000"),10);
const [S0,S1]=arg("--win","3227-6000").split("-").map(v=>parseInt(v,10));
const inWin=f=>f>=S0&&f<S1;
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/tape_play1.json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const prg=require("./rom_image.js").readRom([]).subarray(16);
/* ── 通道 A：调度层（bank7，$C000 窗）走 cpu.onEnd 观察 ────────────────────────────────
 * onEnd 里的 cpu.pc = 下一条待执行指令 ⇒ 事件语义 =「即将执行该指令」= 决策时刻。
 * 逻辑址不区分 bank 拷贝 ⇒ 逐挂点校验 cpu.physOf(pc)===0x10000+log（带内 $C000 窗固定
 * bank14/15 才成立），不等计入 mism 作为负面证据。
 * ★ 中断向量装载不是指令执行 ⇒ NMI 分发器的**第一条**指令 log$FF60 在这条通道上永远不可
 *   观察（实测 0 次）；要看 NMI 必须挂内层 log$FF62（opcode 10 = BMI $FF6C）。P5b11 挂的
 *   本来就是 $FF62/$FF64/$FF6C，其结论不受本条影响。*/
const SCHED=[
  [0xed88,0xa9,"head"],[0xed94,0x30,"br_fast"],[0xedc0,0x20,"chain"],[0xede9,0xad,"tickinc"],
  [0xff62,0x10,"nmi"],   // NMI 分发器可观察的第一条指令：抢占证人（见通道 B 的口径说明）
];
/* ── 通道 B：运动层（bank2，$8000 窗）走 cpu.compiled[ph] 派发 = 该址指令的真入口 ──────
 * 本批口径勘正（原稿用 onEnd，实测虚高 3 例，机理如下）：onEnd 报的是「刚执行完那条指令的
 * 后继 pc」，所以 JSR 执行完就先声称一次「即将执行 $9e38」；若这一刻被 NMI 抢占，声称与实
 * 际执行分离 ⇒ 一次入口出现两次 pc=$9e38 声称。全带实测：声称 1626 / 派发 1623，差的 3 例
 * 其**后续观察**一律紧跟 ff62→ff64→ff66→eb9b（NMI 分发器，正是上面 $FF60 不可观察那条的另
 * 一面），且第三口径 execK（观察序列中 pc 由 9e38 走到 9e3a 的次数）=1623 与派人口径逐例相
 * 等、外壳重入 0 例 ⇒ 派人口径=真入口口径。compiled 表按 **phys** 索引 ⇒ bank 同名异体
 * （bank6 的 log$8000 双槽循环、ph$100b7/ph$18058 那批）天然不进计数，与 motion_probe 的
 * route 通道同口径，可直接做多重集互校。*/
const MOT=[
  [0x8058,0xa0,"ring"],   // LDY #$00 扫描环体入口（P5b10 的 gate 挂点）
  [0x805a,0xb9,"scan"],   // LDA $003C,Y 槽级扫描门读（决策时刻，bit7=激活/bit5=冻结）
  [0x80ad,0x85,"enter"],  // STA $19 槽号落定 = slot_animator_jmpi_80ad 入口
  [0x80b7,0xb5,"route"],  // LDA $43,X 两分支必经合流点，$43,x 尚未被 handler 改写（P5b9 定案挂点）
  [0x81ca,0xbd,"H0"],[0x81f2,0xb5,"H1"],[0x825c,0xb5,"H2"],[0x83ad,0xb5,"H8"],
  [0x87bf,0xb5,"H26"],[0x8803,0xb5,"H27"],[0x8e4c,0xb5,"H56"],
  [0x9e38,0xa4,"K"],      // LDY $19 运动内核入口
  [0x9e3f,0x60,"K0"],     // RTS = d==0 早返（P5b7 钉住的早返站）
  [0x9ecb,0x20,"A0"],[0x9ed2,0x20,"A1"],[0x9ed9,0x20,"A2"],[0x9ee0,0x20,"A3"],
];
/* 四象限臂：A0=X+/Y+ A1=X+/Y- A2=X-/Y- A3=X-/Y+（$9EE7 向量表，P5b3 反汇编）*/
const STAG=new Map();
for(const [log,op,tag] of SCHED){ const ph=0x10000+log;
  if(prg[ph]!==op) throw new Error("调度层挂点 opcode 自检失败 log$"+log.toString(16)+"(ph$"+ph.toString(16)
    +") 期望 "+op.toString(16)+" 实为 "+prg[ph].toString(16)+"（挂点表与 ROM 漂移，先核 disph 再跑）");
  STAG.set(log,[log,op,tag]); }
for(const [log,op] of MOT){ const ph=log;
  if(prg[ph]!==op) throw new Error("运动层挂点 opcode 自检失败 ph$"+ph.toString(16)
    +" 期望 "+op.toString(16)+" 实为 "+prg[ph].toString(16)); }
const MCLAIM=new Map(MOT.map(([ph,,tag])=>[ph,tag]));   // 通道 A 对运动层地址的「声称」计数（只为量出抢占差值）
const caller0=(sp)=>{ const ra=(m[0x100|((sp+2)&0xFF)]<<8)|m[0x100|((sp+1)&0xFF)];
  const ph=cpu.physOf((ra+1)&0xFFFF); return "ret$"+ra.toString(16)+(ph>=0?"@ph$"+ph.toString(16):"@ram"); };
const logs=[]; const mism={}; const claim={}; const entp={};
let frame=0, lap=-1, lapF0=0, chainNow=0, fastNow=-1;
/* 声称数与派发数**都**按「帧号 ≥ S0」计（不卡右界，免得把窗口右端一次正常入口误报成差值），
 * 差值就是本带上「被中断抢占的声称」数——这条差值本身是证据，不静默丢弃。*/
const inRun=(f)=>f>=S0;
const oe=cpu.onEnd;
cpu.onEnd=()=>{
  const pc=cpu.pc, e=STAG.get(pc);
  if(e){
    const act=cpu.physOf(pc);
    if(act!==0x10000+e[0]){ const k=e[2]+" pc$"+pc.toString(16)+" ph$"+act.toString(16); mism[k]=(mism[k]||0)+1; }
    else{
      if(e[2]==="head"){ if(inWin(frame)&&lap>=0) logs.push({t:"lapend",lap,f0:lapF0,chain:chainNow,fast:fastNow});
        lap++; chainNow=0; fastNow=-1; lapF0=frame; }
      else if(e[2]==="br_fast") fastNow=(cpu.n===1)?1:0;
      else if(e[2]==="chain") chainNow=1;
      if(inWin(frame)){
        const tag=e[2], L={t:tag,f:frame,lap};
        if(tag==="head"||tag==="tickinc") L.a4=m[0x4a5];
        logs.push(L);
      }
    }
  }
  /* 声称侧同样要过 bank 归属：onEnd 报的是**逻辑**址，bank6/bank5 的同名异体（ph$18058、
   ph$100b7…）也会落进同一个 pc ⇒ 不筛 phys 就会把它们的执行算成运动层的声称（首轮实测
   route 声称比派发多 2133，正是 ph$100b7 那 2131 次加上少量抢占）。筛 phys===log 后剩下的
   差值才是「被中断抢占的声称」。*/
  if(inRun(frame)){ const ct=MCLAIM.get(cpu.pc); if(ct&&cpu.physOf(cpu.pc)===cpu.pc) claim[ct]=(claim[ct]||0)+1; }
  if(oe) oe();
};
/* 运动层挂点：在**派发时刻**（指令执行前）取样，语义与 motion_probe 的 route 通道一致 */
for(const [ph,op,tag] of MOT){
  const orig=cpu.compiled[ph];
  if(!orig) throw new Error("cpu.compiled[ph$"+ph.toString(16)+"] 不存在——该址不是已证的编译指令边界，换挂点");
  cpu.compiled[ph]=(c)=>{
    if(inWin(frame)){
      const L={t:tag,f:frame,lap};
      if(tag==="ring") L.prev=m[0x19];   // 上一槽遗留值，只作上下文，不当槽号用
      else if(tag==="scan"){ const y=c.y; L.s=y; L.v=m[0x003c+y]; L.d=m[0x0316+y]; }
      else if(tag==="enter"){
        /* $80AD 是 STA $19：取样在它**之前** ⇒ $19 还是上一槽的遗留值，槽号只能取 A
           （$8063 tya → $8065 jsr $80ad 传进来的就是槽号）。motion_probe 的 enter 挂点读
           m[$19] 因此整列错位一格，本批改掉；P5b9 的结论不依赖 enter（用的是 $80B7 route 与 K）。*/
        const sl=c.a; L.s=sl; L.d=m[0x0316+sl]; L.h=m[0x0043+sl];
      }
      else{
        const sl=m[0x19]; L.s=sl; L.d=m[0x0316+sl]; L.ang=m[0x030f+sl];
        if(tag==="route"){ L.h=m[0x0043+sl]&0x7f; L.bit7=(m[0x0043+sl]&0x80)?1:0; L.scan=m[0x003c+sl]; }
        else if(tag==="K") L.caller=caller0(c.sp);
        else if(tag==="A0"||tag==="A1"||tag==="A2"||tag==="A3"){ L.xa=m[0x2f]|(m[0x30]<<8); L.ya=m[0x2b]|(m[0x2c]<<8); }
      }
      logs.push(L);
    }
    if(inRun(frame)) entp[tag]=(entp[tag]||0)+1;
    orig(c);
  };
}

/* 每帧末尾把 lap 层的圈属性补一条记录（圈表由分析器从事件重建，这里只留 head/br_fast/chain/tickinc） */
let lastLap=-2;
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
  if(inWin(f)) logs.push({t:"frame",f,lap,a4:m[0x4a5],s35:m[0x35]}); }
if(lap>=0&&inWin(N-1)) logs.push({t:"lapend",lap,f0:lapF0,chain:chainNow,fast:fastNow});
const out=arg("--json",null); if(out) fs.writeFileSync(out,logs.map(l=>JSON.stringify(l)).join("\n")+"\n");
const cnt={}; for(const l of logs) cnt[l.t]=(cnt[l.t]||0)+1;
const diff={}; for(const t of Object.keys(entp)) if(claim[t]!==entp[t]) diff[t]=(claim[t]||0)-entp[t];
console.log("帧窗 "+S0+".."+(S1-1)+"  事件="+logs.length+"  lap总数="+lap
  +"  声称(onEnd)-派发(compiled)差(f>=S0，=被中断抢占的声称)="+JSON.stringify(diff)
  +"  挂点 bank 不匹配="+JSON.stringify(mism)+"  "+JSON.stringify(cnt));
