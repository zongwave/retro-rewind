"use strict";
// G2 冷块静态证据通道·步骤②：静态可达性闭包（over-approximate）。
// 口径：从"向量根 + 已证 idiom 入口 + da65 dyn 入口"出发，沿具体控制流边
// （分支/JMP/JSR+回落）扩散；JMPI 间接跳按**字节对全展开**过近似——凡 ROM 中
// 以相邻两字节出现过的 $8000..$FFFF 逻辑值都当作可能目标展开（覆盖跳表；
// 对"运行期算出的目标"不健全，故 STATIC-DATA 判据还须叠加"所有带测从未执行"）。
// 逻辑址→物理候选按实测窗口集展开：$8000←偶bank{0..12} $A000←奇bank{1..13}
// $C000←bank14 $E000←bank15（bankmap_probe 五带实测，combos 21）。
// 报告默认落 translated/static_audit.json（OUT=... 可覆盖）。假设口径见 HANDOFF §3。
//   CLASS ∈ data|cold|exec-unproven|all-unproven
const fs=require("fs"),path=require("path");
const WS=path.join(__dirname,"..");
const {Machine}=require(path.join(WS,"boards/dd2/machine.js")); // 只为对齐 ROM 读取
const romBuf=require(path.join(WS,"tools/rom_image.js")).readRom([]);
const MODS=require(path.join(WS,"../idiom/index.js"));
const P=1<<13, NP=131072;
const prg=romBuf.subarray(16,16+131072);
// ---- SPEC → 长度/类别 ----
const specSrc=fs.readFileSync(path.join(WS,"core/cpu/mos6502.js"),"utf8");
const T=specSrc.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
const MN=T.map(e=>e.slice(0,e.indexOf(',')));
const MD=T.map(e=>e.slice(e.indexOf(',')+1));
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const BRANCH=new Set(["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"]);
// ---- 窗口候选（实测口径） ----
const EVEN=[0,2,4,6,8,10,12],ODD=[1,3,5,7,9,11,13];
function logToPhys(log){
  if(log>=0xE000) return 14*P+0x2000+(log&0x1FFF);          // bank15 唯一
  if(log>=0xC000) return 14*P+(log&0x1FFF);                  // bank14 唯一
  if(log>=0xA000) return ODD.map(b=>b*P+(log&0x1FFF));
  if(log>=0x8000) return EVEN.map(b=>b*P+(log&0x1FFF));
  return [];                                                  // RAM：不占 PRG
}
function physToLog(ph){ const b=ph>>13,off=ph&0x1FFF;
  if(b===14)return 0xC000+off; if(b===15)return 0xE000+off;
  return (b&1)?0xA000+off:0x8000+off; }
// ---- JMPI 过近似目标域（三档，PAIRMODE=pair|align|table，默认 table） ----
// pair: ROM 任意相邻字节对(最粗,不实用) align: 偶对齐字节对
// table: "跳表跑"——同 8K bank 内、偶对齐、连续≥RUN(默认3)个字节对且同窗口类
const PAIRMODE=process.env.PAIRMODE||"table"; const RUN=+(process.env.RUN||3);
const winClass=(v)=>v>=0xE000?3:v>=0xC000?2:v>=0xA000?1:v>=0x8000?0:-1;
const pairVals=[]; { const seen=new Uint8Array(0x10000);
  if(PAIRMODE==="pair"){ for(let i=0;i<NP-1;i++){ const v=prg[i]|(prg[i+1]<<8);
      if(v>=0x8000&&!seen[v]){seen[v]=1;pairVals.push(v);} } }
  else if(PAIRMODE==="align"){ for(let i=0;i<NP-1;i+=2){ const v=prg[i]|(prg[i+1]<<8);
      if(v>=0x8000&&!seen[v]){seen[v]=1;pairVals.push(v);} } }
  else { for(let b=0;b<16;b++){ const base=b*P; let run=[],runWin=-1;
      const flush=()=>{ if(run.length>=RUN) for(const v of run) if(!seen[v]){seen[v]=1;pairVals.push(v);} run=[]; };
      for(let i=0;i<P-1;i+=2){ const v=prg[base+i]|(prg[base+i+1]<<8); const wc=winClass(v);
        if(wc>=0&&wc===runWin){ run.push(v); } else { flush(); run=wc>=0?[v]:[]; runWin=wc; } }
      flush(); } } }
// ---- 可达闭包 ----
const reached=new Uint8Array(NP); const work=[];
function mark(p){ if(p>=0&&p<NP&&!reached[p]){reached[p]=1;work.push(p);} }
function markLog(l){ const c=logToPhys(l); if(typeof c==="number")mark(c); else for(const p of c)mark(p); }
// 根：向量 + idiom 入口 + da65 dyn 入口
markLog(prg[0x1FFF9]<<8|prg[0x1FFF8]); markLog(prg[0x1FFFB]<<8|prg[0x1FFFA]); markLog(prg[0x1FFFD]<<8|prg[0x1FFFC]);
let nRoots=work.length;
for(const m of MODS) for(const rt of m.routines) mark(rt.entryPhys);
let nDyn=0;
if(process.env.USE_DYN==="1"){ const dyn=JSON.parse(fs.readFileSync(path.join(WS,"translated/dyn_entries.json"),"utf8")).entries;
  for(const k in dyn){ markLog(+k); nDyn++; } }
let pairExpanded=false;
function expandPairs(){ if(pairExpanded)return; pairExpanded=true;
  for(const v of pairVals) markLog(v); }
while(work.length){
  const ph=work.pop();
  // far 桥压栈对：A9 v0 48 A9 v1 48 → 目标 (v1:v0)+1 与 (v0:v1)+1 两个落点全标
  if(prg[ph]===0xA9&&prg[ph+2]===0x48&&prg[ph+3]===0xA9&&prg[ph+5]===0x48){
    const v0=prg[ph+1],v1=prg[ph+4];
    markLog(((v1<<8|v0)+1)&0xFFFF); markLog(((v0<<8|v1)+1)&0xFFFF);
  }
  const op=prg[ph], mn=MN[op], len=LEN[MD[op]];
  const lo=prg[(ph+1)&(NP-1)]|0, hi=prg[(ph+2)&(NP-1)]|0;
  const W=hi<<8|lo, opndLog=physToLog(ph); // 分支基准用逻辑下一条
  if(BRANCH.has(mn)){ const off=lo<128?lo:lo-256;
    markLog(((opndLog+len+off)&0xFFFF)); mark(ph+len); continue; }
  if(mn==="jmp"){ expandPairs(); markLog(W); continue; }
  if(mn==="jmpi"){ expandPairs(); continue; }
  if(mn==="jsr"){ markLog(W); mark(ph+len); continue; }
  if(mn==="rti"||mn==="brk"||mn==="kil"||mn==="rts"){ continue; }
  mark(ph+len);
}
// ---- 交叉分类 ----
const args=process.argv.slice(2); const li=args.indexOf("--list");
const LISTC=li>=0?args[li+1]:null, LISTN=li>=0?parseInt(args[li+2],10):0;
const files=args.filter((a,i)=>!a.startsWith("--")&&!(li>=0&&i===li+1||li>=0&&i===li+2));
const N=1<<17, f64=(p)=>{const b=fs.readFileSync(p);return new Float64Array(b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength));};
const h=f64(files[0]); for(let k=1;k<files.length;k++){const g=f64(files[k]);for(let i=0;i<N;i++)h[i]+=g[i];}
const ID=new Uint8Array(N);
for(const m of MODS) for(const rt of m.routines) for(const [a,b] of rt.spans) ID.fill(1,a,Math.min(b,N));
const blocks=JSON.parse(fs.readFileSync(path.join(WS,"translated/blocks.json"),"utf8"));
const keys=Object.keys(blocks).map(Number).sort((a,b)=>a-b);
// block key=phys(0x10000 基? 检查: audit 里 k>>14 给 bank0..7 → key 是 0x0000..0x1FFFF 的 phys)
const cls={}; const lists={data:[],cold:[],execun:[]};
function blockEnd(k){ let o=k; for(const op of blocks[k]) o+=LEN[MD[op]]; return o; }
function isFill(k,e){ for(let o=k;o<e;o++){ const b=prg[o]; if(b!==0x00&&b!==0xFF) return false; } return e>k; }
for(const k of keys){ const ins=blocks[k].length;
  const pv=ID[k]===1, ex=h[k]>0, rc=reached[k]===1;
  let c;
  if(pv)c="proven"; else if(ex)c="execun"; else if(!rc)c="data"; else c="cold";
  cls[c]=(cls[c]||0)+1; cls[c+"_ins"]=(cls[c+"_ins"]||0)+ins;
  if(c==="data"||c==="cold"){ const e=blockEnd(k); const fill=isFill(k,e);
    if(c==="data"&&fill){cls.fill=(cls.fill||0)+1; cls.fill_ins=(cls.fill_ins||0)+(e-k);}
    lists[c].push([k,ins,e-k,fill?1:0]);
  } else if(c==="execun")lists.execun.push([k,ins]);
}
console.log("# static_reach  roots vec+idiom+"+nDyn+"dyn  pairVals="+pairVals.length+" pairExpanded="+pairExpanded);
console.log("reached phys bytes-boundaries:",reached.reduce((a,b)=>a+b,0));
for(const c of ["proven","execun","cold","data"])
  console.log(c.padEnd(7),String(cls[c]||0).padStart(5),"blocks",(cls[c+"_ins"]||0)+"条");
console.log("data 中 DATA-FILL(全00/FF垫):",cls.fill||0,"块",(cls.fill_ins||0)+"字节");
if(LISTC&&lists[LISTC]){ const L=lists[LISTC].sort((a,b)=>(b[2]||0)-(a[2]||0)).slice(0,LISTN);
  for(const r of L){ const [k,ins]=r, bytes=r[2]||0, fill=r[3];
    let prev=""; if(!fill){ const e=Math.min(k+bytes,k+24);
      for(let o=k;o<e;o++)prev+=(o>k?" ":"")+prg[o].toString(16).padStart(2,"0"); }
    console.log(LISTC,"phys$"+k.toString(16),"bank"+(k>>13),"win$"+physToLog(k).toString(16),
      "静态"+ins+"条/"+bytes+"B"+(fill?" [FILL]":" bytes:"+prev)); } }
fs.writeFileSync(process.env.OUT||path.join(WS,"translated/static_audit.json"),JSON.stringify({mode:process.env.PAIRMODE||"table",pairVals:pairVals.length,cls,
  data:lists.data,cold:lists.cold},null,1));
