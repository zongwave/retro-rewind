"use strict";
/* P5b11 逻辑 tick 调度取证工具（取证工具，非规则落地）。
 * 为什么不用 tools/motion_probe.js 的挂点通道：编译产物把主循环整段编成一个 JS 块
 * （game/gen/dd2.prg.gen.js: M[126344]=function LED88(c){…}），块内指令**不再回到 step()**，
 * 于是 cpu.compiled[ph] 包装在 $ED88/$EDC0/$EDD9 这类站内一次都不触发（实测 hook 命中={}）。
 * 本工具改用官方指令边界通道 cpu.onEnd——编译块每条指令末尾都经 c.edge()→onEnd 采样中断/帧尾
 * （与 oracle 同一采样点），因此包装它=在每条指令边界免费取一次现场，且不改变执行语义。
 * 观测口径：onEnd 里的 cpu.pc 是**下一条待执行指令**的逻辑地址，故事件语义是「即将执行该指令」；
 * 对分支站，此刻标志位已由上一条指令置好、分支尚未执行 ⇒ 正是「决策时刻」，taken 用与 core
 * branch() 同一判据（bmi=n / bne=z===0 / beq=z===1 / bcc=c===0），**不要**用「flag===0」笼统判。
 *
 * 被观测的调度链（bank7，phys=0x10000+log；注意 tools/disph.js 的 p2log 标签把 phys$1exxxx
 * 印成 $axxx，那是 $8000/$A000 窗的启发式，对本 $C000 窗不适用——运行时 physOf($ED88)=ph$1ed88）：
 *   $EB50 NMI：PHA/TXA/PHA/TYA/PHA → JSR $FE62(OAM DMA) → JSR $C670 → JSR $F638
 *              → **$EB5E INC $F1** → LDA $E8/STA $2001 → JSR $FD8B → JSR $FC34(bank#5→$8003) → JMP $EC21(RTI)
 *   $ED88 主帧循环头：LDA #0/STA $F1 → JSR $E7A2/$EEE4 → ($35 负→$EDD6 快道，跳过整段 tick)
 *              → ($34&8 非零→跳过 JSR $FC92) → 14 段服务链 … $EDBD JSR $FC74 /
 *              **$EDC0 JSR $FC43(=本链，bank#2→$8000)** / $EDC3 JSR $8020 → … → $EDD6 JSR $E247
 *   $EDD9 等待环：LDA $F1 / CMP #$02 / $EDDD BCC 自环；$EDDF BEQ $EDE9(==2) 否则 $EDE1 冷支(>2，CMP $066A 高水位)
 *   $EDE9 让位门：$04A6←$04A5、**$EDF2 INC $04A5**；三道键位门 $EDF6/$EDFC/$EE02 出环($EE07/$EE17/$EE1D)，
 *              否则 $EE04 JMP $ED88
 * 跳板家族（每个跳板 = LDA $BFFF/PHA + LDA #bank/JSR $FF2D + JSR $80xx + JMP $FC2F 复原）：
 *   $FC20 bank#5→$8000(far 包装，先 STA $07FF)  $FC34 bank#5→$8003(NMI 路)
 *   $FC43 bank#2→$8000(本链)  $FC52 bank#4→$8003  $FC74/$FC92 bank#2→$8003/$8006  $FC83 bank#4→$8000
 * 用法: node tools/motion_tick.js --frames 6000 --win 3227-6000 --json /tmp/tick1.jsonl */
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
const TAKEN={bmi:(c)=>c.n===1,bne:(c)=>c.z===0,beq:(c)=>c.z===1,bcc:(c)=>c.c===0,
  bpl:(c)=>c.n===0,bvc:(c)=>c.v===0,bcs:(c)=>c.c===1};
/* 逻辑地址→标签表；挂点前逐个与 ROM 字节自检，漂移即抛错（宁可不出数，不能出错数）。
 * op=该指令首字节；br=分支站，第 4 项给**分支类型**（与 core branch() 同判据）。
 * 每个 op 都已与 phys$1xxxx 实字节逐个对过（$EDE9 是 ad a5 04 = LDA $04A5，不是 a5）。*/
const T=[
  [0xed88,0xa9,"head"],[0xed92,0xa5,"lda35"],[0xed94,0x30,"br_fast","bmi"],
  [0xed96,0xa5,"lda34"],[0xed9a,0xd0,"br_34_08","bne"],
  [0xedbd,0x20,"jsr_fc74"],[0xedc0,0x20,"jsr_fc43"],[0xedc3,0x20,"jsr_8020"],
  [0xedcd,0x20,"jsr_c14e"],[0xedd6,0x20,"jsr_e247"],
  [0xedd9,0xa5,"wait_lda"],[0xeddb,0xc9,"_silent"],[0xeddd,0x90,"br_spin","bcc"],
  [0xeddf,0xf0,"br_eq2","beq"],[0xede1,0xcd,"wait_cold"],
  [0xede9,0xad,"tick_inc"],[0xedf6,0xd0,"br_34_02","bne"],[0xedfc,0xd0,"br_35_01","bne"],
  [0xee02,0xd0,"br_35_04","bne"],[0xee04,0x4c,"jmp_ed88"],[0xee0e,0x4c,"jmp_ed88b"],
  [0xee14,0x4c,"jmp_ed76"],[0xee1a,0x4c,"jmp_ff85"],[0xee20,0x4c,"jmp_ed76b"],
  /* NMI 向量在本页 = $FF60，是一个**按 $EC 标志位三向分发**的调度器：
   *   BIT $EC → $FF62 BPL $FF6C(bit7=0) / $FF64 BVC $FF69(bit7=1 且 bit6=0 → **变体 B** $EB6E)
   *            / 两条都不跳($FF66 → **变体 C** $EB9B，即 bit7=1 且 bit6=1)
   *   $FF6C: BVC $FF71(bit7=0 且 bit6=1 ⇒ **不碰 $F1**，带外收尾支 67 次) ; 否则 → 变体 A $EB50
   *   分发键 = $EC 的 bit7(BPL) 与 bit6(BIT 置 V=bit6)。taken 判据必须按类型（§口径勘正），
   *   动态与静态逐支吻合：$FF62 taken 1847/未 4041；$FF64 taken **1266→$EB6E** / 未 **2775→$EB9B**；
   *   $FF6C taken **67→$FF71** / 未 **1780→$EB50**；分析窗 f3227–5999 **100% 走变体 C**。
   * 三个变体各自 INC $F1（$EB5E / $EBF7 / $EB92）⇒ $F1 = 「本圈见过几次 NMI」的计数，与变体无关。*/
  [0xff60,0x24,"nmi_vec"],[0xff62,0x10,"nmi_bpl","bpl"],[0xff64,0x50,"nmi_bvc_v","bvc"],
  [0xff66,0x4c,"nmi_jmp_eb9b"],[0xff69,0x4c,"nmi_jmp_eb6e"],[0xff6c,0x50,"nmi_bvc_a","bvc"],[0xff6e,0x4c,"nmi_jmp_eb50"],
  [0xeb50,0x48,"nmi_h_eb50"],[0xeb5e,0xe6,"nmi_inc_eb5e"],[0xeb6e,0x48,"nmi_h_eb6e"],[0xeb92,0xe6,"nmi_inc_eb92"],
  [0xeb9b,0x48,"nmi_h_eb9b"],[0xebf7,0xe6,"nmi_inc_ebf7"],
  [0xed76,0x20,"loop_ed76"],[0xff85,0x78,"loop_ff85"],
  [0xedc9,0xa5,"f1_probe"],[0xfb91,0xa9,"f1_clr"],
  [0xfc34,0xad,"tramp_fc34"],[0xfc43,0xad,"tramp_fc43"],[0xfc20,0x8d,"tramp_fc20"],
  [0xfc74,0xad,"tramp_fc74"],[0xfc92,0xad,"tramp_fc92"],
];
const TAG=new Map();
for(const e of T){
  const ph=0x10000+e[0];
  if(prg[ph]!==e[1]) throw new Error("挂点 opcode 自检失败 log$"+e[0].toString(16)+"(ph$"+ph.toString(16)
    +") 期望 "+e[1].toString(16)+" 实为 "+prg[ph].toString(16)+"（挂点表与 ROM 漂移，先核 disph 再跑）");
  TAG.set(e[0],e);
}
/* 本机 push 先写后减 ⇒ 栈顶两项=JSR 压入的原始值=JSR 末字节址；第 k 层在 SP+1+2k/SP+2+2k。
 * 冒烟自检：tramp_fc43 入口的第 0 层 caller 必须是 ret$edc2@ph$1edc3（$EDC0 的 JSR $FC43）。*/
const caller0=(sp)=>{ const ra=(m[0x100|((sp+2)&0xFF)]<<8)|m[0x100|((sp+1)&0xFF)];
  const ph=cpu.physOf((ra+1)&0xFFFF);
  return "ret$"+ra.toString(16)+(ph>=0?"@ph$"+ph.toString(16):"@ram"); };
const logs=[];
let frame=0, lap=0, nmi=0;   // 全局计数（窗口外也计），便于离带核对 1:1 关系
let ep=null;                 // 当前等待环回合
const oe=cpu.onEnd;
cpu.onEnd=()=>{
  const pc=cpu.pc; const e=TAG.get(pc);
  if(e){
    const name=e[2];
    if(name==="head") lap++;
    else if(name==="nmi_inc_eb5e"||name==="nmi_inc_ebf7"||name==="nmi_inc_eb92") nmi++;
    if(inWin(frame)){
      const f=frame, f1=m[0xf1], a4=m[0x4a5];
      if(name==="br_spin"){ if(ep){ ep.spins++;
          if(cpu.c===0){ /* taken ⇒ 继续自环 */ }
          else { logs.push({t:"waitx",f,lap,f1,spins:ep.spins,f0:ep.f0}); ep=null; } } }
      else if(e[3]){
        logs.push({t:name,f,lap,taken:TAKEN[e[3]](cpu)?1:0,f1,a4,s34:m[0x34],s35:m[0x35]});
      }
      else if(name==="wait_lda"){ if(!ep) { ep={f0:frame,spins:0};
          logs.push({t:"wait0",f,lap,f1,a4}); } }
      else if(name.startsWith("nmi_inc_")) logs.push({t:name,f,nmi,f1pre:f1,a4});
      else if(name==="f1_probe") logs.push({t:"f1probe",f,lap,f1,a4});
      else if(name==="f1_clr") logs.push({t:"f1clr",f,f1pre:f1,by:caller0(cpu.sp)});
      else if(name==="_silent"){ /* 只做 opcode 自检，不发事件 */ }
      else if(name==="tick_inc") logs.push({t:"tickinc",f,lap,a4,f1});
      else if(name.startsWith("tramp_"))
        logs.push({t:name,f,lap,caller:caller0(cpu.sp),f1,a4});
      else logs.push({t:name,f,lap,f1,a4,s34:m[0x34],s35:m[0x35],sp:cpu.sp,pc:"$"+pc.toString(16)});
    }
  }
  if(oe) oe();
};
/* $F1/$04A5/$34/$35/$E0/$063F 写入通道（与 pc 边界通道互校；注意本机 RMW 一次执行发两次写：旧值+新值） */
const ow=bus.write.bind(bus);
bus.write=function(a,v){ if(inWin(frame)&&(a===0x00f1||a===0x04a5||a===0x0034||a===0x0035||a===0x00e0||a===0x063f))
    logs.push({t:"W"+a.toString(16),f:frame,v,pc:"ph$"+cpu.physOf(cpu.pc).toString(16)});
  return ow(a,v); };
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
  if(inWin(f)) logs.push({t:"frame",f,f1:m[0xf1],a4:m[0x4a5],a6:m[0x4a6],s34:m[0x34],s35:m[0x35],
    e0:m[0xe0],t63f:m[0x63f]}); }
const out=arg("--json",null);
if(out) fs.writeFileSync(out,logs.map(l=>JSON.stringify(l)).join("\n")+"\n");
const cnt={}; for(const l of logs) cnt[l.t]=(cnt[l.t]||0)+1;
console.log("帧窗 "+S0+".."+(S1-1)+"  事件="+logs.length+"  lap总数="+lap+"  nmi总数="+nmi+"  "+JSON.stringify(cnt));
