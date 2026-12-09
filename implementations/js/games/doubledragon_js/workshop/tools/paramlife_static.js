"use strict";
/* P5b13 参数来源静态层（R-MOVE-2 取证第一半：不跑机器，只把「谁会写运动距离参数、
 * 值从哪里取、在什么闸门后面、所在 handler 是否调用运动内核」摊成表）。
 * 为什么需要静态层：P5b8/P5b12 的写手普查只看见**带内执行过**的 19 站/879 写；
 * 静态扫 bank4 得到 57 条对 $0316,X 的写指令 ⇒ 「带内没出现的写手」与「带内出现的写手
 * 属于哪个 handler」必须分开记账，否则参数生命周期表会有系统性的幸存者偏差。
 * 表来源全是 ROM 实字节：handler 入口取自 $80CA 向量表（索引=$43,x 低 7 位，×2 定标，
 * P5b9 已把 <<2 勘正为 ×2）；写手指令按 3 字节 abs,X 形态扫；值来源由 handler 入口
 * 起线性反汇编、跟踪最后一次给 A 赋值的指令得到（线性跟踪不解析分支，分支是否夹在中间
 * 记成 cond 标志，真正的逐例裁决交给动态层的预测命中）。 */
const fs=require("fs"),path=require("path");
const WS=path.join(__dirname,"..");
const prg=require("./rom_image.js").readRom([]).subarray(16);
const specSrc=fs.readFileSync(path.join(WS,"core","cpu","mos6502.js"),"utf8");
const T=specSrc.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
const MN=T.map(e=>e.slice(0,e.indexOf(',')));  const MD=T.map(e=>e.slice(e.indexOf(',')+1));
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const BR=new Set(["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"]);
const W_OPC={0x9d:"STA",0x9e:"STX",0x9c:"STY",0x1e:"ASL",0x3e:"ROL",0x5e:"LSR",0x7e:"ROR",0xfe:"INC",0xce:"DEC"};
const A_DEFS=new Set(["lda","ldx","ldy","tax","txa","tay","tya","pla","plp","adc","sbc","and","ora","eor","asl","lsr","rol","ror","dec","inc"]);
const dec=(ph)=>{ const op=prg[ph], mn=MN[op]||"???", md=MD[op]||"m", len=LEN[md]||1;
  const o={ph,op,mn,md,len,bytes:[...prg.subarray(ph,ph+len)].map(b=>b.toString(16).padStart(2,"0")).join(" ")};
  if(md==="r"){o.target=ph+2+((prg[ph+1]^0x80)-0x80);o.text=mn+" ph$"+o.target.toString(16);}
  else if(md==="c"||md==="i"){o.imm=prg[ph+1];o.text=mn+" #$"+o.imm.toString(16);}
  else if(md==="z"){o.zp=prg[ph+1];o.text=mn+" $"+o.zp.toString(16);}
  else if(md==="X"){o.zp=prg[ph+1];o.text=mn+" $"+o.zp.toString(16)+",X";}
  else if(md==="Y"){o.zp=prg[ph+1];o.text=mn+" $"+o.zp.toString(16)+",Y";}
  else if(md==="I"){o.zp=prg[ph+1];o.text=mn+" ($"+o.zp.toString(16)+",X)";}
  else if(md==="J"){o.zp=prg[ph+1];o.text=mn+" ($"+o.zp.toString(16)+"),Y";}
  else if(md==="a"){o.text=mn+" A";}
  else{o.abs=(prg[ph+2]<<8)|prg[ph+1];o.text=mn+" $"+o.abs.toString(16).padStart(4,"0")+(md==="A"?",X":md==="B"?",Y":"");}
  return o;};
const linear=(lo,hi)=>{ const out=[]; for(let pc=lo;pc<hi;){ const i=dec(pc); out.push(i); pc+=i.len;
  if(i.mn==="kil") break; } return out; };
/* ── handler 向量表：索引 0..127，每项 2 字节（表体 phys 0x80ca 起）──────────────── */
const TBL=0x80ca;
const handlers=[];
for(let h=0;h<128;h++){ const lo=prg[TBL+2*h],hi=prg[TBL+2*h+1]; handlers.push(lo|(hi<<8)); }
const sortedEntries=[...new Set(handlers)].sort((a,b)=>a-b);
const spanOf=(h)=>{ /* handler 体范围 = 本入口 → 下一个更小的入口地址（入口地址空间上的后继）*/
  const nxt=sortedEntries.find(e=>e>handlers[h]); return [handlers[h],nxt===undefined?0x9fff:nxt]; };
/* ── 全 ROM 对 $0316,X 的写指令 ─────────────────────────────────────────────── */
const writerSites=[];
for(let i=0x8000;i<0xa000&&i+2<prg.length;i++)
  if(prg[i+1]===0x16&&prg[i+2]===0x03&&W_OPC[prg[i]]) writerSites.push({ph:i,op:W_OPC[prg[i]]});
/* ── 运动内核调用点：JSR $9E38 直接调用；JMP 到"尾巴例程"= 尾调用（尾巴里再 JSR）──── */
const jsrK=[],jmps=[];
for(let i=0x8000;i<0xa000;i++){ if(prg[i]===0x20&&prg[i+1]===0x38&&prg[i+2]===0x9e) jsrK.push(i);
  if(prg[i]===0x4c) jmps.push({ph:i,target:prg[i+1]|(prg[i+2]<<8)}); }
const tailHasK=new Set();
for(const j of jmps){ const t=j.target; if(t<0x8000||t>=0xa000) continue;
  for(let k=t;k<Math.min(t+0x40,0xa000);k++) if(prg[k]===0x20&&prg[k+1]===0x38&&prg[k+2]===0x9e){ tailHasK.add(j.ph); break; } }
/* ── 每个写手：归属 handler + 值来源（线性跟踪 A 的定义链）+ bit7 一次性闸门 ──────── */
function classify(site){
  const own=handlers.map((e,h)=>({h,lo:e,hi:spanOf(h)[1]})).filter(x=>site.ph>=x.lo&&site.ph<x.hi);
  const owner=own.length?own.sort((a,b)=>b.lo-a.lo)[0]:null;
  const lo=owner?owner.lo:0x8000, ins=linear(lo,site.ph+3);
  const chain=[]; let cond=false, gate=null, skip=null;
  for(const i of ins){ if(i.ph>site.ph) break;
    if(gate===null&&i.mn==="lda"&&i.md==="X"&&i.zp===0x43) gate={readSite:"$43,X"};
    if(gate&&skip===null&&i.mn==="bmi"&&i.target>i.ph) skip=i.target;
    if(BR.has(i.mn)&&chain.length) cond=true;
    if(A_DEFS.has(i.mn)) chain.push(i);
    if(i.mn==="sta"&&i.ph===site.ph) break; }
  const d=chain[chain.length-1]||null;
  const isAcc=(x)=>x.len===1&&["asl","lsr","rol","ror"].includes(x.mn);
  let src=(site.op!=="STA")?{kind:"SELF_OP",self:site.op,expr:site.op+" $0316,X",pred:"rmw"}:{kind:"UNKNOWN"};
  if(d&&site.op==="STA"){ const back=chain.slice(-3);
    const acc=back.filter(isAcc).pop()||null;
    const ld=back.filter(x=>x.mn==="lda").pop()||null;
    const tr=(["tya","txa","tax","tay"].includes(d.mn))?d:null;
    if(tr&&(!ld||tr.ph>ld.ph)) src={kind:tr.mn==="tya"?"FROM_Y":"FROM_X",expr:tr.mn,pred:tr.mn==="tya"?"Y":"X"};
    else if(ld&&acc&&ld.ph<acc.ph&&ld.md==="A"&&ld.abs===0x0316)
      src={kind:"SELF_OP",self:acc.mn.toUpperCase(),expr:ld.text+" ; "+acc.mn+" a",pred:acc.mn==="lsr"?"pre>>1":null};
    else if(ld&&(ld.md==="c"||ld.md==="i")) src={kind:"CONST",val:ld.imm,expr:"#$"+ld.imm.toString(16),pred:"imm"};
    else if(ld&&ld.md==="B") src={kind:"TABLE_Y",abs:ld.abs,expr:"$"+ld.abs.toString(16)+",Y",pred:"rom[abs+Y]"};
    else if(ld&&ld.md==="A") src={kind:"TABLE_X",abs:ld.abs,expr:"$"+ld.abs.toString(16)+",X",pred:"rom[abs+X]"};
    else if(ld&&(ld.md==="z"||ld.md==="X"||ld.md==="Y")) src={kind:"VAR",zp:ld.zp,mode:ld.md,expr:ld.text,pred:"mem"};
    else if(ld) src={kind:"OTHER",expr:ld.text};
    else if(d.mn==="tya") src={kind:"FROM_Y",expr:"Y",pred:"Y"};
    else if(d.mn==="txa") src={kind:"FROM_X",expr:"X",pred:"X"};
    else src={kind:"OTHER",expr:d.text};
    src.defPh=d.ph; src.defText=chain.slice(-3).map(x=>x.mn+" "+(x.text||"").replace(/^[a-z]+ /,"")).join(" ; ");
  }
  return {ph:site.ph,op:site.op,owner:owner?owner.h:null,ownerEntry:owner?owner.lo:null,
    gated:gate&&skip!==null&&site.ph<skip,skipTarget:skip,cond,src};
}
const sites=writerSites.map(classify);
const siteByPh=new Map(sites.map(s=>[s.ph,s]));
/* 每个 handler 是否调用内核：体内 JSR $9E38 / JMP 到含 JSR 的尾巴 */
const handlerCallsK={};
for(let h=0;h<128;h++){ const [lo,hi]=spanOf(h); let k="none";
  for(let a=lo;a<hi;a++){ if(prg[a]===0x20&&prg[a+1]===0x38&&prg[a+2]===0x9e) k="jsr$9e38@"+a.toString(16);
    else if(tailHasK.has(a)) k=k==="none"?"tailjmp@"+a.toString(16):k; }
  handlerCallsK[h]=k; }
module.exports={prg,dec,linear,handlers,spanOf,sites,siteByPh,handlerCallsK,writerSites,jsrK,tailHasK};
