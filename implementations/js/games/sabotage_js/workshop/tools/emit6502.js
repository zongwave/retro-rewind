"use strict";
/* Shared 6502 -> JS instruction emitter (adapted from the DD2 workshop). */
const { MN, MD, LEN } = require("./disasm6502.js");
const H=n=>"0x"+n.toString(16).toUpperCase();
const hx=(n,w)=>"$"+n.toString(16).toUpperCase().padStart(w,"0");
// 有效地址计算 + 其总线助读（操作数字节以字面量形式取指）
function eaCode(md,b,store){
  // 与解释器 ea() 的取指/助读逐周期对齐：每个操作数字节都过 fetchConst(字面量)
  // （占一个取指总线周期、推进 pc），页跨界/写模式的助读用 read(地址)。
  const z=b[1]||0, w=(b[2]||0)<<8|z;
  switch(md){
    case 'z': return {s:`const ea=c.fetchConst(${H(z)});`, ea:"ea"};
    case 'X': return {s:`const eb=c.fetchConst(${H(z)}); c.read(eb); const ea=(eb+c.x)&0xFF;`, ea:"ea"};
    case 'Y': return {s:`const eb=c.fetchConst(${H(z)}); c.read(eb); const ea=(eb+c.y)&0xFF;`, ea:"ea"};
    case 'a': return {s:`const elo=c.fetchConst(${H(z)}), ehi=c.fetchConst(${H(b[2]||0)}); const ea=(ehi<<8)|elo;`, ea:"ea"};
    case 'A': case 'B': { const R=md==='A'?"c.x":"c.y";
      return {s:`const elo=c.fetchConst(${H(z)}), ehi=c.fetchConst(${H(b[2]||0)});`
             + `const eb=(ehi<<8)|elo, ea=(eb+${R})&0xFFFF;`
             + `if(((ea&0xFF00)!==(eb&0xFF00))${store?"||true":""}) c.read((eb&0xFF00)|(ea&0xFF));`, ea:"ea"}; }
    case 'I': return {s:`const ez=c.fetchConst(${H(z)}); c.read(ez); const ep=(ez+c.x)&0xFF;`
                    + `const elo=c.read(ep), ehi=c.read((ep+1)&0xFF); const ea=(ehi<<8)|elo;`, ea:"ea"};
    case 'J': return {s:`const ez=c.fetchConst(${H(z)}); const elo=c.read(ez), ehi=c.read((ez+1)&0xFF);`
                    + `const eb=(ehi<<8)|elo, ea=(eb+c.y)&0xFFFF;`
                    + `if(((ea&0xFF00)!==(eb&0xFF00))${store?"||true":""}) c.read((eb&0xFF00)|(ea&0xFF));`, ea:"ea"};
    case 'i': case 'm': case 'r': case 'c': return {s:"const ea=0;", ea:"ea"};
    default: throw new Error("eaCode: mode "+md);
  }
}
function opndCode(md,b){
  if(md==='i') return {s:`const v=c.fetchConst(${H(b[1]||0)});`, v:"v"};
  if(md==='c') return {s:"", v:"c.a"};
  const e=eaCode(md,b,false);
  return {s:e.s+`const v=c.read(${e.ea});`, v:"v"};
}
const LD={lda:"c.a",ldx:"c.x",ldy:"c.y"};
const ST={sta:"c.a",stx:"c.x",sty:"c.y",sax:"(c.a&c.x)"};
const ALU={
  ora:"c.a|=v; c.nz(c.a);", and:"c.a&=v; c.nz(c.a);", eor:"c.a^=v; c.nz(c.a);",
  adc:"c.adc(v);", sbc:"c.sbc(v);", cmp:"c.cmp(c.a,v);", cpx:"c.cmp(c.x,v);", cpy:"c.cmp(c.y,v);",
  axs:"const t=(c.a&c.x)-v; c.c=t>=0?1:0; c.x=t&0xFF; c.nz(c.x);",
  bit:"c.v=(v>>6)&1; c.z=(v&c.a)?0:1; c.n=v>>7;"
};
const RMW={
  asl:"v=c.asl(v);", lsr:"v=c.lsr(v);", rol:"v=c.rol(v);", ror:"v=c.ror(v);",
  dec:"v=(v-1)&0xFF; c.nz(v);", inc:"v=(v+1)&0xFF; c.nz(v);",
  slo:"v=c.asl(v); c.a|=v; c.nz(c.a);", sre:"v=c.lsr(v); c.a^=v; c.nz(c.a);",
  rla:"v=c.rol(v); c.a&=v; c.nz(c.a);", rra:"v=c.ror(v); c.adc(v);",
  dcp:"v=(v-1)&0xFF; c.cmp(c.a,v);", isb:"v=(v+1)&0xFF; c.adc(v);"
};
const BR={bpl:"c.n===0",bmi:"c.n===1",bvc:"c.v===0",bvs:"c.v===1",bcc:"c.c===0",bcs:"c.c===1",
  bne:"c.z===0",beq:"c.z===1"};
// 隐含指令：body 前的固定总线 choreography；D=c.readConst(c.pc,下一字节字面量)
const IMPL={
  tay:"D c.y=c.a; c.nz(c.y);",  tax:"D c.x=c.a; c.nz(c.x);",  txa:"D c.a=c.x; c.nz(c.a);",
  tya:"D c.a=c.y; c.nz(c.a);",  tsx:"D c.x=c.sp; c.nz(c.x);",  txs:"D c.sp=c.x;",
  iny:"D c.y=(c.y+1)&0xFF; c.nz(c.y);", dey:"D c.y=(c.y-1)&0xFF; c.nz(c.y);",
  inx:"D c.x=(c.x+1)&0xFF; c.nz(c.x);", dex:"D c.x=(c.x-1)&0xFF; c.nz(c.x);",
  clc:"D c.c=0;", sec:"D c.c=1;", cli:"D c.i=0;", sei:"D c.i=1;", clv:"D c.v=0;",
  cld:"D c.d=0;", sed:"D c.d=1;",
  php:"D c.push(c.status|0x30);", pha:"D c.push(c.a);",
  pla:"D c.read(0x100|c.sp); c.a=c.pull(); c.nz(c.a);",
  plp:"D c.read(0x100|c.sp); c.setFlagsFromStack(c.pull());",
  rts:"D c.read(0x100|c.sp); const lo=c.pull(),hi=c.pull(); c.pc=((hi<<8)|lo); T c.pc=(c.pc+1)&0xFFFF;",
  rti:"D c.read(0x100|c.sp); c.setFlagsFromStack(c.pull()); const lo=c.pull(),hi=c.pull(); c.pc=(hi<<8)|lo;",
  kil:"c.crashed=true;"
};
// 单指令展开。a=CPU 地址 phys=物理偏移 b=指令字节 nb=下一字节字面量
function emit(a,phys,b,nb){
  const op=b[0], mn=MN[op], md=MD[op], len=LEN[md];
  const L=[];
  L.push(`c.fetchConst(${H(op)});`);                       // 取指周期：操作码即字面量
  const nxtIsCross=(((a+len)&0x1FFF)===0);                 // 尾随助读落到下一个 8K 窗口
  const D=`c.readConst(c.pc,${H(nb)});`;
  const body=()=>{
    if(LD[mn]!==undefined){ const {s,v}=opndCode(md,b); return `${s} ${LD[mn]}=v; c.nz(v);` ; }
    if(mn==="lax"){ const {s,v}=opndCode(md,b); return `${s} c.a=c.x=v; c.nz(v);`; }
    if(ST[mn]!==undefined){ const e=eaCode(md,b,true); return `${e.s} c.write(${e.ea},${ST[mn]});`; }
    if(ALU[mn]!==undefined){ const {s,v}=opndCode(md,b); return `${s} ${ALU[mn]}`; }
    if(RMW[mn]!==undefined){
      if(md==='c') return `D c.a=(()=>{let v=c.a; ${RMW[mn]} return v;})();`;
      const e=eaCode(md,b,true);
      return `${e.s} const v0=c.read(${e.ea}); c.write(${e.ea},v0); let v=v0; ${RMW[mn]} c.write(${e.ea},v);`;
    }
    if(BR[mn]!==undefined){
      const off=(b[1]||0), so=off<0x80?off:off-256;
      return `const bo=c.fetchConst(${H(off)}); if(${BR[mn]}){ if(c.onTakenBranch)c.onTakenBranch();`
           + ` c.readConst(c.pc,${H(nb)}); const t=(c.pc+${H(so&0xFFFF)})&0xFFFF;`
           + ` if((t&0xFF00)!==(c.pc&0xFF00)) c.read((c.pc&0xFF00)|(t&0xFF)); c.pc=t; }`;
    }
    switch(mn){
      case "anc": return `const iv=c.fetchConst(${H(b[1]||0)}); c.a&=iv; c.nz(c.a); c.c=c.n;`;
      case "alr": return `const iv=c.fetchConst(${H(b[1]||0)}); c.a=c.lsr(c.a&iv);`;
      case "arr": return `const iv=c.fetchConst(${H(b[1]||0)}); const t=c.a&iv; c.a=((t>>1)|(c.c<<7))&0xFF;`
                       + ` c.nz(c.a); c.c=c.a>>6; c.v=((c.a>>6)^(c.a>>5))&1;`;
      case "xaa": return `const iv=c.fetchConst(${H(b[1]||0)}); c.a=c.a&c.x&iv; c.nz(c.a);`;
      case "nop":
        if(md==='m') return D;
        if(md==='i') return `c.fetchConst(${H(b[1]||0)});`;
        { const e=eaCode(md,b,false); return `${e.s} c.read(${e.ea});`; }
      case "jmp": {
        if(md==='a') return `const jlo=c.fetchConst(${H(b[1]||0)}),jhi=c.fetchConst(${H(b[2]||0)}); c.pc=(jhi<<8)|jlo;`;
        throw new Error("jmp mode "+md);
      }
      case "jmpi": return `const jlo=c.fetchConst(${H(b[1]||0)}),jhi=c.fetchConst(${H(b[2]||0)});`
                        + ` const jp=(jhi<<8)|jlo, jl=c.read(jp), jh=c.read((jp&0xFF00)|((jp+1)&0xFF)); c.pc=(jh<<8)|jl;`;
      case "jsr": {
        // RTS 的尾随助读会落到这里操作数高字节的地址上：那一个字节记进常量表，
        // 内存镜像里的这片代码随后被抹掉，值只能来自编译期。
        return `const slo=c.fetchConst(${H(b[1]||0)}); c.read(0x100|c.sp); const sr=c.pc;`
             + ` c.push(sr>>8); c.push(sr&0xFF); const shi=c.readConst(c.pc,${H(b[2]||0)}); c.pc=(shi<<8)|slo;`;
      }
      case "brk": return `c.fetchConst(${H(nb)}); c.interruptSequence(0xFFFE,true);`;
      case "las": { const e=eaCode(md,b,true); return `${e.s} const v=c.read(${e.ea})&c.sp; c.a=c.x=c.sp=v; c.nz(v);`; }
      case "kil": return `c.crashed=true;`;
      case "rti": case "rts": case "tay": case "tax": case "txa": case "tya": case "tsx": case "txs":
      case "iny": case "dey": case "inx": case "dex": case "clc": case "sec": case "cli": case "sei":
      case "clv": case "cld": case "sed": case "php": case "pha": case "pla": case "plp":
        return IMPL[mn];
      default: throw new Error("no emitter for "+mn+" mode "+md+" (op $"+op.toString(16)+")");
    }
  };
  let s=body();
  // T = RTS 的尾随助读：地址来自栈上返回地址，编译期不可知，
  // 由 bus.codeConst（编译期常量表）提供字节值，内存镜像里那片代码已被抹掉。
  s=s.replace(/\bD\b/g,D).replace(/\bT\b/g, "c.read(c.pc);");
  L.push("{ "+s.replace(/\s+/g," ").trim()+" }");   // 每条指令一个作用域，临时名互不干扰
  return L.map(x=>"  "+x).join("\n");
}

module.exports={emit,MN,MD,LEN};
