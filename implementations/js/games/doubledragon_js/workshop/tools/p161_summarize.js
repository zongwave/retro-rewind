"use strict";
/* P5b161 汇总：零页蹦床 $07f0/$07f3 的装载-补丁-执行三方对账。
 * 判据：
 *  J4   带件 meta.producerSha ⇄ 盘上 tools/p161_ramcode.js；tapeSha ⇄ 盘上带子；staticSha ⇒ 不等即 throw。
 *  L2   恒等三方：ENTRIES[$7f0].n ＝ CTRL(按目标计)[0x7f0] ＝ RXE[$7f0]；且 $7f0 入口 caller 只有 ph$1484e；
 *       ramExec opcode $7f0="8d"、$7f3="60"；CTRL 目标集合只有 $7f0；区内在体 jsr 恒空。
 *  L3   补丁和＝执行数：LOADS[ph$14840@$7f1].n＋LOADS[ph$14848@$7f1].n ＝ RXE[$7f0]（全局）；
 *       逐 boot：补丁两站 boots 键集合 ⊆ {1..boots}，逐 boot 和 ≤ 该 boot 执行数（执行数无逐 boot 发布⇒只校全局等式）。
 *  L4   安装例程：bus 侧值 $7f0=8d/$7f2=40/$7f3=60 笔数 ＝ 解码侧 ph$14188/ph$1418d/ph$14192 笔数（两仪器互钉）；
 *       三站逐 boot 键集合＝{1..boots}（每 boot 至少装一次）；regionInits 每 boot 首值∈{全 ff, 全 00}。
 *  L5   区间口径复现钉：perTargetRam 逐落点 ramArrivals ⇄ p5b160_access.json 已发布值逐格相等（带名映射 bossinj→boss）。
 *  只登记不判：ph$1fd7b boot 清零（解码侧结构性不可见，窗口哨兵独有通道）；WCH 列表溢出（计数以 byAddr/busVals 为准）。
 * 用法：node p161_summarize.js --in /tmp/p161_out --out evidence/p5b161_ramcode [--bands pause,bossinj,over] */
const fs=require("fs"),path=require("path");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const IN=arg("--in","/tmp/p161_out"), OUT=arg("--out","evidence/p5b161_ramcode");
const sha=p=>require("crypto").createHash("sha256").update(fs.readFileSync(p)).digest("hex");
const TOOL=path.join(W,"tools","p161_ramcode.js");
const P160=path.join(W,"evidence","p5b160_access.json");
const ALL=[["pause","tapes/tape_pause.json"],["bossinj","evidence/p5b113_tape_bossinj_s3.json"],["over","tapes/tape_gameover.json"]];
const ONLY=arg("--bands","").split(",").filter(Boolean);
const BANDS=ONLY.length?ALL.filter(b=>ONLY.includes(b[0])):ALL;
if(!BANDS.length) throw new Error("--bands 取值都不认识");
const BANDA={"pause":"pause","bossinj":"boss","over":"over"};
const read=fp=>fs.readFileSync(fp,"utf8").trim().split("\n").map(l=>JSON.parse(l));
const gates={}; const B={};
for(const [band,tapeArg] of BANDS){
  const rows=read(path.join(IN,"p161_"+band+".jsonl"));
  const meta=rows[0], tail=rows.find(r=>r.t==="tail");
  if(meta.t!=="meta"||!tail) throw new Error(band+" 缺 meta/tail");
  if(meta.producer!=="tools/p161_ramcode.js") throw new Error(band+" meta.producer="+meta.producer);
  if(meta.producerSha!==sha(TOOL)) throw new Error("J4 producerSha 失配 "+band);
  if(meta.tapeSha!==sha(path.join(W,tapeArg))) throw new Error("J4 tapeSha 失配 "+band);
  if(meta.staticSha!==sha(path.join(W,"tools","paramlife_static.js"))) throw new Error("J4 staticSha 失配 "+band);
  if(tail.frames!==meta.frames||tail.boots!==meta.resets.length+1) throw new Error(band+" 帧/boots 不符");
  const g=[];
  /* L2 */
  const E=tail.entries["$7f0"], C=tail.ctrlByTarget["$7f0"], R=tail.ramExec.find(r=>r.addr==="$7f0");
  if(!E||!C||!R) throw new Error("L2 缺 $7f0 读数 "+band);
  if(!(E.n===C&&C===R.n)) throw new Error("L2 三方恒等不等 "+band+" E="+E.n+" C="+C+" R="+R.n);
  if(E.callers.length!==1||E.callers[0][0]!=="ph$1484e"||E.callers[0][1]!==E.n) throw new Error("L2 caller 不唯一 "+band+" "+JSON.stringify(E.callers));
  if(Object.keys(tail.ctrlByTarget).join()!=="$7f0") throw new Error("L2 CTRL 目标集合非单点 "+band);
  const op={}; for(const r of tail.ramExec) op[r.addr]=r.opcode;
  if(op["$7f0"]!=="8d"||op["$7f3"]!=="60") throw new Error("L2 opcode 不符 "+band+" "+JSON.stringify(op));
  if(Object.keys(tail.jsrTargets).length!==0) throw new Error("L2 区内在体 jsr 非空 "+band);
  g.push(["L2",E.n,C,R.n]);
  /* L3 */
  const L={}; for(const d of tail.loadDetail) L[d.site]=d;
  const p1=L["ph$14840@$7f1"], p2=L["ph$14848@$7f1"];
  if(!p1||!p2) throw new Error("L3 缺补丁站 "+band);
  if(p1.n+p2.n!==R.n) throw new Error("L3 补丁和≠执行数 "+band+" "+(p1.n+p2.n)+" vs "+R.n);
  const bootKeys=new Set(Array.from({length:tail.boots},(_,i)=>String(i+1)));
  for(const d of [p1,p2]) for(const bk in d.boots) if(!bootKeys.has(bk)) throw new Error("L3 补丁 boot 键越界 "+band+" "+bk);
  g.push(["L3",p1.n,p2.n,p1.n+p2.n,R.n]);
  /* L4 */
  const inst=[["ph$14188@$7f0","$7f0=8d"],["ph$1418d@$7f2","$7f2=40"],["ph$14192@$7f3","$7f3=60"]];
  const l4=[];
  for(const [site,valk] of inst){
    const d=L[site]; if(!d) throw new Error("L4 缺安装站 "+band+" "+site);
    const bv=tail.busVals[valk]; if(bv===undefined) throw new Error("L4 缺 bus 值 "+band+" "+valk);
    if(bv!==d.n) throw new Error("L4 解码⇄bus 不等 "+band+" "+site+" dec="+d.n+" bus="+bv);
    const dk=new Set(Object.keys(d.boots));
    for(const bk of bootKeys) if(!dk.has(bk)) throw new Error("L4 boot 未安装 "+band+" "+site+" boot="+bk);
    l4.push([site,d.n,bv]);
  }
  for(const [bnum,bytes] of tail.regionInits){
    const arr=bytes.split(" ");
    const allff=arr.every(x=>x==="ff"), all00=arr.every(x=>x==="00");
    if(!(allff||all00)) throw new Error("L4 regionInit 非全ff/全00 "+band+" boot"+bnum+" "+bytes);
  }
  const fin=tail.regionFinal.split(" ");
  if(fin[0]!=="8d"||fin[3]!=="60") throw new Error("L4 终态蹦床形状不符 "+band+" "+tail.regionFinal);
  g.push(["L4",l4.map(x=>x[1]).join("/"),tail.boots]);
  /* L5 */
  const p160=JSON.parse(fs.readFileSync(P160,"utf8")).bands[BANDA[band]];
  if(!p160) throw new Error("L5 p160 无带 "+BANDA[band]);
  const mine=tail.perTargetRam, theirs=p160.targets;
  const ks=new Set([...Object.keys(mine),...Object.keys(theirs)]);
  let n5=0;
  for(const k of ks){ const a=mine[k], b=theirs[k];
    if(!a||!b) throw new Error("L5 落点集合不等 "+band+" "+k);
    if(a.ramArrivals!==b.ramArrivals) throw new Error("L5 ramArrivals 不等 "+band+" "+k+" "+a.ramArrivals+" vs "+b.ramArrivals);
    n5++; }
  g.push(["L5",n5]);
  /* 登记面 */
  const regs={
    bootClearSite:"ph$1fd7b", bootClearWindowChanges:Object.entries(tail.windowChangesByAddr),
    wchOverflow:tail.windowChangesOverflow, wchCapNote:"WCH 列表只取前 400，计数以 byAddr/busVals 为准",
    pokeRegion:tail.pokeRegion.length,
    bootClearBus:Object.fromEntries(Object.entries(tail.busSites).filter(([k])=>k.startsWith("ph$1fd7d"))),
    installerClear:tail.busVals["$7f1=00"]
  };
  B[band]={frames:tail.frames,boots:tail.boots,tape:tapeArg,tapeSha:meta.tapeSha,
    identity:{entries:E.n,ctrl:C,rxe:R.n},patchSum:{sty:p1.n,sta:p2.n},
    installs:l4,windowByAddr:tail.windowChangesByAddr,perTargetRam:mine,registered:regs,
    regionFinal:tail.regionFinal,ramExec:tail.ramExec,loadDetail:tail.loadDetail,
    busVals:tail.busVals,windowChanges:tail.windowChanges};
  gates[band]=g;
}
const doc={schema:"dd2-p5b161/v1",generatedBy:"tools/p161_summarize.js",toolSha:sha(__filename),
  ramcodeSha:sha(TOOL),staticSha:sha(path.join(W,"tools","paramlife_static.js")),
  p5b160Sha:sha(P160),gates,bands:B};
fs.mkdirSync(path.dirname(path.join(W,OUT)),{recursive:true});
fs.writeFileSync(path.join(W,OUT+".json"),JSON.stringify(doc,null,1)+"\n");
console.log("SUMMARIZE PASS bands="+Object.keys(B).join(",")+" gates="+JSON.stringify(gates));
