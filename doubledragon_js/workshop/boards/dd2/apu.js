"use strict";
/* APU — observable-state-exact model of the oracle's PAPU (jsnes v3).
 * The CPU can observe: $4015 status bits (length counters, frame IRQ flag,
 * DMC IRQ), the frame-IRQ/DMC-IRQ lines into the CPU's irqFlags, the frame
 * counter timing, and above all the cycles that DMC DMA steals from the
 * CPU. Waveform/envelope/sweep/linear-counter output is *not* observable,
 * so it is omitted here (the golden capture runs the oracle with
 * emulateSound:false). Everything below mirrors the oracle's state machine
 * cycle-for-cycle: catch-up event scheduling, deferred $4015 flag clear,
 * $4017 reset phase compensation, DMC start/disable delays, even-cycle DMC
 * timer, implicit DMA abort.
 *
 * cpu facade: {cycles, dataBus, setIrqSource(src,active),
 *              startDmcDma(), stopDmcDma(), startAbortedDmcDma()}
 */
const IRQ_SOURCE_FRAME = 2;
const IRQ_SOURCE_DMC = 4;
// In 4-step mode the IRQ flag is set 1 CPU cycle before the clock event
// (29828 vs 29829), so step 3 is split into two sub-steps.
const FRAME_STEPS_4 = [7457, 14913, 22371, 29828, 29829];
const FRAME_STEPS_5 = [7457, 14913, 22371, 29829, 37281];
const FRAME_PERIOD_4 = 29830;
const FRAME_PERIOD_5 = 37282;
const LENGTH_LOOKUP = [
  0x0a,0xfe,0x14,0x02,0x28,0x04,0x50,0x06,
  0xa0,0x08,0x3c,0x0a,0x0e,0x0c,0x1a,0x0e,
  0x0c,0x10,0x18,0x12,0x30,0x14,0x60,0x16,
  0xc0,0x18,0x48,0x1a,0x10,0x1c,0x20,0x1e];
const DMC_FREQ = [0xd60,0xbe0,0xaa0,0xa00,0x8f0,0x7f0,0x710,0x6b0,
                  0x5f0,0x500,0x470,0x400,0x350,0x2a0,0x240,0x1b0];

class LengthChannel {
  constructor(apu){
    this.apu=apu; this.isEnabled=false;
    this.lengthCounter=0; this.lengthCounterEnable=false;
  }
  setEnabled(v){ this.isEnabled=v; if(!v) this.lengthCounter=0; }
  clockLengthCounter(){
    if(this.lengthCounterEnable && this.lengthCounter>0) this.lengthCounter--;
  }
  getLengthStatus(){ return this.lengthCounter===0||!this.isEnabled?0:1; }
}

class Dmc {
  constructor(apu){
    this.apu=apu;
    this.isEnabled=false;      // $4015 bit4 (audio only; NOT in getLengthStatus)
    this.irqEnabled=false; this.loop=false;
    this.period=428;           // CPU cycles
    this.timer=428;
    this.irqFlag=false;
    // output unit (timing-relevant: buffer reload drives DMA requests)
    this.outputLevel=0; this.shiftRegister=0; this.bitsRemaining=8; this.silence=true;
    // memory reader
    this.sampleAddress=0xc000; this.sampleLength=1;
    this.currentAddress=0xc000; this.bytesRemaining=0;
    this.buffer=0; this.bufferEmpty=true;
    this.startDelay=0; this.disableDelay=0; this.lastFetchCycle=-100;
  }
  clockDelays(){
    if(this.disableDelay!==0 && --this.disableDelay===0){
      this.bytesRemaining=0;
      this.apu.cpu.stopDmcDma();
    }
    if(this.startDelay!==0 && --this.startDelay===0) this._requestDma();
  }
  _clockOutput(){
    if(!this.silence){
      if((this.shiftRegister&1)!==0){ if(this.outputLevel<=125) this.outputLevel+=2; }
      else { if(this.outputLevel>=2) this.outputLevel-=2; }
    }
    this.shiftRegister>>=1;
    if(--this.bitsRemaining===0){
      this.bitsRemaining=8;
      if(this.bufferEmpty){ this.silence=true; }
      else{
        this.silence=false; this.shiftRegister=this.buffer; this.bufferEmpty=true;
        this._requestDma();
      }
    }
  }
  _requestDma(){
    if(!this.bufferEmpty || this.startDelay!==0) return;
    const cpu=this.apu.cpu;
    if(this.bytesRemaining>0){
      cpu.startDmcDma();
    } else if(cpu.cycles-this.lastFetchCycle<=2){
      // Implicit abort: a reload DMA that starts right after the last byte
      // is aborted a couple of cycles in, but still halts the CPU (unless
      // the halt cycle would be a write). nesdev wiki: DMC DMA.
      cpu.startAbortedDmcDma();
    }
  }
  // Called by the DMA engine with the byte read at currentAddress.
  dmaComplete(value){
    this.lastFetchCycle=this.apu.cpu.cycles;
    if(this.bytesRemaining===0) return;
    this.buffer=value; this.bufferEmpty=false;
    this.currentAddress=this.currentAddress===0xffff?0x8000:this.currentAddress+1;
    this.bytesRemaining--;
    if(this.bytesRemaining===0){
      if(this.loop) this._restart();
      else if(this.irqEnabled) this._setIrq(true);
    }
  }
  _restart(){ this.currentAddress=this.sampleAddress; this.bytesRemaining=this.sampleLength; }
  _setIrq(active){ this.irqFlag=active; this.apu.cpu.setIrqSource(IRQ_SOURCE_DMC,active); }
  writeReg(address,value){
    if(address===0x4010){
      this.irqEnabled=(value&0x80)!==0; this.loop=(value&0x40)!==0;
      if(!this.irqEnabled) this._setIrq(false);
      this.period=DMC_FREQ[value&0xf]>>3;
    } else if(address===0x4011){
      this.outputLevel=value&0x7f;
    } else if(address===0x4012){
      this.sampleAddress=0xc000|(value<<6);
    } else if(address===0x4013){
      this.sampleLength=(value<<4)|1;
    } else if(address===0x4015){
      this._setIrq(false); // writing $4015 always clears the DMC irq flag
      const put=this.apu._isPutCycle();
      if((value&0x10)===0){
        if(this.disableDelay===0) this.disableDelay=put?2:3;
      } else {
        this.disableDelay=0;
        if(this.bytesRemaining===0){
          this._restart();
          this.startDelay=put?2:3;
        }
      }
    }
  }
  setEnabled(v){ this.isEnabled=v; }
  getLengthStatus(){ return this.bytesRemaining>0?1:0; }
  getIrqStatus(){ return this.irqFlag?1:0; }
}

class Apu {
  constructor(cpu){
    this.cpu=cpu;
    this.square1=new LengthChannel(this);
    this.square2=new LengthChannel(this);
    this.triangle=new LengthChannel(this);
    this.noise=new LengthChannel(this);
    this.dmc=new Dmc(this);
    this.lastCycle=0; this.nextEventCycle=0;
    this.frameCycleCounter=0; this.frameStep=0; this.countSequence=0;
    this.nextFrameEvent=FRAME_STEPS_4[0];
    this.frameIrqEnabled=false; this.frameIrqActive=false;
    // Reading $4015 defers the flag clear to the next put->get transition.
    this.frameIrqClearPending=false; this.frameIrqClearDelay=0;
    // Init sound registers (mirrors the oracle's constructor).
    for(let i=0;i<0x14;i++){
      if(i===0x10) this._writeRegister(0x4010,0x10);
      else this._writeRegister(0x4000+i,0);
    }
    this.updateChannelEnable(0);
    this._scheduleNextEvent();
  }
  // ---- bus-facing API (catch up to the current cycle around the access) ----
  readReg(address){
    this.catchUp(this.cpu.cycles);
    const value=this._readStatus(address);
    this._scheduleNextEvent();
    return value;
  }
  writeReg(address,value){
    this.catchUp(this.cpu.cycles);
    this._writeRegister(address,value);
    this._scheduleNextEvent();
  }
  _readStatus(){
    let tmp=0;
    tmp|=this.square1.getLengthStatus();
    tmp|=this.square2.getLengthStatus()<<1;
    tmp|=this.triangle.getLengthStatus()<<2;
    tmp|=this.noise.getLengthStatus()<<3;
    tmp|=this.dmc.getLengthStatus()<<4;
    tmp|=this.cpu.dataBus&0x20;            // bit5: open bus from CPU data bus
    tmp|=(this.frameIrqActive?1:0)<<6;     // flag is reported even when inhibited
    tmp|=this.dmc.getIrqStatus()<<7;
    if(this.frameIrqActive){
      this.frameIrqClearPending=true;
      this.frameIrqClearDelay=this._isPutCycle()?1:2;
    }
    return tmp&0xff;
  }
  _writeRegister(address,value){
    if(address<0x4004){ this._sq(this.square1,0x4000,address,value);
    } else if(address<0x4008){ this._sq(this.square2,0x4004,address,value);
    } else if(address<0x400c){ this._tri(address,value);
    } else if(address<=0x400f){ this._noise(address,value);
    } else if(address>=0x4010 && address<=0x4013){ this.dmc.writeReg(address,value);
    } else if(address===0x4015){
      this.updateChannelEnable(value);
      this.dmc.writeReg(address,value);
    } else if(address===0x4017){
      this.countSequence=(value>>7)&1;
      // Divider reset is delayed past the write cycle by 3 (put) or 4 (get)
      // CPU cycles; start negative to compensate.
      this.frameCycleCounter=this._isPutCycle()?-3:-4;
      this.frameStep=0;
      this._updateNextFrameEvent();
      if(value&0x40){
        this.frameIrqEnabled=false; this.frameIrqClearPending=false;
        this._setFrameIrq(false);
      } else {
        this.frameIrqEnabled=true;
        this._setFrameIrq(this.frameIrqActive);
      }
      if(this.countSequence===1){ // 5-step: immediate quarter+half clock
        this.clockQuarterFrame(); this.clockHalfFrame();
      }
    }
  }
  _sq(ch,base,address,value){
    const off=address-base;
    if(off===0){ ch.lengthCounterEnable=(value&0x20)===0;
    } else if(off===3){ if(ch.isEnabled) ch.lengthCounter=LENGTH_LOOKUP[(value&0xf8)>>3]; }
  }
  _tri(address,value){
    if(address===0x4008){ this.triangle.lengthCounterEnable=(value&0x80)===0;
    } else if(address===0x400b){
      if(this.triangle.isEnabled)
        this.triangle.lengthCounter=LENGTH_LOOKUP[(value&0xf8)>>3];
    }
  }
  _noise(address,value){
    if(address===0x400c){ this.noise.lengthCounterEnable=(value&0x20)===0;
    } else if(address===0x400f){
      if(this.noise.isEnabled)
        this.noise.lengthCounter=LENGTH_LOOKUP[(value&0xf8)>>3];
    }
  }
  updateChannelEnable(value){
    this.square1.setEnabled((value&1)!==0);
    this.square2.setEnabled((value&2)!==0);
    this.triangle.setEnabled((value&4)!==0);
    this.noise.setEnabled((value&8)!==0);
    this.dmc.setEnabled((value&16)!==0);
  }
  // ---- catch-up clocking (see oracle PAPU.catchUp) ----
  catchUp(cycle){
    while(this.lastCycle<cycle){
      let next=this.nextEventCycle;
      if(next<=this.lastCycle) next=this.lastCycle+1;
      if(next>cycle){ this._advance(cycle-this.lastCycle); this.lastCycle=cycle; return; }
      if(next-1>this.lastCycle){ this._advance(next-1-this.lastCycle); this.lastCycle=next-1; }
      this.clockCycle(next);
      this.lastCycle=next;
      this._scheduleNextEvent();
    }
  }
  _advance(n){
    if(n<=0) return;
    this.frameCycleCounter+=n;
    const a=this.lastCycle;
    this.dmc.timer-=2*(((a+n)>>1)-(a>>1)); // DMC clock ticks on even cycles
  }
  _scheduleNextEvent(){
    const last=this.lastCycle, dmc=this.dmc;
    if((this.frameIrqClearDelay|dmc.disableDelay|dmc.startDelay)!==0){
      this.nextEventCycle=last+1; return;
    }
    let next=last+(this.nextFrameEvent-this.frameCycleCounter);
    // DMC timer expiry: loses 2 on each even cycle.
    let even=last+1; if(even&1) even++;
    const steps=(dmc.timer+1)>>1;
    const d=steps>1?even+2*(steps-1):even;
    if(d<next) next=d;
    this.nextEventCycle=next>last?next:last+1;
  }
  clockCycle(cycle){
    this._curClock=cycle; // label for facade logs: events clock at their own cycle
    const dmc=this.dmc;
    if((this.frameIrqClearDelay|dmc.disableDelay|dmc.startDelay)!==0) this._clockDelays();
    if(++this.frameCycleCounter>=this.nextFrameEvent) this._advanceFrameSteps();
    if((cycle&1)===0){
      dmc.timer-=2;
      if(dmc.timer<=0){ dmc.timer=dmc.period; dmc._clockOutput(); }
    }
    this._curClock=-1;
  }
  _clockDelays(){
    if(this.frameIrqClearDelay!==0 && --this.frameIrqClearDelay===0){
      if(this.frameIrqClearPending){
        this.frameIrqClearPending=false;
        this._setFrameIrq(false);
      }
    }
    this.dmc.clockDelays();
  }
  _advanceFrameSteps(){
    const steps=this.countSequence===0?FRAME_STEPS_4:FRAME_STEPS_5;
    const period=this.countSequence===0?FRAME_PERIOD_4:FRAME_PERIOD_5;
    for(;;){
      if(this.frameStep<steps.length && this.frameCycleCounter>=steps[this.frameStep]){
        this.fireFrameStep(this.frameStep); this.frameStep++;
      } else if(this.frameStep>=steps.length && this.frameCycleCounter>=period){
        this.frameStep=0; this.frameCycleCounter-=period;
        // 4-step: flag asserted for 3 cycles (29828/9/30); on the wrap cycle
        // it is set only if inhibit is clear, otherwise actively cleared.
        if(this.countSequence===0){
          this.frameIrqClearPending=false;
          this._setFrameIrq(this.frameIrqEnabled);
        }
      } else break;
    }
    this._updateNextFrameEvent();
  }
  _updateNextFrameEvent(){
    const steps=this.countSequence===0?FRAME_STEPS_4:FRAME_STEPS_5;
    const period=this.countSequence===0?FRAME_PERIOD_4:FRAME_PERIOD_5;
    this.nextFrameEvent=this.frameStep<steps.length?steps[this.frameStep]:period;
  }
  fireFrameStep(step){
    if(this.countSequence===0){
      switch(step){
        case 0: this.clockQuarterFrame(); break;
        case 1: this.clockQuarterFrame(); this.clockHalfFrame(); break;
        case 2: this.clockQuarterFrame(); break;
        case 3: // flag asserted unconditionally, 1 cycle before the clock
          this.frameIrqClearPending=false; this._setFrameIrq(true); break;
        case 4:
          this.clockQuarterFrame(); this.clockHalfFrame();
          this.frameIrqClearPending=false; this._setFrameIrq(true); break;
      }
    } else {
      switch(step){
        case 0: this.clockQuarterFrame(); break;
        case 1: this.clockQuarterFrame(); this.clockHalfFrame(); break;
        case 2: this.clockQuarterFrame(); break;
        case 3: break; // nothing at step 3 of the 5-step sequence
        case 4: this.clockQuarterFrame(); this.clockHalfFrame(); break;
      }
    }
  }
  // Quarter frame clocks envelopes and the triangle linear counter — all
  // audio-only, hence not observable by the CPU. Kept as a hook for parity.
  clockQuarterFrame(){}
  clockHalfFrame(){
    this.square1.clockLengthCounter();
    this.square2.clockLengthCounter();
    this.triangle.clockLengthCounter();
    this.noise.clockLengthCounter();
  }
  _setFrameIrq(active){
    this.frameIrqActive=active;
    this.cpu.setIrqSource(IRQ_SOURCE_FRAME,active&&this.frameIrqEnabled);
  }
  // APU clock is CPU/2: odd CPU cycles are the "put" half. DMA and the
  // delayed-write effects key off this phase.
  _isPutCycle(){ return (this.cpu.cycles&1)===1; }
}
module.exports={Apu,IRQ_SOURCE_FRAME,IRQ_SOURCE_DMC};
