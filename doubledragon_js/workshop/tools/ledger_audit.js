"use strict"
// G2 台账审计：把"剩余地道层工作量"变成可审计的四象限，而不是一个含糊的块数。
// 输入：translated/blocks.json（da65 块起点→静态指令序列）+ 若干 tools/hotmap.js
//       产出的 phys 执行直方图 + idiom 注册表里的已证 span。
// 输出：块数/指令数四象限（执行×已证）+ 未证且从未执行的块清单摘要（按 bank）。
// 用法: node tools/ledger_audit.js <hist1.bin> [hist2.bin ...] [--list N]
const fs=require("fs"),path=require("path");
const WS=path.join(__dirname,"..");
const MODS=require(path.join(WS,"../idiom/index.js"));
const N=1<<17;
const f64=(p)=>{const b=fs.readFileSync(p);return new Float64Array(b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength));};
const args=process.argv.slice(2); const li=args.indexOf("--list");
const LIST=li>=0?parseInt(args[li+1],10):0;
const files=args.filter((a,i)=>!a.startsWith("--")&&!(li>=0&&i===li+1));
if(!files.length) throw new Error("用法: ledger_audit.js <hist.bin> [...] [--list N]");
const h=f64(files[0]);
for(let k=1;k<files.length;k++){ const g=f64(files[k]); for(let i=0;i<N;i++) h[i]+=g[i]; }
const ID=new Uint8Array(N);
for(const m of MODS) for(const rt of m.routines) for(const [a,b] of rt.spans) ID.fill(1,a,Math.min(b,N));
const blocks=JSON.parse(fs.readFileSync(path.join(WS,"translated/blocks.json"),"utf8"));
const keys=Object.keys(blocks).map(Number).sort((a,b)=>a-b);
const q={ex_pv:0,ex_un:0,co_pv:0,co_un:0}; const qi={ex_pv:0,ex_un:0,co_pv:0,co_un:0};
const perBank={}; let coldList=[];
for(const k of keys){
  const ins=blocks[k].length;
  const ex=h[k]>0, pv=ID[k]===1;
  const key=(ex?"ex_":"co_")+(pv?"pv":"un");
  q[key]++; qi[key]+=ins;
  const bk=k>>14; perBank[bk]=perBank[bk]||{ex_un:0,co_un:0};
  if(!pv) perBank[bk][ex?"ex_un":"co_un"]++;
  if(!ex&&!pv) coldList.push([bk,k,ins]);
}
const sum=(o)=>Object.values(o).reduce((a,b)=>a+b,0);
const totIns=keys.reduce((a,k)=>a+blocks[k].length,0);
console.log("# G2 台账审计  blocks="+keys.length+" 静态指令="+totIns);
console.log("histograms:",files.join(","));
console.log("块四象限  已证span内 | 未证");
console.log("  被带测执行   "+q.ex_pv+"      "+q.ex_un+"   (合计 "+(q.ex_pv+q.ex_un)+")");
console.log("  从未执行     "+q.co_pv+"      "+q.co_un+"   (合计 "+(q.co_pv+q.co_un)+")");
console.log("指令四象限(块静态指令条数) 已证="+(qi.ex_pv+qi.co_pv)+" 未证="+(qi.ex_un+qi.co_un));
console.log("  执行且已证 "+qi.ex_pv+" / 执行未证 "+qi.ex_un+" / 冷且已证 "+qi.co_pv+" / 冷未证 "+qi.co_un);
console.log("按 bank 未证块数（执行/冷）：");
for(const bk of Object.keys(perBank).sort((a,b)=>a-b))
  console.log("  bank"+(+bk).toString(16)+"  执行未证 "+String(perBank[bk].ex_un).padStart(5)+
    "  冷未证 "+String(perBank[bk].co_un).padStart(5));
if(LIST){ coldList.sort((a,b)=>a[0]-b[0]||b[2]-a[2]).slice(0,LIST).forEach(([bk,k,ins])=>
  console.log("冷未证 bank"+(+bk).toString(16)+" phys$"+k.toString(16)+" 静态"+ins+"条")); }
