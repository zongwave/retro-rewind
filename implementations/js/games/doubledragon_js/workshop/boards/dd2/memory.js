"use strict";
/* 2A03 bus + DMA + interrupt wiring for the DD2 board — mirrors the golden
 * oracle (jsnes v3) CPU-class bus semantics cycle-for-cycle:
 *  - cycles++ before the data movement of every access; apu catch-up guard
 *    after the increment; ppu sync only for observable ranges.
 *  - $4015 reads don't drive the external data bus; $4016/17 OR the
 *    controller bits with open bus; APU $4000-$4017 write dispatch.
 *  - RDY-halt DMA: halt/dummy/alignment cycles, get-cycle (even) DMA reads,
 *    put-cycle OAM writes to $2004, DMC register conflicts (_dmaFetch),
 *    aborted-DMC vanishing on write cycles.
 *  - two-generation NMI/IRQ sampling at every cycle end.
 *  - $4016 OUT0 output latch update at APU clock edges (strobe phase).
 * The cpu core (core/cpu/mos6502.js) calls bus.read/bus.write for every
 * 6502 bus cycle; the machine owns instruction-level interrupt injection.
 */
const IRQ_SOURCE_MAPPER = 1;
const IRQ_SOURCE_FRAME = 2;
const IRQ_SOURCE_DMC = 4;

class Controller {
  constructor(){ this.state=new Array(8).fill(0x40); } // 0x40 released / 0x41 pressed
  setBits(bits){ for(let i=0;i<8;i++) this.state[i]=(bits>>i)&1?0x41:0x40; }
}

class Bus {
  constructor(){
    this.mem=new Uint8Array(0x10000);
    this.ramPowerOn();
    this.cycles=0; this.dataBus=0;
    this.cpu=null; this.ppu=null; this.apu=null; this.mmc3=null; // wired by machine
    // interrupt lines
    this.irqFlags=0;
    this.needNmi=false; this.nmiLine=false; this.prevNeedNmi=false;
    this.runIrq=false; this.prevRunIrq=false;
    this.resetPending=false;
    // DMA unit state
    this.dmaNeedHalt=false; this.dmcDmaRunning=false; this.dmcDmaAbort=false;
    this.codeConst=null;   // Int16Array(phys)->code byte | -1，由 machine.enableCompiled() 装上
    this.dmcNeedDummy=false; this.oamDmaRunning=false; this.oamDmaPage=0;
    this.abortedDmaCycle=-1; this.lastDmaEndCycle=-1; this._lastDmaReadAddr=0;
    // controllers
    this.controllers=[null,new Controller(),new Controller()];
    this.joy1StrobeState=0; this.joy2StrobeState=0;
    this.joypadLastWrite=0; this.joypadLastWriteCycle=-2; this.joypadOutputBit0=0;
  }
  attach(cpu){ this.cpu=cpu; }
  ramPowerOn(){
    this.mem.fill(0xff,0,0x2000);
    for(let p=0;p<4;p++){
      const j=p*0x800;
      this.mem[j+0x008]=0xf7; this.mem[j+0x009]=0xef;
      this.mem[j+0x00a]=0xdf; this.mem[j+0x00f]=0xbf;
    }
  }
  // ------------------------------------------------------------------ bus
  // constVal：编译产物(游戏已编译成 JS)用的"指令流常量替换"通道。
  // 6502 取指周期（操作数助读周期、隐含指令的尾随 PC 助读）在总线上是真的发生
  // 一次读——周期数、APU/PPU 推进、数据总线电平都得照旧；但字节值不再从内存镜像取，
  // 而是由编译期已知的常量（JS 里的字面量/常量表）提供。这样"代码被抹成 0xFF"
  // 也照样逐帧复现：驱动执行的只有生成的 JS，内存里那片 PRG 不再是程序。
  // 未提供 constVal 时行为与旧实现逐字节一致（对拍基线不受影响）。
  read(addr,constVal){
    if(this.dmaNeedHalt) this._runDma(addr);
    this.cycles++;
    if(this.cycles>=this.apu.nextEventCycle) this.apu.catchUp(this.cycles);
    let value;
    if(addr<0x2000){
      value=this.dataBus=this.mem[addr&0x7ff];
    } else if(addr>=0x8000){
      if(constVal!==undefined) value=this.dataBus=constVal&0xFF;
      else{
        // MMC3 copies PRG banks into mem, so reads don't reach the mapper.
        let v=this.mem[addr];
        if(this.codeConst){
          // 与 reloadPrg 的拷贝语义一致：槽位值按 %n8 回绕（MMC3 寄存器 6bit，
          // 允许写入 >n8 的槽位值），否则抹零补偿会指错物理块、读出 0xFF。
          const n8=this.mmc3.mm.prg8k.length;
          const cc=this.codeConst[(this.mmc3.prg[(addr-0x8000)>>13]%n8)*0x2000+(addr&0x1FFF)];
          if(cc>=0) v=cc; }
        value=this.dataBus=v;
      }
    } else if(addr===0x4015){
      // Internal to the 2A03: doesn't update the external data bus.
      value=this._regLoad(addr);
    } else {
      if(addr<0x8000&&(addr<0x4000||addr>=0x4020||addr===0x4017)) this._syncPpu(addr);
      value=this._dispatchLoad(addr);
      this.dataBus=value;
    }
    this._endCycle();
    return value;
  }
  write(addr,value){
    if(this.abortedDmaCycle===this.cycles+1&&this.dmcDmaAbort){
      // A pending 1-cycle aborted DMC DMA lands on a write: it vanishes.
      this.dmcDmaRunning=false; this.dmcDmaAbort=false;
      this.dmaNeedHalt=this.oamDmaRunning;
    }
    this.cycles++;
    if(this.cycles>=this.apu.nextEventCycle) this.apu.catchUp(this.cycles);
    this.dataBus=value;
    if(addr<0x2000){
      this.mem[addr&0x7ff]=value;
    } else {
      if(addr<0x4000||addr>=0x4020) this._syncPpu(addr);
      this._dispatchWrite(addr,value);
    }
    this._endCycle();
  }
  _syncPpu(addr){
    const ppu=this.ppu;
    ppu.catchUp();
    if(addr<0x4000){
      // A PPU register access can change the PPU's upcoming events.
      ppu.nextEventDot=0;
    }
  }
  _dispatchLoad(addr){
    addr&=0xffff;
    if(addr>0x4017){
      if(addr<0x6000) return this.dataBus;   // expansion area: open bus
      return this.mem[addr];                 // cart RAM (ROM handled earlier)
    }
    if(addr>=0x2000) return this._regLoad(addr);
    return this.mem[addr&0x7ff];
  }
  _dispatchWrite(addr,value){
    if(addr>=0x8000){ this.mmc3.write(addr,value); return; }
    if(addr>=0x6000){ this.mem[addr]=value; return; }   // cart SRAM
    if(addr>0x4017){ this.mem[addr]=value; return; }    // expansion area
    if(addr>0x2007&&addr<0x4000){ this._regWrite(0x2000+(addr&7),value); return; }
    this._regWrite(addr,value);
  }
  _regLoad(addr){
    if(addr<0x4000){
      const ppu=this.ppu;
      switch(addr&7){
        case 0x0: case 0x1: case 0x3: case 0x5: case 0x6:
          return ppu.openBus;              // write-only registers: open-bus latch
        case 0x2: return ppu.readStatus();
        case 0x4: return ppu.readOamData();
        case 0x7: return ppu.readData();
      }
    }
    switch(addr){
      case 0x4015: return this.apu.readReg(0x4015);
      case 0x4016: return (this._joyRead(1)&0x1f)|(this.dataBus&0xe0);
      case 0x4017: return (this._joyRead(2)&0x1f)|(this.dataBus&0xe0);
      default: return this.dataBus;        // APU registers are write-only
    }
  }
  _regWrite(addr,value){
    if(addr>=0x2000&&addr<=0x3fff){
      this.ppu.openBus=value; this.ppu.openBusFrames=36;
    }
    switch(addr){
      case 0x2000: this.ppu.updateCtrl1(value); return;
      case 0x2001: this.ppu.updateCtrl2(value); return;
      case 0x2003: this.ppu.writeOamAddr(value); return;
      case 0x2004: this.ppu.writeOamData(value); return;
      case 0x2005: this.ppu.writeScroll(value); return;
      case 0x2006: this.ppu.writeAddr(value); return;
      case 0x2007: this.ppu.writeData(value); return;
      case 0x4014: this.startOamDma(value); return;
      case 0x4016: this._joyWrite(value); return;
      default:
        if(addr>=0x4000&&addr<=0x4017) this.apu.writeReg(addr,value);
    }
  }
  // ------------------------------------------------------------- joypads
  // OUT0 is an APU-clock-latched pin: a write on a "get" cycle reaches the
  // pin at the end of that cycle; a write on a "put" cycle waits for the
  // next edge (and may be overwritten before then). Strobing happens on the
  // 1->0 transition of OUT0.
  _joyWrite(value){
    const cycle=this.cycles;
    if(cycle-this.joypadLastWriteCycle>1){
      const prevBit=this.joypadLastWrite&1;
      if(prevBit!==this.joypadOutputBit0){
        if(this.joypadOutputBit0===1&&prevBit===0){ this.joy1StrobeState=0; this.joy2StrobeState=0; }
        this.joypadOutputBit0=prevBit;
      }
    }
    this.joypadLastWrite=value; this.joypadLastWriteCycle=cycle;
    if(!this.apu._isPutCycle()){
      const newBit=value&1;
      if(this.joypadOutputBit0===1&&newBit===0){ this.joy1StrobeState=0; this.joy2StrobeState=0; }
      this.joypadOutputBit0=newBit;
    }
  }
  _syncJoypadOutput(){
    const newBit=this.joypadLastWrite&1;
    if(newBit!==this.joypadOutputBit0){
      if(this.joypadOutputBit0===1&&newBit===0){ this.joy1StrobeState=0; this.joy2StrobeState=0; }
      this.joypadOutputBit0=newBit;
    }
  }
  _joyRead(who){
    this._syncJoypadOutput();
    const c=this.controllers[who];
    if(this.joypadOutputBit0) return c.state[0];  // held in shift: always bit A
    const strobe=who===1?this.joy1StrobeState:this.joy2StrobeState;
    let ret=strobe<8?c.state[strobe]:1;           // past the 8th bit: line floats high
    if(strobe<8){
      if(who===1) this.joy1StrobeState++; else this.joy2StrobeState++;
    }
    return ret;
  }
  setButtons(who,bits){ this.controllers[who].setBits(bits); }
  // -------------------------------------------------------- irq/nmi lines
  requestMapperIrq(){ this.irqFlags|=IRQ_SOURCE_MAPPER; }
  clearMapperIrq(){ this.irqFlags&=~IRQ_SOURCE_MAPPER; }
  setIrqSource(src,active){
    if(active) this.irqFlags|=src; else this.irqFlags&=~src;
  }
  requestReset(){ this.resetPending=true; }
  // Second half of every cycle: deposit 3 dots in the PPU and sample the
  // interrupt lines (two generations, per real 6502 behavior).
  _endCycle(){
    const ppu=this.ppu;
    ppu.dotTarget+=3;
    let nmi;
    if(ppu.dotTarget>ppu.nextEventDot){
      ppu.runCycleExact();
      nmi=ppu.nmiAtPoll;
    } else {
      nmi=ppu.nmiOutput;
    }
    this.prevNeedNmi=this.needNmi;
    if(nmi&&!this.nmiLine) this.needNmi=true;
    this.nmiLine=nmi;
    this.prevRunIrq=this.runIrq;
    this.runIrq=this.irqFlags!==0&&this.cpu.i===0;
  }
  // ------------------------------------------------------------------ DMA
  startDmcDma(){ this.dmcDmaRunning=true; this.dmcNeedDummy=true; this.dmaNeedHalt=true; }
  stopDmcDma(){
    if(!this.dmcDmaRunning) return;
    if(this.dmaNeedHalt&&!this.oamDmaRunning){
      this.dmcDmaRunning=false; this.dmcNeedDummy=false; this.dmaNeedHalt=false;
    } else {
      this.dmcDmaAbort=true;
    }
  }
  startAbortedDmcDma(){
    if(this.dmcDmaRunning) return;
    this.dmcDmaRunning=true; this.dmcDmaAbort=true;
    this.dmaNeedHalt=true; this.abortedDmaCycle=this.cycles+1;
  }
  startOamDma(page){ this.oamDmaRunning=true; this.oamDmaPage=page; this.dmaNeedHalt=true; }

  _haltedRead(addr,skipRead){
    this.cycles++;
    if(this.cycles>=this.apu.nextEventCycle) this.apu.catchUp(this.cycles);
    if(!skipRead) this._dmaBusRead(addr);
    this._endCycle();
  }
  _dmaBusRead(addr){
    let value;
    if(addr<0x2000){
      value=this.mem[addr&0x7ff];
    } else {
      if(addr<0x8000&&(addr<0x4000||addr>=0x4020||addr===0x4017)) this._syncPpu(addr);
      value=this._dispatchLoad(addr);
      if(addr===0x4015) return value; // internal: doesn't drive the bus
    }
    this.dataBus=value;
    return value;
  }
  // DMA's own fetch. If the halted CPU was reading $4000-$401F, the readable
  // registers are enabled and alias on the low 5 bits (nesdev "DMA register
  // conflicts").
  _dmaFetch(addr,haltedAddr){
    this.cycles++;
    if(this.cycles>=this.apu.nextEventCycle) this.apu.catchUp(this.cycles);
    let value;
    if((haltedAddr&0xffe0)!==0x4000){
      if(addr>=0x4000&&addr<=0x401f){
        value=this.dataBus;                    // registers disabled: nothing drives the bus
      } else {
        value=this._dmaBusRead(addr);
      }
      this._lastDmaReadAddr=addr;
    } else {
      const internal=0x4000|(addr&0x1f);
      if(internal===0x4015){
        const status=this.apu.readReg(0x4015);
        const external=addr===internal?this.dataBus:this._dmaBusRead(addr);
        value=(status&0xdf)|(external&0x20);
      } else if(internal===0x4016||internal===0x4017){
        let port;
        if(this._lastDmaReadAddr===internal){
          port=this.dataBus;  // /OE stays low across back-to-back reads: no extra clock
        } else {
          port=this._regLoad(internal);
        }
        const external=addr===internal?this.dataBus:this._dmaBusRead(addr);
        value=this.dataBus=(external&0xe0)|(port&0x1f);
      } else {
        value=this._dmaBusRead(addr);
      }
      this._lastDmaReadAddr=internal;
    }
    this._endCycle();
    return value;
  }
  _dmaWrite(addr,value){
    this.cycles++;
    if(this.cycles>=this.apu.nextEventCycle) this.apu.catchUp(this.cycles);
    this.dataBus=value;
    this._syncPpu(addr);
    this._dispatchWrite(addr,value);
    this._endCycle();
  }
  _runDma(addr){
    this._runDmaCycles(addr);
    this.lastDmaEndCycle=this.cycles;
  }
  _runDmaCycles(addr){
    this.dmaNeedHalt=false;
    this._lastDmaReadAddr=addr;
    const isController=addr===0x4016||addr===0x4017;
    // NES controllers clock on the first of back-to-back /OE reads only.
    const skipRepeatReads=isController;
    let skipFirstRead=false;
    if(this.dmcDmaRunning&&isController){
      const dmcAddr=this.apu.dmc.currentAddress;
      if((dmcAddr&0x1f)===(addr&0x1f)) skipFirstRead=true;
    }
    // Halt cycle: the CPU's pending read repeats, result discarded.
    this._haltedRead(addr,skipFirstRead||(this.dmcDmaAbort&&isController));
    if(this.dmcDmaAbort){
      this.dmcDmaRunning=false; this.dmcDmaAbort=false; this.dmcNeedDummy=false;
      if(!this.oamDmaRunning) return;
    }
    let oamCount=0,oamAddr=0,oamValue=0;
    while(this.dmcDmaRunning||this.oamDmaRunning){
      // The upcoming cycle is cycles+1; DMA reads live on even ("get") cycles.
      const getCycle=((this.cycles+1)&1)===0;
      let dmcReady=this.dmcDmaRunning&&!this.dmaNeedHalt&&!this.dmcNeedDummy;
      if(this.dmcDmaAbort){
        this.dmcDmaRunning=false; this.dmcDmaAbort=false;
        this.dmcNeedDummy=false; this.dmaNeedHalt=false; dmcReady=false;
      } else if(this.dmaNeedHalt){
        this.dmaNeedHalt=false;
      } else if(this.dmcNeedDummy){
        this.dmcNeedDummy=false;
      }
      if(getCycle){
        if(dmcReady){
          const dmc=this.apu.dmc;
          const v=this._dmaFetch(dmc.currentAddress,addr);
          this.dmcDmaRunning=false; this.dmcDmaAbort=false;
          dmc.dmaComplete(v);
        } else if(this.oamDmaRunning&&(oamCount&1)===0){
          oamValue=this._dmaFetch((this.oamDmaPage<<8)|oamAddr,addr);
          oamAddr=(oamAddr+1)&0xff; oamCount++;
        } else {
          this._haltedRead(addr,skipRepeatReads);
        }
      } else {
        if(this.oamDmaRunning&&(oamCount&1)===1){
          this._dmaWrite(0x2004,oamValue);
          oamCount++;
          if(oamCount===512) this.oamDmaRunning=false;
        } else {
          this._haltedRead(addr,skipRepeatReads); // alignment cycle
        }
      }
    }
  }
}
module.exports={Bus,IRQ_SOURCE_MAPPER,IRQ_SOURCE_FRAME,IRQ_SOURCE_DMC};
