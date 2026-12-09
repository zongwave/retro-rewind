"use strict";
/* NMOS 6502 (2A03) core — jsnes-cycle-parallel model.
 *
 * Bus contract: exactly one bus.read/bus.write call per 2A03 cycle, with the
 * *same access sequence* as the golden oracle (jsnes v3 emulate()): implied
 * opcodes end with a discarded read of PC; zp,x/y do a dummy read of the
 * unindexed base; abs,x/y and (zp),y do a fixup dummy on page-cross or store;
 * RMW reads, writes back the old byte, then writes the new one; JSR/RTS/RTI/
 * PLA/PLP carry their stack dummies; branches do their taken/cross dummies.
 * The machine derives all PPU/APU timing from these calls (+3 dots per
 * access), so access-count parity with the oracle IS the timing contract.
 *
 * Flag/ALU semantics are the Klaus-Dormann-verified logic from the hwref core
 * (see mos6502_hwref.js, still green on _tests/_klaus6502.js semantics); only
 * the bus choreography and the jsnes-defined undocumented-op quirks
 * (ARR's C/V, ALR, ANE mask) follow the oracle here.
 *
 * Interrupts: the machine owns the two-generation NMI/IRQ sampling
 * (prevNeedNmi/prevRunIrq, cycle-end). At instruction end it calls
 * cpu.onEnd() and may set cpu.pendingNmi/pendingIrq; the next step() runs
 * the 7-cycle interrupt sequence (2 dummy fetches, PC/status pushes with
 * NMI hijack, vector reads). Taken branches call cpu.onTakenBranch() so the
 * machine can implement the "branch swallows a fresh IRQ" quirk.
 */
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

const MNP=T.map(e=>e.slice(0,e.indexOf(',')));
const MDP=T.map(e=>e.slice(e.indexOf(',')+1));

const WR=new Set(["sta","stx","sty","sax","asl","lsr","rol","ror","dec","inc",
  "slo","sre","rla","rra","dcp","isb","sha","shx","shy","las"]);

class Cpu{
  constructor(bus){
    this.bus=bus;
    this.a=0;this.x=0;this.y=0;this.sp=0;this.pc=0x8000; // oracle inits PC at $8000; reset's dummy fetches read from there
    this.c=0;this.z=1;this.i=1;this.d=0;this.v=0;this.n=0;this.b=1; // b: bit-4 shadow; never written after reset (PLP/RTI ignore bits 4/5, pushes don't touch it)
    this.accesses=0;this.crashed=false;this.resetPending=false;
    this.pendingNmi=false;this.pendingIrq=false;this.dataBus=0;
    // translated-block fast path (wired by machine; null = pure interpreter)
    this.blocks=null;this.physOf=null;this.blockStop=null;this.trInstr=0;this.intInstr=0;this.blockHits=null;this.traceEntries=null;this.compiledProven=null;this.onWild=null;this.wildSeen={};
    // 编译产物路径（tools/compile_prg.js 生成的 JS 游戏逻辑）：非 null 时 pc>=$8000
    // 一律由生成的函数执行，**没有解释器兜底**，缺函数直接抛。
    this.compiled=null;this.cmpEdges=0;this.cmpBlocks=0;
    this.onEnd=null;this.onTakenBranch=null;this.hijackNmi=null;this.releaseIrq=null;
  }
  get status(){ return 0x20|(this.n?0x80:0)|(this.v?0x40:0)|(this.d?8:0)|(this.b?0x10:0)|(this.i?4:0)|(this.z?2:0)|(this.c?1:0); }
  set status(s){ this.c=s&1;this.z=s&2?1:0;this.i=s&4?1:0;this.d=s&8?1:0;this.b=s&0x10?1:0;this.v=s&0x40?1:0;this.n=s&0x80?1:0; }
  // PLP/RTI: bits 4/5 (B and unused) are ignored when pulling status from the stack.
  setFlagsFromStack(s){ this.c=s&1;this.z=s&2?1:0;this.i=s&4?1:0;this.d=s&8?1:0;this.v=s&0x40?1:0;this.n=s&0x80?1:0; }

  read(a){ this.accesses++; this.dataBus=this.bus.read(a&0xFFFF)&0xFF; return this.dataBus; }
  write(a,v){ this.accesses++; this.dataBus=v&0xFF; this.bus.write(a&0xFFFF,this.dataBus); }
  fetch(){ const v=this.read(this.pc); this.pc=(this.pc+1)&0xFFFF; return v; }
  // 编译产物专用：同一个取指周期（accesses/数据总线/PPU 点距一样），但字节值来自
  // 编译期常量而不是内存镜像。游戏编译成 JS 后，指令的操作数就是 JS 里的字面量。
  readConst(a,v){ this.accesses++; this.dataBus=this.bus.read(a&0xFFFF,v)&0xFF; return this.dataBus; }
  fetchConst(v){ const x=this.readConst(this.pc,v); this.pc=(this.pc+1)&0xFFFF; return x; }
  push(v){ this.write(0x100|this.sp,v); this.sp=(this.sp-1)&0xFF; }
  pull(){ this.sp=(this.sp+1)&0xFF; return this.read(0x100|this.sp); }
  nz(v){ v&=0xFF; this.z=v?0:1; this.n=v>>7; }

  // ea(mode, write) -> effective address, performing the oracle's addressing
  // bus cycles. _cross flags a page crossing for load-cycle purposes.
  ea(md,w){
    switch(md){
      case 'z': return this.fetch();
      case 'X': { const b=this.fetch(); this.read(b); return (b+this.x)&0xFF; }
      case 'Y': { const b=this.fetch(); this.read(b); return (b+this.y)&0xFF; }
      case 'a': { const lo=this.fetch(); return (this.fetch()<<8)|lo; }
      case 'A': case 'B': {
        const lo=this.fetch(), hi=this.fetch(), base=(hi<<8)|lo;
        const a=(base+(md==='A'?this.x:this.y))&0xFFFF;
        this._cross=((a&0xFF00)!==(base&0xFF00));
        if(this._cross||w) this.read((base&0xFF00)|(a&0xFF));
        return a;
      }
      case 'I': { const z=this.fetch(); this.read(z); const p=(z+this.x)&0xFF;
        const lo=this.read(p); return (this.read((p+1)&0xFF)<<8)|lo; }
      case 'J': { const p=this.fetch(); const lo=this.read(p); const hi=this.read((p+1)&0xFF);
        const base=(hi<<8)|lo, a=(base+this.y)&0xFFFF;
        this._cross=((a&0xFF00)!==(base&0xFF00));
        if(this._cross||w) this.read((base&0xFF00)|(a&0xFF));
        return a; }
      default: return 0;
    }
  }
  opnd(md){ return md==='i'?this.fetch():this.read(this.ea(md,false)); }
  rmw(md){ const a=this.ea(md,true); const v=this.read(a); this.write(a,v);
    const F=this._rmwFn; const nv=F(v); this.write(a,nv); return nv; }

  adc(v){ if(this.d){ const a0=this.a; let lo=(this.a&0xF)+(v&0xF)+this.c, hi=(this.a>>4)+(v>>4);
      if(lo>9){hi++;lo+=6;} if(hi>9)hi+=6; this.c=hi>0xF?1:0;
      this.a=((hi<<4)|(lo&0xF))&0xFF;
      this.v=((~(a0^v)&(a0^this.a))>>7)&1; this.nz(this.a); return; }
    const t=this.a+v+this.c; this.c=t>255?1:0;
    this.v=((~(this.a^v)&(this.a^(t&0xFF)))>>7)&1; this.a=t&0xFF; this.nz(this.a); }
  sbc(v){ if(this.d){ const a0=this.a; let lo=(this.a&0xF)-(v&0xF)-(1-this.c), hi=(this.a>>4)-(v>>4);
      if(lo<0){lo+=10;hi--;} let cc; if(hi<0){hi+=10;cc=0;}else cc=1;
      this.a=((hi<<4)|lo)&0xFF; this.c=cc;
      this.v=(((a0^v)&(a0^this.a))>>7)&1; this.nz(this.a); return; }
    const t=this.a+(~v&0xFF)+this.c; this.c=t>255?1:0;
    this.v=(((this.a^v)&(this.a^(t&0xFF)))>>7)&1; this.a=t&0xFF; this.nz(this.a); }
  cmp(r,v){ this.c=r>=v?1:0; this.nz(r-v); }
  asl(v){ this.c=v>>7; v=(v<<1)&0xFF; this.nz(v); return v; }
  lsr(v){ this.c=v&1; v>>=1; this.nz(v); return v; }
  rol(v){ const c=this.c; this.c=v>>7; v=((v<<1)|c)&0xFF; this.nz(v); return v; }
  ror(v){ const c=this.c; this.c=v&1; v=(v>>1)|(c<<7); this.nz(v); return v; }

  interruptSequence(vector,isBrk){
    if(!isBrk){ this.read(this.pc); this.read(this.pc); }
    this.push(this.pc>>8); this.push(this.pc&0xFF);
    if(this.hijackNmi&&this.hijackNmi()){ vector=0xFFFA; }
    else if(!isBrk&&this.releaseIrq) this.releaseIrq();
    this.push((this.status&0xcf)|(isBrk?0x30:0x20));
    this.i=1;
    const lo=this.read(vector); const hi=this.read(vector+1);
    this.pc=(hi<<8)|lo;
    this.postInterrupt=true; // machine clears prevNeedNmi/prevRunIrq
  }

  step(){
    if(this.crashed) return 0;
    if(this.resetPending){ this.resetPending=false; this.sp=0;
      // The oracle's reset runs the generic interrupt sequence, so
      // it includes the two dummy opcode fetches (7 cycles total).
      this.read(this.pc); this.read(this.pc);
      this.read(0x100|this.sp); this.sp=(this.sp-1)&0xFF;
      this.read(0x100|this.sp); this.sp=(this.sp-1)&0xFF;
      this.read(0x100|this.sp); this.sp=(this.sp-1)&0xFF;
      const lo=this.read(0xFFFC); const hi=this.read(0xFFFD);
      this.pc=(hi<<8)|lo; this.i=1;
      this.postInterrupt=true; return; }
    if(this.pendingNmi||this.pendingIrq){ this.pendingNmi=this.pendingIrq=false;
      this.interruptSequence(0xFFFE,false); return; }
    if(this.compiled){
      if(this.pc>=0x8000){
        const ph=this.physOf(this.pc);
        const fn=ph>=0?this.compiled[ph]:null;
        if(!fn) throw new Error("compiled mode: pc$"+this.pc.toString(16)+
          " (phys "+(ph<0?"ram":ph)+") 没有对应的编译产物——不允许退回解释器执行 ROM");
        this.cmpBlocks++;
        // 兜底桩命中 = wild 入口（真 ROM 正常控制流不该落到非指令边界/数据字节）。
        // 上报一次/地址，供页面显示调试信息；不影响执行（语义仍与解释器逐位一致）。
        if(this.compiledProven&&!this.compiledProven[ph]&&this.onWild&&!this.wildSeen[ph]){
          this.wildSeen[ph]=1; try{this.onWild(this.pc,ph);}catch(e){} }
        fn(this); return;
      }
      // pc<0x8000：游戏启动时自己写进 RAM 的存根（$07F0 STA $4000 / $07F3 RTS），
      // 没有 ROM 字节可编译，按设计留在解释器路径。
    }
    if(this.blocks){
      const ph=this.physOf(this.pc);
      const blk=ph>=0?this.blocks[ph]:null;
      if(blk){ if(this.blockHits&&!this.blockHits[ph]) this.blockHits[ph]=1; else if(this.blockHits) this.blockHits[ph]++;
        if(typeof blk==="function") blk(this); else this.runBlock(blk); return; }
      if(this.traceEntries&&ph>=0) this.traceEntries[ph]=1;
    }
    this.intInstr++;
    const op=this.fetch(), e=T[op], cm=e.indexOf(','), mn=e.slice(0,cm), md=e[cm+1];
    this.exec(mn,md,op);
    if(this.onEnd) this.onEnd();
  }

  // Pre-decoded straight-line run generated from the ROM disassembly
  // (tools/tr_gen.js). Executes the exact opcode bytes the interpreter would
  // fetch at these physical PRG offsets; stops like a single step() boundary:
  // pending interrupt, frame end, crash, or block end.
  // Entry point used by the generated transliterated JS functions
  // (translated/js/banks.gen.js, tools/tr_render.js; named `tr` because `x`
  // is taken by the X register): execute exactly the
  // instruction whose opcode byte is `op`, with the same bus access sequence
  // the interpreter would perform. Returns true when the enclosing block must
  // stop (pending interrupt, frame end, crash) - mirroring one step() boundary.
  tr(op){
    const f=this.fetch();
    if(f!==op){ this.crashed=true; this.blockMismatch="pc$"+((this.pc-1)&0xFFFF).toString(16)+" want "+op+" got "+f; return true; }
    this.exec(MNP[op],MDP[op],op);
    this.trInstr++;
    if(this.onEnd) this.onEnd();
    return this.crashed||this.pendingIrq||this.pendingNmi||(this.blockStop?this.blockStop():false);
  }

  // 编译块的指令间边界：与解释器 runBlock 完全同一顺序——
  // 先补 onEnd（机器在这里采样中断），再看中断/崩溃/帧结束。
  edge(){ this.cmpEdges++; if(this.onEnd)this.onEnd();
    return this.crashed||this.pendingNmi||this.pendingIrq||(this.blockStop&&this.blockStop()); }

  runBlock(blk){
    for(let k=0;k<blk.length;k++){
      const op=this.fetch();
      if(op!==blk[k]){ this.crashed=true; this.blockMismatch="pc$"+((this.pc-1)&0xFFFF).toString(16)+" want "+blk[k]+" got "+op; return; }
      this.exec(MNP[op],MDP[op],op);
      this.trInstr++;
      if(this.onEnd) this.onEnd();
      if(this.pendingIrq||this.pendingNmi||this.crashed) return;
      if(this.blockStop&&this.blockStop()) return;
    }
  }

  branch(cond){
    const off=this.fetch();
    if(!cond) return;
    if(this.onTakenBranch) this.onTakenBranch();
    this.read(this.pc);
    const t=(this.pc+(off<0x80?off:off-256))&0xFFFF;
    if((t&0xFF00)!==(this.pc&0xFF00)) this.read((this.pc&0xFF00)|(t&0xFF));
    this.pc=t;
  }

  exec(mn,md,op){
    const W=WR.has(mn);
    switch(mn){
      case "lda": { const v=this.opnd(md); this.a=v; this.nz(v); return; }
      case "ldx": { const v=this.opnd(md); this.x=v; this.nz(v); return; }
      case "ldy": { const v=this.opnd(md); this.y=v; this.nz(v); return; }
      case "lax": { const v=this.opnd(md); this.a=this.x=v; this.nz(v); return; }
      case "sta": case "stx": case "sty": case "sax": {
        const v=mn==="sta"?this.a:mn==="stx"?this.x:mn==="sty"?this.y:(this.a&this.x);
        this.write(this.ea(md,true),v); return; }
      case "ora": { const v=this.opnd(md); this.a|=v; this.nz(this.a); return; }
      case "and": { const v=this.opnd(md); this.a&=v; this.nz(this.a); return; }
      case "eor": { const v=this.opnd(md); this.a^=v; this.nz(this.a); return; }
      case "adc": { this.adc(this.opnd(md)); return; }
      case "sbc": { this.sbc(this.opnd(md)); return; }
      case "cmp": { this.cmp(this.a,this.opnd(md)); return; }
      case "cpx": { this.cmp(this.x,this.opnd(md)); return; }
      case "cpy": { this.cmp(this.y,this.opnd(md)); return; }
      case "axs":  { const v=this.opnd(md); const t=(this.a&this.x)-v; this.c=t>=0?1:0; this.x=t&0xFF; this.nz(this.x); return; }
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
        if(md==='c'){ this.read(this.pc); this.a=F(this.a); return; }
        this._rmwFn=F; this.rmw(md); return; }
      case "dec": this._rmwFn=v=>{const r=(v-1)&0xFF;this.nz(r);return r;}; this.rmw(md); return;
      case "inc": this._rmwFn=v=>{const r=(v+1)&0xFF;this.nz(r);return r;}; this.rmw(md); return;
      case "slo": this._rmwFn=v=>{v=this.asl(v);this.a|=v;this.nz(this.a);return v;}; this.rmw(md); return;
      case "sre": this._rmwFn=v=>{v=this.lsr(v);this.a^=v;this.nz(this.a);return v;}; this.rmw(md); return;
      case "rla": this._rmwFn=v=>{v=this.rol(v);this.a&=v;this.nz(this.a);return v;}; this.rmw(md); return;
      case "rra": this._rmwFn=v=>{v=this.ror(v);this.adc(v);return v;}; this.rmw(md); return;
      case "dcp": this._rmwFn=v=>{v=(v-1)&0xFF;this.cmp(this.a,v);return v;}; this.rmw(md); return;
      case "isb": this._rmwFn=v=>{v=(v+1)&0xFF;this.adc(v);return v;}; this.rmw(md); return;
      case "anc": { this.a&=this.fetch(); this.nz(this.a); this.c=this.n; return; }
      case "alr": { this.a=this.lsr(this.a&this.fetch()); return; }
      case "arr": { const t=this.a&this.fetch();
        this.a=((t>>1)|(this.c<<7))&0xFF; this.nz(this.a);
        this.c=this.a>>6; this.v=((this.a>>6)^(this.a>>5))&1; return; }
      case "xaa": { this.a=this.a&this.x&this.fetch(); this.nz(this.a); return; }
      case "bit": { const v=this.opnd(md); this.v=(v>>6)&1; this.z=(v&this.a)?0:1; this.n=v>>7; return; }
      case "jmp": { this.pc=md==='p'?this.ind():this.fetch16(); return; }
      case "jmpi":{ const lo=this.fetch(),hi=this.fetch(),ptr=(hi<<8)|lo;
        const l=this.read(ptr); const h=this.read((ptr&0xFF00)|((ptr+1)&0xFF));
        this.pc=(h<<8)|l; return; }
      case "jsr": { const lo=this.fetch(); this.read(0x100|this.sp);
        const r=this.pc; this.push(r>>8); this.push(r&0xFF);
        const hi=this.read(this.pc); this.pc=(hi<<8)|lo; return; }
      case "rts": { this.read(this.pc); this.read(0x100|this.sp);
        const lo=this.pull(); const hi=this.pull(); this.pc=((hi<<8)|lo);
        this.read(this.pc); this.pc=(this.pc+1)&0xFFFF; return; }
      case "rti": { this.read(this.pc); this.read(0x100|this.sp);
        this.setFlagsFromStack(this.pull()); const lo=this.pull(); const hi=this.pull();
        this.pc=(hi<<8)|lo; return; }
      case "brk": { this.fetch(); this.interruptSequence(0xFFFE,true); return; }
      case "php": { this.read(this.pc); this.push(this.status|0x30); return; }
      case "plp": { this.read(this.pc); this.read(0x100|this.sp); this.setFlagsFromStack(this.pull()); return; }
      case "pha": { this.read(this.pc); this.push(this.a); return; }
      case "pla": { this.read(this.pc); this.read(0x100|this.sp);
        this.a=this.pull(); this.nz(this.a); return; }
      case "tay": this.read(this.pc); this.y=this.a; this.nz(this.y); return;
      case "tax": this.read(this.pc); this.x=this.a; this.nz(this.x); return;
      case "txa": this.read(this.pc); this.a=this.x; this.nz(this.a); return;
      case "tya": this.read(this.pc); this.a=this.y; this.nz(this.a); return;
      case "tsx": this.read(this.pc); this.x=this.sp; this.nz(this.x); return;
      case "txs": this.read(this.pc); this.sp=this.x; return;
      case "iny": this.read(this.pc); this.y=(this.y+1)&0xFF; this.nz(this.y); return;
      case "dey": this.read(this.pc); this.y=(this.y-1)&0xFF; this.nz(this.y); return;
      case "inx": this.read(this.pc); this.x=(this.x+1)&0xFF; this.nz(this.x); return;
      case "dex": this.read(this.pc); this.x=(this.x-1)&0xFF; this.nz(this.x); return;
      case "clc": this.read(this.pc); this.c=0; return;
      case "sec": this.read(this.pc); this.c=1; return;
      case "cli": this.read(this.pc); this.i=0; return;
      case "sei": this.read(this.pc); this.i=1; return;
      case "clv": this.read(this.pc); this.v=0; return;
      case "cld": this.read(this.pc); this.d=0; return;
      case "sed": this.read(this.pc); this.d=1; return;
      case "las": { const v=this.read(this.ea(md,true))&this.sp; this.a=this.x=this.sp=v; this.nz(v); return; }
      case "nop": { if(md==='m'){this.read(this.pc);return;} if(md==='i')this.fetch(); else this.read(this.ea(md,false)); return; }
      case "kil": this.crashed=true; return;
      default: throw new Error("unimplemented mnemonic "+mn+" (op $"+op.toString(16)+")");
    }
  }
  fetch16(){ const lo=this.fetch(); return (this.fetch()<<8)|lo; }
}
module.exports={Cpu};
