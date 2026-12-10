"use strict";
/* P5c2 · dd2-predicate-grid/v1 生成器：把判定例程 $B35A(abs_delta_vs_four) 的
 * **全部输入定义域**在真 6502 解释器上逐点执行，产出机器级 golden。
 *
 * 与 dd2-kernel-grid/v1（P5c1）同一方法，只是换一条例程、换一种定义域：
 *   $9E38 的输入是两个独立字节 (θ,d) ⇒ 直接 256×256 全枚举；
 *   $B35A 的输入是**两个 16 位操作数**（2^32）——但它的结果只依赖
 *   δ=(Y−X) mod 2^16，于是定义域坍缩到 65,536 点。**坍缩本身由机器证明**：
 *     G2 同一 δ 换一组操作数（换 base）⇒ 输出逐点相同；
 *     G4 两槽互换（差值取负）⇒ 绝对差相同；
 *     G5 换槽号对 ⇒ 输出相同。三条都不依赖任何模型（机器 vs 机器）。
 *
 * 例程口径（逐字节反汇编 tools/disph.js 0b35a 0b394，与 idiom
 *   abs_delta_vs_four 头注一致）：
 *     $B35A LDY $19 / LDX $1A
 *     $B35E A=$0092,Y ; SEC ; SBC $0092,X ; STA $29      ← 低字节
 *     $B367 A=$009B,Y ; SBC $009B,X ; STA $2A            ← 高字节（N 由这条决定）
 *     $B36F BPL  $B386                                   ← 非负跳过取补
 *     $B371…$B384 $2A:$29 ← EOR#$FFFF + 1（两字节取补，进位穿过 $29→$2A）
 *     $B386 LDA $2A ; BNE $B392                          ← 高位非零 ⇒ C=1
 *     $B38A LDA $29 ; CMP #$04 ; BCS $B392               ← 高位=0 时看低位≥4
 *     $B390 CLC / $B391 RTS      $B392 SEC / $B393 RTS
 *   出口只有两个：$B391(C=0) 与 $B393(C=1)。零页写手只有 $29/$2A（G1b 逐点核）。
 *
 * 机器口径：与 v1 同一台参照机（Machine＋完整 ROM 图，**不** enableCompiled）。
 *   phys$0b35a 在 8KB block 5 ⇒ prg[1]=5 把它落进 $A000 窗，逻辑址＝$B35A（不换位）。
 *   栈里预置返回址 $B400（窗口内、span 外）⇒ RTS 之后 pc 离开 span，出口＝上一条
 *   指令的站点，只有两个已知 RTS 站点，不靠「哨兵址」（本核 RTS 把拉回的返回址 +1）。
 *   注意本核 status 的 C 是 **bit0**（bit1 是 Z）——见 §自我纠错。
 *
 * 闸门：
 *   G1  主盘 65,536 点（base 按 δ&15 轮换）→ golden；逐点核「写手只有 $29/$2A」
 *   G1b 机器自洽：出口站点 ⟺ 机器自己写出的 $2A:$29 的阈判定（无模型）
 *   G2  base 无关性：换一套 base 表再跑全 65,536 点，逐点与主盘相同
 *   G3  取负对称（两盘互推）：outA(δ) ＝ outB(−δ)（零额外执行，跨两套操作数）
 *   G4  槽互换反对称：抽样 δ，两槽角色互换 ⇒ 绝对差相同
 *   G5  槽号无关性：抽样 δ × 六组 (Y,X) 槽对 ⇒ 与基准槽对相同（另登记同槽退化点）
 *   G6  入口标志无关性：C/Z/V/N 各置位（抽样，掩码 0x25/0x26/0x64/0xa4；注意本核
 *       status 的 C=bit0、Z=bit1、I=bit2、**D=bit3**、B=bit4、U=bit5、V=bit6、N=bit7，
 *       首版把 0x28/0x2c 当成 V/N 实为 D=1 ⇒ 见 evidence 自我纠错）；
 *       D=1（域外）与 B=1、I=0 只登记
 *   G7  零页垃圾无关性：抽样 δ × 8 组垃圾种子
 *   G8  实战带交叉：pairloop.js 的 B7 事件（地道层编译机上的真实调用）逐条与网格比
 *   G8b 三通道登记（只登记）：实战带操作数 vs dd2-trace/v3 同帧同槽的 yhi/y3 字段
 *
 * 用法: node tools/predicate_grid.js
 *          [--out tapes/dd2_predicate_grid_v1.jsonl]
 *          [--live /tmp/pl_*.jsonl,...] [--trace tapes/trace_play1_v3.jsonl] [--quick]
 */
const fs=require("fs"), path=require("path"), crypto=require("crypto");
const W=path.join(__dirname,"..");
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const LIST=(n)=>{const i=argv.indexOf(n);return i>=0?argv[i+1].split(",").filter(Boolean):[];};
const QUICK=argv.includes("--quick");

const romBuf=require("./rom_image.js").readRom([]);
const ROM_MD5=crypto.createHash("md5").update(romBuf).digest("hex");
const ENTRY=0xb35a, SPAN_LO=0xb35a, SPAN_HI=0xb394, EXIT_CLC=0xb391, EXIT_SEC=0xb393;
const RET=0xb400, PRG_BLOCK=5, STATUS0=0x24, JUNK_SEED=0x5eed01;
const OUT=arg("--out",path.join(W,"tapes/dd2_predicate_grid_v1.jsonl"));
const OUTL=arg("--out-live",path.join(W,"tapes/dd2_predicate_live_v1.jsonl"));
const TRACE=arg("--trace",path.join(W,"tapes/trace_play1_v3.jsonl"));
const LIVE=LIST("--live");

/* 16 组 base：覆盖 0/跨字节/跨页/$8000 符号位/回绕边界等样式。X 槽＝base，
 * Y 槽＝base+δ ⇒ δ=(Y−X) mod 2^16 精确受控，且同一 δ 在两套表里落到不同操作数上。*/
const BASES=[0x0000,0x0001,0x000f,0x00ff,0x0100,0x0fff,0x4000,0x7fff,
             0x8000,0x8001,0xa55a,0xc000,0xff00,0xfffd,0xfffe,0xffff];
const BASES_B=BASES.slice(7).concat(BASES.slice(0,7));   // 换一套映射（同一批值，不同 δ→base）
const SLOTS=[[0,1],[1,0],[2,5],[5,2],[3,6],[7,4]];
const STEP_BUDGET=40;

function mulberry32(a){return function(){a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(a^a>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296;};}
function newMachine(){
  const m=new Machine(Buffer.from(romBuf));
  m.cpu.resetPending=false;
  m.mmc3.prgSel=0; m.mmc3.prg[0]=PRG_BLOCK-1; m.mmc3.prg[1]=PRG_BLOCK;
  m.mmc3.reloadPrg();
  return m;
}
const REF=newMachine();
if(REF.bus.mem[ENTRY]!==0xa4||REF.bus.mem[ENTRY+1]!==0x19)
  throw new Error("映射自检失败：$B35A 首字节不是 a4 19（prg 窗口没落对？）");
const scratch=new Uint8Array(0x800);
/* 执行一个点：注入两槽操作数＋垃圾零页＋入口标志，单步到离开 span。 */
function execPt(m,o){
  const mem=m.bus.mem,cpu=m.cpu,rnd=mulberry32(o.seed===undefined?JUNK_SEED:o.seed);
  for(let i=0;i<0x800;i++) mem[i]=(rnd()*256)|0;
  const wantWrites=!!o.checkWrites;
  const sy=o.slotY, sx=o.slotX;
  mem[0x19]=sy; mem[0x1a]=sx;
  mem[0x92+sy]=o.yv&255; mem[0x9b+sy]=(o.yv>>8)&255;
  mem[0x92+sx]=o.xv&255; mem[0x9b+sx]=(o.xv>>8)&255;
  cpu.a=0;cpu.x=0;cpu.y=0;cpu.sp=0xfd;cpu.status=o.status===undefined?STATUS0:o.status;
  cpu.crashed=false;
  mem[0x1fe]=RET&255; mem[0x1ff]=(RET>>8)&255;      // RTS 先拉低字节（$01FE）再拉高字节（$01FF）
  const b=m.bus; b.needNmi=b.prevNeedNmi=false; b.runIrq=b.prevRunIrq=false; b.irqFlags=0; b.cycles=0;
  if(wantWrites) scratch.set(mem.subarray(0,0x800));   // 快照取在注入全部完成之后（含栈里的返回址）
  cpu.pc=ENTRY;
  let steps=0,prev=cpu.pc;
  for(;;){
    if(cpu.pc<SPAN_LO||cpu.pc>=SPAN_HI) break;
    if(++steps>STEP_BUDGET||cpu.crashed)
      throw new Error(`runaway steps=${steps} pc=$${cpu.pc.toString(16)} crashed=${cpu.crashed}`);
    prev=cpu.pc; cpu.step();
    if(b.ppu&&b.ppu.frameEnded) b.ppu.frameEnded=false;   // 帧边界在指令边界继续
  }
  let wv=0;
  if(wantWrites){
    for(let i=0;i<0x800;i++){
      if(mem[i]!==scratch[i]&&i!==0x29&&i!==0x2a) wv++;
    }
  }
  return {exit:prev,c:cpu.status&1,out:(mem[0x2a]<<8)|mem[0x29],steps,cyc:b.cycles,wv};
}
const hex2=(n)=>(n&255).toString(16).padStart(2,"0");
const hex4=(n)=>(n&65535).toString(16).padStart(4,"0");
const point=(m,delta,base,slot,extra)=>execPt(m,Object.assign(
  {slotY:slot[0],slotX:slot[1],yv:(base+delta)&65535,xv:base},extra||{}));

let fails=0, pass=0;
const gate=(name,ok,note)=>{ if(ok)pass++; else fails++;
  console.log(`${ok?"✓":"✗"} ${name}${note?" — "+note:""}`); };
const reg=(name,note)=>console.log(`  · 登记（不作判据）：${name}${note?" —— "+note:""}`);

/* ── G1 主盘 ─────────────────────────────────────────────────────────────── */
const NROW=256, PER=256;   // 主盘恒为全定义域：G4/G5/G6/G7/G8 都按任意 δ 查这张表
const rows=[], outA=new Uint16Array(65536), cA=new Uint8Array(65536);
let badExit=0, badWrite=0, badSelf=0, stepsMax=0, cycLo=1e9, cycHi=0;
let nClc=0, nSec=0, n0=0;
const gridLines=[];
gridLines.push(JSON.stringify({t:"head",contract:"dd2-predicate-grid/v1",routine:"$b35a",
  routineName:"abs_delta_vs_four",physEntry:"0x0b35a",span:["0x0b35a","0x0b394"],
  exits:{clc:"$b391",sec:"$b393"},window:{prgBlock:PRG_BLOCK,logLo:"$a000",logHi:"$c000"},
  retAddr:"$b400",status:STATUS0,zeroPageSeed:JUNK_SEED,romMd5:ROM_MD5,
  operands:{ySlot:"$19",xSlot:"$1a",bytes:["$0092(lo)","$009b(hi)"],
            note:"Y 槽字节＝24 位 Y 坐标的 $92:$9B，即 traced y16 的**高**两字节；traced y16＝$89:$92 是低两字节"},
  deltaDef:"delta=(Y-X) mod 2^16; X=base, Y=(base+delta)&0xffff",
  bases:BASES.map(hex4), baseSel:"bases[delta&15]", rows:NROW, perRow:PER,
  outField:"o=每 δ 4 位 hex（$2A 后 $29）；c=每 δ 一位；e=每 δ 出口站点末位（1=$b391 CLC，3=$b393 SEC）",
  invarianceBases:BASES_B.map(hex4)}));
const t0=Date.now();
for(let r=0;r<NROW;r++){
  let os="",cs="",es="";
  for(let k=0;k<PER;k++){
    const d=r*PER+k, base=BASES[d&15], got=point(REF,d,base,[0,1],{checkWrites:true});
    outA[d]=got.out; cA[d]=got.c;
    if(got.exit!==EXIT_CLC&&got.exit!==EXIT_SEC) badExit++;
    if(got.exit===EXIT_CLC)nClc++; else nSec++;
    if(got.wv) badWrite++;
    // G1b：机器自己的输出 vs 机器自己的进位（不引模型）
    const selfC=((got.out&65280)!==0||(got.out&255)>=4)?1:0;
    if(got.c!==selfC) badSelf++;
    if(got.out===0)n0++;
    stepsMax=Math.max(stepsMax,got.steps); cycLo=Math.min(cycLo,got.cyc); cycHi=Math.max(cycHi,got.cyc);
    os+=hex2(got.out>>8)+hex2(got.out&255); cs+=String(got.c); es+=got.exit===EXIT_CLC?"1":"3";
  }
  gridLines.push(JSON.stringify({t:"row",r,o:os,c:cs,e:es}));
}
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,gridLines.join("\n")+"\n");
const c0set=[]; for(let d=0;d<NROW*PER;d++) if(!cA[d]) c0set.push(d);
gate("G1 主盘全点执行并落 golden",badExit===0&&badWrite===0,
  `点=${NROW*PER} 出口违例=${badExit} 写手违例=${badWrite} 步数≤${stepsMax} 周期${cycLo}..${cycHi} ${(Date.now()-t0)/1000}s`);
gate("G1b 出口站点⟺机器自写阈判定（无模型）",badSelf===0,
  `违例=${badSelf}｜C=0 出口=${nClc} C=1 出口=${nSec}｜机器写回为 0 的点=${n0}｜C=0 的 δ 数=${c0set.length}`);
reg("C=0 的 δ 集合",c0set.map(hex4).join(" "));

/* ── G2 base 无关性（机器 vs 机器，全点）────────────────────────────────────── */
let badBase=0;
const outB=new Uint16Array(NROW*PER);
{
  let nClcB=0;
  for(let d=0;d<NROW*PER;d++){
    const got=point(REF,d,BASES_B[d&15],[0,1]);
    outB[d]=got.out;
    if(got.out!==outA[d]||got.c!==cA[d]) badBase++;
    if(got.exit===EXIT_CLC)nClcB++;
  }
  gate("G2 同一 δ 换 base（操作数不同）输出逐点相同",badBase===0,
    `点=${NROW*PER} 差异=${badBase}｜C=0 出口=${nClcB}（主盘 ${nClc}）`);
}
/* ── G3 取负对称：outA(δ) ＝ outB(−δ)，跨两套操作数，零额外执行 ─────────────── */
let badNeg=0, nNeg=0;
for(let d=0;d<NROW*PER;d++){
  const nd=(0x10000-d)&65535;
  if(outA[d]!==outB[nd]){ badNeg++; continue; }
  nNeg++;
}
gate("G3 取负对称 outA(δ)＝outB(−δ)（差值取负＝换操作数大小端序）",badNeg===0,
  `点=${NROW*PER} 差异=${badNeg}`);
/* ── G4 两槽互换（δ→−δ，走另一条取补路径）───────────────────────────────────── */
{
  const bad=[]; let n=0;
  for(let d=0;d<65536;d+=(QUICK?64:64)){
    const base=BASES[d&15];
    // 角色互换：Y 槽拿 base、X 槽拿 base+δ ⇒ 差值取负；仍读槽对 (0,1) 之外的 (1,0)
    const ys=execPt(REF,{slotY:1,slotX:0,yv:base,xv:(base+d)&65535});
    if(ys.out!==outA[d]||ys.c!==cA[d])
      bad.push(`δ=${hex4(d)} 互换后 out=${hex4(ys.out)} c=${ys.c}｜主盘 out=${hex4(outA[d])} c=${cA[d]}`);
    n++;
  }
  gate("G4 两槽角色互换（差值取负）绝对差与进位不变",bad.length===0,
    `抽样=${n} 反例=${bad.length}${bad.length?" 首例 "+bad[0]:""}`);
}
/* ── G5 槽号无关性 ───────────────────────────────────────────────────────── */
{
  let bad=0, n=0; const sameSlot=point(REF,0x1234,BASES[4],[3,3]);
  for(let d=0;d<65536;d+=(QUICK?64:64)){
    for(const sp of SLOTS){
      const got=point(REF,d,BASES[d&15],sp);
      if(got.out!==outA[d]||got.c!==cA[d]) bad++;
      n++;
    }
  }
  gate("G5 槽号无关性（六组 (Y,X) 槽对）",bad===0,`样本=${n} 差异=${bad}`);
  reg("同一槽退化点（Y 槽＝X 槽，δ 必为 0）",
    `out=${hex4(sameSlot.out)} c=${sameSlot.c} 出口=$${sameSlot.exit.toString(16)}（注入的 δ 被同槽抹平，机器读到的两操作数同一地址）`);
}
/* ── G6 入口标志无关性；D=1 只登记 ───────────────────────────────────────── */
{
  let bad=0, n=0;
  for(let d=0;d<65536;d+=(QUICK?32:32)){
    for(const st of [0x25,0x26,0x64,0xa4]){        // C=1 / Z=1 / V=1 / N=1（I|U 恒置）
      const got=point(REF,d,BASES[d&15],[0,1],{status:st});
      if(got.out!==outA[d]||got.c!==cA[d]) bad++;
      n++;
    }
  }
  gate("G6 入口 C/Z/V/N 不改变输出与进位",bad===0,`样本=${n} 差异=${bad}`);
  let dChg=0, dN=0;
  for(let d=0;d<256;d++){
    const base=BASES[d&15];
    const got=point(REF,d,base,[0,1],{status:STATUS0|0x08});   // D=1
    if(got.out!==outA[d]||got.c!==cA[d]) dChg++;
    dN++;
  }
  reg("入口 D=1（十进制模式）",`${dChg}/${dN} 个点的输出或进位改变 ⇒ 本 golden 声明**二进制模式域**`+
      `（SBC 在 D=1 下按 BCD 借位；实战带内的 status 未被 pairloop 采样 ⇒ 域外行为只量化不豁免）`);
  {  // 登记：本参照机在中断线清零后，入口 B / 入口 I 同样不改变输出
    let bChg=0, iChg=0, n2=0;
    for(let d=0;d<65536;d+=257){
      const base=BASES[d&15];
      if(point(REF,d,base,[0,1],{status:STATUS0|0x10}).out!==outA[d]) bChg++;   // B=1
      if(point(REF,d,base,[0,1],{status:STATUS0&~0x04}).out!==outA[d]) iChg++;  // I=0
      n2++;
    }
    reg(`入口 B=1 / 入口 I=0（各 ${n2} 点抽样）`,
      `改变输出的点数 B=${bChg}、I=${iChg}（量具在每次执行前把 needNmi/runIrq/irqFlags 清零，故 I=0 也不会中途取中断）`);
  }
}
/* ── G7 零页垃圾无关性 ───────────────────────────────────────────────────── */
{
  let bad=0, n=0;
  for(let d=0;d<65536;d+=(QUICK?128:128)){
    for(let seed=1;seed<=8;seed++){
      const got=point(REF,d,BASES[d&15],[0,1],{seed:JUNK_SEED+seed*7919});
      if(got.out!==outA[d]||got.c!==cA[d]) bad++;
      n++;
    }
  }
  gate("G7 零页其它字节（8 组垃圾种子）不改变输出",bad===0,`样本=${n} 差异=${bad}`);
}
/* ── G8 实战带交叉（pairloop.js 的 B7 事件＝地道层编译机上的真实调用）────────── */
let liveTotal=0, liveBad=0, liveSelfBad=0, liveSlotBad=0;
const byTape={};
{
  const liveLines=[];
  liveLines.push(JSON.stringify({t:"head",contract:"dd2-predicate-live/v1",
    source:"tools/pairloop.js 的 B7 事件（钩 ph$0ad60＝jsr $b35a 之后第一条指令，记返回进位与 $29:$2A）",
    machine:"地道层编译机（enableCompiled＋idiom，erase）实战回放",
    grid:"tapes/dd2_predicate_grid_v1.jsonl",fields:{f:"视频帧",lap:"扫描环圈号",ys:"$19",xs:"$1a",
      y:"$0092:$009b 读回（[$92lo,$9Bhi]）",x:"同左，槽 $1A",d:"δ=(Y−X) mod 2^16",o:"机器写回的 $2A:$29",
      c:"钩点上的 C（＝例程返回的进位）"},romMd5:ROM_MD5,tapes:[]}));
  for(const file of LIVE){
    const tape=path.basename(file).replace(/^pl_/,"").replace(/\.jsonl$/,"");
    const lines=fs.readFileSync(file,"utf8").trim().split("\n");
    let cnt=0;
    for(const line of lines){
      if(line.indexOf('"B7"')<0) continue;
      const e=JSON.parse(line);
      if(e.t!=="B7") continue;
      const y16=(e.y1[1]<<8)|e.y1[0], x16=(e.y2[1]<<8)|e.y2[0];
      const d=(y16-x16)&65535, out=(e.d2a<<8)|e.d29;
      liveTotal++; cnt++;
      if(e.o>7||e.a>7) liveSlotBad++;   // pairloop 记的槽对字段是 o/a
      if(out!==outA[d]||e.c!==cA[d]) liveBad++;
      const selfC=((out&65280)!==0||(out&255)>=4)?1:0;
      if(e.c!==selfC) liveSelfBad++;
      liveLines.push(JSON.stringify({t:"c",f:e.f,lap:e.lap,ys:e.o,xs:e.a,
        y:e.y1,x:e.y2,d:hex4(d),o:hex4(out),c:e.c}));
    }
    byTape[tape]=cnt;
    liveLines.push(JSON.stringify({t:"tape",name:tape,records:cnt}));
  }
  fs.writeFileSync(OUTL,liveLines.join("\n")+"\n");
  gate("G8 实战带真实调用与网格逐条相同（地道层编译机 vs 纯解释器）",
    LIVE.length>0&&liveTotal>1000&&liveBad===0&&liveSelfBad===0&&liveSlotBad===0,
    `调用=${liveTotal} 与网格差异=${liveBad} 自洽违例=${liveSelfBad} 槽号违例=${liveSlotBad}｜分盘 ${Object.entries(byTape).map(([k,v])=>k+"="+v).join(" ")}`);
}
/* ── G8b 三通道登记：实战带操作数 vs dd2-trace/v3 同帧同槽字段（只登记）──────── */
if(LIVE.length&&fs.existsSync(TRACE)){
  const want=new Map();      // frame → [ {ys,xs,y,x} ]
  for(const file of LIVE){
    if(!/play1/.test(path.basename(file))) continue;
    for(const line of fs.readFileSync(file,"utf8").trim().split("\n")){
      if(line.indexOf('"B7"')<0) continue;
      const e=JSON.parse(line); if(e.t!=="B7") continue;
      if(!want.has(e.f)) want.set(e.f,[]);
      want.get(e.f).push(e);
    }
  }
  let seen=0, hit=0, miss=0, noRow=0;
  for(const line of fs.readFileSync(TRACE,"utf8").trim().split("\n")){
    const row=JSON.parse(line); const evs=want.get(row.f); if(!evs) continue;
    seen+=evs.length;
    for(const e of evs){
      const hb=(h,i)=>parseInt(h.substr(i*2,2),16);   // trace 行字段是 hex 串，必须成对取字节
      const okY=hb(row.yhi,e.o)===e.y1[0]&&hb(row.y3,e.o)===e.y1[1];
      const okX=hb(row.yhi,e.a)===e.y2[0]&&hb(row.y3,e.a)===e.y2[1];
      if(okY&&okX) hit++; else { miss++; if(noRow===0) noRow=1; }
    }
  }
  reg("实战带操作数 vs dd2-trace/v3 同帧同槽 yhi/y3 字段",
    `事件=${seen} 全等=${hit} 不等=${miss}（**只登记不判据**：trace 的采样点在帧边界，B7 在帧内，`+
    `record8 装载等帧内写手会把两者分开；本项只用来确认两边读的是同一组字节 $0092/$009B）`);
}
/* ── 汇总 ───────────────────────────────────────────────────────────────── */
const sha=(p)=>crypto.createHash("sha256").update(fs.readFileSync(p)).digest("hex");
console.log("");
console.log(`sha256(${path.basename(OUT)})=${sha(OUT)}`);
console.log(`sha256(${path.basename(OUTL)})=${sha(OUTL)}`);
console.log(`${fails===0?"PREDICATE GRID GATE PASS":"PREDICATE GRID GATE FAIL"}: ${pass}/${pass+fails} gates`);
process.exit(fails===0?0:1);
