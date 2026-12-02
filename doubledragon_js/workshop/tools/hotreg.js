"use strict";
// G2 地道层选区工具②：合并多份 hotmap 直方图，扣除已证 span，按"连续热段"排序。
// 用法: node tools/hotreg.js <a.bin> [b.bin ...] [--top N]
// 输出：并集已执行指令数、地道层覆盖率、未覆盖热段榜（phys/bank/log/字节数/指令数）。
const fs=require("fs"),path=require("path");
const MODS=require(path.join(__dirname,"../../idiom/index.js"));
const N=1<<17;
const f64=(p)=>{const b=fs.readFileSync(p);return new Float64Array(b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength));};
const args=process.argv.slice(2); const topI=args.indexOf("--top");
const TOP=topI>=0?parseInt(args[topI+1],10):20; const files=args.filter((a,i)=>!a.startsWith("--")&&i!==topI+1);
if(!files.length) throw new Error("用法: hotreg.js <a.bin> [b.bin...] [--top N]");
const h=f64(files[0]);
for(let k=1;k<files.length;k++){ const g=f64(files[k]); for(let i=0;i<N;i++) h[i]+=g[i]; }
const ID=new Uint8Array(N);
for(const m of MODS) for(const rt of m.routines) for(const [a,b] of rt.spans) ID.fill(1,a,Math.min(b,N));
let tot=0,prov=0; for(let i=0;i<N;i++){ if(h[i]){ tot+=h[i]; if(ID[i]) prov+=h[i]; } }
const runs=[]; let s=-1,c=0;
for(let i=0;i<N;i++){ const hot=h[i]>0&&!ID[i];
  if(hot){ if(s<0){s=i;c=0;} c+=h[i]; }
  if(s>=0&&(!hot||i===N-1)){ runs.push([s,i-1,c,i-s]); s=-1; } }
runs.sort((a,b)=>b[2]-a[2]);
console.log("union_instr",Math.round(tot),"idiom_coverage",(100*prov/tot).toFixed(2)+"%",
  "uncovered_instr",Math.round(tot-prov),
  "runs",runs.length,"runs>=1000",runs.filter(r=>r[2]>=1000).length);
const logOf=(ph)=>ph>=0x1C000?ph-0x10000:0x8000+(ph%0x4000);
for(const r of runs.slice(0,TOP)) console.log("phys$"+r[0].toString(16)+"-$"+r[1].toString(16)+
  " bank"+(r[0]>>14).toString(16)+" log$"+logOf(r[0]).toString(16)+
  " bytes"+r[3]+" instr"+Math.round(r[2]));
