"use strict";
/* Gate 1: MOS 6502 core vs Klaus Dormann's official NMOS functional test ROM.
 * Protocol: success = PC self-loop at $3469; failure = PC stuck at any other
 * self-trap address collected from the official .lst listing. */
const fs=require("fs"),path=require("path");
const {Cpu}=require("../core/cpu/mos6502.js");
const bin=fs.readFileSync(path.join(__dirname,"6502_functional_test.bin"));
if(bin.length!==65536) throw new Error("unexpected bin size "+bin.length);

// collect trap loop addresses from the listing
const lst=fs.readFileSync(path.join(__dirname,"6502_functional_test.lst"),"utf8");
const loops=new Map(); let succ=null;
for(const line of lst.split("\n")){
  const m=line.match(/^([0-9a-f]{4}) : [0-9a-f]{2,6}\s+>\s+(jmp|bpl|bmi|bvc|bvs|bcc|bcs|bne|beq)\s+\*/);
  if(m){ const a=parseInt(m[1],16); loops.set(a,line.trim().slice(-40)); if(a===0x3469)succ=a; }
}
if(succ!==0x3469) throw new Error("success loop $3469 not found in lst");

const mem=new Uint8Array(65536); mem.set(bin);
const bus={ read:a=>mem[a], write:(a,v)=>{mem[a]=v;} };
const cpu=new Cpu(bus);
cpu.sp=0xFD; cpu.pc=0x0400;   // program start per listing ("Program start address is at $0400")

const LIMIT=400e6; let last=0, stall=0, prev=0;
while(cpu.cycles<LIMIT){
  cpu.step();
  const stuck=(cpu.pc===prev); prev=cpu.pc;
  if(cpu.crashed){ console.log("FAIL: KIL (JAM) at pc=$"+(cpu.pc-1).toString(16)); process.exit(1); }
  if(cpu.pc===0x3469&&stuck){ console.log("PASS: 6502 functional test complete. cycles="+cpu.cycles+" accesses="+cpu.accesses); process.exit(0); }
  if(loops.has(cpu.pc)&&cpu.pc!==0x3469&&stuck){
    console.log("FAIL at $"+cpu.pc.toString(16)+"  ("+loops.get(cpu.pc)+")");
    console.log(" A=$"+cpu.a.toString(16)+" X=$"+cpu.x.toString(16)+" Y=$"+cpu.y.toString(16)+" S=$"+cpu.sp.toString(16)+" P=$"+cpu.status.toString(16)+" cycles="+cpu.cycles);
    process.exit(1);
  }
  if(cpu.pc===last){ if(++stall>200){ console.log("FAIL: PC stalled at $"+cpu.pc.toString(16)); process.exit(1);} } else { stall=0; last=cpu.pc; }
}
console.log("FAIL: timeout after "+cpu.cycles+" cycles, pc=$"+cpu.pc.toString(16));
process.exit(1);
