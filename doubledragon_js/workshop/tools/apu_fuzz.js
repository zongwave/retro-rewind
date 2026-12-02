"use strict";
/* Directed fuzz of boards/dd2/apu.js against the live oracle PAPU: random
 * $4000-$4017 access sequences (both frame-counter modes, DMC start/loop/IRQ,
 * $4015 churn, length loads) driven at random cycle offsets. A tiny shared
 * DMA engine model (read+4 halt/dummy/align/fetch) feeds both sides, so
 * DMC DMA request timelines are compared event-for-event.
 * Usage: node tools/apu_fuzz.js [cycles] [seed] */
const fs=require("fs");
const path=require("path");
function loadJsnes(){
  const src=fs.readFileSync(path.join(__dirname,"../../../../_tools/headless/node_modules/jsnes/dist/jsnes.js"),"utf8");
  const mod={exports:{}};
  new Function("module","exports","globalThis",src)(mod,mod.exports,globalThis);
  if(typeof mod.exports.NES!=="function") throw new Error("jsnes load failed");
  return mod.exports;
}
const jsnes=loadJsnes();
const {Apu}=require("../boards/dd2/apu.js");
const TOTAL=parseInt(process.argv[2]||"400000",10);
let seed=parseInt(process.argv[3]||"1",10);
const rnd=()=>{seed=(seed*1103515245+12345)>>>0; return seed>>>16;};

const nes=new jsnes.NES({emulateSound:false});
const cpu=nes.cpu, opapu=nes.papu, odmc=opapu.dmc;
cpu.dataBus=0xff;
const logO=[], logM=[], mism=[];
// mirrored irq-line snapshot transitions; label events with the cycle the
// oracle actually clocked (the fuzz loop catches up in batches, so
// cpu.cycles alone would mislabel events inside a batch — on the real
// machine the every-cycle guard makes batches event-exact).
let flagsO=0;
function oEv(){ return opapu._curClock>=0?opapu._curClock:cpu.cycles; }
cpu.setIrqSource=function(src,active){
  flagsO=(active?(flagsO|src):(flagsO&~src))&7; logO.push([oEv(),"f",flagsO]);
};

const facade={
  cycles:0, dataBus:0xff, _ap:null,
  get evCycle(){ return this._ap&&this._ap._curClock>=0?this._ap._curClock:this.cycles; },
  setIrqSource(src,active){ this.flags=(active?(this.flags|src):(this.flags&~src))&7; logM.push([this.evCycle,"f",this.flags]); },
  startDmcDma(){ logM.push([this.evCycle,"start"]); },
  stopDmcDma(){ logM.push([this.evCycle,"stop"]); },
  startAbortedDmcDma(){ logM.push([this.evCycle,"startAbort"]); },
  flags:0,
};
const apu=new Apu(facade); facade._ap=apu;
logM.length=0; // drop ctor events (oracle ctor predates any hook)

// --- shared DMA engine model: complete a pending fetch 4 cycles after start
const dmaQO=[]; const dmaQM=[];
const oCc=opapu.clockCycle.bind(opapu);
opapu.clockCycle=function(cy){ opapu._curClock=cy; const r=oCc(cy); opapu._curClock=-1; return r; };
const oStart=cpu.startDmcDma.bind(cpu);
cpu.startDmcDma=function(){ logO.push([oEv(),"start"]); if(oEv()>=2300&&oEv()<=2700)console.log("O start @",oEv(),"lastFetch",odmc.lastFetchCycle,"br",odmc.bytesRemaining,"sd",odmc.startDelay); oStart(); dmaQO.push(cpu.cycles+4); };
const oAbort=cpu.startAbortedDmcDma.bind(cpu);
cpu.startAbortedDmcDma=function(){ logO.push([oEv(),"startAbort"]); oAbort(); };
const oStop=cpu.stopDmcDma.bind(cpu);
cpu.stopDmcDma=function(){ logO.push([oEv(),"stop"]); oStop(); };
facade.startDmcDma=function(){ logM.push([facade.evCycle,"start"]); dmaQM.push(facade.evCycle+4); };

// dmaComplete mirror: only fires on the oracle side via the engine below
let byteFeed=0;
function engineStep(){
  while(dmaQO.length&&dmaQO[0]<=cpu.cycles){
    dmaQO.shift();
    facade.cycles=cpu.cycles;
    apu.catchUp(cpu.cycles);
    const v=(byteFeed=(byteFeed*1664525+1013904223)>>>0)&0xff;
    const o=odmc.dmaComplete(v);
    apu.dmc.dmaComplete(v);
  }
  while(dmaQM.length&&dmaQM[0]<=facade.cycles) dmaQM.shift(); // ours is mirrored 1:1
}
const APUS=new Set([0x4015,0x4017,0x4000,0x4001,0x4002,0x4003,0x4004,0x4006,0x4007,
  0x4008,0x4009,0x400a,0x400b,0x400c,0x400d,0x400e,0x400f,0x4010,0x4011,0x4012,0x4013]);
function op(now){
  const addr=rnd()%0x20;
  const a=0x4000+addr;
  if(!APUS.has(a)) return;
  const v=rnd()&0xff;
  facade.cycles=cpu.cycles=now;
  
  if(a===0x4015&&rnd()&1){
    cpu.dataBus=v; facade.dataBus=v;
    const ro=opapu.readReg(0x4015);
    const rm=apu.readReg(0x4015);
    if(ro!==rm&&mism.length<10) mism.push(`c=${now} $4015 O=${ro.toString(16)} M=${rm.toString(16)}`);
  } else {
    cpu.dataBus=v; facade.dataBus=v;
    opapu.writeReg(a,v);
    apu.writeReg(a,v);
  }
  engineStep();
}
let last=0;
while(cpu.cycles<TOTAL){
  last=cpu.cycles+(rnd()%50);
  cpu.cycles=last;
  opapu.catchUp(last);
  engineStep();
  if((rnd()&3)!==0) continue;
  op(cpu.cycles);
  if((rnd()&7)===0) op(cpu.cycles); // back-to-back same/near cycle
}
// final sync + snapshots
cpu.cycles+=1;
opapu.catchUp(cpu.cycles);
facade.cycles=cpu.cycles; apu.catchUp(cpu.cycles);
engineStep(); facade.cycles=cpu.cycles; apu.catchUp(cpu.cycles);
function snap(o,extra){ return JSON.stringify(extra); }
const so={st:opapu._readStatus(0x4015),fc:opapu.frameCycleCounter,fs:opapu.frameStep,
  cs:opapu.countSequence,fa:opapu.frameIrqActive,fp:opapu.frameIrqClearPending,fd:opapu.frameIrqClearDelay,
  lc:[opapu.square1.lengthCounter,opapu.square2.lengthCounter,opapu.triangle.lengthCounter,opapu.noise.lengthCounter],
  le:[opapu.square1.lengthCounterEnable,opapu.square2.lengthCounterEnable,opapu.triangle.lengthCounterEnable,opapu.noise.lengthCounterEnable],
  en:[opapu.square1.isEnabled,opapu.square2.isEnabled,opapu.triangle.isEnabled,opapu.noise.isEnabled],
  dmc:{irq:odmc.irqFlag,br:odmc.bytesRemaining,ca:odmc.currentAddress,be:odmc.bufferEmpty,
    t:odmc.timer,p:odmc.period,sd:odmc.startDelay,dd:odmc.disableDelay,loop:odmc.loop,ie:odmc.irqEnabled,
    br2:odmc.bitsRemaining,sil:odmc.silence,ol:odmc.outputLevel,lf:odmc.lastFetchCycle}};
const sm={st:apu._readStatus(),fc:apu.frameCycleCounter,fs:apu.frameStep,
  cs:apu.countSequence,fa:apu.frameIrqActive,fp:apu.frameIrqClearPending,fd:apu.frameIrqClearDelay,
  lc:[apu.square1.lengthCounter,apu.square2.lengthCounter,apu.triangle.lengthCounter,apu.noise.lengthCounter],
  le:[apu.square1.lengthCounterEnable,apu.square2.lengthCounterEnable,apu.triangle.lengthCounterEnable,apu.noise.lengthCounterEnable],
  en:[apu.square1.isEnabled,apu.square2.isEnabled,apu.triangle.isEnabled,apu.noise.isEnabled],
  dmc:{irq:apu.dmc.irqFlag,br:apu.dmc.bytesRemaining,ca:apu.dmc.currentAddress,be:apu.dmc.bufferEmpty,
    t:apu.dmc.timer,p:apu.dmc.period,sd:apu.dmc.startDelay,dd:apu.dmc.disableDelay,loop:apu.dmc.loop,ie:apu.dmc.irqEnabled,
    br2:apu.dmc.bitsRemaining,sil:apu.dmc.silence,ol:apu.dmc.outputLevel,lf:apu.dmc.lastFetchCycle}};
// normalize event logs: drop duplicate consecutive same-cycle same-line snapshots
let di=-1;
for(let i=0;i<Math.min(logO.length,logM.length);i++){ if(String(logO[i])!==String(logM[i])){di=i;break;} }
const eq=JSON.stringify(so)===JSON.stringify(sm)&&di===-1&&logO.length===logM.length&&mism.length===0;
console.log("cycles:",cpu.cycles,"irq O/M:",logO.length,logM.length,"$4015 mism:",mism.length);
if(di>=0) console.log("log diverge@",di,logO.slice(Math.max(0,di-2),di+3).join(" | "),"||",logM.slice(Math.max(0,di-2),di+3).join(" | "));
if(mism.length) console.log(mism.slice(0,6));
if(!eq){ console.log("O:",JSON.stringify(so)); console.log("M:",JSON.stringify(sm)); }
console.log(eq?"FUZZ PASS":"FUZZ FAIL");
