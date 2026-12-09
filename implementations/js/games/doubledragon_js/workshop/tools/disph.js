"use strict";
/* 按 phys 区间线性反汇编（用核心 SPEC，与执行语义同源）。
 * 用法: node tools/disph.js <physLoHex> <physHiHex> [--from 起始址] （址均为 phys） */
const fs=require("fs"),path=require("path");
const WS=path.join(__dirname,"..");
const romBuf=require("./rom_image.js").readRom([]);
const prg=romBuf.subarray(16);
const specSrc=fs.readFileSync(path.join(WS,"core","cpu","mos6502.js"),"utf8");
const T=specSrc.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
const MN=T.map(e=>e.slice(0,e.indexOf(',')));
const MD=T.map(e=>e.slice(e.indexOf(',')+1));
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const BR=new Set(["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"]);
const p2log=(ph)=>{const b=ph>>13,o=ph&0x1FFF;return (b&1)?0xA000+o:0x8000+o;};
const a=process.argv.slice(2);
let LO=parseInt(a[0],16), HI=parseInt(a[1],16);
const fi=a.indexOf("--from"); let pc=fi>=0?parseInt(a[fi+1],16):LO;
const hex=(n)=>n.toString(16).padStart(2,"0");
while(pc<HI){
  const op=prg[pc]; const mn=MN[op]||"???", md=MD[op]||"m"; const len=LEN[md]||1;
  const bs=[...prg.subarray(pc,pc+len)].map(hex).join(" ").padEnd(8," ");
  let arg="";
  if(md==="r"){const t=pc+2+((prg[pc+1]^0x80)-0x80);arg="ph$"+t.toString(16).padStart(5,"0");}
  else if(md==="c"||md==="i")arg="#$"+hex(prg[pc+1]);
  else if(md==="z")arg="$"+hex(prg[pc+1]);
  else if(md==="X")arg="$"+hex(prg[pc+1])+",X";
  else if(md==="Y")arg="$"+hex(prg[pc+1])+",Y";
  else if(md==="J")arg="($"+hex(prg[pc+1])+"),Y";
  else if(md==="I")arg="($"+hex(prg[pc+1])+",X)";
  else if(md==="a")arg=(mn==="jmpi"?"(":"")+"$"+hex(prg[pc+2])+hex(prg[pc+1])+(mn==="jmpi"?"?":"");
  else if(md==="A")arg="$"+hex(prg[pc+2])+hex(prg[pc+1])+",X";
  else if(md==="B")arg="$"+hex(prg[pc+2])+hex(prg[pc+1])+",Y";
  else if(md==="m")arg="";
  console.log(`$${(p2log(pc)).toString(16).padStart(4,"0")} ph$${pc.toString(16).padStart(5,"0")}  ${bs} ${mn.padEnd(6," ")} ${arg}`);
  pc+=len;
}
