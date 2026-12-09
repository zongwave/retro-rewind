"use strict";
// G2 地道层选区工具③：把热图直方图按"真实指令边界"切成连续未证代码段。
// 背景：hotreg 的热段榜按字节地址连续性切段，而直方图只在指令起始址计数
//       （操作数字节恒为 0），于是线性指令流被切成一堆 1-3 字节的碎段，看不出结构。
//       本工具用编译产物的指令址序列做骨架，把相邻未证指令（含段内冷指令）并成段。
// 用法: node tools/segmap.js <hist1.bin> [hist2...] [--range phLo phHi] [--cold 6] [--min 200] [--top 25]
const fs=require("fs"),path=require("path");
const GEN=path.join(__dirname,"../game/gen/dd2.prg.gen.js");
const MODS=require(path.join(__dirname,"../../idiom/index.js"));
const N=1<<17;
const args=process.argv.slice(2);
function opt(name,def){const i=args.indexOf(name);return i>=0?args[i+1]:def;}
const coldLook=parseInt(opt("--cold","6"),10);
const minHeat=parseInt(opt("--min","200"),10);
const TOP=parseInt(opt("--top","25"),10);
const rI=args.indexOf("--range");
const range=rI>=0?[parseInt(args[rI+1],16),parseInt(args[rI+2],16)]:[0,N-1];
const optIdx=new Set();
for(const nm of ["--cold","--min","--top"]){const i=args.indexOf(nm); if(i>=0){optIdx.add(i);optIdx.add(i+1);}}
if(rI>=0) for(const d of [1,2,3]) optIdx.add(rI+d);
const files=args.filter((a,i)=>!a.startsWith("--")&&!optIdx.has(i));
if(!files.length) throw new Error("用法: segmap.js <hist.bin> [...] [--range lo hi] [--cold N] [--min N] [--top N]");
const f64=p=>{const b=fs.readFileSync(p);return new Float64Array(b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength));};
const h=f64(files[0]);
for(let k=1;k<files.length;k++){const g=f64(files[k]);for(let i=0;i<N;i++)h[i]+=g[i];}
// 指令址骨架
const re=/^\/\/ — (\S+) @\$([0-9A-Fa-f]+) \(phys \$([0-9A-Fa-f]+)\) — (.*)$/;
const instrs=new Map();
{const lines=fs.readFileSync(GEN,"utf8").split("\n");
 for(const L of lines){const m=L.match(re); if(!m) continue;
   const ph=parseInt(m[3],16); if(!instrs.has(ph)) instrs.set(ph,{tag:m[1],log:m[2].toUpperCase(),text:m[4].trim()});}}
const addrs=[...instrs.keys()].sort((a,b)=>a-b);
// 已证 span 位图（按指令址覆盖判断）
const ID=new Uint8Array(N);
for(const m of MODS) for(const rt of m.routines) for(const [a,b] of rt.spans) ID.fill(1,a,Math.min(b,N));
const prov=a=>ID[a]===1;
const coldGapLim=coldLook;
const segs=[]; let cur=null;
for(let i=0;i<addrs.length;i++){
  const a=addrs[i];
  if(a<range[0]){continue;} if(a>range[1]){break;}
  const hot=h[a]>0;
  if(prov(a)){ if(cur){cur.end=addrs[i-1];segs.push(cur);cur=null;} continue; }
  if(hot){ if(!cur) cur={start:a,end:a,heat:h[a],nin:1,nhot:1,ncold:0}; else {cur.end=a;cur.heat+=h[a];cur.nin++;cur.nhot++;cur.ncold+=cur.gapCold||0;cur.gapCold=0;} continue; }
  // 未证且冷：只有当后续 coldGapLim 条内出现热指令才并入（由回溯合并处理）
  if(cur){ cur.pending=(cur.pending||0)+1; cur.pendEnd=a; }
  if(cur && cur.pending>0){ /* 暂挂，遇到热指令时并入 */ }
  if(!cur){ /* 段外冷指令忽略 */ }
}
if(cur){segs.push(cur);}
// 上面把冷指令留在了 pending 中且没有并入；此处做二次合并：段间若只隔 <=coldGapLim 条冷指令则并段
segs.sort((a,b)=>a.start-b.start);
const merged=[];
for(const s of segs){
  const p=merged[merged.length-1];
  if(p){ const between=addrs.filter(a=>a>p.end&&a<s.start).length;
    if(between<=coldGapLim && !addrs.slice(addrs.indexOf(p.end)+1,addrs.indexOf(s.start)).some(a=>prov(a))){
      p.end=s.end;p.heat+=s.heat;p.nin+=between+s.nin;p.nhot+=s.nhot;continue; } }
  merged.push({...s});
}
const cand=merged.filter(s=>s.heat>=minHeat).sort((a,b)=>b.heat-a.heat);
const logOf=ph=>ph>=0x1C000?ph-0x10000:0x8000+(ph%0x4000);
console.log("# segs>="+minHeat+" heat: "+cand.length+"  (heat sum "+Math.round(cand.reduce((a,s)=>a+s.heat,0))+")");
for(const s of cand.slice(0,TOP)){
  const a0=instrs.get(s.start),a1=instrs.get(s.end);
  console.log("phys$"+s.start.toString(16)+"-$"+s.end.toString(16)+" log$"+logOf(s.start).toString(16)+"-$"+logOf(s.end).toString(16)+
    " instr"+s.nin+" heat"+Math.round(s.heat)+"  ["+a0.tag+" "+a0.text.slice(0,34)+"] … ["+a1.tag+" "+a1.text.slice(0,30)+"]");
}
