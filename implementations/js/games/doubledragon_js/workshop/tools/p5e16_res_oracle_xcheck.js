"use strict";
/* P5e16 · RES 路对 oracle 的锁步对拍（issue #2 审核链上照登的那条"oracle（jsnes）对 RES 路未对拍"的正面闭合尝试）
 *
 * 缘起＝`evidence/p5d3_res_pin.md`"只登记不作判据"那一节写着「oracle（jsnes）无同粒度『只拉 RES 线』的
 * 原语 ⇒ RES 路未与 oracle 对拍」。**本批实测＝那句话不成立**（读的是钉在盘上的那份 jsnes 字节，
 * sha256 见 json 的 `oracle.sha`，非引用外部文档）：
 *   - `dist/jsnes.js:837-839` 有 `IRQ_NORMAL=0 / IRQ_NMI=1 / IRQ_RESET=2`；
 *   - `:1110-1119` `requestIrq(IRQ_RESET) ⇒ cpu.resetPending=true`；
 *   - `:1422-1426` `emulate()` 开头消费 `resetPending ⇒ _interruptSequence(VECTOR_RESET)`；
 *   - `:2104-2135` 那条序列＝真 RES 语义（两次哑读 opcode＋**三次读作写的压栈**（R/W 保持高⇒SP 减但不写）
 *     ＋从 `$FFFC` 取 pc＋置 I），**不清 RAM／不重建 PPU·APU·mapper** ⇒ 与 `NES.reset()`（`:10402` 重建
 *     cpu/ppu/papu/mapper＝POWER 语义）是两码事；
 *   - 且 jsnes 自己的 mapper 就用它（`:7030`／`:7475`／`:7563`／`:7817`）。
 *   ⇒ RES 路**可以**对拍；本工具就是把这条腿做出来（复刻侧同帧同动作＝`cpu.resetPending=true`，
 *   与 `tools/p5d3_res_pin.js:115` 用的注入点是同一枚字段）。
 *
 * 口径＝**除注入的 RES 事件外与 `tools/machine_xcheck.js` 同**（快照字段逐枚照搬，读数才可直接对照；
 * 差分仪本身是钉值 `eacae86f0c72…`，本批一字未改，另立一件只为本批要往同一时间线里插 RES 事件）。
 * 冷重启（tape 的 `resets`）＝POWER 语义，本工具不处理 ⇒ 见到就拒绝跑，防止两种语义混在一本账里。
 *
 * 用法：node tools/p5e16_res_oracle_xcheck.js --frames N --tape tapes/x.json \
 *          [--res 300,1500] [--res-side both|ours|oracle] [--no-res] [--buf-every K] \
 *          [--translated] [--compiled] [--idiom] [--no-erase] [--sp-probe K] [--json out.json]
 *   --res F[,F…]   在这些帧**跑该帧之前**注入 RES（与 p5d3 同一时机）
 *   --res-side     牙齿对照＝只注入单侧（单边注入必须红，否则这条腿没牙）
 *   --no-res       基线对照＝同帧数同带子不注入（证明红来自 RES，而不是本工具自己的快照）
 *   --sp-probe K   每次 RES 后连记 K 帧双侧 sp/pc/cyc（分叉定位用，不作判据）
 * 退出码＝分叉帧数 0 ? 0 : 1（判红口径与差分仪一致：崩溃也计入）。*/
const fs=require("fs");
const path=require("path");
const ORACLE="/home/ft/wzong/workspace/src/_tools/headless/node_modules/jsnes/dist/jsnes.js";
function sha256(buf){ return require("crypto").createHash("sha256").update(buf).digest("hex"); }
function loadJsnes(){
  const src=fs.readFileSync(ORACLE,"utf8");
  const mod={exports:{}};
  new Function("module","exports","globalThis",src)(mod,mod.exports,globalThis);
  return {ns:mod.exports,sha:sha256(Buffer.from(src,"utf8"))};
}
function argv(flag,dflt){ const i=process.argv.indexOf(flag); return i>=0?process.argv[i+1]:dflt; }
const has=(f)=>process.argv.includes(f);
const N=parseInt(argv("--frames","600"),10);
const bufEveryIdx=process.argv.indexOf("--buf-every");
const bufEvery=bufEveryIdx>=0?parseInt(process.argv[bufEveryIdx+1],10):0;
if(!Number.isInteger(N)||N<=0) throw new Error("--frames 需要正整数");
if(!Number.isInteger(bufEvery)||bufEvery<0) throw new Error("--buf-every 需要非负整数（0/缺省＝不比像素）");
const RES=(argv("--res","")).split(",").filter(x=>x!=="").map(x=>parseInt(x,10)).sort((a,b)=>a-b);
for(const f of RES) if(!(f>=0&&f<N)) throw new Error("--res 越界："+f);
if(new Set(RES).size!==RES.length) throw new Error("--res 有重复帧");
if(has("--no-res")&&RES.length) throw new Error("--no-res 与 --res 互斥（要基线就别给帧号）");
const SIDE=argv("--res-side","both");
if(!["both","ours","oracle"].includes(SIDE)) throw new Error("--res-side 只认 both/ours/oracle");
if(!has("--no-res")&&!RES.length&&!has("--allow-no-res-but-why"))
  throw new Error("没给 --res 就不是本工具的判据（要基线请显式 --no-res）");
const SPPROBE=parseInt(argv("--sp-probe","0"),10);
/* --max-fails：差分仪本身（machine_xcheck.js:124,135）到 8 枚分叉帧就 break——那是"快腿"的省时间口径。
 * 本批长腿要的是**逐事件愈合距离**（每枚 RES 事件分叉多少帧才重新相等），一条带子最多 19 枚事件 ⇒
 * 沿用 8 会把后面的事件全吞掉（本批实测：L5 三枚事件只跑到第 1 枚就 break，resEvents=1）。
 * 缺省仍为 8（与差分仪同口径，短腿读数不受影响），长腿显式放宽。*/
const MAXFAILS=parseInt(argv("--max-fails","8"),10);
if(!Number.isInteger(MAXFAILS)||MAXFAILS<=0) throw new Error("--max-fails 需要正整数");
const jsonOut=argv("--json",null);
const tapeIdx=process.argv.indexOf("--tape");
const tapePath=tapeIdx>=0?process.argv[tapeIdx+1]:null;
const tapeDoc=tapePath?JSON.parse(fs.readFileSync(tapePath,"utf8")):null;
const tape=tapeDoc?tapeDoc.frames:null;
if(tapeDoc&&tapeDoc.resets&&tapeDoc.resets.length)
  throw new Error("该 tape 带 resets（冷重启＝POWER 语义）⇒ 与 RES 语义不同轴，本工具拒绝混跑（POWER 路归 machine_xcheck）");
const {ns:jsnes,sha:oracleSha}=loadJsnes();
const {Machine}=require("../boards/dd2/machine.js");
const romBuf=require("./rom_image.js").readRom(process.argv.slice(2));
const trOn=has("--translated"), cmpOn=has("--compiled"), noErase=has("--no-erase"), idiomOn=has("--idiom");
const nes=new jsnes.NES({emulateSound:false});
nes.loadROM(romBuf.toString("binary"));
const ours=new Machine(romBuf);
if(trOn) ours.enableTranslated(path.join(__dirname,"../translated/blocks.json"),
  has("--rendered")?{rendered:path.join(__dirname,"../translated/js/banks.gen.js")}:null);
if(cmpOn){ const opts={codeConst:path.join(__dirname,"../game/gen/dd2.codeconst.gen.js"),
   ranges:path.join(__dirname,"../game/gen/dd2.code.ranges.json"), erase:!noErase};
  if(idiomOn) opts.idiom=require("../../idiom/index.js");
  const r=ours.enableCompiled(path.join(__dirname,"../game/gen/dd2.prg.gen.js"),opts);
  console.log("compiled mode:",r.functions,"JS 函数, 抹除 PRG 代码字节",r.erased,
    idiomOn?"idiom: "+ours.idiomInfo.routines+" 例程":""); }
function oracleButtons(bits){
  for(let k=0;k<8;k++){ if((bits>>k)&1) nes.controllers[1].buttonDown(k); else nes.controllers[1].buttonUp(k); }
}
/* 快照字段＝逐枚照搬 tools/machine_xcheck.js:70-88（差分仪字节未改；同字段读数才互可对照） */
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
function bufDiff(){
  const ob=nes.ppu.buffer, mb=ours.video();
  let diff=0,maxd=0;
  for(let i=0;i<256*240;i++){ const a=ob[i]>>>0,b=mb[i]>>>0;
    if(a!==b){ diff++; const d=Math.abs(a-b); if(d>maxd)maxd=d; } }
  return {diff,maxd};
}
const FIELDS=["cycles","pc","sp","a","x","y","st","irq","ramhash","v","line","odd"];
function diffOf(so,sm,dfO,dfM){
  const bad=[];
  const hex=(n)=>"$"+(n>>>0).toString(16);
  if(dfO!==dfM) bad.push("cycles");
  if(so.pc!==sm.pc) bad.push("pc");
  if(so.sp!==sm.sp) bad.push("sp");
  if(so.a!==sm.a) bad.push("a");
  if(so.x!==sm.x) bad.push("x");
  if(so.y!==sm.y) bad.push("y");
  if(so.st!==sm.st) bad.push("st");
  if(so.irq!==sm.irq) bad.push("irq");
  if(so.ram!==sm.ram) bad.push("ramhash");
  if(so.v!==sm.v) bad.push("v");
  if(so.line!==sm.line) bad.push("line");
  if(so.odd!==sm.odd) bad.push("odd");
  return bad;
}
const resSet=new Map(RES.map((f,i)=>[f,i]));
const events=[];            // 逐事件读数
const divergences=[];       // 逐帧分叉读数
const fieldEver=new Set();
let prevO=0,prevM=0,fails=0,bufChecks=0,firstFailFrame=null,crash=null;
let probeLeft=0,probeEv=-1,framesRun=0;
console.log(`route=res-oracle-xcheck frames=${N} side=${SIDE} res=${RES.join(",")||"(none)"} `+
  `bufEvery=${bufEvery} maxFails=${MAXFAILS} tape=${tapePath||"(no tape)"} oracleSha=${oracleSha.slice(0,16)}…`);
for(let f=0;f<N;f++){
  framesRun=f+1;
  if(resSet.has(f)){
    const e=resSet.get(f);
    const so=snapO(), sm=snapM();
    if(SIDE==="both"||SIDE==="oracle") nes.cpu.requestIrq(nes.cpu.IRQ_RESET);
    if(SIDE==="both"||SIDE==="ours") ours.cpu.resetPending=true;
    events.push({e,frame:f,before:{O:{sp:so.sp,pc:so.pc,cyc:so.cyc},M:{sp:sm.sp,pc:sm.pc,cyc:sm.cyc}},
      injected:(SIDE==="both"?"both":(SIDE==="oracle"?"oracle-only":"ours-only"))});
    console.log(`resinj e=${e} f=${f} O{sp=${hex8(so.sp)},pc=${hex8(so.pc)}} M{sp=${hex8(sm.sp)},pc=${hex8(sm.pc)}}`);
    if(SPPROBE>0){ probeLeft=SPPROBE; probeEv=e; }
  }
  if(tape){ const bits=tape[f]|0; oracleButtons(bits); ours.bus.setButtons(1,bits); }
  let errO=null,errM=null;
  try{ nes.frame(); }catch(e){ errO=String(e); }
  try{ ours.frame(); }catch(e){ errM=String(e); }
  if(errO||errM){ crash={frame:f,O:errO,M:errM}; fails++; if(firstFailFrame===null) firstFailFrame=f;
    console.log(`frame ${f}: crash O=${errO} M=${errM}`); break; }
  const so=snapO(), sm=snapM();
  const dfO=so.cyc-prevO, dfM=sm.cyc-prevM; prevO=so.cyc; prevM=sm.cyc;
  if(probeLeft>0){
    probeLeft--;
    console.log(`spprobe e=${probeEv} f=${f} O{sp=${hex8(so.sp)},pc=${hex8(so.pc)},cyc=${so.cyc}} `+
      `M{sp=${hex8(sm.sp)},pc=${hex8(sm.pc)},cyc=${sm.cyc}}`);
    const ev=events[events.length-1];
    if(ev){ (ev.probe=ev.probe||[]).push({f,O:{sp:so.sp,pc:so.pc,cyc:so.cyc},M:{sp:sm.sp,pc:sm.pc,cyc:sm.cyc},
      equal:{sp:so.sp===sm.sp,pc:so.pc===sm.pc,cyc:so.cyc===sm.cyc}}); }
  }
  const bad=diffOf(so,sm,dfO,dfM);
  if(bad.length){
    fails++; if(firstFailFrame===null) firstFailFrame=f;
    for(const b of bad) fieldEver.add(b);
    const rec={frame:f,cyc:so.cyc,fields:bad,O:{sp:so.sp,pc:so.pc,cyc:so.cyc},M:{sp:sm.sp,pc:sm.pc,cyc:sm.cyc}};
    divergences.push(rec);
    console.log(`frame ${f} (cyc ${so.cyc}): `+bad.map(b=>{
      const k={cycles:["cyc","cyc"],ramhash:["ram","ram"],v:["v","v"]}[b]||[b==="pc"?"pc":b,b==="pc"?"pc":b];
      return `${b} ${hex8(so[k[0]])}/${hex8(sm[k[1]])}`; }).join("  "));
    if(fails>=MAXFAILS) break;
  } else {
    if(bufEvery>0 && (f%bufEvery)===0){
      bufChecks++;
      const bd=bufDiff();
      if(bd.diff){ fails++; if(firstFailFrame===null) firstFailFrame=f;
        divergences.push({frame:f,fields:["framebuffer"],bufdiff:bd.diff,maxdelta:bd.maxd});
        console.log(`frame ${f}: FRAMEBUFFER diff px ${bd.diff} (max packed delta ${bd.maxd}) —— 状态同帧相等 ⇒ 纯像素分叉`);
        if(fails>=MAXFAILS) break; }
    }
    if((f&255)===255||f===N-1) console.log(`frame ${f}: ok (${dfO} cyc)`);
  }
}
function hex8(n){ return "$"+((n>>>0).toString(16)); }
const verdict=fails===0?"RES_XCHECK_PASS":"RES_XCHECK_FAIL";
console.log(`${verdict} framesRun=${framesRun}/${N} side=${SIDE} resEvents=${events.length} `+
  `divergentFrames=${divergences.length} `+
  `fields={${[...fieldEver].sort().join(",")}} firstFailFrame=${firstFailFrame} buf checks=${bufChecks}`+
  (framesRun<N?` STOPPED_EARLY(maxFails=${MAXFAILS})`:"")+(crash?` crash=${JSON.stringify(crash)}`:""));
const doc={schema:"dd2-p5e16/v1",
  instrument:{tool:"tools/p5e16_res_oracle_xcheck.js",toolSha:sha256(fs.readFileSync(__filename)),
    fieldSet:FIELDS,fieldSetSource:"tools/machine_xcheck.js snapO/snapM（该件字节未改）"},
  oracle:{path:"jsnes v3（宿主 node_modules，sha 现读）",sha:oracleSha,
    primitive:"cpu.requestIrq(cpu.IRQ_RESET=2) ⇒ resetPending ⇒ _interruptSequence($FFFC)",
    powerPrimitive:"NES.reset()（重建 cpu/ppu/papu/mapper＝POWER 语义，本工具不用）"},
  run:{frames:N,tape:tapePath?path.relative(process.cwd(),tapePath):null,
    bufEvery,side:SIDE,resFrames:RES,noRes:has("--no-res"),spProbe:SPPROBE,
    maxFails:MAXFAILS,framesRun,stoppedEarly:framesRun<N,
    route:{translated:trOn,compiled:cmpOn,idiom:idiomOn,noErase}},
  verdict,failCount:fails,divergentFrames:divergences.length,firstFailFrame,
  fieldsEverDiverged:[...fieldEver].sort(),bufChecks,crash,events,divergences};
if(jsonOut) fs.writeFileSync(jsonOut,JSON.stringify(doc));
if(fails!==0) process.exitCode=1;
