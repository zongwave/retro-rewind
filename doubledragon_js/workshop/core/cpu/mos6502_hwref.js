"use strict";
/* NMOS 6502 (2A03) core — written from spec for the DD2 arcade-js-style port.
 * Bus contract: bus.read(addr)/bus.write(addr,val), exactly one call per bus
 * access (dummy reads included, NMOS patterns). The machine advances the PPU
 * from CPU access count (+3 dots/access), jsnes-style. Verified by Klaus
 * Dormann's 6502_functional_test.bin via _tests/_klaus6502.js.
 * Undocumented opcodes: functional subset; KIL sets crashed; quirks
 * (AHX phantom bytes, ARR/AXS flag edges) simplified — see README "known gaps". */

// 256-entry explicit spec: "mnem,mode". modes:
// m=imp i=imm z=zp X=zpx Y=zpy a=abs A=abx B=aby I=(zp,x) J=(zp),y r=rel c=acc p=(ind)
const SPEC=`brk,m ora,I kil,m slo,I nop,z ora,z asl,z slo,z php,m ora,i asl,c anc,i nop,a ora,a asl,a slo,a
bpl,r ora,J kil,m slo,J nop,X ora,X asl,X slo,X clc,m ora,B nop,m nop,B nop,A ora,A asl,A slo,A
jsr,a and,I kil,m rla,I bit,z and,z rol,z rla,z plp,m and,i rol,c anc,i bit,a and,a rol,a rla,a
bmi,r and,J kil,m rla,J nop,X and,X rol,X rla,X sec,m and,B nop,m nop,B nop,A and,A rol,A rla,B
rti,m eor,I kil,m sre,I nop,z eor,z lsr,z sre,z pha,m eor,i lsr,c alr,i jmp,a eor,a lsr,a sre,a
bvc,r eor,J kil,m sre,J nop,X eor,X lsr,X sre,X cli,m eor,B nop,m nop,B nop,A eor,A lsr,A sre,B
rts,m adc,I kil,m rra,I nop,z adc,z ror,z rra,z pla,m adc,i ror,c arr,i jmpi,a adc,a ror,a rra,a
bvs,r adc,J kil,m rra,J nop,X adc,X ror,X rra,X sei,m adc,B nop,m rra,B nop,A adc,A ror,A rra,A
nop,i sta,I nop,i sax,I sty,z sta,z stx,z sax,z dey,m nop,i txa,m xaa,i sty,a sta,a stx,a sax,a
bcc,r sta,J nop,i sax,J sty,X sta,X stx,Y sax,Y tya,m sta,B txs,m nop,m sty,A sta,A stx,A sax,B
ldy,i lda,I ldx,i lax,I ldy,z lda,z ldx,z lax,z tay,m lda,i tax,m lax,i ldy,a lda,a ldx,a lax,a
bcs,r lda,J nop,i lax,J ldy,X lda,X ldx,Y lax,Y clv,m lda,B tsx,m las,B ldy,A lda,A ldx,B lax,A
cpy,i cmp,I nop,i dcp,I cpy,z cmp,z dec,z dcp,z iny,m cmp,i dex,m axs,i cpy,a cmp,a dec,a dcp,a
bne,r cmp,J nop,i dcp,J nop,X cmp,X dec,X dcp,X cld,m cmp,B nop,m nop,B nop,A cmp,A dec,A dcp,A
cpx,i sbc,I nop,i isb,I cpx,z sbc,z inc,z isb,z inx,m sbc,i nop,m isb,i cpx,a sbc,a inc,a isb,a
beq,r sbc,J nop,i isb,J nop,X sbc,X inc,X isb,X sed,m sbc,B nop,m isb,B nop,A sbc,A inc,A isb,B
`;

const T=SPEC.split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
if(T.length!==256) throw new Error("SPEC must have 256 entries, got "+T.length);

class Cpu {
  constructor(bus){
    this.bus=bus;
    this.a=0;this.x=0;this.y=0;this.sp=0xFD;this.pc=0;
    this.c=1;this.z=1;this.i=1;this.d=0;this.v=0;this.n=1;
    this.accesses=0;this.cycles=0;this.crashed=false;
    this.irqLine=false;this.nmiPending=false;this.dataBus=0;this._cross=false;
  }
  get status(){ return 0x20|(this.n?0x80:0)|(this.v?0x40:0)|(this.d?8:0)|(this.i?4:0)|(this.z?2:0)|(this.c?1:0); }
  set status(s){ this.c=s&1;this.z=s&2?1:0;this.i=s&4?1:0;this.d=s&8?1:0;this.v=s&0x40?1:0;this.n=s&0x80?1:0; }
  reset(){ this.sp=0xFD; this.i=1; this.d=0; this.pc=this.vec(0xFFFC); }
  nmi(){ this.nmiPending=true; }
  setIRQ(v){ this.irqLine=!!v; }

  read(a){ a&=0xFFFF; this.accesses++; this.cycles++; return this.dataBus=this.bus.read(a)&0xFF; }
  write(a,v){ a&=0xFFFF; this.accesses++; this.cycles++; this.dataBus=v&0xFF; this.bus.write(a,v&0xFF); }
  vec(a){ const lo=this.read(a); const hi=this.read(a+1); return (hi<<8)|lo; }
  fetch(){ const v=this.read(this.pc); this.pc=(this.pc+1)&0xFFFF; return v; }
  fetch16(){ const lo=this.fetch(); return (this.fetch()<<8)|lo; }
  push(v){ this.write(0x100|this.sp,v); this.sp=(this.sp-1)&0xFF; }
  pull(){ this.sp=(this.sp+1)&0xFF; return this.read(0x100|this.sp); }
  push16v(v){ this.push(v>>8); this.push(v&0xFF); }
  pull16v(){ const lo=this.pull(); return (this.pull()<<8)|lo; }
  nz(v){ v&=0xFF; this.z=v?0:1; this.n=v>>7; }

  ea(mode){
    switch(mode){
      case 'i': return this.fetch();
      case 'z': return this.fetch();
      case 'X': return (this.fetch()+this.x)&0xFF;
      case 'Y': return (this.fetch()+this.y)&0xFF;
      case 'a': return this.fetch16();
      case 'A': { const b=this.fetch16(), a=(b+this.x)&0xFFFF; this._cross=(a&0xFF00)!==(b&0xFF00); if(this._cross)this.read((b&0xFF00)|(a&0xFF)); return a; }
      case 'B': { const b=this.fetch16(), a=(b+this.y)&0xFFFF; this._cross=(a&0xFF00)!==(b&0xFF00); if(this._cross)this.read((b&0xFF00)|(a&0xFF)); return a; }
      case 'I': { const p=(this.fetch()+this.x)&0xFF; this.read(p); const lo=this.read(p), hi=this.read((p+1)&0xFF); return (hi<<8)|lo; }
      case 'J': { const p=this.fetch(); this.read(p); const lo=this.read(p), hi=this.read((p+1)&0xFF); const b=(hi<<8)|lo, a=(b+this.y)&0xFFFF; this._cross=(a&0xFF00)!==(b&0xFF00); if(this._cross)this.read((b&0xFF00)|(a&0xFF)); return a; }
      case 'r': { let o=this.fetch(); if(o>127)o-=256; this._brTarget=(this.pc+o)&0xFFFF; this._brCross=((this._brTarget>>8)!==(this.pc>>8)); return o; }
      default: return 0;
    }
  }
  opnd(md){ return md==='i'?this.fetch():this.read(this.ea(md)); }

  interrupt(vec,brk){ this.push16v(this.pc); this.push(this.status|(brk?0x10:0)|0x20); this.i=1; this.d=0; this.pc=this.vec(vec); }
  rmw(a,fn){ const v0=this.read(a); this.write(a,v0); const v=fn(v0); this.write(a,v); return v; }

  adc(v){ if(this.d){ const a0=this.a; this.a0=a0; let lo=(this.a&0xF)+(v&0xF)+this.c, hi=(this.a>>4)+(v>>4);
      if(lo>9){hi++;lo+=6;} if(hi>9)hi+=6; this.c=hi>0xF?1:0;
      this.a=((hi<<4)|(lo&0xF))&0xFF; this.v=((~(this.a0^v)&(this.a0^this.a))>>7)&1; this.nz(this.a); return; }
    const t=this.a+v+this.c; this.c=t>255?1:0;
    this.v=((~(this.a^v)&(this.a^(t&0xFF)))>>7)&1; this.a=t&0xFF; this.nz(this.a); }
  sbc(v){ if(this.d){ let lo=(this.a&0xF)-(v&0xF)-(1-this.c), hi=(this.a>>4)-(v>>4);
      if(lo<0){lo+=10;hi--;} let cc; if(hi<0){hi+=10;cc=0;}else cc=1;
      this.a=((hi<<4)|lo)&0xFF; this.c=cc; this.nz(this.a); return; }
    const t=this.a+(~v&0xFF)+this.c; this.c=t>255?1:0;
    this.v=(((this.a^v)&(this.a^(t&0xFF)))>>7)&1; this.a=t&0xFF; this.nz(this.a); }
  cmp(r,v){ this.c=r>=v?1:0; this.nz(r-v); }
  asl(v){ this.c=v>>7; v=(v<<1)&0xFF; this.nz(v); return v; }
  lsr(v){ this.c=v&1; v>>=1; this.nz(v); return v; }
  rol(v){ const c=this.c; this.c=v>>7; v=((v<<1)|c)&0xFF; this.nz(v); return v; }
  ror(v){ const c=this.c; this.c=v&1; v=(v>>1)|(c<<7); this.nz(v); return v; }

  step(){
    if(this.crashed) return 4;
    if(this.nmiPending){ this.nmiPending=false; this.read(this.pc); this.read(this.pc); this.interrupt(0xFFFA,false); return 7; }
    if(this.irqLine&&!this.i){ this.read(this.pc); this.read(this.pc); this.interrupt(0xFFFE,false); return 7; }
    const op=this.fetch(), e=T[op], cm=e.indexOf(',');
    this._cross=false;
    return this.exec(op,e.slice(0,cm),e[cm+1]);
  }
  branch(cond){ const off=this.ea('r'); if(!cond){ this.read(this.pc); return 2; }
    this.pc=this._brTarget; this.cycles++; if(this._brCross)this.cycles++; this.read(this.pc); return 3; }

  // load/store/alu base cycles for non-acc/imm modes
  lc(md){ if(md==='a')return 4; if(md==='A'||md==='B'||md==='J')return this._cross?5:4; if(md==='I')return 6; return 4; }

  exec(op,mn,md){
    if(md==='i'){ // one accessor helper for plain loads via ea not used; LD handles i
      const LD=(r)=>{ const v=this.fetch(); r(v); this.nz(v); this.cycles++; return 2; };
      switch(mn){
        case "lda": return LD(v=>this.a=v);
        case "ldx": return LD(v=>this.x=v);
        case "ldy": return LD(v=>this.y=v);
        case "lax": return LD(v=>{this.a=v;this.x=v;});
        default: break;
      }
    }
    const LD=(r)=>{ const v=this.read(this.ea(md)); r(v); this.nz(v); this.cycles++; return this.lc(md); };
    switch(mn){
      case "lda": return LD(v=>this.a=v);
      case "ldx": return LD(v=>this.x=v);
      case "ldy": return LD(v=>this.y=v);
      case "lax": return LD(v=>{this.a=v;this.x=v;});
      case "sta": case "stx": case "sty": case "sax": {
        const v=mn==="sta"?this.a:mn==="stx"?this.x:mn==="sty"?this.y:(this.a&this.x);
        const a=this.ea(md);
        if(md==='X'||md==='Y'){ const v0=this.read(a); this.write(a,v0); this.write(a,v); this.cycles++; return 5; }
        this.write(a,v); this.cycles++;
        return md==='A'||md==='B'?5:md==='a'?4:md==='I'||md==='J'?6:md==='i'?2:4; }
      case "ora": { const v=this.opnd(md); this.a|=v; this.nz(this.a); this.cycles++; return md==='i'?2:this.lc(md); }
      case "and": { const v=this.opnd(md); this.a&=v; this.nz(this.a); this.cycles++; return md==='i'?2:this.lc(md); }
      case "eor": { const v=this.opnd(md); this.a^=v; this.nz(this.a); this.cycles++; return md==='i'?2:this.lc(md); }
      case "adc": { const v=this.opnd(md); this.adc(v); this.cycles++; return md==='i'?2:this.lc(md)+(this.d?1:0); }
      case "sbc": { const v=this.opnd(md); this.sbc(v); this.cycles++; return md==='i'?2:this.lc(md)+(this.d?1:0); }
      case "cmp": { const v=this.opnd(md); this.cmp(this.a,v); this.cycles++; return md==='i'?2:this.lc(md); }
      case "cpx": { const v=this.opnd(md); this.cmp(this.x,v); this.cycles++; return md==='i'?2:md==='a'?4:3; }
      case "cpy": { const v=this.opnd(md); this.cmp(this.y,v); this.cycles++; return md==='i'?2:md==='a'?4:3; }
      case "axs":  { const v=this.opnd(md); const w=this.a&this.x,t=w-v; this.c=w>=v?1:0; this.x=t&0xFF; this.nz(this.x); this.cycles++; return md==='i'?2:md==='a'?4:4; }
      case "bpl": return this.branch(this.n===0);
      case "bmi": return this.branch(this.n===1);
      case "bvc": return this.branch(this.v===0);
      case "bvs": return this.branch(this.v===1);
      case "bcc": return this.branch(this.c===0);
      case "bcs": return this.branch(this.c===1);
      case "bne": return this.branch(this.z===0);
      case "beq": return this.branch(this.z===1);
      case "asl": case "lsr": case "rol": case "ror": {
        const F={asl:v=>this.asl(v),lsr:v=>this.lsr(v),rol:v=>this.rol(v),ror:v=>this.ror(v)}[mn];
        if(md==='c'){ this.a=F(this.a); this.cycles++; return 2; }
        const a=this.ea(md); this.rmw(a,F); this.cycles++; return md==='a'||md==='X'?7:6; }
      case "dec": { const a=this.ea(md); this.rmw(a,v=>{const r=(v-1)&0xFF;this.nz(r);return r;}); this.cycles++; return md==='a'||md==='X'?6:5; }
      case "inc": { const a=this.ea(md); this.rmw(a,v=>{const r=(v+1)&0xFF;this.nz(r);return r;}); this.cycles++; return md==='a'||md==='X'?6:5; }
      case "slo": { const a=this.ea(md); this.rmw(a,v=>{v=this.asl(v);this.a|=v;this.nz(this.a);return v;}); this.cycles++; return md==='a'||md==='X'?6:5; }
      case "sre": { const a=this.ea(md); this.rmw(a,v=>{v=this.lsr(v);this.a^=v;this.nz(this.a);return v;}); this.cycles++; return md==='a'||md==='X'?6:5; }
      case "rla": { const a=this.ea(md); this.rmw(a,v=>{v=this.rol(v);this.a&=v;this.nz(this.a);return v;}); this.cycles++; return md==='a'||md==='X'?6:5; }
      case "rra": { const a=this.ea(md); this.rmw(a,v=>{v=this.ror(v);this.adc(v);return v;}); this.cycles++; return md==='a'||md==='X'?6:5; }
      case "dcp": { const a=this.ea(md); this.rmw(a,v=>{v=(v-1)&0xFF;this.cmp(this.a,v);return v;}); this.cycles++; return md==='a'||md==='X'?6:5; }
      case "isb": { const a=this.ea(md); this.rmw(a,v=>{v=(v+1)&0xFF;this.adc(v);return v;}); this.cycles++; return md==='a'||md==='X'?6:5; }
      case "anc": { this.a&=this.fetch(); this.nz(this.a); this.c=this.n; this.cycles++; return 2; }
      case "alr": { this.a&=this.fetch(); this.lsr(this.a); this.cycles++; return 2; }
      case "arr": { this.a&=this.fetch(); this.lsr(this.a); this.cycles++; return 2; }
      case "xaa": { this.a=(this.a&this.x)&this.fetch(); this.nz(this.a); this.cycles++; return 2; }
      case "bit": { const v=this.opnd(md); this.v=(v>>6)&1; this.z=(v&this.a)?0:1; this.n=v>>7; this.cycles++; return md==='a'?4:3; }
      case "jmp": { this.pc=this.fetch16(); this.cycles+=2; return 3; }
      case "jmpi":{ const a=this.fetch16(); const lo=this.read(a), hi=this.read((a&0xFF00)|((a+1)&0xFF)); this.pc=(hi<<8)|lo; this.cycles+=4; return 5; }
      case "jsr": { const t=this.fetch16(); this.push16v((this.pc-1)&0xFFFF); this.pc=t; this.cycles+=2; return 6; }
      case "rts": { const v=this.pull16v(); this.read(v); this.pc=(v+1)&0xFFFF; this.cycles+=2; return 6; }
      case "rti": { this.status=this.pull(); this.pc=this.pull16v(); this.cycles+=2; return 6; }
      case "brk": { this.fetch(); this.interrupt(0xFFFE,true); this.cycles+=3; return 7; }
      case "php": { this.push(this.status|0x30); this.cycles++; return 3; }
      case "plp": { this.status=this.pull(); this.cycles+=3; return 4; }
      case "pha": { this.push(this.a); this.cycles++; return 3; }
      case "pla": { this.a=this.pull(); this.nz(this.a); this.cycles+=3; return 4; }
      case "tay": this.y=this.a; this.nz(this.y); this.cycles++; return 2;
      case "tax": this.x=this.a; this.nz(this.x); this.cycles++; return 2;
      case "txa": this.a=this.x; this.nz(this.a); this.cycles++; return 2;
      case "tya": this.a=this.y; this.nz(this.a); this.cycles++; return 2;
      case "tsx": this.x=this.sp; this.nz(this.x); this.cycles++; return 2;
      case "txs": this.sp=this.x; this.cycles++; return 2;
      case "iny": this.y=(this.y+1)&0xFF; this.nz(this.y); this.cycles++; return 2;
      case "dey": this.y=(this.y-1)&0xFF; this.nz(this.y); this.cycles++; return 2;
      case "inx": this.x=(this.x+1)&0xFF; this.nz(this.x); this.cycles++; return 2;
      case "dex": this.x=(this.x-1)&0xFF; this.nz(this.x); this.cycles++; return 2;
      case "clc": this.c=0; this.cycles++; return 2;
      case "sec": this.c=1; this.cycles++; return 2;
      case "cli": this.i=0; this.cycles++; return 2;
      case "sei": this.i=1; this.cycles++; return 2;
      case "clv": this.v=0; this.cycles++; return 2;
      case "cld": this.d=0; this.cycles++; return 2;
      case "sed": this.d=1; this.cycles++; return 2;
      case "las": { const a=this.ea(md); const v=this.read(a)&this.sp; this.sp=this.a=this.x=v; this.nz(v); this.cycles+=3; return 4; }
      case "nop": { if(md==='m'){this.cycles++;return 2;} if(md==='i')this.fetch(); else this.read(this.ea(md)); this.cycles++; return md==='a'||md==='A'?4:md==='i'?2:3; }
      case "kil": this.crashed=true; this.cycles+=4; return 4;
      default: throw new Error("unimplemented mnemonic "+mn+" (op $"+op.toString(16)+")");
    }
  }
}
module.exports={Cpu};
