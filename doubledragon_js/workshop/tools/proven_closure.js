"use strict";
/* G2 常驻不变量审计（b124 立）：static-reachable(过近似) − compiledProven 必须为空。
 * 背景：da65 DATA 误标活码岛（$1914b/$1cf31）不在 blocks.json → 不进静态四象限，
 * 台账/hist/claims 通道全部失明，用户实机才暴露（wild 入口刷屏事故 2026-12-06）。
 * 口径：根=复位/NMI/IRQ 向量 + idiom entryPhys + **全部 blocks.json 指令起点**
 * （已译码头全部当根——冷分支也算入口，覆盖审计宁滥勿漏）；边=分支/jsr(+返回)/
 * jmp(abs|ind)/jmpi 表口径展开(三档)/far 桥压栈对(+1)；log→phys 按窗口类镜像展开。
 * 输出：可达但未 proven 的连续区（按码形干净度过滤），≥MINB 者逐区反汇编备查。
 * 区域=指令跨度(rs)全涂后的连续区——入口小 stub 不再被操作数碎片化吞掉(b126 勘正)。
 * 用法: node tools/proven_closure.js [--min 12] [--pair]  （--pair=最粗档参照）
 */
const fs=require("fs"),path=require("path");
const WS=path.join(__dirname,"..");
const romBuf=require("./rom_image.js").readRom([]);
const MODS=require(path.join(WS,"../idiom/index.js"));
const P=1<<13,NP=1<<17;
const prg=romBuf.subarray(16,16+NP);
const T=fs.readFileSync(path.join(WS,"core/cpu/mos6502.js"),"utf8").match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
const MN=T.map(e=>e.slice(0,e.indexOf(',')));
const MD=T.map(e=>e.indexOf(',')<0?'r':e.slice(e.indexOf(',')+1));
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const BRANCH=new Set(["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"]);
const EVEN=[0,2,4,6,8,10,12],ODD=[1,3,5,7,9,11,13];
const winClass=(v)=>v>=0xE000?3:v>=0xC000?2:v>=0xA000?1:v>=0x8000?0:-1;
function logToPhysArr(l){
  if(l>=0xE000) return [15*P+(l&0x1FFF)];
  if(l>=0xC000) return [14*P+(l&0x1FFF)];
  if(l>=0xA000) return ODD.map(b=>b*P+(l&0x1FFF));
  if(l>=0x8000) return EVEN.map(b=>b*P+(l&0x1FFF));
  return []; }
const physToLog=(ph)=>{const b=ph>>13,o=ph&0x1FFF;
  return b===14?0xC000+o:b===15?0xE000+o:(b&1)?0xA000+o:0x8000+o;};
function tablePairs(mode,RUN=3){const out=[],seen=new Uint8Array(0x10000);
  const push=(v)=>{if(v>=0x8000&&!seen[v]){seen[v]=1;out.push(v);}};
  if(mode==="pair"){for(let i=0;i<NP-1;i++)push(prg[i]|(prg[i+1]<<8));}
  else for(let b=0;b<16;b++){const base=b*P;let run=[],rw=-1;
    const flush=()=>{if(run.length>=RUN)for(const v of run)push(v);run=[];};
    for(let i=0;i<P-1;i+=2){const v=prg[base+i]|(prg[base+i+1]<<8),wc=winClass(v);
      if(wc>=0&&wc===rw)run.push(v);else{flush();run=wc>=0?[v]:[];rw=wc;}}
    flush();}
  return out;}
const reached=new Uint8Array(NP),rs=new Uint8Array(NP),work=[];
const mark=(p)=>{if(p>=0&&p<NP&&!reached[p]){reached[p]=1;work.push(p);}};
const markLog=(l)=>{for(const p of logToPhysArr(l))mark(p);};
markLog(prg[0x1FFF9]<<8|prg[0x1FFF8]);markLog(prg[0x1FFFB]<<8|prg[0x1FFFA]);markLog(prg[0x1FFFD]<<8|prg[0x1FFFC]);
const blocks=JSON.parse(fs.readFileSync(path.join(WS,"translated/blocks.json"),"utf8"));
for(const k of Object.keys(blocks).map(Number)){ let o=k;   // 已译码头全部作根（宁滥勿漏）
  for(const op of blocks[k]){ mark(o); o+=LEN[MD[op]]; } }
for(const m of MODS)for(const rt of m.routines)mark(rt.entryPhys);
try{ const dyn=JSON.parse(fs.readFileSync(path.join(WS,"translated/dyn_entries.json"),"utf8")).entries;
  for(const k in dyn)markLog(+k);}catch(e){}
const pairMode=process.argv.includes("--pair");
let expanded=false,pairVals=null;
const expand=()=>{if(expanded)return;expanded=true;pairVals=tablePairs(pairMode?"pair":"table");for(const v of pairVals)markLog(v);};
while(work.length){
  const ph=work.pop();
  if(prg[ph]===0xA9&&prg[ph+2]===0x48&&prg[ph+3]===0xA9&&prg[ph+5]===0x48){
    const v0=prg[ph+1],v1=prg[ph+4];
    markLog(((v1<<8|v0)+1)&0xFFFF);markLog(((v0<<8|v1)+1)&0xFFFF);}
  const op=prg[ph],mn=MN[op],md=MD[op],len=LEN[md];
  for(let q=0;q<len&&ph+q<NP;q++)rs[ph+q]=1; // 指令跨度全涂：报告区不被操作数字节碎片化 (b126 勘正)
  const lo=prg[(ph+1)%NP],hi=prg[(ph+2)%NP];
  if(BRANCH.has(mn)){const so=lo<0x80?lo:lo-256;markLog((physToLog(ph)+2+so)&0xFFFF);}
  else if(mn==="jmp"&&md==="a")markLog(lo|hi<<8);
  else if(mn==="jmp"&&md==="i"){const w=(lo|hi<<8)&0xFFFF;markLog(prg[w]|prg[(w+1)&0xFFFF]<<8);
    if((w&0xFF)===0xFF)markLog(prg[(w+1)&0xFF]|prg[(w+2)&0xFF]<<8);}
  else if(mn==="jsr"){markLog(lo|hi<<8);mark((ph+3)%NP);}
  else if(mn==="jmpi")expand();
  mark((ph+len)%NP);
  if((mn==="jmp"||mn==="jmpi"||mn==="jmp")&&md==="I")expand(); // 间接宽口径保险
}
const M=require(path.join(WS,"game/gen/dd2.prg.gen.js"));
const pb=new Uint8Array(NP);
for(const [a,b] of M.__proven)pb.fill(1,a,Math.min(b,NP));
for(const m of MODS)for(const rt of m.routines)for(const [a,b] of rt.spans)pb.fill(1,a,Math.min(b,NP));
const MIN=parseInt(process.argv.find((a,i,t)=>t[i-1]==="--min")||"12",10);
const regions=[];let s=-1;
for(let i=0;i<NP;i++){ if(rs[i]&&!pb[i]){ if(s<0)s=i; } else if(s>=0){regions.push([s,i]);s=-1;} }
// NMOS 6502 未定义 opcode（落进即"码形不干净"信号）
const kil=new Set([0x2,0x12,0x3,0x13,0x23,0x43,0x63,0x73,0x4,0x14,0x34,0x44,0x54,0x64,0x74,0x80,0x82,0x89,0xc2,0xd4,0xe4,0xf4,0xdb,0xeb,0xfc,0xff,0x52,0x42,0x22,0x45,0x65,0x5b,0x6b,0x7b,0x7c,0x7d,0x7f,0x93,0x9b,0x9c,0x9f,0xb3,0xbb,0xbc,0xbe,0xbf,0xdc,0xde,0xdf,0xe3,0xf3,0xf7,0xfb,0x1b,0x1c,0x1d,0x1e,0x1f]);
const big=regions.filter(([a,b])=>b-a>=2);
// 合并间隔 ≤4B 的碎片（操作数导致的洞）
const merged=[];
for(const [a,b] of big){ const t=merged[merged.length-1];
  if(t&&a-t[1]<=4)t[1]=b; else merged.push([a,b]); }
const show=merged.filter(([a,b])=>b-a>=MIN);
console.log("# proven_closure  mode="+(pairMode?"pair":"table")+"  reachable="
  +reached.reduce((x,v)=>x+v,0)+"  proven="+(NP-pb.reduce((x,v)=>x+(v?0:1),0)));
console.log("# 可达∖proven 合并区(≥"+MIN+"B):",show.length);
// SUSPECT 启发（工作队列优先级，非硬闸）：码形干净 + 从区首能连读≥8 条合法指令
// 且撞到终止/已 proven 边界 + 两侧 2KB proven 密度≥0.5 ⇒ 疑似 da65 误标活码岛。
function decodeRun(a){ let o=a,n=0;
  while(o<a+512){ const op=prg[o],mn=MN[op],len=LEN[MD[op]];
    if(kil.has(op)||!len) return {n,stop:"kil"};
    n++; o+=len;
    if(pb[o]) return {n,stop:"proven"};
    if(mn==="rts"||mn==="jmp"||mn==="rti") return {n,stop:"term"}; }
  return {n,stop:"long"}; }
function dens(a){ let n=0,m=0;
  for(let i=Math.max(0,a-2048);i<Math.min(NP,a+2048);i+=8){m++;n+=pb[i];} return n/m; }
let suspect=0;
for(const [a,b] of show){
  let clean=0,tot=0,o=a;
  while(o<b){const op=prg[o];tot++;if(!kil.has(op))clean++;o+=LEN[MD[op]]||1;}
  const run=decodeRun(a),d=dens(a);
  const sus=(clean/tot>=0.95&&run.n>=8&&run.stop==="term"&&d>=0.5)?" SUSPECT-ISLAND":"";
  if(sus)suspect++;
  console.log("$"+a.toString(16)+"-$"+(b-1).toString(16),(b-a)+"B",
    "合法="+(clean/tot).toFixed(2),"连读="+run.n+run.stop,"邻密="+d.toFixed(2)+sus);
}
console.log("# SUSPECT 计数:",suspect,"（=后续覆盖批的工作队列）");
process.exit(suspect?2:0);  // 有疑似岛=exit 2
