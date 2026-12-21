"use strict";
/* P5b157 汇总：旁路闸门读数＋与 p156 的跨批互钉。
 * 判据：
 *  L0 带齐＋frames/boots；
 *  L1 闸门守恒：gate.n == taken+notTaken+ΣotherOutcome（逐带 throw）；
 *  L2 跨批互钉（读 evidence/p5b156_jsr_attr.json）：taken.n==p156 bypass(prev ph$b076)、notTaken.n==p156 jsrSite$b082.n；
 *  L3 A 值域复核（与工具 T1 同判据，防带件被篡改）：taken⊆[2,ff]、notTaken⊆[00,01]；
 *  L4 入边形状：entry.prevHist 键必须都具名（非 none），且 Σentry.prevHist==entry.n；entry.n 与 gate.n 差值单列（其它入边候选）。
 * 用法：node p157_summarize.js <dir> <out.json> */
const fs=require("fs"),path=require("path");
const dir=process.argv[2],OUT=process.argv[3];
if(!dir||!OUT) throw new Error("用法 p157_summarize.js <dir> <out.json>");
const BANDS=(process.env.BANDS||"boss,over,pause").split(",");
const expect={boss:[60000,2],over:[20300,1],pause:[3600,1]};
const P156=JSON.parse(fs.readFileSync(path.resolve(__dirname,"../evidence/p5b156_jsr_attr.json"),"utf8"));
const per={};
for(const b of BANDS){ const f=path.join(dir,"p157_"+b+".jsonl");
  if(!fs.existsSync(f)) throw new Error("缺带件 "+f);
  const lines=fs.readFileSync(f,"utf8").trim().split("\n");
  const t=JSON.parse(lines[lines.length-1]);
  if(t.t!=="tail"||t.band!==b) throw new Error("tail 错位 "+f);
  if(t.frames!==expect[b][0]||t.boots!==expect[b][1]) throw new Error("L0 frames/boots 不符 "+b);
  const osum=Object.values(t.otherOutcome).reduce((a,x)=>a+x,0);
  if(t.gate.n!==t.taken.n+t.notTaken.n+osum) throw new Error("L1 闸门不守恒 "+b);
  const p=P156.perBand[b]; if(!p) throw new Error("L2 p156 无此带 "+b);
  const byp=p.bypassBCS, jsr85=(p.jsrSites["jsrsite_ph$b082"]||{n:0}).n;
  if(t.taken.n!==byp) throw new Error("L2 taken≠p156旁路 "+b+" "+t.taken.n+" vs "+byp);
  if(t.notTaken.n!==jsr85) throw new Error("L2 notTaken≠p156 jsrSite$b082 "+b+" "+t.notTaken.n+" vs "+jsr85);
  for(const k of Object.keys(t.taken.aHist)) if(parseInt(k,16)<2) throw new Error("L3 taken A<2 "+b+" "+k);
  for(const k of Object.keys(t.notTaken.aHist)) if(parseInt(k,16)>=2) throw new Error("L3 notTaken A≥2 "+b+" "+k);
  const esum=Object.values(t.entry.prevHist).reduce((a,x)=>a+x,0);
  if(esum!==t.entry.n) throw new Error("L4 entry 和≠n "+b);
  if("none" in t.entry.prevHist) throw new Error("L4 entry 有 none 前驱 "+b);
  per[b]={frames:t.frames,boots:t.boots,gate:t.gate,taken:t.taken,notTaken:t.notTaken,
    otherOutcome:t.otherOutcome,entry:t.entry,entryMinusGate:t.entry.n-t.gate.n,w12:{n:t.w12.n,pokeHits:t.w12.pokeHits,perPh:t.w12.perPh},
    p156:{bypassBCS:byp,jsrSiteB082:jsr85}};
}
const doc={schema:"dd2-gate12/v1",generatedBy:"tools/p157_summarize.js",bands:BANDS,perBand:per,
 claims:{
  L1:"闸门守恒：到达 ph$0b076（CMP 末）后恰一条到达以其为 prev＝taken($b085)/notTaken($b078)/其它具名（NMI 插入落 other）",
  L2:"跨批互钉：taken＝p156 旁路笔（prev ph$b076）、notTaken＝p156 jsrSite$b082 到达——两条独立通道同数（p156 的 famAdj/post 口径 vs 本批闸门结果口径）",
  L3:"A 值域＝CMP/BCS 机器语义的动态复核：taken 全 A≥2、notTaken 全 A<2（A 于闸门时刻采样）",
  L4:"入边枚举：进入 $b072 的 prev 边具名；entry.n−gate.n 单列＝其它入边候选（不解释）",
  scope:"A≠ram[$12] 单列=mismatch（NMI 在 LDA $12 与采样之间改写可致合法不等，不构成异常证明）；$12 的领域语义本批不判；W12 不含 pokes 直写（pokeHits 单列）；RMW 同值两笔口径＝bus.write 笔数"}};
fs.writeFileSync(OUT,JSON.stringify(doc,null,1)+"\n");
console.log("SUMMARIZE PASS ->",OUT);
for(const b of BANDS){ const p=per[b];
  console.log(b,"闸门="+p.gate.n,"taken="+p.taken.n,"notTaken="+p.notTaken.n,"other="+JSON.stringify(p.otherOutcome),
   "mismatch="+p.gate.mismatch,"入边="+JSON.stringify(p.entry.prevHist),"W12="+p.w12.n+"/poke"+p.w12.pokeHits); }
