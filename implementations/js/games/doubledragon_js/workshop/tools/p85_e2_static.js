"use strict";
/* P5b85 静态层：状态字节 `$E2,x` 的**写手指令全表**（不跑机器）。
 * 起因：P5b84 把 θ 的来路接到 `$E2,x&$0F→表$8705→$042C,x`，并把「`$E2,x` 自身的来源与
 *   状态机」明确留给本批（证据文 §9 第 4 条）。HANDOFF 全文对 `E2,x` 零批次记账（现 grep＝13 处，
 *   全是引用它的位当门用，没有任何一批做过它的写手归属）⇒ 这是 R-MOVE-3 的空入口。
 * 为什么先做静态：P5b8/P5b13 的教训一样——带内普查只看见**执行过**的写手，
 *   「带内没出现的写手」与「带内出现的写手在哪个例程里」必须分开记账，否则状态生命周期表
 *   带系统性幸存者偏差。
 * 归属口径：phys→例程 直接取交付层 idiom 名册的 routines[].spans（经 selector_static 现算），
 *   名册外的命中单列计数，绝不并进例程表；bank 归属一律由 phys>>13 现算，
 *   **不许按逻辑址相同就认定是同一个例程**（`$81CA`／`$181CA` 那次混淆的教训，见 P5b84 §7）。
 * 预先写死的验收（跑之前定死，不许事后找齐）：
 *   V1 每条命中必须由 dec() 复核：寻址模式与基址取自 dec 的产物，不许由字节形状猜；
 *      dec 给不出基址／长度≤0 ⇒ 归 SUSPECT 并打印，不算写手。
 *   V2 每条命中必须同时给 phys 与 log 双址＋bank 号＋所在例程名（无名＝"（名册外）"）。
 *   V3 至少存在一条 X 变址写（md==="X" 且基址=$00E2）⇒ 否则 `$E2,x` 的"数组/一格一槽"语义
 *      没有静态证人，本批问题定义就要改写。
 *   V4 扫描必须覆盖整个物理镜像（P.length 字节），打印扫描量与命中量；SUSPECT 必须逐条给原因。
 *   V5 名册外命中数必须打印（不许为 0 就当作理所当然：0 也是结论，要能被核对）。
 *   V6 **两级静态对齐证人**（首跑实测后定稿；只有一条全局线性反汇编是不够的）：
 *      W1 全局对齐＝从已证段段首线性反汇编一路走到该地址（最强，但段内一旦撞上非法码就要重同步，
 *         覆盖率有限——首跑实测：段内命中 146 条里只有 79 条 W1，67 条被中途重同步甩掉）；
 *      W2 局部边界＝在该地址之前 1..8 字节内存在一条恰好落在该地址上的指令起点（弱，但抗重同步）；
 *      W3 无证人＝只有字节形状 ⇒ 一律降级为「候选」，不进归属、不进结论。
 *      本层只声明静态侧的账；**最终归属交给动态层（W0＝该地址真被执行过）**，
 *      并且由动态层的 per-band「未登记站写=0」门槛反向检查本层的表有没有漏站（V8）。
 *   V7 首跑实测教训（写死成口径，不许拿全表当结论）：逐字节偏移扫法会产出大量**非对齐假命中**
 *      （本窗口 $e0..$f0 共 569 条，其中 $e6 一家 196 条、名册外 423 条，几乎全是数据字节被
 *      解成指令）。⇒ 可信表只有 ALIGNED=1 那一张；ALIGNED=0 一律标「候选」，只给计数，
 *      不得进归属、不得进文档结论，除非将来有动态证人。
 *   V8 跨层契约（本层先声明，动态层兑现）：表 A（W1∪W2）必须覆盖动态层在观测带里见到的每一个
 *      `$E2..$E8` 写手站；动态层若报「未登记站写>0」即本层漏站，回来补表而不是放宽动态门槛。
 * 用法: node tools/p85_e2_static.js [--json evidence/p85_e2_static.json] [--lo e0] [--hi f0] */
const path=require("path"),fs=require("fs");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const SS=require("./selector_static.js");
const P=SS.P;
const LO=parseInt(arg("--lo","e0"),16), HI=parseInt(arg("--hi","f0"),16);
const OUT=arg("--json","");
const H5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
const BANK=(ph)=>(ph>>13);
const WRITES=["sta","stx","sty","asl","lsr","rol","ror","inc","dec"];
const READS=["lda","ldx","ldy","cmp","cpx","cpy","and","ora","eor","adc","sbc","bit"];
const baseOf=(d)=>((d.md==="z"||d.md==="X"||d.md==="Y")?d.zp:((d.md==="a"||d.md==="A"||d.md==="B")?d.abs:null));
const idxRegOf=(d)=>(d.md==="X"||d.md==="A")?"X":(d.md==="Y"||d.md==="B")?"Y":((d.md==="z"||d.md==="a")?"—":null);
const dec=(ph)=>{ try{ if(ph<0||ph>P.length-3) return null;
    const d=SS.dec(ph); if(!d||!(d.len>0)) return null;
    if(d.md==="a"&&d.abs===undefined){ d.abs=P[ph+1]|(P[ph+2]<<8); }
    return d; }catch(e){ return null; } };
/* ── W1：已证段内全局线性反汇编可达集 ─────────────────────────────────────── */
const W1=new Set();
for(const r of SS.routines) for(const [lo,hi] of r.spans){ let a=lo;
  while(a<hi){ const d=dec(a); if(!d){ a++; continue; } W1.add(a); a+=d.len; } }
/* ── W2：局部边界证人——前面 1..8 字节内有一条恰好落在本地址上的指令起点 ─────── */
function localAlign(ph){ for(let k=1;k<=8;k++){ const dd=dec(ph-k); if(dd&&dd.len===k) return true; } return false; }
const witnessOf=(ph,inSpan)=>W1.has(ph)?"W1":(inSpan&&localAlign(ph)?"W2":"W3");
const writes=[],reads=[],suspect=[];
for(let ph=0;ph<P.length-3;ph++){
  const d=dec(ph); if(!d) continue;
  const mn=(d.mn||"").toLowerCase(), base=baseOf(d);
  if(base===null||base<LO||base>HI) continue;
  const ireg=idxRegOf(d);
  if(Number.isNaN(base)||ireg===null){ suspect.push({ph,text:d.text,md:d.md,why:"基址或寻址模式不可解"}); continue; }
  const inSpan=!!SS.routineAt(ph);
  const rec={ph,phys:H5(ph),log:SS.p2log(ph).toString(16),bank:BANK(ph),text:d.text,md:d.md,
    base:"$"+base.toString(16),idxReg:ireg,exact:(base===0x00E2),inSpan,
    w:witnessOf(ph,inSpan),owner:(SS.routineAt(ph)||{name:"（名册外）"}).name};
  if(WRITES.includes(mn)) writes.push(Object.assign({mn},rec));
  else if(READS.includes(mn)) reads.push(Object.assign({mn},rec));
}
const cnt=(arr,f)=>arr.reduce((m,r)=>{const k=f(r);m[k]=(m[k]||0)+1;return m;},{});
const WA=writes.filter((r)=>r.w!=="W3"), WB=writes.filter((r)=>r.w==="W3");
const RA=reads.filter((r)=>r.w!=="W3"), RB=reads.filter((r)=>r.w==="W3");
const sortKey=(a,b)=>(parseInt(a.base,16)-parseInt(b.base,16))||(a.ph-b.ph);
WA.sort(sortKey); RA.sort(sortKey);
console.log("扫描量="+P.length+" 字节（逐字节尝试反汇编）  窗口=$"+LO.toString(16)+"..$"+HI.toString(16)
  +"  已证例程="+SS.routines.length+"  W1 对齐地址="+W1.size);
console.log("写手命中="+writes.length+"  读手命中="+reads.length+"  SUSPECT="+suspect.length);
console.log("★V6 写手证人分层="+JSON.stringify(cnt(writes,(r)=>r.w))
  +"  段内命中率="+writes.filter((r)=>r.inSpan).length+"/"+writes.length);
console.log("表 A（W1∪W2）写手="+WA.length+" 按基址="+JSON.stringify(cnt(WA,(r)=>r.base)));
console.log("表 A 按模式="+JSON.stringify(cnt(WA,(r)=>r.md))+" 按助记符="+JSON.stringify(cnt(WA,(r)=>r.mn)));
console.log("表 A 按证人级="+JSON.stringify(cnt(WA,(r)=>r.w))+"（W1="+WA.filter(r=>r.w==="W1").length
  +" W2="+WA.filter(r=>r.w==="W2").length+"）");
console.log("★V3 表 A 中 X 变址且基址=$00E2 的写手="+WA.filter(r=>r.md==="X"&&r.base==="$e2").length
  +" 条；$e2 全部写手="+WA.filter(r=>r.base==="$e2").length+" 条");
console.log("★V5 表 A 名册外写手="+WA.filter(r=>r.owner==="（名册外）").length
  +" 条／表 B（无证人，仅候选）="+WB.length+" 条，其按基址="+JSON.stringify(cnt(WB,(r)=>r.base)));
console.log("\n── 表 A：有静态对齐证人的写手（基址 $e2 优先）────────────────────────");
for(const r of WA){
  console.log("  "+r.w+" "+r.phys+" log$"+r.log+" b"+String(r.bank).padStart(2)+" "
    +(r.mn||"").toUpperCase().padEnd(4)+" ["+r.md+"/"+r.idxReg+"] "+r.text.padEnd(20)+" "+r.owner);
}
console.log("\n── 表 A：读手里基址 $e2 的那批（谁在消费这个状态字节）───────────────");
for(const r of RA.filter((r)=>r.base==="$e2")) console.log("  "+r.w+" "+r.phys+" log$"+r.log+" b"+String(r.bank).padStart(2)+" "
  +(r.mn||"").toUpperCase().padEnd(4)+" ["+r.md+"/"+r.idxReg+"] "+r.text.padEnd(20)+" "+r.owner);
console.log("读手：表 A="+RA.length+" 表 B="+RB.length+"；表 A 中基址 $e2 的="+RA.filter((r)=>r.base==="$e2").length
  +"，其中 X 变址="+RA.filter((r)=>r.base==="$e2"&&r.md==="X").length);
if(suspect.length){ console.log("\n── SUSPECT（不算写手，逐条给原因）─────────────────────────────────");
  for(const x of suspect.slice(0,40)) console.log("  "+H5(x.ph)+"  "+x.text+"  md="+x.md+"  因："+x.why); }
const bad=[];
if(suspect.length) bad.push("V1 有 "+suspect.length+" 条 SUSPECT（基址/模式不可解），要逐条给原因后才可放行");
if(!WA.length) bad.push("V6 表 A 为空＝静态侧一条可信写手都没有，本层无法给候选表");
if(!WA.some(r=>r.md==="X"&&r.base==="$e2")) bad.push("V3 表 A 没有 X 变址的 $00E2 写指令⇒`$E2,x`「一格一槽」没有静态证人");
if(WA.some(r=>!r.phys||!r.log||!r.owner)) bad.push("V2 表 A 有命中缺 phys/log/归属字段");
console.log("\n[结论] FAIL="+bad.length);
for(const b of bad) console.log("  FAIL "+b);
if(OUT){ fs.writeFileSync(OUT,JSON.stringify({schema:"dd2-e2-static/v2",window:[LO,HI],
  scanned:P.length,w1:W1.size,writes,reads,suspect},null,1)); console.log("json→"+OUT); }
process.exit(bad.length?1:0);
