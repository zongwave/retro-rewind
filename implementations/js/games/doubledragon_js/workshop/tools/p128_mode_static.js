"use strict";
/* P5b128 静态层：能碰到 `$0422`（`mode_gate_8507` 的第一个操作数＝门的模式格）的读／写／RMW 站点。
 * 线性扫文件序 ⇒ **候选**站点（数据巧合不排除，真归属以动态写手追踪为准；间址族静态扫不到）。
 * 用法: node tools/p128_mode_static.js [--cell=0422] [--slot=7]（表打到 stdout，末行 TOTAL）
 */
const SS=require("./selector_static.js"); const P=SS.P;
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const CELL=parseInt(arg("cell","0422"),16), SLOT=parseInt(arg("slot","7"),10);
const h5=n=>"ph$"+n.toString(16).padStart(5,"0");
const ST=new Set(["sta","stx","sty"]);
const RMW=new Set(["inc","dec","asl","lsr","rol","ror"]);
const READ=new Set(["lda","ldx","ldy","cmp","cpx","cpy","bit","and","ora","eor","adc","sbc","dcp","isc","slo","sre","anc","alr","arr"]);
const rows=[]; const byKind={WRITE:[],RMW:[],READ:[],OTHER:[]};
for(let ip=0;ip<P.length-3;ip++){ const d=SS.dec(ip); if(!d||d.len>3||!d.mn) continue;
  let kind=ST.has(d.mn)?"WRITE":RMW.has(d.mn)?"RMW":READ.has(d.mn)?"READ":"OTHER";
  let note=null;
  if(d.md==="a"){ if(d.abs===CELL) note="direct"; else continue; }
  else if(d.md==="A"||d.md==="B"){ const lo=d.abs,hi=d.abs+SLOT;
    if(CELL>=lo&&CELL<=hi) note=(d.md==="A"?"Xidx":"Yidx")+"(base="+d.abs.toString(16)+",hit@"+(CELL-lo)+")"; else continue; }
  else continue;
  const r=SS.routineAt(ip)||{};
  const line=h5(ip)+"  log$"+SS.p2log(ip).toString(16).padStart(4,"0")+"  "+d.text.padEnd(20)+"  "+note.padEnd(30)+"  ["+(r.name||"(未在册)")+"]";
  rows.push({kind,line}); byKind[kind].push(line);
}
for(const k of ["WRITE","RMW","READ","OTHER"]){ console.log("---- "+k+" ("+byKind[k].length+")"); console.log(byKind[k].join("\n")); }
console.log("TOTAL",rows.length,"cell=$"+CELL.toString(16),"slot<="+SLOT);
