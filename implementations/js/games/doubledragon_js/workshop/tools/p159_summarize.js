"use strict";
/* P5b159 汇总：跳表落点例程的动态画像＋与 p158 的逐落点互钉。
 * 判据（任一不成立即 throw，不产出"看着对"的汇总）：
 *  L0 带齐＋frames/boots＋NMI 向量读数；
 *  L1 逐落点互钉：disp.perTarget 每项＝p158 该带该表的 layout 笔数，且 Σdisp.perTarget＝p158 dispN；
 *  L2 区间记账守恒：派发＝落点ok＋NMI＋Σother；opened＝ok；Σevents＝opened；closed＝opened；
 *  L3 空操作项：落点 $ae9d 首字节＝$60(rts) 且全部区间 n＝1、执行集合只有一格、收口理由恒 rts；
 *  L4 复位不吞区间：boot 收口笔数＝Σ perTarget.reason.boot，且 ≤ boots−1（末次复位后不可能再有 boot 收口）；
 *  J4 带件首行 meta.producerSha＝盘上 tools/p159_targets.js 的 sha256（读数与交付工具同一份字节）；
 *  L5 名目闭合：出现过的收口理由必须全在名册内（新名目＝记账口径变了，必须人来判）。
 * 用法：node p159_summarize.js <dir> <out.json> */
const fs=require("fs"),path=require("path"),Crypto=require("crypto");
const sha256=b=>Crypto.createHash("sha256").update(b).digest("hex");
const META={};
const dir=process.argv[2],OUT=process.argv[3];
if(!dir||!OUT) throw new Error("用法 p159_summarize.js <dir> <out.json>");
const BANDS=(process.env.BANDS||"boss,over,pause").split(",");
const expect={boss:[60000,2],over:[20300,1],pause:[3600,1]};
const REASONS=new Set(["rts","rti","dispatch-inside","cap","boot","run-end"]);
const NULL_TGT="$ae9d";
const P158=JSON.parse(fs.readFileSync(path.resolve(__dirname,"../evidence/p5b158_dispatcher.json"),"utf8"));
const per={};
for(const b of BANDS){ const f=path.join(dir,"p159_"+b+".jsonl");
  if(!fs.existsSync(f)) throw new Error("缺带件 "+f);
  const lines=fs.readFileSync(f,"utf8").trim().split("\n");
  const meta=JSON.parse(lines[0]);
  if(meta.t!=="meta"||meta.band!==b) throw new Error("J4 首行非本带 meta "+b);
  const nowSha=sha256(fs.readFileSync(path.resolve(__dirname,"p159_targets.js")));
  if(meta.producerSha!==nowSha) throw new Error("J4 带件字节≠盘上工具字节 "+b+" 带内="+meta.producerSha.slice(0,16)+" 盘上="+nowSha.slice(0,16));
  meta.lineCount=lines.length-1; META[b]=meta;
  const t=JSON.parse(lines[lines.length-1]);
  if(t.t!=="tail"||t.band!==b) throw new Error("tail 错位 "+f);
  if(t.frames!==expect[b][0]||t.boots!==expect[b][1]) throw new Error("L0 frames/boots 不符 "+b);
  if(t.nmiVec!=="$ff60") throw new Error("L0 NMI 向量漂移 "+b+" "+t.nmiVec);
  const pb=P158.perBand[b]; if(!pb) throw new Error("L1 p158 无此带 "+b);
  // L1
  const expByTgt={}; for(const y in pb.layout) expByTgt[pb.layout[y].tgt]=pb.layout[y].n;
  const sumT=Object.values(t.disp.perTarget).reduce((a,x)=>a+x,0);
  if(sumT!==t.disp.n||sumT!==pb.dispN) throw new Error("L1 ΣperTarget≠派发数 "+b+" "+sumT+"/"+t.disp.n+"/"+pb.dispN);
  for(const k in expByTgt) if((t.disp.perTarget[k]||0)!==expByTgt[k])
    throw new Error("L1 落点笔数≠p158 "+b+" "+k+" "+(t.disp.perTarget[k]||0)+" vs "+expByTgt[k]);
  for(const k in t.disp.perTarget) if(!(k in expByTgt)) throw new Error("L1 p158 没有这个落点 "+b+" "+k);
  // L2
  const osum=Object.values(t.after.other).reduce((a,x)=>a+x,0);
  if(t.disp.n!==t.after.ok+t.after.nmi+osum) throw new Error("L2 派发不守恒 "+b);
  if(t.after.opened!==t.after.ok) throw new Error("L2 opened≠ok "+b);
  const ev=Object.values(t.perTarget).reduce((a,x)=>a+x.events,0);
  if(ev!==t.after.opened) throw new Error("L2 Σevents≠opened "+b+" "+ev+"/"+t.after.opened);
  if(t.after.closed!==t.after.opened) throw new Error("L2 closed≠opened "+b);
  // L3
  const nl=t.perTarget[NULL_TGT];
  if(!nl) throw new Error("L3 空操作落点无事件 "+b);
  if(!nl.static||nl.static.firstByte!=="$60"||nl.static.firstMn!=="rts") throw new Error("L3 落点首字节非 RTS "+b);
  if(Object.keys(nl.reason).length!==1||nl.reason.rts!==nl.events) throw new Error("L3 空操作项收口理由不纯 "+b+" "+JSON.stringify(nl.reason));
  if(nl.maxIns!==1||nl.minIns!==1||nl.n1!==nl.events) throw new Error("L3 空操作项区间指令数非 1 "+b);
  for(const [tk2,s2] of Object.entries(t.perTarget)) if(s2.unbalanced!==0) throw new Error("L2 深度未归零就收口 "+b+" "+tk2+" "+s2.unbalanced);
  if(nl.setSize!==1) throw new Error("L3 空操作项执行集合非单格 "+b+" "+nl.setSize);
  if(nl.writeTotal!==0) throw new Error("L3 空操作项不该有写 "+b+" "+nl.writeTotal);
  // L4/L5
  let bootSum=0; for(const s of Object.values(t.perTarget)) bootSum+=(s.reason.boot||0);
  if(bootSum!==t.after.closedAtBoot) throw new Error("L4 boot 收口笔数不守恒 "+b+" "+bootSum+"/"+t.after.closedAtBoot);
  if(bootSum>t.boots-1) throw new Error("L4 boot 收口多于复位数 "+b+" "+bootSum+">"+(t.boots-1));
  for(const [tk,s] of Object.entries(t.perTarget)) for(const r in s.reason){
    if(!REASONS.has(r)) throw new Error("L5 未登记的收口理由 "+b+" "+tk+" "+r); }
  per[b]={frames:t.frames,boots:t.boots,nmiVec:t.nmiVec,dispN:t.disp.n,ok:t.after.ok,nmi:t.after.nmi,
    other:t.after.other,opened:t.after.opened,closed:t.after.closed,closedAtBoot:t.after.closedAtBoot,
    perTarget:t.perTarget};
}
const tgtIndex={};
for(const b of BANDS) for(const [tk,s] of Object.entries(per[b].perTarget)){
  const r=tgtIndex[tk]||(tgtIndex[tk]={static:s.static,perBand:{},reason:{},insTotal:0,writeCells:{}});
  r.perBand[b]={events:s.events,meanIns:s.meanIns,minIns:s.minIns,maxIns:s.maxIns,n1:s.n1,maxDepth:s.maxDepth,setSize:s.setSize,
    setMin:s.setMin,setMax:s.setMax,sigKinds:s.sigKinds,writeTotal:s.writeTotal,reason:s.reason,
    ramArrivals:s.ramArrivals,ramTop:s.ramTop};
  r.insTotal+=s.insTotal;
  for(const rr in s.reason) r.reason[rr]=(r.reason[rr]||0)+s.reason[rr];
  for(const [k,v] of s.cells) r.writeCells[k]=(r.writeCells[k]||0)+v;
  r.cellsTop=Object.entries(r.writeCells).sort((a,b)=>b[1]-a[1]).slice(0,8);
}
const doc={schema:"dd2-dispatch-targets/v1",generatedBy:"tools/p159_summarize.js",bands:BANDS,
 provenance:{producer:"tools/p159_targets.js",producerSha:sha256(fs.readFileSync(path.resolve(__dirname,"p159_targets.js"))),
  summarizerSha:sha256(fs.readFileSync(path.resolve(__dirname,"p159_summarize.js"))),
  p158FileSha:sha256(fs.readFileSync(path.resolve(__dirname,"../evidence/p5b158_dispatcher.json"))),
  bands:Object.fromEntries(BANDS.map(x=>[x,{tape:META[x].tape,tapeSha:META[x].tapeSha.slice(0,16),frames:META[x].frames,
   resets:META[x].resets,cap:META[x].cap,setcap:META[x].setcap,linesExclMeta:META[x].lineCount}]))},
 pinnedTo:"evidence/p5b158_dispatcher.json",
 method:"区间＝落点（派发后第一条到达）→ 深度模型收口：JSR(0x20) 深度＋1、RTS(0x60) 深度－1，深度归零处那条 RTS 的末＝本例程返回；"
   +"区间内再次到达派发器＝dispatch-inside 当场收口；指令数≥CAP(400)＝cap；physOf(pc)<0 的到达＝零页常驻代码，"
   +"opcode 从 RAM 视图取（否则 JSR/RTS 深度漏计），单列 ramArrivals/ramTop 发布",
 claims:{
  L1:"逐落点笔数与 p158 派发器逐格相等（两批不同工具、同一 p158 口径：tgt=(ram[$2C]<<8)|ram[$2B]）",
  L2:"区间记账闭合：派发＝ok＋NMI＋其它；opened＝ok；Σevents＝opened＝closed",
  L3:"落点 $ae9d（表项 A=0）＝空操作：ROM 首字节 $60，全部区间单指令、执行集合单格、零写",
  L4:"boot 处收口笔数守恒且 ≤ boots−1（每带只有复位那一次可截断区间）",
  scope:"执行集合与写 census 只发布不判；dispatch-inside/cap 只说明收口理由，不说明该例程有无返回语义；"
   +"静态只给落点首字节＋不跟随分支的线性扫描（branches＝该对照的弱点标注）；"
   +"落点例程的领域含义本批一律不命名；区间内 bus.write 口径受编译档外壳影响＝下界；R-MOVE-2/3 不命名"},
 perBand:per,targetIndex:tgtIndex};
fs.writeFileSync(OUT,JSON.stringify(doc,null,1)+"\n");
console.log("SUMMARIZE PASS ->",OUT);
for(const b of BANDS){ const p=per[b];
  console.log(b,"派发="+p.dispN,"ok="+p.ok,"nmi="+p.nmi,"项="+Object.keys(p.perTarget).length,
    "dispatch-inside="+Object.values(p.perTarget).reduce((a,s)=>a+(s.reason["dispatch-inside"]||0),0),
    "cap="+Object.values(p.perTarget).reduce((a,s)=>a+(s.reason.cap||0),0)); }
