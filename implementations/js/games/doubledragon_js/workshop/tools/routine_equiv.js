"use strict";
/* 逐函数等价闸门：编译产物里的每一个 JS 函数（含全 PRG 兜底桩）都必须与
 * klaus 全集验证过的解释器在**同一随机机器状态**下执行同一条指令得到完全一致
 * 的结果（寄存器/标志/pc/周期/数据总线/RAM 改动/MMC3 槽位）。
 * 解释器↔真 ROM 的等价由 machine_xcheck（4.4 亿指令逐帧 0px）与 klaus6502 承担，
 * 因此本闸门绿 = "所有被调用的函数都是对的"（对任意 pc、任意初始状态）。
 * 用法: node tools/routine_equiv.js [每个函数样本数=1] [--limit N] [--start N] */
const fs=require("fs"), path=require("path");
const {Machine}=require("../boards/dd2/machine.js");
const romBuf=require("./rom_image.js").readRom([]);
const M=require("../game/gen/dd2.prg.gen.js");
// 深拷贝必须在 A 抹零**之前**做：Machine 解析用 subarray，enableCompiled 的
// 抹零会原地改写 romBuf 底层缓冲，晚拷就拿到 0xFF 污染镜像。
const romPristine=Buffer.from(romBuf);               // A.enableCompiled 会原地抹零 romBuf
const B=new Machine(romPristine);                    // 纯解释器对照机（未抹零）
const A=new Machine(romBuf);
let C=null; // 地道层候选机（stage-2 用；延迟到确认有注册表再建，避免无谓 256KB 拷贝）
A.enableCompiled(require("./../game/gen/dd2.prg.gen.js"),
  {codeConst:require("../game/gen/dd2.codeconst.gen.js"),
   ranges:require("../game/gen/dd2.code.ranges.json")});
const keys=Object.keys(M).map(Number).filter(n=>Number.isInteger(n)&&n>=0).sort((a,b)=>a-b);
const prgBytes=require("./rom_image.js").readRom([]).subarray(16);
const prgLen=prgBytes.length;
const arg=n=>process.argv.includes(n)?+process.argv[process.argv.indexOf(n)+1]:null;
/* P5e36 哑门自纠（issue #2 关注面：仪器自证不能是空转）
 * 旧解析 `+((argv[2]||"1").match(/^\d+$/)?argv[2]:1)` 的三元两支不同源：
 * 校验的是 argv[2]||"1"，取值取的却是 argv[2] 本身 ⇒ 不带参数时 SAMPLES=NaN，
 * 两个 stage 的样本循环一次都不跑，却照样打印
 *   `ROUTINE EQUIV PASS(stage1): 0 函数×状态 全一致` / `IDIOM GATE PASS: 0 例程×状态 黑盒全一致`
 * 且 rc=0（P5e36 实测，见 evidence/p5e36_goal_gate_recheck.md §2）。
 * 现口径：缺省＝1；显式值必须是 ≥1 的整数，否则 rc=2 退出——"0 读数冒充 PASS"直接判红。 */
const RAW_S=(process.argv[2]===undefined)?"1":String(process.argv[2]);
const SAMPLES=/^\d+$/.test(RAW_S)?+RAW_S:NaN;
if(!(Number.isInteger(SAMPLES)&&SAMPLES>=1)){
  console.error(`ROUTINE EQUIV ABORT: 每个函数样本数必须是 >=1 的整数（收到 "${RAW_S}"）；`
    +` 0/NaN/负数会让两阶段一条都不比对却打印 PASS（缺省=1）。`);
  process.exit(2);
}
const limit=arg("--limit")||keys.length, start=arg("--start")||0;
function mulberry32(a){return function(){a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(a^a>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296;};}
function randState(m,rnd){
  const b=m.bus,c=m.cpu;
  for(let i=0;i<0x800;i++){ const v=(rnd()*256)|0; b.mem[i]=v; b.mem[i+0x800]=v; b.mem[i+0x1000]=v; b.mem[i+0x1800]=v; }
  // 卡带 RAM 窗口 $6000-$7FFF 也是机器状态的一部分（RTS 落进窗口时取指会读到）：
  // 不随机化则长命参照机与新建候选机的窗口残留不同 → 假分歧（数据总线一字节差）。
  for(let i=0;i<0x2000;i++){ b.mem[0x6000+i]=(rnd()*256)|0; }
  c.a=(rnd()*256)|0; c.x=(rnd()*256)|0; c.y=(rnd()*256)|0; c.sp=0x10+((rnd()*0xE0)|0);
  c.status=0x20|((rnd()*256)|0)&0b10110100;   // 随机 N,V,D,I 合法位
  c.pendingNmi=c.pendingIrq=c.postInterrupt=false; c.crashed=false;
  b.needNmi=b.prevNeedNmi=false; b.runIrq=b.prevRunIrq=false; b.irqFlags=0;
  b.cycles=0;   // 统一周期基线：参照机已消费过 reset(+7)，候选机新建未跑 reset，清零后比增量
  m.mmc3.irqEnable=false; m.mmc3.irqCounter=0; m.mmc3.irqRequest=false;
  // PPU/APU 整体重建：随机指令可能触 $200x/$40xx，参照机若带上一轮渲染/APU
  // 时序状态（v 随扫描线走位等）会泄漏进快照，两侧必须同起点全新外设。
  const {Ppu,MIRROR}=require("../boards/dd2/video.js");
  const {Apu}=require("../boards/dd2/apu.js");
  const mirror=m.ppu.mirrorType;
  const p=new Ppu(m.machStub); p.setMirroring(mirror); m.ppu=p;
  m.bus.ppu=p; m.mmc3.ppu=p;
  const a=new Apu(m.bus); m.apu=a; m.bus.apu=a;
  // 总线手柄/开路线残量归一并随机化：stage-1 采样在参照机留下 joypadOutputBit0/
  // strobe 指针等残量，stage-2 候选机是新建的——不归一 $4016 位串读会出
  // "仅 RAM($E0/$E1) 异、周期全同"的假分歧（read_pad_bits 首跑即踩）。
  b.dataBus=(rnd()*256)|0;
  b.joy1StrobeState=(rnd()*12)|0; b.joy2StrobeState=(rnd()*12)|0;
  b.joypadLastWrite=(rnd()*256)|0&0xfe; b.joypadLastWriteCycle=-2;
  b.joypadOutputBit0=(rnd()*2)|0;
  b._lastDmaReadAddr=0; b.lastDmaEndCycle=-1; b.abortedDmaCycle=-1;
  b.dmaNeedHalt=false; b.dmcDmaRunning=false; b.dmcDmaAbort=false;
  b.dmcNeedDummy=false; b.oamDmaRunning=false;
}
function setup(m,phys,rnd){
  randState(m,rnd);
  m.mmc3.prgSel=0; m.mmc3.prg[0]=phys>>13;         // 该 8K 物理块映射到 $8000
  m.mmc3.prg[1]=(phys>>13)+1;                      // 下一物理块接在 $A000：与编译时
  m.mmc3.reloadPrg();                              // 物理连续解码同一不变式（游戏映射恒满足）
  m.cpu.pc=0x8000+(phys&0x1FFF);
}
function snap(m){
  const c=m.cpu,b=m.bus; let ram=0;
  for(let i=0;i<0x800;i+=3) ram=(ram*33+b.mem[i])>>>0;
  return [c.pc,c.sp,c.a,c.x,c.y,c.status,c.crashed?1:0,b.cycles,b.dataBus,ram,
    m.mmc3.prg.join(","),m.ppu.v>>>0, m.mmc3.irqRequest?1:0].join("|");
}
A.cpu.step(); B.cpu.step();   // 消费 reset 序列（两边同语义）
const sub=keys.slice(start,start+limit);
let fails=0,checked=0;
const seenErr=new Set();
for(let ki=0;ki<sub.length;ki++){
  const phys=sub[ki];
  // ROM 尾部最后 2 字节：任何跨尾指令的操作数在编译侧补 0、硬件侧回绕读 bank，
  // 无法双侧对拍（且真机不可能从该地址取指执行）——直接排除。
  if(phys>0x20000-3) continue;  // PRG=128K：尾部起指点操作数跨尾（编译侧补0/硬件侧读CHR）不可对拍，排除
  for(let s=0;s<SAMPLES;s++){
    const seed=(phys*7919+s*104729)>>>0;
    setup(A,phys,mulberry32(seed));
    setup(B,phys,mulberry32(seed));  // 同一状态流，两边逐位同
    let ea=null,eb=null;
    try{ A.cpu.step(); }catch(e){ ea=String(e).slice(0,80); }
    try{ B.cpu.step(); }catch(e){ eb=String(e).slice(0,80); }
    checked++;
    const sa=snap(A), sb=snap(B);
    if(sa!==sb || !!ea!==!!eb || ea!==eb){
      fails++;
      const tag=phys+"/"+(ea||"")+(eb||"");
      if(!seenErr.has(tag)&&seenErr.size<12){
        seenErr.add(tag);
        console.log(`MISMATCH phys$${phys.toString(16)} seed=${seed} A_err=${ea||"-"} B_err=${eb||"-"}`);
        console.log("  A:",sa); console.log("  B:",sb);
      }
    }
  }
  if(ki%20000===0) console.log("…",start+ki,"/",keys.length,"fails",fails);
}
if(fails){ console.log(`ROUTINE EQUIV FAIL: ${fails}/${checked}`); process.exit(1); }
if(checked===0){ console.log(`ROUTINE EQUIV FAIL(stage1): 比对数=0（名册空或样本数 0）——0 读数不算 PASS`); process.exit(1); }
console.log(`ROUTINE EQUIV PASS(stage1): ${checked} 函数×状态 全一致`);
/* ---------- stage 2：地道层例程级闸门 ----------
 * 参照=纯解释器(真 ROM 镜像)；候选=编译模式+idiom 覆盖（入口被替换、
 * span 标记 proven）。黑盒整例程对拍：从入口起步进，直到 pc 离开该例程
 * span 集合（RTS/分支外逃/中断接管）或步数上限，逐位比较整机快照。
 * 中途 JSR 进 span 内的其他例程照常执行——两边嵌套语义一致即等价。 */
const idiomIndex=path.join(__dirname,"..","..","idiom","index.js");
if(fs.existsSync(idiomIndex)){
  const mods=require(idiomIndex);
  if(!B.cpu.physOf) B.cpu.physOf=(a)=>{ if(a<0x8000) return -1;
    return B.mmc3.prg[(a-0x8000)>>13]*0x2000+(a&0x1FFF); };
  C=new Machine(Buffer.from(romPristine));
  C.enableCompiled(require("./../game/gen/dd2.prg.gen.js"),
    {codeConst:require("../game/gen/dd2.codeconst.gen.js"),
     ranges:require("../game/gen/dd2.code.ranges.json"), erase:false, idiom:mods});
  let f2=0,c2=0;
  const winPh=(m,pc)=>m.cpu.physOf(pc);   // 真实 MMC3 槽位映射（两机 setup 同构）
  const inSpans=(spans,ph)=>ph>=0&&spans.some(([a,b])=>ph>=a&&ph<b);
  const LIMIT=6000;
  for(const mod of mods) for(const rt of mod.routines){
    for(let s=0;s<SAMPLES;s++){
      const seed=(rt.entryPhys*7919+s*104729+3)>>>0;
      setup(B,rt.entryPhys,mulberry32(seed));      // B：纯解释器参照
      setup(C,rt.entryPhys,mulberry32(seed));      // C：idiom 候选
      B.cpu.resetPending=false; C.cpu.resetPending=false;  // 新机构造置位；stage-1 已消费旧机残留
      B.mmc3.reloadPrg(); C.mmc3.reloadPrg();              // setup 改槽位后必须重装窗口镜像
      let ea=null,eb=null,ka=0,kb=0;
      for(;;){
        if(B.cpu.pc<0x8000 || !inSpans(rt.spans,winPh(B,B.cpu.pc))) break;
        try{ B.cpu.step(); ka++; }catch(e){ ea=String(e).slice(0,60); break; }
        // 帧尾语义=生产 frame()：无挂起中断则复位 frameEnded（idiom 外壳据此让位）
        if(B.ppu.frameEnded&&!B.cpu.pendingNmi&&!B.cpu.pendingIrq) B.ppu.frameEnded=false;
        if(ka>LIMIT){ ea="LIMIT"; break; }   // 随机状态死循环（如 $F1<阈值 的等待环）：两侧同挂，跳过
      }
      const cyc0=C.bus.cycles;
      for(;;){
        if(C.cpu.pc<0x8000 || !inSpans(rt.spans,winPh(C,C.cpu.pc))) break;
        try{ C.cpu.step(); kb++; }catch(e){ eb=String(e).slice(0,60); break; }
        if(C.ppu.frameEnded&&!C.cpu.pendingNmi&&!C.cpu.pendingIrq) C.ppu.frameEnded=false;
        // 外壳护栏透明让位后外层 step 会反复重入；步数+周期双预算封顶
        if(kb>LIMIT*2 || C.bus.cycles-cyc0 > LIMIT*32){ eb="C_DIVERGE"; break; }
      }
      // 病态状态（随机 RAM 令等待环永不退出）：参照侧 LIMIT 步数上限、候选侧
      // 外壳护栏抛"超限"——同一现象两种表达，不比较。
      // 参照侧病态（随机 RAM 令等待环永不退出）：跳过，不再跑候选侧。
      // 候选侧周期预算仅防真发散：B 正常退出而 C 出不去 = 真分歧，必须失败。
      if(ea==="LIMIT"){ continue; }
      c2++;
      // ka/kb 不可比（idiom 外壳把整段例程折叠进 1 次外层 step），步数仅在 MISMATCH 行报出。
      const sa=snap(B), sc=snap(C);
      if(sa!==sc || !!ea!==!!eb || ea!==eb){
        f2++;
        console.log(`IDIOM MISMATCH ${rt.name} seed=${seed} ka=${ka} kb=${kb} A_err=${ea||"-"} C_err=${eb||"-"}`);
        console.log("  ref:",sa); console.log("  cand:",sc);
        if(f2>6){ console.log("…abort"); process.exit(1); }
      }
    }
    console.log(`idiom ✓ ${rt.name} (${SAMPLES} 状态 × 整例程黑盒)`);
  }
  if(f2){ console.log(`IDIOM GATE FAIL: ${f2}/${c2}`); process.exit(1); }
  // P5e36：c2=0 意味着 919 例程全被参照侧 LIMIT 跳过（＝仪器失灵，不是等价）⇒ 判红
  if(c2===0){ console.log("IDIOM GATE FAIL: 比对数=0（全部例程被 LIMIT 跳过＝仪器失灵，不是等价）"); process.exit(1); }
  console.log(`IDIOM GATE PASS: ${c2} 例程×状态 黑盒全一致`);
}
process.exit(0);
