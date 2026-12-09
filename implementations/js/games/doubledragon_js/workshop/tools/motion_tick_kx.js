"use strict";
/* P5b12 §2 的证据工具：三种「运动内核入口」计数口径的对拍（只为定案该用哪个口径，
 * 日常计数用 motion_tick_k.js）。
 *   obsK  = cpu.onEnd 观察里 pc==$9e38 的次数（=「即将执行内核入口」的**声称**数）
 *   entK  = cpu.compiled[$9e38]（idiom 外壳）被 CPU 派发的次数（=真入口，与 motion_probe 同口径）
 *   execK = 观察序列里 pc 由 9e38 走到 9e3a 的次数（= 那条 LDY $19 真执行过的次数）
 * 机理：编译模式下每条指令经 c.compiled[ph] → 末尾 c.edge() → onEnd，而 edge() 只 cmpEdges++
 * （trInstr/intInstr 分别在 tr() 与解释器 step() 里 +1）⇒ 观察序 = 已执行指令序右移一格，
 * Q=cmpEdges+trInstr+intInstr 每执行一条指令 +1，可用它把「声称」与「派发」逐例配对。
 * 关键证据是**未匹配声称的后续观察**：若紧跟 ff62→ff64→ff66→eb9b，就说明这一刻被 NMI 抢占
 * （$FF60 本身不可观察——向量装载不是指令执行）。
 * 用法: node tools/motion_tick_kx.js --frames 6000
 * 实测（全带 6000 帧）：obsK=1626  entK=1623  execK=1623  重入派发=0  无派发匹配的声称=3
 *      3 例的后续观察全部是 ff62→ff64→ff66→eb9b ⇒ 运动层必须用 entK（派发）口径。*/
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
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;/* 三种 K 口径对拍（P5b12 §2 的证据工具；本工具只为定案"该用哪个口径"，不参与日常计数）：
 *   obsK  = onEnd 观察里 cpu.pc==$9e38 的次数（=「即将执行内核入口」的**声称**数）
 *   entK  = cpu.compiled[$9e38]（idiom 外壳）被 CPU 派发的次数（=真入口，与 motion_probe 同口径）
 *   execK = 观察序列里 pc 由 9e38 走到 9e3a 的次数（= `LDY $19` 真执行过的次数）
 * 机理：编译模式下每条指令经 c.compiled[ph] → 末尾 c.edge() → onEnd，而 edge() 只 cmpEdges++
 * （不动 trInstr/intInstr，那两条分别在 tr() 与解释器 step() 里）⇒ 观察序=已执行指令序右移一格，
 * Q=cmpEdges+trInstr+intInstr 每执行一条指令 +1，可用它把"声称"与"派发"逐例配对。
 * 用法: node tools/motion_tick_kx.js --frames 6000      （实测 obsK=1626 entK=execK=1623 重入 0）*/
const Q=()=>cpu.cmpEdges+cpu.trInstr+cpu.intInstr;
const ringN=8; const ring=new Int32Array(ringN).fill(-1); let rp=0;
const kObs=[]; const ents=[]; const caps=[]; let execK=0, inShell=0, reent=0;
const pc2s=(p)=>p<0?"-":p.toString(16);
const oe=cpu.onEnd;
cpu.onEnd=()=>{
  const pc=cpu.pc, q=Q(), prev=ring[(rp-1+ringN)%ringN];
  for(const cc of caps) if(cc.post.length<10) cc.post.push(pc2s(pc)+"/q"+q);
  /* 声称的**后续观察**是关键证据：若紧接着出现 ff62→ff64→ff66→eb9b，就说明这一刻被 NMI 抢占了
     （$FF60 本身不可观察——向量装载不是指令执行）。*/
  if(pc===0x9e38){ kObs.push({q,post:[]}); caps.push(kObs[kObs.length-1]); while(caps.length>6) caps.shift(); }
  if(pc===0x9e3a&&prev===0x9e38) execK++;
  ring[rp]=pc; rp=(rp+1)%ringN;
  if(oe) oe();
};
const origK=cpu.compiled[0x09e38];
cpu.compiled[0x09e38]=(c)=>{ if(inShell){ reent++; return; } inShell=1; const q0=Q();
  try{ origK(c); } finally{ inShell=0; } ents.push(q0); };
for(let f=0;f<N;f++){ if(f<tape.length) ours.bus.setButtons(1,tape[f]|0); ours.frame(); }
const eq=new Map(); for(const q of ents) eq.set(q,(eq.get(q)||0)+1);
const un=[]; for(const k of kObs){ const n=eq.get(k.q)||0; if(n>0) eq.set(k.q,n-1); else un.push(k); }
const obsQ=new Set(kObs.map(k=>k.q)); const entUn=ents.filter(q=>!obsQ.has(q));
console.log("obsK="+kObs.length+"  entK="+ents.length+"  execK="+execK+"  重入派发="+reent
  +"  无派发匹配的观察="+un.length+"  无观察匹配的派发="+entUn.length);
for(const k of un.slice(0,6)){
  let nx=-1; for(const o of kObs) if(o.q>k.q){ nx=o.q-k.q; break; }
  console.log("  未匹配声称 q="+k.q+" 到下一个声称的指令数="+nx+"\\n    后1..10条观察="+k.post.join(" ")); }
console.log("  无观察匹配的派发 q="+entUn.slice(0,6).join(","));
