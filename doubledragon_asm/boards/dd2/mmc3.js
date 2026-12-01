"use strict";
/* MMC3 (TC1260-ish, mapper 4 semantics as the oracle models them).
 * Bank switching is a copy into cpu.mem / ppu.vramMem exactly like the
 * golden oracle: same modulo/index arithmetic so odd bank numbers resolve
 * to identical bytes. IRQ: 8-bit down-counter clocked once per rendered
 * scanline at the PPU dot mmap.irqClockDot (260). */
const {MIRROR}=require("./video.js");
class Mmc3{
  constructor(mm){ // mm: {rom, prg8k:[Uint8Array 8192 x n], chr1k:[Uint8Array 1024 x n], cpuMem, ppu}
    this.mm=mm; this.irqClockDot=260;
    this.cmd=0;this.prgSel=0;this.chrSel=0;
    this.irqCounter=0;this.irqLatch=0;this.irqEnable=0;
    this.prgChanged=false;
    this.prg=[0,1,0,0];          // 8k bank numbers at $8000/$a000/$c000/$e000
    this.chr=[0,0,0,0,0,0,0,0];  // 1k banks at $0000.. by slot order below
    const n8=mm.prg8k.length;
    this.prg[2]=((n8/2|0)-1)*2; this.prg[3]=this.prg[2]+1;
    this.reloadPrg(); this.reloadChr();
  }
  reset(){
    this.cmd=0;this.prgSel=0;this.chrSel=0;this.irqCounter=0;this.irqLatch=0;
    this.irqEnable=0;this.prgChanged=false;
    const n8=this.mm.prg8k.length;
    this.prg=[0,1,((n8/2|0)-1)*2,((n8/2|0)-1)*2+1];
    this.chr=[0,0,0,0,0,0,0,0];
    this.reloadPrg();this.reloadChr();
  }
  write(a,v){
    if(a<0x8000)return false;
    switch(a&0xe001){
      case 0x8000:{this.cmd=v&7;
        const t=(v>>6)&1; if(t!==this.prgSel)this.prgChanged=true;
        this.prgSel=t;this.chrSel=(v>>7)&1;break;}
      case 0x8001:this.exec(this.cmd,v);break;
      case 0xa000:this.mm.ppu.setMirroring((v&1)?MIRROR.HORIZONTAL:MIRROR.VERTICAL);break;
      case 0xa001:break; // saveram toggle (ignored by oracle too)
      case 0xc000:this.irqCounter=v;break;
      case 0xc001:this.irqLatch=v;break;
      case 0xe000:this.irqEnable=0;this.mm.cpu.clearMapperIrq();break;
      case 0xe001:this.irqEnable=1;break;
    }
    return true;
  }
  exec(cmd,arg){
    const S=this.chrSel;
    switch(cmd){
      case 0: if(S===0){this._c(0,arg);this._c(1,arg+1);}else{this._c(4,arg);this._c(5,arg+1);}break;
      case 1: if(S===0){this._c(2,arg);this._c(3,arg+1);}else{this._c(6,arg);this._c(7,arg+1);}break;
      case 2: this._c(S===0?4:0,arg);break;
      case 3: this._c(S===0?5:1,arg);break;
      case 4: this._c(S===0?6:2,arg);break;
      case 5: this._c(S===0?7:3,arg);break;
      case 6:
        if(this.prgChanged){
          const last=this.mm.prg8k.length-2;
          if(this.prgSel===0){this.prg[2]=last;this.prg[3]=last+1;}
          else{this.prg[0]=last;this.prg[1]=last+1;}
          this.prgChanged=false;
        }
        if(this.prgSel===0)this.prg[0]=arg;else this.prg[2]=arg;
        break;
      case 7:
        this.prg[1]=arg;
        if(this.prgChanged){
          const last=this.mm.prg8k.length-2;
          if(this.prgSel===0){this.prg[2]=last;this.prg[3]=last+1;}
          else{this.prg[0]=last;this.prg[1]=last+1;}
          this.prgChanged=false;
        }
        break;
    }
    this.reloadChr();this.reloadPrg();
  }
  // slot i (0..7) covers CHR address i*0x400
  _c(i,bank){this.chr[i]=bank;}
  reloadPrg(){
    const dst=this.mm.cpuMem,src=this.mm.prg8k,n8=src.length;
    for(let i=0;i<4;i++){
      const s=src[this.prg[i]%n8];
      dst.set(s,0x8000+i*0x2000);
    }
  }
  reloadChr(){
    const dst=this.mm.ppu.vramMem,src=this.mm.chr1k,n=src.length;
    for(let i=0;i<8;i++){
      const s=src[this.chr[i]%n];
      dst.set(s,i*0x400);
    }
  }
  clockIrqCounter(){
    if(this.irqEnable===1){
      this.irqCounter--;
      if(this.irqCounter<0){this.mm.cpu.requestMapperIrq();this.irqCounter=this.irqLatch;}
    }
  }
  latchAccess(){} canWriteChr(){return false;}
  onBgRender(){} onSpriteRender(){}
  irqLine(){return false;} // uses cpu.requestMapperIrq one-shot like oracle
}
module.exports={Mmc3};
