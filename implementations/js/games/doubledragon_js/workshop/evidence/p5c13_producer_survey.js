"use strict";
/* P5c13 survey: attribute table 18 entries -> row-type handler family static survey */
const fs=require("fs"),path=require("path");
const WS="/home/ft/wzong/workspace/src/games/implementations/js/games/doubledragon_js/workshop";
const prg=require(path.join(WS,"tools/rom_image.js")).readRom([]).subarray(16);
const specSrc=fs.readFileSync(path.join(WS,"core","cpu","mos6502.js"),"utf8");
const T=specSrc.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
const MN=T.map(e=>e.slice(0,e.indexOf(',')));
const MD=T.map(e=>e.slice(e.indexOf(',')+1));
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const BR={bpl:1,bmi:1,bvc:1,bvs:1,bcc:1,bcs:1,bne:1,beq:1};
const at=(a)=>prg[a];
const u16=(a)=>at(a)|(at(a+1)<<8);
const h4=(n)=>n.toString(16).padStart(4,"0");
const h2=(n)=>n.toString(16).padStart(2,"0");
const TBL=0xae79, TN=18;
const FAMLO=0xae9d, FAMHI=0xb139;
const STORE=new Set(["sta","stx","sty","tsx","pha","php","pla","plp","txs","tax","tay","txa","tya","tsc"]);
const RMW=new Set(["asl","lsr","rol","ror","inc","dec"]);
function dec(a){
  const op=at(a),mn=MN[op]||("???$"+h2(op)),md=MD[op]||"m",len=LEN[md]||1;
  const o={a,mn,md,len,rd:null,wr:null,ctl:null,imm:null};
  const zp=(x)=>(x&0xff);
  if(md==="z"){o.rd=zp(at(a+1));}
  else if(md==="X"||md==="Y"){o.rd=zp(at(a+1));}
  else if(md==="I"||md==="J"){o.rd=zp(at(a+1));o.ind=!0;}
  else if(md==="a"){o.addr=u16(a+1);o.rd=o.addr;}
  else if(md==="A"||md==="B"){o.addr=u16(a+1);o.rd=o.addr;}
  else if(md==="c"||md==="i"){o.imm=at(a+1);}
  if(mn==="jmp"||mn==="jmpi"){o.ctl="jmp";}
  else if(mn==="jsr"){o.ctl="jsr";}
  else if(mn==="rts"||mn==="rti"){o.ctl="rts";}
  else if(BR[mn]){o.ctl="br";}
  if(STORE.has(mn)||RMW.has(mn)||/^(slo|rla|rra|sre)$/.test(mn))o.wr=o.rd;
  if(/^(inx|iny|dex|dey|clc|sec|cli|sei|cld|sed|nop|brk)$/.test(mn))o.wr=null;
  o.arg=(function(){
    if(md==="r")return "$"+h4((a+2+(((at(a+1)^0x80)-0x80)&0xffff))&0xffff);
    if(md==="c"||md==="i")return "#$"+h2(at(a+1));
    if(md==="z")return "$"+h2(at(a+1));
    if(md==="X")return "$"+h2(at(a+1))+",X";
    if(md==="Y")return "$"+h2(at(a+1))+",Y";
    if(md==="I")return "($"+h2(at(a+1))+",X)";
    if(md==="J")return "($"+h2(at(a+1))+"),Y";
    if(md==="a")return (mn==="jmpi"?"(":"")+"$"+h4(u16(a+1))+(mn==="jmpi"?"?":"");
    if(md==="A")return "$"+h4(u16(a+1))+",X";
    if(md==="B")return "$"+h4(u16(a+1))+",Y";
    return "";
  })();
  return o;
}
const ent=[];for(let k=0;k<TN;k++)ent.push(u16(TBL+2*k));
function walk(entry){
  const seen=new Set(),pcs=[],jsrs=new Set(),jmps=new Set(),ind=new Set(),outside=new Set(),loops=[];
  const branches=[];let maxPc=entry,minPc=entry;let stack=[[entry,0]];
  while(stack.length){
    let [pc,depth]=stack.pop();
    if(depth>64){loops.push("$"+h4(pc));continue;}
    while(true){
      if(pc<0||pc>0xffff){outside.add("oob:$"+h4(pc));break;}
      if(seen.has(pc))break;
      seen.add(pc);pcs.push(pc);maxPc=Math.max(maxPc,pc);minPc=Math.min(minPc,pc);
      const o=dec(pc);
      if(o.addr!==undefined&&(o.addr<0x8000||o.addr>=0xc000))outside.add("$"+h4(o.addr));
      if(o.wr!==null&&o.wr!==undefined&&o.wr>=0x2000)outside.add("wr:$"+h4(o.wr));
      if(o.ctl==="rts"){break;}
      if(o.ctl==="jmp"){
        if(o.md==="a"){if(o.addr>=FAMLO&&o.addr<FAMHI)pc=o.addr;else{outside.add("jmp:$"+h4(o.addr));jmps.add("$"+h4(o.addr));}continue;}
        ind.add("$"+h4(pc));break;}
      if(o.ctl==="jsr"){jsrs.add("$"+h4(o.addr));pc+=o.len;continue;}
      if(o.ctl==="br"){const t=(pc+2+(((at(pc+1)^0x80)-0x80)&0xffff))&0xffff;
        branches.push({at:pc,mn:o.mn,to:t});
        if(t>=FAMLO&&t<FAMHI)stack.push([t,depth+1]);else outside.add("br:$"+h4(t));
        pc+=o.len;continue;}
      pc+=o.len;
    }
  }
  pcs.sort((x,y)=>x-y);
  return {entry,pcs,jsrs:[...jsrs].sort(),jmps:[...jmps].sort(),ind:[...ind].sort(),
    outside:[...outside].sort(),branches,minPc,maxPc,
    reads:[...new Set(pcs.map(p=>dec(p)).filter(o=>o.rd!==null&&o.rd!==undefined&&o.wr!==o.rd).map(o=>o.rd))].sort((a,b)=>a-b),
    writes:[...new Set(pcs.map(p=>dec(p)).filter(o=>o.wr!==null&&o.wr!==undefined).map(o=>o.wr))].sort((a,b)=>a-b),
    mn:{}};
}
console.log("# table: addr $"+h4(TBL)+" n="+TN);
ent.forEach((v,k)=>console.log(`  head k=${String(k).padStart(2," ")} idx=${String(2*k).padStart(3," ")} -> $${h4(v)}`));
console.log("\n# per-handler walk (window $"+h4(FAMLO)+".."+h4(FAMHI)+")");
const byEntry={};
for(let k=0;k<TN;k++){
  const e=ent[k];
  if(byEntry[e]){console.log(`k=${k} -> $${h4(e)}  (same entry as k=${byEntry[e]})`);continue;}
  byEntry[e]=k;
  const w=walk(e);
  const m={};w.pcs.forEach(p=>{const n=dec(p).mn;m[n]=(m[n]||0)+1;});
  console.log(`k=${String(k).padStart(2," ")} entry=$${h4(e)} span=$${h4(w.minPc)}..$${h4(w.maxPc)} instrs=${String(w.pcs.length).padStart(3," ")} br=${w.branches.length} jsr=[${w.jsrs.join(" ")}] indJmp=[${w.ind.join(" ")}] jmpOut=[${w.jmps.join(" ")}] out=[${w.outside.join(" ")}]`);
  console.log(`     mn: ${Object.entries(m).sort((a,b)=>b[1]-a[1]).map(([k2,v2])=>k2+":"+v2).join(" ")}`);
  console.log(`     rd(zp)=${JSON.stringify(w.reads.map(x=>h2(x)))}`);
  console.log(`     wr     =${JSON.stringify(w.writes.map(x=>h4(x)))}`);
}
console.log("\n# byte ranges claimed");
const segs=Object.entries(byEntry).map(([k,w])=>null);
