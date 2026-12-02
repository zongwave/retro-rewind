"use strict";
/* 6502 → JS 编译器（arcade-js 路线第一阶段：机器形状的真 JS，不取指、不译码）。
 *
 * 输入 translated/blocks.json（ROM→JS 的块边界）+ 真 ROM 字节（只在构建期读）。
 * 输出 game/gen/dd2.prg.gen.js：每个基本块一个 JS 函数，块内每条指令展开成
 * 真 JS 语句——地址/立即数/分支偏移都是**字面量**，运行期不再从内存镜像取指令；
 * 取指周期的总线副作用（周期计数、APU/PPU 推进、数据总线电平）用
 * c.fetchConst(字面量)/c.readConst(地址,字面量) 保留，因此时序仍与 oracle 对齐。
 *
 * 同步产出 game/gen/dd2.codeconst.gen.js：编译期常量表（phys→字节），只覆盖
 * 无法在发射点写成字面量的指令流读（RTS 尾随助读落在调用方 JSR 操作数高字节上、
 * 以及跨 8K 窗口边界的尾随助读）。machine.enableCompiled() 用它把 PRG 代码段
 * 从内存镜像里抹掉——抹掉后仍能逐帧复现，才是"逻辑已在 JS 里"的证据。
 */
const fs=require("fs"), path=require("path");
const R=p=>path.join(__dirname,"..",p);
const src=fs.readFileSync(R("core/cpu/mos6502.js"),"utf8");
const T=src.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
const MN=T.map(e=>e.slice(0,e.indexOf(',')));
const MD=T.map(e=>e.slice(e.indexOf(',')+1));
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const romBuf=require("./rom_image.js").readRom(process.argv.slice(2)); // gen 重建(默认) / --rom 文件(开发期显式)
const prg16=romBuf[4], prg=romBuf.subarray(16,16+prg16*16384);
const blocks=JSON.parse(fs.readFileSync(R("translated/blocks.json"),"utf8"));
const meta=JSON.parse(fs.readFileSync(R("translated/meta.json"),"utf8"));
const nameByPhys={};
for(const b in meta.banks) for(const k in meta.banks[b].blockMeta) nameByPhys[k]=meta.banks[b].blockMeta[k].name;

const H=n=>"0x"+n.toString(16).toUpperCase();
const hx=(n,w)=>"$"+n.toString(16).toUpperCase().padStart(w,"0");
const codeConst=new Map();      // phys -> byte（发射点写不出字面量的指令流读）
let codeBytes=0;

function opText(mn,md,b,nb){
  const w=(b[2]||0)<<8|(b[1]||0);
  switch(md){ case 'm':return ""; case 'c':return "a"; case 'i':return "#"+hx(b[1]||0,2);
    case 'z':return hx(b[1]||0,2); case 'X':return hx(b[1]||0,2)+",x"; case 'Y':return hx(b[1]||0,2)+",y";
    case 'a':return hx(w,4); case 'A':return hx(w,4)+",x"; case 'B':return hx(w,4)+",y";
    case 'I':return "("+hx(b[1]||0,2)+",x)"; case 'J':return "("+hx(b[1]||0,2)+"),y";
    default:return ""; }
}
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

// ================= 入口集：静态流闭合，所有指令边界都可派发 =================
// 帧尾/中断恢复点会落在块的**中间**（oracle 逐指令检查帧结束，编译块必须同语义），
// 编译模式又没有解释器兜底，所以：每条指令边界都必须是一个函数入口。
// 另补块尾落穿/分支目标/JSR 返回这些"反汇编没标签、动态轨迹没抓到"的入口
// （典型：reset $FF85 序列中段 $FF94——reset 只在构造期跑一次，--dump-entries 抓不到）。
const BRANCH=new Set(["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"]);
const TERM=new Set(["jmp","jmpi","jsr","rts","rti","brk","kil",...BRANCH]);
const starts=new Set(Object.keys(blocks).map(Number));
const prgLen=prg.length, bankTop=prgLen;
function addRegion(p0,work){ // 从 p0 解码到终止/已有入口；边界全部入 starts；返回终止候选
  let o=p0;
  while(o<prgLen&&!starts.has(o)){
    const op=prg[o], mn=MN[op], len=LEN[MD[op]];
    starts.add(o);
    if(TERM.has(mn)){
      if(BRANCH.has(mn)){ const off=prg[o+1]||0, so=off<0x80?off:off-256;
        work.push(o+len, o+len+so); }
      else if(mn==="jsr") work.push(o+len);       // JSR 返回点
      return;
    }
    o+=len;
  }
  if(o<prgLen&&starts.has(o)){ // 撞进已有入口的块：仍要扫其终止候选（下面从 blocks 全量补）
  }
}
{
  // 原始块的内部边界与终止候选
  const work=[];
  for(const k of Object.keys(blocks).map(Number)){
    let o=k;
    for(const op of blocks[k]){ const mn=MN[op], len=LEN[MD[op]]; starts.add(o);
      if(TERM.has(mn)){ if(BRANCH.has(mn)){ const off=prg[o+1]||0, so=off<0x80?off:off-256;
          work.push(o+len,o+len+so); } else if(mn==="jsr") work.push(o+len);
        o=-1; break; }
      o+=len; }
  }
  // 闭包迭代
  while(work.length){ const c=work.pop();
    if(c<0||c>=bankTop||starts.has(c)) continue;
    addRegion(c,work); }
}
const provenKeys=[...starts].sort((a,b)=>a-b);
// —— 全 PRG 兜底桩：任何还不是入口的字节都编成"单指令桩函数"（编译期解码、
// 操作数字面量，运行期不取指）。这保证编译派发的 pc≥$8000 覆盖是**静态完备**的：
// 不存在"没编到"的地址，wild/中段入口也能与解释器逐指令同语义。桩字节**不进**
// 抹零区间（它们可能正被当数据读；被证明是代码的区间才抹零）。
const stubKeys=[];
for(let phys=0;phys<prgLen;phys++) if(!starts.has(phys)) stubKeys.push(phys);
const keys=[...provenKeys,...stubKeys];

let out=`// Generated by tools/compile_prg.js — DO NOT EDIT BY HAND.
// 双截龙 II 的游戏逻辑：ROM 机器码编译成的 JS（arcade-js 路线）。
// 每条指令一个函数；操作数/地址/分支偏移全是字面量，运行期不取指、不译码。
// 取指/助读周期的总线副作用由 c.fetchConst/c.readConst(字面量) 保留，时序与 oracle 对齐；
// 中断/帧尾在每条指令边界经 c.edge() 采样，与逐指令执行的 oracle 同一语义。
"use strict";
const M = {};
`;
let lastBank=-1, nfn=0, nins=0;
for(const phys of keys){
  const bank=phys>>14, local=phys&0x3FFF;
  const origin=bank===prg16-1?0xC000:0x8000;
  const a0=local+origin;
  if(bank!==lastBank){ out+=`\n// ============ bank${bank} (phys ${hx(bank*0x4000,5)}.., CPU 基址 ${hx(origin,4)}) ============\n`; lastBank=bank; }
  const name=nameByPhys[phys]||("E"+(local+origin).toString(16).toUpperCase()) + (starts.has(phys)?"":"_S");
  const op=prg[phys]; if(op===undefined){ console.log("SKIP phys",phys); continue; }
  const len=LEN[MD[op]];
  const b=[...prg.subarray(phys,Math.min(phys+len,prgLen))]; while(b.length<len) b.push(0);
  const nb=prg[Math.min(phys+len,prgLen-1)];
  const hex=b.map(x=>x.toString(16).toUpperCase().padStart(2,"0")).join(" ");
  const isStub=!starts.has(phys);
  if(!isStub) out+=`\n// — ${name} @${hx(a0,4)} (phys ${hx(phys,5)}) — ${hex} ${MN[op].toUpperCase()} ${opText(MN[op],MD[op],b)}\n`;
  out+=`M[${phys}]=function ${name}(c){\n`;
  try{ out+=emit(a0,phys,b,nb)+"\n"; }
  catch(e){ console.log("EMIT FAIL phys",phys.toString(16),"cpu",a0.toString(16),"op",op.toString(16),MN[op],MD[op],e.message); throw e; }
  out+=`  c.edge();\n};\n`;
  codeBytes+=len; nins++; nfn++;
}
// proven 区间表：供运行期区分"真代码函数"与"兜底桩"（桩命中=可上报的调试事件）
{ const iv=[]; for(const k of provenKeys){ const e=k+LEN[MD[prg[k]]];
    const t=iv[iv.length-1]; if(t&&k<=t[1]) t[1]=Math.max(t[1],e); else iv.push([k,e]); }
  out+="M.__proven="+JSON.stringify(iv)+";\n"; }
out+=`\nmodule.exports = M;\n`;
fs.mkdirSync(R("game/gen"),{recursive:true});
fs.writeFileSync(R("game/gen/dd2.prg.gen.js"),out);
// 代码字节区间（供抹零/擦除校验用），相邻/重叠区间合并
const rawRanges=[]; for(const phys of provenKeys){ const op=prg[phys]; if(op===undefined) continue;
  rawRanges.push([phys,phys+LEN[MD[op]]]); }
rawRanges.sort((a,b)=>a[0]-b[0]);
const ranges=[]; for(const r of rawRanges){ const t=ranges[ranges.length-1];
  if(t&&r[0]<=t[1]) t[1]=Math.max(t[1],r[1]); else ranges.push([r[0],r[1]]); }
fs.writeFileSync(R("game/gen/dd2.code.ranges.json"),JSON.stringify(ranges));
// 指令流常量表：被编译代码字节的编译期镜像。运行期内存镜像里这些字节被抹成 0xFF，
// 任何对旧代码地址的"助读"（RTS 尾随读、跳表式数据读）仍从这张 JS 常量表取真值——
// 它是编译产物的一部分（数据），不再是"内存里的程序"。
const cct=new Int16Array(prgLen).fill(-1);
for(const [a,b2] of ranges) for(let o=a;o<b2;o++) cct[o]=prg[o];
const ccN=cct.filter(v=>v>=0).length;
fs.writeFileSync(R("game/gen/dd2.codeconst.gen.js"),
  `// Generated by tools/compile_prg.js — 指令流常量表：被编译代码字节的编译期镜像（-1=非代码）。\n`+
  `module.exports=JSON.parse(${JSON.stringify(JSON.stringify(Array.from(cct)))});\n`);
console.log("compiled fns:",nfn,"code bytes:",codeBytes,"codeConst bytes:",ccN,
  "ranges:",ranges.length,"proven:",provenKeys.length,"stubs:",stubKeys.length,"bytes out:",out.length);
