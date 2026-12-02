"use strict";
// 勘察辅助：打印 phys 区间的块边界/命中/热计数。用法 node tools/regdump.js <loHex> <hiHex>
const fs=require("fs"),path=require("path");
const WS=path.join(__dirname,"..");
const blocks=JSON.parse(fs.readFileSync(path.join(WS,"translated/blocks.json"),"utf8"));
const meta=require(path.join(WS,"translated/meta.json"));
const name={}; for(const b in meta.banks) for(const k in meta.banks[b].blockMeta) name[k]=meta.banks[b].blockMeta[k].name;
const N=1<<17, f64=(p)=>{const b=fs.readFileSync(p);return new Float64Array(b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength));};
const fzh=process.env.HF||"/tmp/h29_fz.bin", hlg=process.env.HG||"/tmp/h29_lg.bin";
const h=f64(fzh), g=f64(hlg);
const MODS=require(path.join(WS,"../idiom/index.js"));
const ID=new Uint8Array(N);
for(const m of MODS) for(const rt of m.routines) for(const [a,b] of rt.spans) ID.fill(1,a,Math.min(b,N));
const T=fs.readFileSync(path.join(WS,"core/cpu/mos6502.js"),"utf8").match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
const MD=T.map(e=>e.slice(e.indexOf(",")+1));
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const lo=parseInt(process.argv[2],16), hi=parseInt(process.argv[3],16);
for(const k of Object.keys(blocks).map(Number).sort((a,b)=>a-b)){ if(k<lo||k>hi) continue;
  let end=k; for(const op of blocks[k]) end+=LEN[MD[op]];
  console.log((name[k]||"?").padEnd(7),"phys$"+k.toString(16),"->","$"+end.toString(16),"n="+String(blocks[k].length).padStart(3),
    "fz="+String(Math.round(h[k])).padStart(7),"lg="+String(Math.round(g[k])).padStart(7), ID[k]?"[PROVEN]":""); }
