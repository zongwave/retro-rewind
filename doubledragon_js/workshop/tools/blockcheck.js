"use strict";
// 终审校验器：blocks.json 全量重放 walk 对账 ROM 现读（终审项 6 固化工具）。
// 块=[指令边界 opcode 序列]，比较必须按 LEN 走步；位置错位比较(逐字节)是伪报源
// （b118 REC-1F110 "漂移"即此类：拿 ops[1]=f0 对 ROM +1 操作数字节 80）。
const fs=require("fs"),path=require("path");
const WS=path.join(__dirname,"..");
const src=fs.readFileSync(path.join(WS,"core/cpu/mos6502.js"),"utf8");
const T=src.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
if(T.length!==256) throw new Error("SPEC len "+T.length);
const MD=T.map(e=>e.slice(e.indexOf(',')+1));
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const B=JSON.parse(fs.readFileSync(path.join(WS,"translated/blocks.json"),"utf8"));
const prg=require("./rom_image.js").readRom(process.argv.slice(2)).subarray(16);
let bad=[],tot=0,inss=0;
for(const k in B){ const a=+k,ops=B[k]; let o=a,i=0; tot++;
  for(;;){ if(i>=ops.length) break;
    if(o>=prg.length){ bad.push(`phys$${(+k).toString(16)} oob@${i}`); break; }
    if(prg[o]!==ops[i]){ bad.push(`phys$${(+k).toString(16)} drift@${i} blk=${ops[i].toString(16)} rom=${prg[o].toString(16)} @phys$${o.toString(16)}`); break; }
    inss++; o+=LEN[MD[prg[o]]]; i++; } }
console.log("blocks",tot,"instr matched",inss,"mismatched",bad.length);
for(const b of bad) console.log(b);
process.exit(bad.length?1:0);
