"use strict";
/* DD2 machine: bus + PPU + MMC3 + APU + 6502 assembled with the oracle's
 * (jsnes v3) wiring:
 *  - iNES parse for mapper 4 (PRG 8k / CHR 1k tables like load8kRomBank /
 *    loadCHRROM lay them out); initial mirroring follows the oracle's
 *    header rule (bit0=0 -> horizontal, 1 -> vertical).
 *  - boot = mapper.loadROM() (banks + CHR + RESET request) then setMirroring,
 *    then the reset sequence runs as the first instruction.
 *  - frame loop: while(!ppu.frameEnded) cpu.step(); frameEnded=false after.
 *  - interrupt injection lives with the machine (two-generation sampling):
 *      onEnd: prevNeedNmi/prevRunIrq -> pending interrupt next step()
 *      hijackNmi: NMI steals any vector once pushes happened (consumes
 *        bus.needNmi); releaseIrq drops the one-shot mapper IRQ bit;
 *      onTakenBranch: "branch swallows a fresh IRQ" quirk;
 *      postInterrupt: sequence clears the prev-generation signals.
 */
const {Bus}=require("./memory.js");
const {Ppu,MIRROR}=require("./video.js");
const {Mmc3}=require("./mmc3.js");
const {Apu}=require("./apu.js");
const {Cpu}=require("../../core/cpu/mos6502.js");

function parseNes(buf){
  if(buf.length<16||buf[0]!==0x4e||buf[1]!==0x45||buf[2]!==0x53||buf[3]!==0x1a)
    throw new Error("not an iNES file");
  const prg16=buf[4], chr8=buf[5], b6=buf[6];
  const mapper=(b6>>4)|(buf[7]>>4);
  if(mapper!==4) throw new Error("this board models mapper 4 (MMC3), got "+mapper);
  const body=buf.subarray(16);
  const prgBytes=prg16*16384;
  if(body.length<prgBytes) throw new Error("short PRG");
  const prg8k=[];
  for(let i=0;i<prg16*2;i++) prg8k.push(body.subarray(i*8192,(i+1)*8192));
  let chrBytes=chr8*8192;
  if(chrBytes===0) throw new Error("CHR-RAM boards not supported (oracle loads CHR-ROM)");
  if(body.length<prgBytes+chrBytes) throw new Error("short CHR");
  const chr1k=[];
  for(let i=0;i<chrBytes/1024;i++) chr1k.push(body.subarray(prgBytes+i*1024,prgBytes+(i+1)*1024));
  return {prg8k,chr1k,mapper,mirrorBit:b6&1,fourScreen:!!(b6&8)};
}

class Machine {
  constructor(romBuf){
    const rom=parseNes(romBuf);
    this.romInfo=rom;
    this.bus=new Bus();
    this.machStub={mmap:null};
    this.ppu=new Ppu(this.machStub);
    this.mmc3=new Mmc3({prg8k:rom.prg8k,chr1k:rom.chr1k,cpuMem:this.bus.mem,ppu:this.ppu});
    this.machStub.mmap=this.mmc3;       // ppu reads mmap.irqClockDot/clockIrqCounter
    this.mmc3.mm.cpu=this.bus;          // mapper IRQ line into bus.irqFlags
    this.apu=new Apu(this.bus);         // bus is the CPU-side facade for the APU
    this.bus.ppu=this.ppu; this.bus.apu=this.apu; this.bus.mmc3=this.mmc3;
    this.cpu=new Cpu(this.bus);
    this.bus.attach(this.cpu);
    // machine-owned interrupt wiring
    const bus=this.bus, cpu=this.cpu;
    cpu.onEnd=()=>{ if(!cpu.postInterrupt&&(bus.prevNeedNmi||bus.prevRunIrq)) cpu.pendingIrq=true; };
    cpu.onTakenBranch=()=>{ if(bus.runIrq&&!bus.prevRunIrq) bus.runIrq=false; };
    cpu.hijackNmi=()=>{ if(bus.needNmi){ bus.needNmi=false; return true; } return false; };
    cpu.releaseIrq=()=>bus.clearMapperIrq();
    // boot: mapper.loadROM() equivalents (banks/CHR done by Mmc3 ctor) + reset
    this.ppu.setMirroring(rom.mirrorBit?MIRROR.VERTICAL:MIRROR.HORIZONTAL);
    cpu.resetPending=true;
  }
  // Enable the translated-block fast path from translated/blocks.json
  // (keyed by physical PRG offset). Dispatch is by current bank mapping.
  enableTranslated(blocksPath,opts){
    const blocks=JSON.parse(require("fs").readFileSync(blocksPath,"utf8"));
    if(opts&&opts.rendered){
      // Replace the opcode-array blocks with the generated transliterated JS
      // functions (translated/js/banks.gen.js); byte-identical semantics,
      // machine_xcheck proves it against the oracle.
      const fns=require(opts.rendered);
      for(const k in blocks) if(typeof fns[k]==="function") blocks[k]=fns[k];
    }
    this.cpu.blocks=blocks;
    const mmc3=this.mmc3;
    this.cpu.physOf=(a)=>{ if(a<0x8000) return -1;
      return mmc3.prg[(a-0x8000)>>13]*0x2000+(a&0x1FFF); };
    this.cpu.blockStop=()=>this.ppu.frameEnded;
  }
  // 打开编译产物：游戏逻辑改由 tools/compile_prg.js 生成的 JS 驱动。
  // 关键动作是把这台机器的 PRG **代码字节从内存里抹掉**（填 0xFF）：
  // 抹完还能与 oracle（另一份完整 ROM 的 jsnes）逐帧一致，才证明执行的真的是 JS。
  // 被当作数据读的字节（跳表/图块/常量表）不在抹除范围内——那是数据，不是程序。
  enableCompiled(genPath,opts){
    const M=typeof genPath==="string"?require(genPath):genPath;
    const cc=!opts||!opts.codeConst?null:(Array.isArray(opts.codeConst)?opts.codeConst:require(opts.codeConst));
    if(opts&&opts.codeConst){
      this.bus.codeConst=Array.isArray(cc)?Int16Array.from(cc):
        new Int16Array(this.romInfo.prg8k.length*8192).fill(-1).map((v,i)=>cc[i]!==undefined?cc[i]:-1);
    }
    let erased=0;
    if(!opts||opts.erase!==false){
      let ranges=opts&&opts.ranges;
      if(!ranges||typeof ranges==="string"){
        const fs=require("fs"), path=require("path");
        ranges=JSON.parse(fs.readFileSync(typeof ranges==="string"?ranges:
          path.join(__dirname,"../../game/gen/dd2.code.ranges.json"),"utf8"));
      }
      const prg8k=this.romInfo.prg8k;
      for(const [s,e] of ranges){ let p=s;
        while(p<e){ const b=p>>13, off=p&0x1FFF, endOff=Math.min(e-(b<<13),8192);
          prg8k[b].fill(0xFF,off,endOff); erased+=endOff-off; p+=endOff-off; } }
    }
    this.erasedCodeBytes=erased;
    this.mmc3.reloadPrg();                       // 当前窗口里的代码也一起变 0xFF
    const mmc3=this.mmc3;
    this.cpu.compiled=M; this.cpu.blocks=null; this.cpu.trInstr=0; this.cpu.intInstr=0;
    if(!this.cpu.physOf) this.cpu.physOf=(a)=>{ if(a<0x8000) return -1;
      return mmc3.prg[(a-0x8000)>>13]*0x2000+(a&0x1FFF); };
    this.cpu.blockStop=()=>this.ppu.frameEnded;
    if(M.__proven){ const pb=new Uint8Array(this.romInfo.prg8k.length*8192);
      for(const [a,b] of M.__proven) pb.fill(1,a,Math.min(b,pb.length));
      this.cpu.compiledProven=pb; this.cpu.wildSeen={}; }
    if(opts && opts.idiom) this.idiomInfo=this.applyIdioms(opts.idiom);
    return {functions:Object.keys(M).length, erased};
  }
  // G2 地道层覆盖：把"按用途命名的例程函数"装到其入口物理地址上，替换机器形状
  // 的编译入口；span 区间标记为 proven（已过 routine_equiv stage-2 闸门才许登记）。
  // 覆盖是纯替换派发入口，未覆盖地址完全走原编译函数——增量、可回退。
  applyIdioms(mods){
    const M=this.cpu.compiled; if(!M) throw new Error("applyIdioms 需要先 enableCompiled");
    const pb=this.cpu.compiledProven; let n=0; const names=[];
    for(const mod of mods){
      for(const rt of mod.routines){
        const fn=mod.functions&&mod.functions[rt.entryPhys];
        if(!fn) throw new Error("idiom 缺少入口函数 phys$"+rt.entryPhys.toString(16));
        // 保存原件供重入回退。M 是 module-cache 共享表：同进程第二次 boot
        // （reset-tape/bot 软锁重启）时 M[entry] 已是首轮装的 shell，无条件覆盖
        // 会把 shell 自己当"原件"存进 mod.gen——该 shell 若首轮 memo 未落，
        // 次轮 memo 即 tainted gen→busy 秒回→护栏空转→pc 冻结活锁
        // (12-05 实锤：墙带 reset@26278 后 f29158)。原件改挂 shell.__idioOrig
        // 随迁：dup-entry（同入口两个 mod）与二次 boot 都从旧 shell 取回真原件。
        const cur=M[rt.entryPhys];
        const orig=(cur&&cur.__idioShell)?cur.__idioOrig:cur;
        if(mod.gen&&orig) mod.gen[rt.entryPhys]=orig;
        if(orig) fn.__idioOrig=orig;
        M[rt.entryPhys]=fn;
        if(pb) for(const [a,b] of rt.spans) pb.fill(1,a,Math.min(b,pb.length));
        names.push(rt.name+"@$"+rt.entryPhys.toString(16)); n++;
      }
    }
    return {routines:n, list:names};
  }
  // 桩命中（wild 入口）上报：fn(pc, phys)。页面用它显示调试信息而非崩溃。
  setWildReporter(fn){ this.cpu.onWild=fn; }
  setButtons(c,bits){ this.bus.setButtons(c,bits); }
  frame(){
    const cpu=this.cpu, ppu=this.ppu;
    if(cpu.crashed) throw new Error("game crashed");
    // The oracle's emulate() runs an instruction AND its trailing interrupt
    // sequence before the frame loop re-checks frameEnded; mirror that by
    // never exiting the loop with an interrupt sequence still pending.
    for(;;){
      cpu.step();
      if(cpu.postInterrupt){ cpu.postInterrupt=false; this.bus.prevNeedNmi=false; this.bus.prevRunIrq=false; }
      if(ppu.frameEnded&&!cpu.pendingNmi&&!cpu.pendingIrq) break;
      if(cpu.crashed) break;
    }
    ppu.frameEnded=false;
    if(cpu.crashed) throw new Error("game crashed (KIL) at pc=$"+cpu.pc.toString(16));
  }
  video(){ return this.ppu.snapshot(); }
}
module.exports={Machine,parseNes};
