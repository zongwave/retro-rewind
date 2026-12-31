"use strict";
/* Cross-check boards/dd2/apu.js against the golden oracle (jsnes v3) while
 * the real ROM boots: every $4000-$4017 bus access, dmaComplete, and IRQ
 * line transition is mirrored into our Apu and compared.
 * Usage: node tools/apu_xcheck.js [frames] */
const fs=require("fs");
const path=require("path");
function loadJsnes(){
  // Plain require() returns an empty object for this UMD bundle on this
  // host; evaluate it with an explicit module/export sink instead.
  const src=fs.readFileSync("/home/ft/wzong/workspace/src/_tools/headless/node_modules/jsnes/dist/jsnes.js","utf8");
  const mod={exports:{}};
  new Function("module","exports","globalThis",src)(mod,mod.exports,globalThis);
  if(typeof mod.exports.NES!=="function") throw new Error("jsnes load failed");
  return mod.exports;
}
const jsnes=loadJsnes();
const {Apu}=require("../boards/dd2/apu.js");
const N=parseInt(process.argv[2]||"300",10);
const romPath=require("./rom_image.js").readRom(process.argv.slice(2)); // gen 重建(默认) / --rom 文件(开发期显式)

const nes=new jsnes.NES({emulateSound:false});
nes.loadROM(romPath.toString("binary"));
const cpu=nes.cpu, mmap=nes.mmap, dmc=nes.papu.dmc;

const logO=[], logM=[], mism=[];
const facade={
  cycles:0, dataBus:0, _ap:null,
  get evCycle(){ return this._ap&&this._ap._curClock>=0?this._ap._curClock:this.cycles; },
  setIrqSource(src,active){ logM.push([this.evCycle,src,active]); },
  startDmcDma(){ logM.push([this.evCycle,"start"]); },
  stopDmcDma(){ logM.push([this.evCycle,"stop"]); },
  startAbortedDmcDma(){ logM.push([this.evCycle,"startAbort"]); },
};
const apu=new Apu(facade); facade._ap=apu;
logM.length=0; // drop our ctor's cycle-0 events (oracle ctor predates its hook)
let ops=0; let lastW4017=-1;
function isApu(a){ return (a>=0x4000&&a<=0x4013)||a===0x4015||a===0x4017; }
// mirror points: mmap.load/write (normal + DMA halted accesses), dmaComplete.
const oLoad=mmap.load.bind(mmap);
mmap.load=function(addr){
  const v=oLoad(addr);
  if(isApu(addr)){
    facade.cycles=cpu.cycles; facade.dataBus=cpu.dataBus; ops++;
    if(addr===0x4015){
      const vM=apu.readReg(0x4015);
      if(vM!==v&&mism.length<10) mism.push(`c=${cpu.cycles} $4015 read O=${v.toString(16)} M=${vM.toString(16)}`);
    } // reads of $4010/$4011 return open bus, not the APU: nothing to mirror
  }
  return v;
};
const oWrite=mmap.write.bind(mmap);
mmap.write=function(addr,v){
  oWrite(addr,v);
  if(isApu(addr)){
    facade.cycles=cpu.cycles; facade.dataBus=cpu.dataBus; ops++;
    if(addr===0x4017&&v!==lastW4017){lastW4017=v;console.log(`  c=${cpu.cycles} w$4017=${v.toString(16)}`);}
    apu.writeReg(addr,v);
  }
};
const oDma=dmc.dmaComplete.bind(dmc);
dmc.dmaComplete=function(v){
  facade.cycles=cpu.cycles; facade.dataBus=cpu.dataBus;
  apu.catchUp(cpu.cycles);
  const r=oDma(v);
  apu.dmc.dmaComplete(v);
  return r;
};
const oIrq=cpu.setIrqSource.bind(cpu);
cpu.setIrqSource=function(src,active){ logO.push([cpu.cycles,src,active]); oIrq(src,active); };
const MNAME={startDmcDma:"start",stopDmcDma:"stop",startAbortedDmcDma:"startAbort"};
["startDmcDma","stopDmcDma","startAbortedDmcDma"].forEach(m=>{
  const o=cpu[m].bind(cpu);
  cpu[m]=function(){ logO.push([cpu.cycles,MNAME[m]]); return o(); };
});

for(let f=0;f<N;f++){ nes.frame(); if((f&63)===0)process.stderr.write("."); }
process.stderr.write("\n");
// sync both to the final cycle before comparing anything
nes.papu.catchUp(cpu.cycles);
facade.cycles=cpu.cycles; facade.dataBus=cpu.dataBus;
apu.catchUp(cpu.cycles);
// compare state snapshots + logs
let diverge=0;
const cmp=(a,b)=>a.length!==b.length?"len "+a.length+"/"+b.length:a.findIndex((e,i)=>String(e)!==String(b[i]));
let li=-1;
for(let i=0;i<Math.min(logO.length,logM.length);i++){ if(String(logO[i])!==String(logM[i])){ li=i; break; } }
if(li>=0||logO.length!==logM.length){ diverge++;
  const k=li>=0?li:Math.min(logO.length,logM.length);
  console.log("log diverge at",k,"O:",logO.slice(Math.max(0,k-2),k+3).join(" | "),"M:",logM.slice(Math.max(0,k-2),k+3).join(" | ")); }
// (already synced above)
const sO={status:nes.papu._readStatus(0x4015),frame:nes.papu.frameCycleCounter,
  steps:nes.papu.frameStep,seq:nes.papu.countSequence,irqA:nes.papu.frameIrqActive,
  lc:[nes.papu.square1.lengthCounter,nes.papu.square2.lengthCounter,
      nes.papu.triangle.lengthCounter,nes.papu.noise.lengthCounter],
  dmc:{br:dmc.bytesRemaining,ca:dmc.currentAddress,be:dmc.bufferEmpty,
       t:dmc.timer,p:dmc.period,sd:dmc.startDelay,dd:dmc.disableDelay,irq:dmc.irqFlag},
  last:nes.papu.lastCycle};
const facade2Save=facade.dataBus;
const sM={status:apu._readStatus(),frame:apu.frameCycleCounter,
  steps:apu.frameStep,seq:apu.countSequence,irqA:apu.frameIrqActive,
  lc:[apu.square1.lengthCounter,apu.square2.lengthCounter,
      apu.triangle.lengthCounter,apu.noise.lengthCounter],
  dmc:{br:apu.dmc.bytesRemaining,ca:apu.dmc.currentAddress,be:apu.dmc.bufferEmpty,
       t:apu.dmc.timer,p:apu.dmc.period,sd:apu.dmc.startDelay,dd:apu.dmc.disableDelay,irq:apu.dmc.irqFlag},
  last:apu.lastCycle};
console.log("frames:",N,"mirrored ops:",ops,"irq/dma events O/M:",logO.length,logM.length);
console.log("oracle final:",JSON.stringify(sO));
console.log("ours   final:",JSON.stringify(sM));
if(mism.length){ diverge++; console.log("$4015 mismatches:",mism.slice(0,10)); }
const same=JSON.stringify(sO)===JSON.stringify(sM)&&li===-1&&mism.length===0;
console.log(same&&diverge===0?"XCHECK PASS":"XCHECK FAIL");
/* 12-31 判据修正：旧版只打印 XCHECK FAIL、进程仍退 0 ⇒ 按 rc 判的闸门全是假绿。*/
process.exitCode=(same&&diverge===0)?0:1;

