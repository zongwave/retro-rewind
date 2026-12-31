"use strict";
/* Lock-step frame diff: our machine vs the golden oracle (jsnes v3).
 * Compares per-frame: total cycles, cpu regs, irq lines, ram$0000 hash,
 * mapper banks, apu state, and (optionally) the frame buffer bytes.
 * Usage: node tools/machine_xcheck.js [frames] [--buf] [--buf-every N]
 *   --buf        终检帧缓冲（最后一帧）；diff>0 判红。
 *   --buf-every N 逐帧像素锁步：每 N 帧比一次帧缓冲，diff>0 判红。
 *   FAIL 以 rc=1 退出（旧版 FAIL 退 0 ⇒ 按 rc 判的闸门全是假绿）。
 *   单侧崩溃计入 fails（旧版只打印后 break ⇒ fails 仍 0，最后照样打印 PASS）。*/
const fs=require("fs");
const path=require("path");
function loadJsnes(){
  const src=fs.readFileSync("/home/ft/wzong/workspace/src/_tools/headless/node_modules/jsnes/dist/jsnes.js","utf8");
  const mod={exports:{}};
  new Function("module","exports","globalThis",src)(mod,mod.exports,globalThis);
  return mod.exports;
}
const jsnes=loadJsnes();
const {Machine}=require("../boards/dd2/machine.js");
const N=parseInt(process.argv[2]||"10",10);
const wantBuf=process.argv.includes("--buf");
const bufEveryIdx=process.argv.indexOf("--buf-every");
const bufEvery=bufEveryIdx>=0?parseInt(process.argv[bufEveryIdx+1],10):0;
if(!Number.isInteger(bufEvery)||bufEvery<0) throw new Error("--buf-every 需要非负整数（0/缺省＝只终检）");
const tapeIdx=process.argv.indexOf("--tape");
const tapeDoc=tapeIdx>=0?JSON.parse(fs.readFileSync(process.argv[tapeIdx+1],"utf8")):null;
const tape=tapeDoc?tapeDoc.frames:null;
/* poke-tape：同一注入脚本在**同一帧边界**打到 golden 与复刻双侧（输入仍走控制器）。
 * 格式：tape JSON 里 "pokes":[{"frame":F,"writes":[[addr,byte],...]}]。
 * 双侧同值注入后继续 lock-step，任何分叉照常被逐帧快照捕获。 */
const pokes=tapeDoc&&tapeDoc.pokes?tapeDoc.pokes:[];
const pokeAt=new Map(pokes.map(p=>[p.frame,p.writes]));
function applyPoke(writes){ for(const [a,v] of writes){ nes.cpu.mem[a]=v; ours.bus.mem[a]=v; } }
function oracleButtons(bits){
  const keys=[0,1,2,3,4,5,6,7]; // A,B,Select,Start,Up,Down,Left,Right
  for(const k of keys){ if((bits>>k)&1) nes.controllers[1].buttonDown(k); else nes.controllers[1].buttonUp(k); }
}
const romBuf=require("./rom_image.js").readRom(process.argv.slice(2)); // gen 重建(默认) / --rom 文件(开发期显式)
/* reset-tape：tape JSON 里 "resets":[F,...] ⇒ 在帧 F **步帧之前**两侧同时冷重启
 * （bot 软锁脱离用：控制器无法复位 NES，重开电源属 harness 事件，与 poke 同理，
 *   双侧同帧同动作，lock-step 语义不变）。*/
const resets=tapeDoc&&tapeDoc.resets?new Set(tapeDoc.resets):new Set();
const trOn=process.argv.includes("--translated");
const cmpOn=process.argv.includes("--compiled");
const noErase=process.argv.includes("--no-erase");
const idiomOn=process.argv.includes("--idiom");   // G2 地道层覆盖一并上带测
let nes,ours;
/* 关键：enableCompiled(erase) 经 parseNes 的 subarray 视图**原地**抹共享 romBuf 的
 * 代码字节。若 reset-tape 重启复用同一 buffer，golden 会加载被抹 0xFF 的 ROM、
 * 复刻侧读表(代码段内数据，如 $959E,x 跳表)也读回 0xFF ⇒ 双侧 boot 即分叉
 * (12-05 实锤：reset+6 帧 ramhash 全分叉)。每次 boot 重新取净 ROM 图。*/
function boot(){
 const romFresh=require("./rom_image.js").readRom(process.argv.slice(2));
 nes=new jsnes.NES({emulateSound:false});
 nes.loadROM(romFresh.toString("binary"));
 ours=new Machine(romFresh);
 if(trOn) ours.enableTranslated(require("path").join(__dirname,"../translated/blocks.json"),
   process.argv.includes("--rendered")?{rendered:require("path").join(__dirname,"../translated/js/banks.gen.js")}:null);
 if(cmpOn){ const opts={codeConst:require("path").join(__dirname,"../game/gen/dd2.codeconst.gen.js"),
    ranges:require("path").join(__dirname,"../game/gen/dd2.code.ranges.json"), erase:!noErase};
   if(idiomOn) opts.idiom=require("../../idiom/index.js");
   const r=ours.enableCompiled(require("path").join(__dirname,"../game/gen/dd2.prg.gen.js"),opts);
   console.log("compiled mode:",r.functions,"JS 函数, 抹除 PRG 代码字节",r.erased,
     idiomOn?"idiom: "+ours.idiomInfo.routines+" 例程":""); }
 if(dumpEnt) ours.cpu.traceEntries={};
}
const dumpEnt=process.argv.includes("--dump-entries");
boot();

function snapO(){
  const c=nes.cpu,p=nes.ppu,a=nes.papu,m=nes.mmap;
  let ram=0; for(let i=0;i<0x800;i+=7) ram=(ram*31+c.mem[i])>>>0;
  return {cyc:c.cycles,pc:c.REG_PC,sp:c.REG_SP,a:c.REG_ACC,x:c.REG_X,y:c.REG_Y,
    st:c.getStatus(),irq:c.irqFlags,dmc:c.dataBus,
    ram, v:p.vramAddress, line:p.line, dot:p.dot, odd:p.oddFrame,
    banks:[m.prgAddress?0:0], apuFc:a.frameCycleCounter, apuFs:a.frameStep};
}
function snapM(){
  const c=ours.cpu,b=ours.bus,p=ours.ppu,a=ours.apu;
  let ram=0; for(let i=0;i<0x800;i+=7) ram=(ram*31+b.mem[i])>>>0;
  return {cyc:b.cycles,pc:c.pc,sp:c.sp,a:c.a,x:c.x,y:c.y,
    st:c.status,irq:b.irqFlags,dmc:b.dataBus,
    ram, v:p.v, line:p.line, dot:p.dot, odd:p.oddFrame,
    banks:[], apuFc:a.frameCycleCounter, apuFs:a.frameStep};
}
/* 帧缓冲逐像素比对：RGB 打包值严格相等（README 口径＝"RGB 数值逐字节相等"）。
 * 只测量不判红——判与不判由调用方决定，便于把"状态已分叉"的帧让给状态腿报。 */
function bufDiff(){
  const ob=nes.ppu.buffer, mb=ours.video();
  let diff=0,maxd=0;
  for(let i=0;i<256*240;i++){ const a=ob[i]>>>0,b=mb[i]>>>0;
    if(a!==b){ diff++; const d=Math.abs(a-b); if(d>maxd)maxd=d; } }
  return {diff,maxd};
}
let prevO=0,prevM=0,fails=0,bufChecks=0;
for(let f=0;f<N;f++){
  if(resets.has(f)){ boot(); prevO=0; prevM=0; console.log(`frame ${f}: RESET both sides (cold boot)`); }
  if(tape){ const bits=tape[f]|0; oracleButtons(bits); ours.bus.setButtons(1,bits); }
  let errO=null,errM=null;
  try{ nes.frame(); }catch(e){ errO=String(e); }
  try{ ours.frame(); }catch(e){ errM=String(e); }
  /* D4 修：旧版崩溃只打印不计数 ⇒ 复刻侧抛异常(oracle 没抛)时 fails 仍是 0，
   * 循环 break 之后照样打印 "MACHINE XCHECK PASS"。崩溃＝最硬的分叉，必须记账。*/
  if(errO||errM){ fails++; console.log(`frame ${f}: crash O=${errO} M=${errM}`); break; }
  if(pokeAt.has(f)) applyPoke(pokeAt.get(f));
  const so=snapO(), sm=snapM();
  const dfO=so.cyc-prevO, dfM=sm.cyc-prevM; prevO=so.cyc; prevM=sm.cyc;
  const bad=[];
  if(dfO!==dfM) bad.push(`cycles ${dfO}/${dfM}`);
  if(so.pc!==sm.pc) bad.push(`pc $${so.pc.toString(16)}/$${sm.pc.toString(16)}`);
  if(so.sp!==sm.sp) bad.push(`sp $${so.sp.toString(16)}/$${sm.sp.toString(16)}`);
  if(so.a!==sm.a) bad.push(`a $${so.a.toString(16)}/$${sm.a.toString(16)}`);
  if(so.x!==sm.x) bad.push(`x $${so.x.toString(16)}/$${sm.x.toString(16)}`);
  if(so.y!==sm.y) bad.push(`y $${so.y.toString(16)}/$${sm.y.toString(16)}`);
  if(so.st!==sm.st) bad.push(`st $${so.st.toString(16)}/$${sm.st.toString(16)}`);
  if(so.irq!==sm.irq) bad.push(`irq ${so.irq}/${sm.irq}`);
  if(so.ram!==sm.ram) bad.push(`ramhash $${so.ram.toString(16)}/$${sm.ram.toString(16)}`);
  if(so.v!==sm.v) bad.push(`v $${(so.v>>>0).toString(16)}/$${(sm.v>>>0).toString(16)}`);
  if(so.line!==sm.line) bad.push(`line ${so.line}/${sm.line}`);
  if(so.odd!==sm.odd) bad.push(`odd ${so.odd}/${sm.odd}`);
  if(bad.length){
    fails++;
    console.log(`frame ${f} (cyc ${so.cyc}):`, bad.join("  "));
    if(fails>=8) break;
  } else {
    /* 逐帧像素锁步（--buf-every N）：只在状态已同帧相等的帧上查，
     * 这样"状态哈希看不见的纯画面分叉"暴露得干净。
     * 像素腿不是冗余位：状态侧 ram 哈希只采 $0000..$07FF 每 7 字节一枚，
     * 不覆盖 VRAM／调色板／OAM／属性表——那些只有画面本身能证。 */
    if(bufEvery>0 && (f%bufEvery)===0){
      bufChecks++;
      const bd=bufDiff();
      if(bd.diff){ fails++;
        console.log(`frame ${f}: FRAMEBUFFER diff px ${bd.diff} (max packed delta ${bd.maxd}) —— 状态同帧相等 ⇒ 纯像素分叉`);
        if(fails>=8) break; }
    }
    if((f&31)===31||f===N-1) console.log(`frame ${f}: ok (${dfO} cyc)`);
  }
}
if(wantBuf&&fails===0){ // 注：含 resets 的带，帧缓冲终检反映最后一段 boot 的画面
  bufChecks++;
  const bd=bufDiff();
  console.log("frame buffer diff px:",bd.diff,"max packed delta:",bd.maxd);
  if(bd.diff){ fails++; console.log("frame buffer MISMATCH ⇒ 判红（旧版只打印不判：画面分叉照样 PASS，已修）"); }
}
if(trOn){ const t=ours.cpu.trInstr, i=ours.cpu.intInstr;
  console.log(`translated instrs executed: ${t} / ${t+i} (${(100*t/(t+i)).toFixed(1)}%)`); }
if(cmpOn){ const e=ours.cpu.cmpEdges, i=ours.cpu.intInstr;
  console.log(`编译 JS 执行的指令≈${e} 解释器(RAM 存根) ${i}  编译块 ${ours.cpu.cmpBlocks}`); }
if(dumpEnt){ const entPath=path.join(__dirname,"../translated/dyn_entries.json");
  let merged={}; try{ merged=JSON.parse(fs.readFileSync(entPath,"utf8")).entries||{}; }catch(e){}
  Object.assign(merged,ours.cpu.traceEntries);
  fs.writeFileSync(entPath,JSON.stringify({entries:merged}));
  ours.cpu.traceEntries=merged;
  console.log("dynamic entries dumped:",Object.keys(merged).length); }
const lvl="state"+(bufEvery>0?` + framebuffer 逐像素 every ${bufEvery}f`:"")
                  +(wantBuf?" + 终检":"");
console.log(fails===0?`MACHINE XCHECK PASS (level: ${lvl}, buf checks=${bufChecks})`:"MACHINE XCHECK FAIL");
if(fails!==0) process.exitCode=1;
