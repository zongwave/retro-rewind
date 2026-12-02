"use strict";
// G2 冷块静态证据通道：静态可达性闭包（over-approximate）×带测直方图 → 四分类，
// 并按划账规则产出 STATIC-DATA 划账清单（translated/static_data_clearance.json）。
// 闭包：根=复位/NMI/IRQ 向量+已证 idiom entryPhys；具体边=分支/jmp/jsr(+回落)；
// jmpi 过近似目标域三档：table(默认，跳表跑：同 8K bank、偶对齐、连续≥3 个
// ≥$8000 同窗口类字节对) | align | pair(任意字节对，最粗)。far 桥压栈对
// `A9 v0 48 A9 v1 48` 双落点(+1)标注。逻辑→物理按实测窗口集（$8000←偶bank、
// $A000←奇bank、$C000/$E000=bank14/15；bankmap_probe 口径，勿再探）。
// 划账纪律：table 口径不可达 且 五带全非执行 且 未 proven，且命中内容规则
// （pair 全域口径仅作参照列 pairReach 记录，非硬闸——它把 106k 边界标可达，过粗）。 R1 FILL(全00/FF) / R2 PERIODIC(周期≤32、≥95%字节同相位) /
// R3 POINTER(≥50% 偶对齐字节对落在 $8000..$FFFF) 才入清单；其余留 HOLD。
// 用法: node tools/static_reach.js <hist1.bin> [hist2...] [--list data|cold|execun N]
const fs=require("fs"),path=require("path");
const WS=path.join(__dirname,"..");
const romBuf=require(path.join(WS,"tools/rom_image.js")).readRom([]);
const MODS=require(path.join(WS,"../idiom/index.js"));
const P=1<<13, NP=131072;
const prg=romBuf.subarray(16,16+131072);
const specSrc=fs.readFileSync(path.join(WS,"core/cpu/mos6502.js"),"utf8");
const T=specSrc.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
const MN=T.map(e=>e.slice(0,e.indexOf(',')));
const MD=T.map(e=>e.slice(e.indexOf(',')+1));
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const BRANCH=new Set(["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"]);
const EVEN=[0,2,4,6,8,10,12],ODD=[1,3,5,7,9,11,13];
function logToPhys(log){
  if(log>=0xE000) return 14*P+0x2000+(log&0x1FFF);
  if(log>=0xC000) return 14*P+(log&0x1FFF);
  if(log>=0xA000) return ODD.map(b=>b*P+(log&0x1FFF));
  if(log>=0x8000) return EVEN.map(b=>b*P+(log&0x1FFF));
  return []; }
function physToLog(ph){ const b=ph>>13,off=ph&0x1FFF;
  if(b===14)return 0xC000+off; if(b===15)return 0xE000+off;
  return (b&1)?0xA000+off:0x8000+off; }
const winClass=(v)=>v>=0xE000?3:v>=0xC000?2:v>=0xA000?1:v>=0x8000?0:-1;
function buildPairs(mode,RUN=3){ const out=[],seen=new Uint8Array(0x10000);
  const push=(v)=>{ if(v>=0x8000&&!seen[v]){seen[v]=1;out.push(v);} };
  if(mode==="pair"){ for(let i=0;i<NP-1;i++) push(prg[i]|(prg[i+1]<<8)); }
  else if(mode==="align"){ for(let i=0;i<NP-1;i+=2) push(prg[i]|(prg[i+1]<<8)); }
  else { for(let b=0;b<16;b++){ const base=b*P; let run=[],rw=-1;
      const flush=()=>{ if(run.length>=RUN) for(const v of run) push(v); run=[]; };
      for(let i=0;i<P-1;i+=2){ const v=prg[base+i]|(prg[base+i+1]<<8), wc=winClass(v);
        if(wc>=0&&wc===rw) run.push(v); else { flush(); run=wc>=0?[v]:[]; rw=wc; } }
      flush(); } }
  return out; }
function computeReach(pvals){
  const reached=new Uint8Array(NP), work=[];
  const mark=(p)=>{ if(p>=0&&p<NP&&!reached[p]){reached[p]=1;work.push(p);} };
  const markLog=(l)=>{ const c=logToPhys(l); if(typeof c==="number")mark(c); else for(const p of c)mark(p); };
  markLog(prg[0x1FFF9]<<8|prg[0x1FFF8]); markLog(prg[0x1FFFB]<<8|prg[0x1FFFA]); markLog(prg[0x1FFFD]<<8|prg[0x1FFFC]);
  for(const m of MODS) for(const rt of m.routines) mark(rt.entryPhys);
  if(process.env.USE_DYN==="1"){ const dyn=JSON.parse(fs.readFileSync(path.join(WS,"translated/dyn_entries.json"),"utf8")).entries;
    for(const k in dyn) markLog(+k); }
  let exp=false; const expand=()=>{ if(exp)return; exp=true; for(const v of pvals) markLog(v); };
  while(work.length){
    const ph=work.pop();
    if(prg[ph]===0xA9&&prg[ph+2]===0x48&&prg[ph+3]===0xA9&&prg[ph+5]===0x48){
      const v0=prg[ph+1],v1=prg[ph+4];
      markLog(((v1<<8|v0)+1)&0xFFFF); markLog(((v0<<8|v1)+1)&0xFFFF); }
    const op=prg[ph], mn=MN[op], len=LEN[MD[op]];
    const lo=prg[(ph+1)&(NP-1)]|0, hi=prg[(ph+2)&(NP-1)]|0, W=hi<<8|lo;
    if(BRANCH.has(mn)){ const off=lo<128?lo:lo-256;
      markLog((physToLog(ph)+len+off)&0xFFFF); mark(ph+len); continue; }
    if(mn==="jmp"){ markLog(W); continue; }
    if(mn==="jmpi"){ expand(); continue; }
    if(mn==="jsr"){ markLog(W); mark(ph+len); continue; }
    if(mn==="rti"||mn==="brk"||mn==="kil"||mn==="rts") continue;
    mark(ph+len);
  }
  return reached; }
// ---- 主流程 ----
const args=process.argv.slice(2); const li=args.indexOf("--list");
const LISTC=li>=0?args[li+1]:null, LISTN=li>=0?parseInt(args[li+2],10):0;
const files=args.filter((a,i)=>!a.startsWith("--")&&!(li>=0&&(i===li+1||i===li+2)));
if(!files.length) throw new Error("用法: static_reach.js <hist.bin> [...] [--list CLASS N]");
const N=1<<17, f64=(p)=>{const b=fs.readFileSync(p);return new Float64Array(b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength));};
const h=f64(files[0]); for(let k=1;k<files.length;k++){const g=f64(files[k]);for(let i=0;i<N;i++)h[i]+=g[i];}
const ID=new Uint8Array(N);
for(const m of MODS) for(const rt of m.routines) for(const [a,b] of rt.spans) ID.fill(1,a,Math.min(b,N));
const blocks=JSON.parse(fs.readFileSync(path.join(WS,"translated/blocks.json"),"utf8"));
const meta=require(path.join(WS,"translated/meta.json"));
const nameBy={}; for(const b in meta.banks) for(const k in meta.banks[b].blockMeta) nameBy[k]=meta.banks[b].blockMeta[k].name;
const keys=Object.keys(blocks).map(Number).sort((a,b)=>a-b);
const rcTable=computeReach(buildPairs("table"));
const rcPair=computeReach(buildPairs("pair"));
console.log("# static_reach table-marked",rcTable.reduce((a,b)=>a+b,0),"pair-marked",rcPair.reduce((a,b)=>a+b,0));
const blockEnd=(k)=>{ let o=k; for(const op of blocks[k]) o+=LEN[MD[op]]; return o; };
const KIL=new Set([0x02,0x12,0x22,0x32,0x42,0x52,0x62,0x72,0xD2,0xF2]);
function ruleOf(k,e){
  let fill=true; for(let o=k;o<e;o++){const b=prg[o]; if(b!==0&&b!==0xFF){fill=false;break;}}
  if(fill&&e>k) return "R1-FILL";
  for(let p=1;p<=32;p++){ if(e-k<4*p) continue; let m=0,n=0;
    for(let o=k;o+p<e;o++){ n++; if(prg[o]===prg[o+p]) m++; }
    if(m/n>=0.95) return "R2-PERIODIC"; }
  if(e-k>=6){ let inr=0,tot=0;
    for(let o=k;o+1<e;o+=2){ const v=prg[o]|(prg[o+1]<<8); tot++; if(v>=0x8000) inr++; }
    if(tot&&inr/tot>=0.5) return "R3-POINTER"; }
  for(const op of blocks[k]) if(KIL.has(op)) return "R4-JAM";
  { const hist=new Set(); for(let o=k;o<e;o++) hist.add(prg[o]);
    if(hist.size<=32) return "R5-LOWENT"; }
  return "HOLD"; }
const cls={}, lists={data:[],cold:[],execun:[]}, clear=[], hold=[];
for(const k of keys){ const ins=blocks[k].length;
  const pv=ID[k]===1, ex=h[k]>0, rc=rcTable[k]===1, rcS=rcPair[k]===1;
  let c; if(pv)c="proven"; else if(ex)c="execun"; else if(!rc)c="data"; else c="cold";
  cls[c]=(cls[c]||0)+1; cls[c+"_ins"]=(cls[c+"_ins"]||0)+ins;
  if(c==="data"){ const e=blockEnd(k); const rule=ruleOf(k,e);
    const row={phys:"$"+k.toString(16),log:"$"+physToLog(k).toString(16),bank:k>>13,ins,bytes:e-k,
      rule,label:nameBy[k]||"?",pairReach:rcS?1:0};
    lists.data.push(row); (rule==="HOLD"?hold:clear).push(row); cls["rule_"+rule]=(cls["rule_"+rule]||0)+1; }
  else if(c==="cold") lists.cold.push({phys:"$"+k.toString(16),ins,bytes:blockEnd(k)-k});
  else if(c==="execun") lists.execun.push([k,ins]); }
for(const c of ["proven","execun","cold","data"])
  console.log(c.padEnd(7),String(cls[c]||0).padStart(5),"blocks",(cls[c+"_ins"]||0)+"条");
for(const r of ["R1-FILL","R2-PERIODIC","R3-POINTER","R4-JAM","R5-LOWENT","HOLD"]) console.log(" 划账规则",r.padEnd(12),cls["rule_"+r]||0);
console.log("可划账",clear.length,"| HOLD",hold.length,"| 划账总字节",clear.reduce((a,r)=>a+r.bytes,0));
if(LISTC&&lists[LISTC]){ const L=lists[LISTC].slice().sort((a,b)=>b.bytes-a.bytes).slice(0,LISTN);
  for(const r of L){ let prev=""; if(r.rule==="HOLD"){ const e=Math.min(Number(r.phys.slice(1),16)+r.bytes,Number(r.phys.slice(1),16)+24);
      for(let o=Number(r.phys.slice(1),16);o<e;o++)prev+=(prev?" ":"")+prg[o].toString(16).padStart(2,"0"); }
    console.log(LISTC,JSON.stringify(r).slice(0,220),prev?("bytes:"+prev):""); } }
fs.writeFileSync(path.join(WS,"translated/static_audit.json"),
  JSON.stringify({cls,data:lists.data,cold:lists.cold},null,1));
fs.writeFileSync(path.join(WS,"translated/static_data_clearance.json"),
  JSON.stringify({note:"STATIC-DATA 划账清单：table/pair 双口径不可达+五带非执行+规则命中。划账=equivalence-debt.txt 每行 1 例程同构。",
    cleared:clear,hold},null,1));
