"use strict";
/* P5b57 路由索引账：把 v6 golden 里每笔派发读数 rd 换成「路由到哪个 handler、该 handler 含不含运动尾」，
 * 再与实际出现的内核调用 K 对账。要回答的是「运动事件由谁发起」里最具体的一层：
 * 扫描环读到的索引字节 → $80CA 向量表 → handler 本体 → 是否走到 $9E38。
 * 静态侧只用已证事实：
 *   · $80B9 只有一条 ASL ⇒ 表偏移＝2×(v&$7F)，bit7 不参与路由（P5b9 勘正／P5b29／P5b51）；
 *   · 表 base ph$80CA，128 项 ×2B ⇒ 跨度 ph$80CA..ph$81C9（P5b9 文档里写的 $81A9 是跨度串笔误，本批勘正）；
 *   · 含尾判定＝从 handlerEntry(idx) 跟 JSR/JMP 目标、相对分支、span 直落，到 $9E38 或 ph$9fbf 即判含尾（P5b19 的 49 项）。
 * 归属方向（本批的口径要点）：以 K 为主语反查——每笔内核归属于「同槽、帧号为 f 或 f-1、序号在它之前」的最近一笔派发。
 *   正向（rd 去找下一个 K）会把邻帧里本属于下一帧派发的内核错配给上一帧的派发，band0 首跑就是这样造出 6 例假反例。
 * 计数窗口＝整份 golden（与 P5b51..P5b56 已发表计数同口径）；--from 只用于变异注入的取样范围。
 * 用法: node tools/trace7_index_ledger.js <v6 golden> [--label 名] [--from 帧]
 *       [--pin 档.json] [--observe [--pinout 档.json]] [--verbose]
 *       [--mv-dropK n] [--mv-orphanK n] [--mv-idxswap n] */
const fs=require("fs");
const SS=require("./selector_static.js");
const argv=process.argv.slice(2), arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const VALOPT=new Set(["--label","--from","--pin","--pinout","--mv-dropK","--mv-orphanK","--mv-idxswap"]);
let file=null; for(let i=0;i<argv.length;i++){ if(argv[i].startsWith("--")){ if(VALOPT.has(argv[i]))i++; continue; } file=argv[i]; break; }
if(!file||!fs.existsSync(file)) throw new Error("用法: trace7_index_ledger.js <v6 golden jsonl> [--label 名]");
const LABEL=arg("--label",file);
const FROM=NUM(arg("--from","3227"));
const FIRST=argv.includes("--observe");
const PININ=arg("--pin",null), PINOUT=arg("--pinout",null);
const PIN=PININ?JSON.parse(fs.readFileSync(PININ,"utf8")):null;
if(PININ&&!FIRST&&PIN.from!==FROM) throw new Error(`钉档口径不符：--pin 记的 from=${PIN.from}，本次 --from=${FROM}`);
const mv={dropK:NUM(arg("--mv-dropK","0")),orphanK:NUM(arg("--mv-orphanK","0")),idxswap:NUM(arg("--mv-idxswap","0"))};
const used={dropK:0,orphanK:0,idxswap:0};
const out=(s)=>console.log(s); const FAIL=[], OBS=[];
const KEYF=["mev","rd","we","rw"];
const RE={rd:/^R([0-6]):([0-9a-f]{2})@([0-9]+)$/, K:/^K([0-6]):([0-9a-f]{4})@([0-9]+)$/,
  T:/^T([0-6]):([XY][+-]):([0-9a-f]{4}):(-?[0-9]+)@([0-9]+)$/};
let rows=fs.readFileSync(file,"utf8").trim().split("\n").map(l=>JSON.parse(l));
for(const r of rows) for(const k of KEYF.concat(["rt","dist"]))
  if(r[k]===undefined) throw new Error("不是 dd2-trace/v6 golden：f"+r.f+" 缺键 "+k);
/* ── 解析：整份计数；mev 里 K/T 同组，按类型拆组会丢组内次序（P5b55 勘正五条之一）── */
const rd=[],K=[],T=[]; let noOrd=0, tokTot=0;
for(const r of rows){ for(const t of String(r.rd||"").split(";").filter(x=>x)){ tokTot++;
    const m=RE.rd.exec(t); if(!m){ if(!/@[0-9]+$/.test(t)) noOrd++; continue; }
    rd.push({f:r.f,slot:+m[1],v:parseInt(m[2],16),ord:+m[3]}); }
  for(const t of String(r.mev||"").split(";").filter(x=>x)){ tokTot++;
    let m=RE.K.exec(t); if(m){ K.push({f:r.f,slot:+m[1],thd:m[2],ord:+m[3]}); continue; }
    m=RE.T.exec(t); if(m){ T.push({f:r.f,slot:+m[1],axis:m[2],thd:m[3],d:+m[4],ord:+m[5]}); continue; }
    if(!/@[0-9]+$/.test(t)) noOrd++; } }
if(tokTot>0&&noOrd===tokTot) throw new Error("不是 dd2-trace/v6 golden：整份 "+tokTot+" 条事件都没有 @n 序号线");
/* ── 静态索引语义表（ROM 性质，与带无关）── */
const hex4e=(n)=>"$"+n.toString(16).padStart(4,"0");
const tailOf=new Array(128), entryOf=new Array(128), nameOf=new Array(128);
for(let i=0;i<128;i++){ const mt=SS.motionTailOf(i); entryOf[i]=SS.handlerEntry(i);
  tailOf[i]=mt?mt.kind:"none"; const r=SS.routineAt(entryOf[i]); nameOf[i]=r?r.name:"未归属"; }
const TAILSET=[...Array(128).keys()].filter(i=>tailOf[i]!=="none");
/* ── 派发索引语义贴到事件上 ── */
for(const e of rd){ e.i7=e.v&0x7f; e.bit7=(e.v>>7)&1; e.kind=tailOf[e.i7]; e.owner=false; }
/* ── 归属：每笔 K → 同槽、帧号 f 或 f-1、序号在前、序号最大的那笔 rd ── */
const bySlotRd=new Map(); for(const e of rd){ const a=bySlotRd.get(e.slot)||[]; a.push(e); bySlotRd.set(e.slot,a); }
for(const a of bySlotRd.values()) a.sort((x,y)=>x.ord-y.ord);
function ownerOfK(k){ const a=bySlotRd.get(k.slot)||[]; let lo=0,hi=a.length;
  while(lo<hi){ const m=(lo+hi)>>1; if(a[m].ord<=k.ord) lo=m+1; else hi=m; }
  for(let i=lo-1;i>=0;i--){ const e=a[i]; if(e.f===k.f||e.f===k.f-1) return e; }
  return null; }
function attribute(){ for(const e of rd){ e.owner=false; }
  for(const k of K){ const e=ownerOfK(k); k.owner=e; if(e){ k.leg=(e.f===k.f)?"same":"neighbor"; e.owner=true; } } }
attribute();
/* ── 变异注入（注入域＝判据读取域：本份 golden 里被归属/被计数的 rd 与 K）── */
if(mv.dropK){ for(let i=K.length-1;i>=0&&used.dropK<mv.dropK;i--){ const k=K[i];
    if(k.owner&&k.owner.kind!=="none"){ K.splice(i,1); used.dropK++; } }
  attribute(); }
if(mv.orphanK){ for(const k of K){ if(used.orphanK>=mv.orphanK) break;
    const bad=[0,1,2,3,4,5,6].filter(s=>s!==k.slot&&!rd.some(e=>e.slot===s&&(e.f===k.f||e.f===k.f-1)));
    if(!bad.length) continue; k.slot0=k.slot; k.slot=bad[0]; used.orphanK++; } }
if(mv.idxswap){ for(const e of rd){ if(used.idxswap>=mv.idxswap) break; if(!e.owner) continue;
    const free=TAILSET.length?[...Array(128).keys()].filter(i=>tailOf[i]==="none")[0]:null;
    if(free===null||free===e.i7) continue; e.v0=e.v; e.v=(e.bit7<<7)|free; e.i7=free; e.kind="none"; used.idxswap++; } }
/* 变异之后再统一归属一次：首版把归属只算在变异之前，orphanK 改挂槽之后 C31 读的还是旧归属，
 * 造出一条 FAIL=[] 的空变异（＝P5b53 dropR／P5b54 siteSwap／P5b55 setval「注入域≠读取域」同错的第四例，
 * 这次的表现形式不是注入样本选错，而是判据拿的是变异前的中间结果）。*/
attribute();
/* ── C28 无尾索引的派发不应拥有内核 ── */
{ const bad=[]; let n=0;
  for(const e of rd) if(e.kind==="none"){ n++; if(e.owner)
      bad.push(`f${e.f}s${e.slot} idx=${e.i7}[${nameOf[e.i7]}@${hex4e(entryOf[e.i7])}] 无尾却拥有内核`); }
  out(`  C28 无尾索引的派发（共 ${n}） 拥有内核=${bad.length}${bad.length?" 明细="+JSON.stringify(bad.slice(0,4)):""}`);
  if(bad.length) FAIL.push(`C28(${bad.length})`); }
/* ── C29 含尾索引的派发必须拥有内核（bit7 不参与，P5b29/P5b51 已证路由与 bit7 无关）── */
{ const bad=[]; let n=0;
  for(const e of rd) if(e.kind!=="none"){ n++; if(!e.owner)
      bad.push(`f${e.f}s${e.slot} idx=${e.i7}[${nameOf[e.i7]}] bit7=${e.bit7} 含尾(${e.kind})却没有内核`); }
  out(`  C29 含尾索引的派发（共 ${n}） 没有内核=${bad.length}${bad.length?" 明细="+JSON.stringify(bad.slice(0,4)):""}`);
  if(bad.length) FAIL.push(`C29(${bad.length})`); }
/* ── C31 每笔内核都必须有先行同槽派发（f 或 f-1）── */
{ const bad=K.filter(k=>!k.owner).map(k=>`K f${k.f}s${k.slot}@${k.ord} thd=${k.thd}${k.slot0!==undefined?` (原 s${k.slot0})`:""}`);
  out(`  C31 内核反查（共 ${K.length}） 无先行同槽派发=${bad.length}${bad.length?" 明细="+JSON.stringify(bad.slice(0,4)):""}`);
  if(bad.length) FAIL.push(`C31(${bad.length})`); }
/* ── C32 索引账（分带钉值／首观测）── */
const LED={}; for(const e of rd){ const key=String(e.i7);
  const b=LED[key]||(LED[key]={name:nameOf[e.i7],entry:hex4e(entryOf[e.i7]),tail:e.kind,n:0,bit7:0,own:0,same:0,neighbor:0});
  b.n++; if(e.bit7)b.bit7++; }
for(const k of K){ const e=k.owner; if(!e) continue; const b=LED[String(e.i7)]; b.own++; b[k.leg]++; }
const CNT={rd:rd.length,k:K.length,t:T.length,tailN:rd.filter(e=>e.kind!=="none").length,
  bit7:rd.filter(e=>e.bit7).length, idxn:0, notailN:rd.filter(e=>e.kind==="none").length};
CNT.idxn=Object.keys(LED).length;
{ const d=[];
  if(PIN&&!FIRST){ const pc=PIN.counts||{};
    for(const k of Object.keys(pc)) if(CNT[k]!==pc[k]) d.push(`${k}=${CNT[k]}≠钉 ${pc[k]}`);
    const pp=PIN.ledger||{}; for(const k of new Set([...Object.keys(pp),...Object.keys(LED)])){
      const a=pp[k]||{}, b=LED[k]||{};
      for(const f of ["n","bit7","own","same","neighbor","tail"]) if((a[f]||0)!==(b[f]||0)) d.push(`idx${k}.${f}=${b[f]||0}≠钉 ${a[f]||0}`);
      if(a.name&&a.name!==b.name) d.push(`idx${k}.name=${b.name}≠钉 ${a.name}`); } }
  out(`  C32 索引账 ${Object.keys(CNT).map(k=>FIRST?`${k}=${CNT[k]}`:`${k}=${CNT[k]}(钉 ${PIN&&PIN.counts?PIN.counts[k]:"?"})`).join(" ")} 索引数=${CNT.idxn} 钉值失配=${d.length}${d.length?" 明细="+JSON.stringify(d.slice(0,6)):""}`);
  if(d.length) FAIL.push(`C32钉值(${d.slice(0,6).join("；")})`); }
/* ── C33 含尾集合与本带激活子集（观察）── */
{ const act=new Set(Object.keys(LED).map(Number));
  const activeTail=TAILSET.filter(i=>act.has(i)), idle=TAILSET.filter(i=>!act.has(i));
  const nt=[...act].filter(i=>tailOf[i]==="none").sort((a,b)=>a-b);
  out(`  C33 静态含尾 ${TAILSET.length} 项；本带激活 ${activeTail.length} 项；激活但静态无尾的索引=${JSON.stringify(nt)}［观察］`);
  OBS.push(`C33:${JSON.stringify({activeTail:activeTail,idleTail:idle,notailActive:nt})}`); }
if(argv.includes("--verbose")){ const L=Object.keys(LED).map(Number).sort((a,b)=>a-b);
  for(const i of L){ const b=LED[String(i)];
    out(`    idx ${String(i).padStart(3)} ${b.entry} ${b.tail.padEnd(6)} 派发=${b.n} bit7=${b.bit7} 拥有内核=${b.own}（同帧 ${b.same}／邻帧 ${b.neighbor}）  ${b.name}`); } }
out(`  静态基线 向量表 ph$${SS.HANDLER_TABLE.toString(16)}..ph$${(SS.HANDLER_TABLE+255).toString(16)}（128 项 ×2B） 含尾索引=${TAILSET.length}`);
if(noOrd) FAIL.push(`C34缺序号线(${noOrd})`);
if(PINOUT) fs.writeFileSync(PINOUT, JSON.stringify({label:LABEL,from:FROM,counts:CNT,ledger:LED},null,1)+"\n");
out(`  结论行：FAIL=${JSON.stringify(FAIL)}`);
out(`      变异消耗=${JSON.stringify(used)}`);
process.exit(FAIL.length?1:0);
