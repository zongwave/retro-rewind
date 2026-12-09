"use strict";
/* 2C02 per-dot PPU — self-contained model, byte-comparable with the golden
 * oracle (jsnes v3). Timing contract: the machine calls catchUp() before any
 * CPU access that can observe or change PPU state, and CPU cycles deposit
 * 3 dots each into dotTarget. nextEventDot marks the next dot the CPU could
 * notice without a register access (VBlank set/clear, NMI line move, mapper
 * scanline clock, odd-frame dot skip); the machine syncs there exactly.
 *
 * Structure follows the real pipeline (nesdev wiki) as the oracle models it:
 * background shift-register pipeline with the standard fetch schedule,
 * byte-level sprite evaluation state machine (incl. the overflow bug and
 * misaligned-OAM behavior), sprite fetch/output units with 8-sprite limit,
 * sprite0 hit (never at x=255), mask-apply delay of 2 dots, odd-frame
 * dot-340 skip with the stale-X-counter glitch, VBlank flag at 241.1 with
 * read-at-241.0 suppression, pre-render line, OAM corruption when rendering
 * is cut mid-line, open-bus latch with 36-frame decay.
 */
const MASK_DELAY=2;
// secIdx increments on relative dots 0,1,2,7 of each 8-dot sprite-fetch group.
const SEC_IDX_STEP=(()=>{const t=new Int32Array(65);let n=0;for(let r=0;r<64;r++){t[r]=n;if(r%8===0||r%8===1||r%8===2||r%8===7)n++;}t[64]=n;return t;})();
const REV=(()=>{const t=new Uint8Array(256);for(let i=0;i<256;i++){let v=0;for(let b=0;b<8;b++)if(i&(1<<b))v|=1<<(7-b);t[i]=v;}return t;})();
const NTSC=new Uint32Array([0x525252,0xB40000,0xA00000,0xB1003D,0x740069,0x00005B,0x00005F,0x001840,0x002F10,0x084A08,0x006700,0x124200,0x6D2800,0x000000,0x000000,0x000000,0xC4D5E7,0xFF4000,0xDC0E22,0xFF476B,0xD7009F,0x680AD7,0x0019BC,0x0054B1,0x006A5B,0x008C03,0x00AB00,0x2C8800,0xA47200,0x000000,0x000000,0x000000,0xF8F8F8,0xFFAB3C,0xFF7981,0xFF5BC5,0xFF48F2,0xDF49FF,0x476DFF,0x00B4F7,0x00E0FF,0x00E375,0x03F42B,0x78B82E,0xE5E218,0x787878,0x000000,0x000000,0xFFFFFF,0xFFF2BE,0xF8B8B8,0xF8B8D8,0xFFB6FF,0xFFC3FF,0xC7D1FF,0x9ADAFF,0x88EDF8,0x83FFDD,0xB8F8B8,0xF5F8AC,0xFFFFB0,0xF8D8F8,0x000000,0x000000]);

class PaletteTable{
  constructor(){this.table=new Uint32Array(NTSC);this.emphTable=[];this.cur=-1;
    for(let e=0;e<8;e++){const t=new Uint32Array(64);
      let rF=1,gF=1,bF=1;
      if(e&1){gF=0.75;bF=0.75;} if(e&2){rF=0.75;bF=0.75;} if(e&4){rF=0.75;gF=0.75;}
      for(let i=0;i<64;i++){const c=NTSC[i];
        const r=Math.floor(((c>>16)&0xff)*rF),g=Math.floor(((c>>8)&0xff)*gF),b=Math.floor((c&0xff)*bF);
        t[i]=(r<<16)|(g<<8)|b;}
      this.emphTable.push(t);}
    this.setEmphasis(0);
  }
  setEmphasis(e){if(e!==this.cur){this.cur=e;this.table.set(this.emphTable[e]);}}
}

const MIRROR={VERTICAL:0,HORIZONTAL:1,SCREEN0:2,SCREEN1:3,FOUR:4};

class Ppu{
  constructor(machine){
    this.m=machine;                     // {mmap} at minimum; mmap.irqClockDot
    this.vramMem=new Uint8Array(0x8000);
    this.mirror=new Uint16Array(0x8000);
    for(let i=0;i<0x8000;i++)this.mirror[i]=i;
    this.spriteMem=new Uint8Array(0x100);
    this.secondaryOAM=new Uint8Array(32).fill(0xff);
    this.pal=new PaletteTable();
    this.palColors=new Uint32Array(32);
    this.buf=new Uint32Array(256*240);
    this.mirrorType=-1; this.setMirroring(MIRROR.VERTICAL);
    // registers
    this.v=0;this.t=0;this.x=0;this.w=true;this.readBuffer=0;this.oamAddr=0;
    this.openBus=0;this.openBusFrames=0;
    this.nmiEnabled=false;this.spriteSize=0;this.bgTable=0;this.spTable=0;this.addrInc=1;
    this.emph=0;this.spOn=0;this.bgOn=0;this.spClip=0;this.bgClip=0;this.gray=0;
    this.vblankFlag=0;this.s0Hit=0;this.overflow=0;
    this.nmiOutput=false;this.nmiAtPoll=false;
    // timing
    this.dotTarget=0;this.dotsRun=0;this.nextEventDot=0;
    this.line=241;this.dot=2;this.scanline=0;this.oddFrame=false;
    this.nmiSuppressed=false;this.frameEnded=false;
    this.renderingOn=false;this.maskDelay=0;
    // bg pipeline
    this.bgLo=0;this.bgHi=0;this.atLo=0;this.atHi=0;this.latLo=0;this.latHi=0;
    this.ntByte=0;this.atBits=0;this.ptLo=0;this.ptHi=0;
    // evaluation
    this.secIdx=0;this.secFull=false;this.oamLatch=0;this.evalDone=false;
    this.ovfStep=0;this.s0Next=false;this.s0Line=false;
    this.corruptPending=false;this.corruptRow=0;
    // output units
    this.sprCount=0;this.sprLo=new Uint8Array(8);this.sprHi=new Uint8Array(8);
    this.sprAttr=new Uint8Array(8);this.sprX=new Uint8Array(8);
    this.sprLatchX=new Uint8Array(8);this.sprFetchCount=0;
    this.skipGlitch=false;
    this.sprLine=new Uint16Array(256);this.sprLineValid=false;this.sprLineFor=-1;
    this.updateCtrl1(0);this.updateCtrl2(0);
  }

  // ---- mirroring / palette ------------------------------------------------
  define(from,to,size){for(let i=0;i<size;i++)this.mirror[from+i]=to+i;}
  setMirroring(mt){
    if(mt===this.mirrorType)return; this.mirrorType=mt;
    for(let i=0;i<0x8000;i++)this.mirror[i]=i;
    this.define(0x3f20,0x3f00,0x20);this.define(0x3f40,0x3f00,0x20);
    this.define(0x3f80,0x3f00,0x20);this.define(0x3fc0,0x3f00,0x20);
    this.define(0x3000,0x2000,0xf00);this.define(0x4000,0x0000,0x4000);
    if(mt===MIRROR.HORIZONTAL){this.define(0x2400,0x2000,0x400);this.define(0x2c00,0x2800,0x400);}
    else if(mt===MIRROR.VERTICAL){this.define(0x2800,0x2000,0x400);this.define(0x2c00,0x2400,0x400);}
    else if(mt===MIRROR.SCREEN0){this.define(0x2400,0x2000,0x400);this.define(0x2800,0x2000,0x400);this.define(0x2c00,0x2000,0x400);}
    else if(mt===MIRROR.SCREEN1){this.define(0x2000,0x2400,0x400);this.define(0x2800,0x2400,0x400);this.define(0x2c00,0x2400,0x400);}
  }
  load(a){return this.vramMem[this.mirror[a]];}
  writeMem(a,v){this.vramMem[a]=v;
    if(a>=0x3f00&&a<0x3f20)this._palette(a&0x1f);}
  mirroredWrite(a,v){
    if(a>=0x3f00&&a<0x3f20){
      if((a&3)===0){this.writeMem(a&0x3f0f,v);this.writeMem((a&0x3f0f)|0x10,v);}
      else this.writeMem(a,v);
    } else this.writeMem(this.mirror[a],v);
  }
  _palette(i){
    let v=this.vramMem[0x3f00+i]&0x3f;
    if(this.gray)v&=0x30;
    this.palColors[i]=this.pal.table[v];
  }
  updatePalettes(){for(let i=0;i<32;i++)this._palette(i);}
  updateCtrl1(v){
    this.nmiEnabled=!!(v&0x80);this.spriteSize=(v>>5)&1;this.bgTable=(v>>4)&1;
    this.spTable=(v>>3)&1;this.addrInc=(v>>2)&1;
    this.t=(this.t&0x73ff)|((v&3)<<10);
    this._updateNmi();
  }
  updateCtrl2(v){
    this.emph=(v>>5)&7;this.spOn=(v>>4)&1;this.bgOn=(v>>3)&1;
    this.spClip=(v>>2)&1;this.bgClip=(v>>1)&1;this.gray=v&1;
    if(!this.gray)this.pal.setEmphasis(this.emph);
    this.updatePalettes();
    this.maskDelay=MASK_DELAY;
  }
  _applyRenderEnable(){
    const on=this.bgOn===1||this.spOn===1;
    if(this.renderingOn&&!on){this._materialize();this._markCorrupt();}
    this.renderingOn=on;
  }
  _updateNmi(){this.nmiOutput=this.nmiEnabled&&this.vblankFlag!==0;}
  _isRenderingLine(){return this.renderingOn&&(this.line<240||this.line===261);}

  // ---- CPU-side registers --------------------------------------------------
  readStatus(){
    if(this.line===241&&this.dot===1)this.nmiSuppressed=true;
    let v=(this.vblankFlag<<7)|(this.s0Hit<<6)|(this.overflow<<5)|(this.openBus&0x1f);
    this.vblankFlag=0;this._updateNmi();this.w=true;
    this.openBus=v;this.openBusFrames=36;
    return v;
  }
  writeOamAddr(v){this.oamAddr=v;}
  readOamData(){
    if(this._isRenderingLine()){
      const d=this.dot;
      if(d>=1&&d<=64)return 0xff;
      if(d>=257&&d<=320)return this.secondaryOAM[this.secIdx&0x1f];
      if(d===0||d>320)return this.secondaryOAM[0];
    }
    return this.spriteMem[this.oamAddr];
  }
  writeOamData(v){
    if(this._isRenderingLine()){this.oamAddr=(this.oamAddr+4)&0xfc;return;}
    if((this.oamAddr&3)===2)v&=0xe3;
    this.spriteMem[this.oamAddr]=v;this.oamAddr=(this.oamAddr+1)&0xff;
  }
  writeScroll(v){
    if(this.w){this.t=(this.t&0x7fe0)|(v>>3);this.x=v&7;}
    else this.t=(this.t&0x0c1f)|((v&0xf8)<<2)|((v&7)<<12);
    this.w=!this.w;
  }
  writeAddr(v){
    if(this.w)this.t=(this.t&0x00ff)|((v&0x3f)<<8);
    else{this.t=(this.t&0x7f00)|v;this.v=this.t;
      if(this.v<0x2000)this.m.mmap.latchAccess(this.v);}
    this.w=!this.w;
  }
  readData(){
    const a=this.v&0x3fff;let v;
    if(a<=0x3eff){
      v=this.readBuffer;
      if(a<0x2000){this.readBuffer=this.vramMem[a];this.m.mmap.latchAccess(a);}
      else this.readBuffer=this.load(a);
    }else{
      let p=a&0x1f; if((p&0x13)===0x10)p&=0x0f;
      v=(this.vramMem[0x3f00+p]&0x3f)|(this.openBus&0xc0);
      this.readBuffer=this.load(a&0x2fff);
    }
    this._incV();return v;
  }
  writeData(v){
    const a=this.v&0x3fff;
    if(a>=0x2000)this.mirroredWrite(a,v);
    else{if(this.m.mmap.canWriteChr(a))this.writeMem(a,v);this.m.mmap.latchAccess(a);}
    this._incV();
  }
  _incV(){
    if(this._isRenderingLine()){this._incX();this._incY();}
    else this.v=(this.v+(this.addrInc===1?32:1))&0x7fff;
  }
  _incX(){let v=this.v;if((v&0x1f)===31)v=(v&~0x1f)^0x400;else v++;this.v=v;}
  _incY(){let v=this.v;
    if((v&0x7000)!==0x7000)v+=0x1000;
    else{v&=~0x7000;let y=(v&0x3e0)>>5;
      if(y===29){y=0;v^=0x800;}else if(y===31)y=0;else y++;
      v=(v&~0x3e0)|(y<<5);}
    this.v=v;
  }

  // ---- catch-up / dot clock --------------------------------------------------
  catchUp(){
    const target=this.dotTarget;
    while(this.dotsRun<target){
      const line=this.line,dot=this.dot;
      if(line>=240&&line<=260&&(line!==241||dot>=2)&&this.maskDelay===0){
        const left=341-dot,owed=target-this.dotsRun;
        if(owed>=left){this.dotsRun+=left;this._nextLine();}
        else{this.dotsRun+=owed;this.dot=dot+owed;}
      }else{this._tick();this.dotsRun++;}
    }
  }
  runCycleExact(){
    const t=this.dotTarget;this.dotTarget=t-2;this.catchUp();
    this.nmiAtPoll=this.nmiOutput;this.dotTarget=t;this.catchUp();
    this._schedule();
  }
  _until(line,dot){let d=(line-this.line)*341+(dot-this.dot);if(d<0)d+=262*341;return d;}
  _schedule(){
    let d=this._until(241,1);
    let e=this._until(261,1);if(e<d)d=e;
    e=this._until(261,339);if(e<d)d=e;
    if(this.renderingOn){
      const irqDot=this.m.mmap.irqClockDot,line=this.line;let next;
      if(line<240){next=this.dot<=irqDot?line:line+1;if(next===240)next=261;}
      else if(line===261&&this.dot>irqDot)next=0;
      else next=261;
      e=this._until(next,irqDot);if(e<d)d=e;
    }
    if(this.maskDelay!==0&&this.maskDelay-1<d)d=this.maskDelay-1;
    this.nextEventDot=this.dotsRun+d;
  }
  _tick(){
    const line=this.line,dot=this.dot;
    if(line<240){
      if(this.renderingOn)this._renderDot(line,dot,false);
      else{
        if(dot>=1&&dot<=256){this._blank(line,dot-1);
          for(let i=0;i<this.sprCount;i++)if(this.sprX[i]!==0)this.sprX[i]--;
        }else if(dot===340)this._countersNoRender();
      }
    }else if(line===261){
      if(dot===1){this.vblankFlag=0;this.s0Hit=0;this.overflow=0;this._updateNmi();}
      if(this.renderingOn)this._renderDot(line,dot,true);
      else if(dot===340)this._countersNoRender();
    }else if(line===241&&dot===1)this._startVBlank();
    if(this.maskDelay!==0&&--this.maskDelay===0)this._applyRenderEnable();
    if(dot<340){
      if(dot===339&&line===261&&this.oddFrame&&this.renderingOn){
        this._nextLine();
        this.skipGlitch=true;this.sprCount=this.sprFetchCount;this.sprLineValid=false;
        return;
      }
      this.dot=dot+1;
    }else this._nextLine();
  }
  _nextLine(){
    this.dot=0;let line=this.line+1;
    if(line===262){line=0;this.oddFrame=!this.oddFrame;}
    this.line=line;this.scanline=line>=241?line-241:line+21;
  }
  _startVBlank(){
    if(!this.nmiSuppressed){this.vblankFlag=1;this._updateNmi();}
    this.nmiSuppressed=false;
    if(this.openBusFrames>0){this.openBusFrames--;if(this.openBusFrames===0)this.openBus=0;}
    // The oracle completes the frame buffer and ends the frame at
    // the start of VBlank (241.1), not at the end of the prerender line.
    this._endFrame();this.frameEnded=true;
  }
  _blank(line,x){
    const v=this.v&0x3fff;
    this.buf[(line<<8)|x]=v>=0x3f00?this.palColors[v&0x1f]:this.palColors[0];
  }
  _countersNoRender(){this.sprLineValid=false;this.sprX.fill(0);this.sprCount=this.sprFetchCount;}

  _renderDot(line,dot,pre){
    if(this.corruptPending)this._doCorrupt();
    if(dot===0)return;
    if(dot>320&&dot===this.m.mmap.irqClockDot)this.m.mmap.clockIrqCounter();
    if(dot<=256){
      if(!pre){this._outSpan(line,dot,dot+1);this._evaluateSpan(line,dot,dot+1);}
      else{this._shiftBg();this._bgFetch(dot);if(dot===256)this._incY();}
    }else if(dot<=320)this._spriteFetchSpan(line,dot,dot+1,pre);
    else if(dot<=336){if(dot===321)this.m.mmap.onBgRender();this._shiftBg();this._bgFetch(dot);}
    else if(dot===337)this.ntByte=this.load(0x2000|(this.v&0xfff));
    else if(dot===339)this.ntByte=this.load(0x2000|(this.v&0xfff));
    else if(dot===340){
      for(let i=0;i<8;i++)this.sprX[i]=this.sprLatchX[i];
      this.sprCount=this.sprFetchCount;
      this._buildSpriteLine(line===261?0:line+1);
    }
  }

  _bgFetch(dot){
    switch(dot&7){
      case 1:this.ntByte=this.load(0x2000|(this.v&0xfff));break;
      case 3:{const v=this.v;
        const at=this.load(0x23c0|(v&0xc00)|((v>>4)&0x38)|((v>>2)&7));
        this.atBits=(at>>(((v>>4)&4)|(v&2)))&3;break;}
      case 5:{const a=(this.bgTable<<12)|(this.ntByte<<4)|(this.v>>12);
        this.ptLo=this.vramMem[a];break;}
      case 7:{const a=((this.bgTable<<12)|(this.ntByte<<4)|(this.v>>12))+8;
        this.ptHi=this.vramMem[a];this.m.mmap.latchAccess(a);break;}
      case 0:this._reloadBg();this._incX();break;
    }
  }
  _shiftBg(){
    this.bgLo=(this.bgLo<<1)&0xffff;this.bgHi=((this.bgHi<<1)|1)&0xffff;
    this.atLo=((this.atLo<<1)|this.latLo)&0xff;this.atHi=((this.atHi<<1)|this.latHi)&0xff;
  }
  _reloadBg(){
    this.bgLo=(this.bgLo&0xff00)|this.ptLo;this.bgHi=(this.bgHi&0xff00)|this.ptHi;
    this.latLo=this.atBits&1;this.latHi=this.atBits>>1;
  }

  // Output pixels for dots [from,to) on a visible line (naive per-dot path).
  _outSpan(line,from,to){
    const bit=15-this.x,abit=7-this.x;
    const showBg=this.bgOn===1,bgL=this.bgClip===1;
    const row=line<<8;
    for(let dot=from;dot<to;dot++){
      const x=dot-1;
      let bg=0;
      if(showBg&&(x>=8||bgL)){
        const p=((this.bgLo>>bit)&1)|(((this.bgHi>>bit)&1)<<1);
        if(p)bg=p|(((this.atLo>>abit)&1)<<2)|(((this.atHi>>abit)&1)<<3);
      }
      let idx=bg;
      if(this.sprLineValid){
        const spr=this.sprLine[x];
        if(spr!==0&&this.spOn===1&&(x>=8||this.spClip===1)){
          if(spr&0x200&&bg!==0&&x!==255)this.s0Hit=1;
          if(bg===0||!(spr&0x100))idx=spr&0x1f;
        }
      }else if(this.sprCount!==0||this.skipGlitch){
        const spr=this._spritePixel(x,bg);
        if(spr!==0&&(bg===0||!(spr&0x100)))idx=spr&0x1f;
      }
      this.buf[row|x]=this.palColors[idx];
      this._shiftBg();
      if((dot&7)===0){this._reloadBg();this._incX();if(dot===256)this._incY();}
      else if((dot&1)===1)this._bgFetch(dot);
    }
  }

  _spritePixel(x,bg){
    let res=0;const n=this.sprCount,g=this.skipGlitch;this.skipGlitch=false;
    const show=this.spOn===1&&(x>=8||this.spClip===1);
    for(let i=0;i<n;i++){
      if(this.sprX[i]!==0&&!g){this.sprX[i]--;continue;}
      const p=((this.sprLo[i]>>7)&1)|((this.sprHi[i]>>6)&2);
      this.sprLo[i]=this.sprLo[i]<<1;this.sprHi[i]=this.sprHi[i]<<1;
      if(g&&this.sprLatchX[i]!==0)this.sprX[i]=this.sprLatchX[i]-1;
      if(p===0||!show)continue;
      if(i===0&&this.s0Line&&bg!==0&&x!==255)this.s0Hit=1;
      if(res===0){const a=this.sprAttr[i];res=0x10|p|((a&3)<<2)|((a&0x20)<<3);}
    }
    return res;
  }

  _buildSpriteLine(forLine){
    const sl=this.sprLine;sl.fill(0);this.sprLineFor=forLine;this.sprLineValid=true;
    for(let i=this.sprCount-1;i>=0;i--){
      let lo=this.sprLo[i],hi=this.sprHi[i];
      if((lo|hi)===0)continue;
      const attr=this.sprAttr[i];
      const flags=0x10|((attr&3)<<2)|((attr&0x20)<<3)|(i===0&&this.s0Line?0x200:0);
      const x0=this.sprX[i];
      for(let b=0;b<8&&x0+b<256;b++){
        const p=((lo>>7)&1)|((hi>>6)&2);
        lo=(lo<<1)&0xff;hi=(hi<<1)&0xff;
        if(p!==0)sl[x0+b]=flags|p;
      }
    }
  }
  _materialize(){
    if(!this.sprLineValid)return;this.sprLineValid=false;
    if(this.line!==this.sprLineFor||this.dot>256)return;
    const done=this.dot>0?this.dot-1:0;
    for(let i=0;i<this.sprCount;i++){
      const x0=this.sprX[i];
      if(done<=x0)this.sprX[i]=x0-done;
      else{const s=Math.min(done-x0,8);this.sprX[i]=0;
        this.sprLo[i]=(this.sprLo[i]<<s)&0xff;this.sprHi[i]=(this.sprHi[i]<<s)&0xff;}
    }
  }

  // Dots [from,to) of 257..320.
  _spriteFetchSpan(line,from,to,pre){
    if(from===257){
      this.v=(this.v&0x7be0)|(this.t&0x41f);
      this.secIdx=0;this.sprFetchCount=0;this.s0Line=this.s0Next;
      this.m.mmap.onSpriteRender();
    }
    const evalLine=pre?(261&0xff):line;
    for(let slot=(from-257)>>3;slot<8;slot++){
      const fd=264+(slot<<3);
      if(fd>=to)break;
      if(fd>=from)this._fetchSprite(slot,evalLine);
    }
    this.secIdx=(this.secIdx+SEC_IDX_STEP[to-257]-SEC_IDX_STEP[from-257])&0x1f;
    if(pre&&from<=304&&to>280)this.v=(this.v&0x41f)|(this.t&0x7be0);
    const irqDot=this.m.mmap.irqClockDot;
    if(irqDot>=from&&irqDot<to)this.m.mmap.clockIrqCounter();
    this.oamAddr=0;
  }
  _fetchSprite(slot,line){
    const b=slot<<2;
    const y=this.secondaryOAM[b],tile=this.secondaryOAM[b+1],
      attr=this.secondaryOAM[b+2],x=this.secondaryOAM[b+3];
    const h=this.spriteSize?16:8;
    let row=line-y;
    const inRange=row>=0&&row<h;
    if(attr&0x80)row=h-1-row;
    row&=h-1;
    let a;
    if(h===8)a=(this.spTable<<12)|(tile<<4)|row;
    else a=((tile&1)<<12)|((tile&0xfe)<<4)|((row&8)<<1)|(row&7);
    let lo=this.vramMem[a],hi=this.vramMem[a+8];
    this.m.mmap.latchAccess(a+8);
    if(!inRange){lo=0;hi=0;}
    else if(attr&0x40){lo=REV[lo];hi=REV[hi];}
    this.sprLo[slot]=lo;this.sprHi[slot]=hi;this.sprAttr[slot]=attr;this.sprLatchX[slot]=x;
    if((lo|hi)!==0)this.sprFetchCount=slot+1;
  }

  // evaluation, dots [from,to)
  _evaluateSpan(line,from,to){
    for(let dot=from;dot<to;dot++){
      if(dot<=64){
        if((dot&1)===0){this.secondaryOAM[(dot>>1)-1]=0xff;this.secIdx=(dot>>1)&0x1f;
          if(dot===64)this._startEval();}
      }else if((dot&1)===1)this.oamLatch=this.spriteMem[this.oamAddr];
      else this._evalSprites(line);
    }
  }
  _startEval(){this.secIdx=0;this.secFull=false;this.evalDone=false;this.ovfStep=0;this.s0Next=false;}
  // Sprite with Y=y outputs on rows y+1..y+h (the +1 quirk). Evaluation on
  // line N and pattern fetch at line N's 257-320 both test row = N - y for
  // the output that will appear on line N+1 — identical to the oracle.
  _inRange(y){const row=this.line-y;return row>=0&&row<(this.spriteSize?16:8);}
  _evalSprites(){
    const s=this.oamLatch;let addr=this.oamAddr;
    if(this.evalDone)addr+=4;
    else if(!this.secFull){
      const step=this.secIdx&3;
      this.secondaryOAM[this.secIdx]=s;
      if(step===0){
        if(this._inRange(s)){if(this.dot===66)this.s0Next=true;this.secIdx++;addr++;}
        else addr=(addr+4)&~3;
      }else if(step<3){this.secIdx++;addr++;}
      else{this.secIdx++;addr=this._inRange(s)?addr+1:(addr+1)&~3;}
      if(this.secIdx===32){this.secFull=true;this.secIdx=0;}
    }else{
      if(this.ovfStep===0){
        if(this._inRange(s)){this.overflow=1;this.ovfStep=1;addr++;}
        else addr+=5;
      }else if(this.ovfStep<3){this.ovfStep++;addr++;}
      else{this.ovfStep=0;addr=this._inRange(s)?addr+1:addr+5;}
    }
    if(addr>0xff){this.evalDone=true;addr&=0xff;}
    this.oamAddr=addr;
  }

  _markCorrupt(){
    const line=this.line;if(!(line<240||line===261))return;
    const dot=this.dot;let row=this.secIdx;
    if(dot>=65&&dot<=256)row=(row+3)&0x1c;
    this.corruptPending=true;this.corruptRow=row&0x1f;
  }
  _doCorrupt(){
    this.corruptPending=false;
    const b=this.corruptRow<<3;
    for(let i=0;i<8;i++)this.spriteMem[b+i]=this.spriteMem[i];
    this.secondaryOAM[this.corruptRow]=this.secondaryOAM[0];
  }

  _endFrame(){
    // TV clipping, identical to the oracle's default writeFrame path.
    for(let y=0;y<240;y++){
      this.buf.fill(0,y<<8,(y<<8)+8);
      this.buf.fill(0,(y<<8)+248,(y<<8)+256);
    }
    this.buf.fill(0,0,8<<8);this.buf.fill(0,232<<8,240<<8);
  }
  snapshot(){return this.buf;}
}
module.exports={Ppu,MIRROR};
