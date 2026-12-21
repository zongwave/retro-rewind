"use strict";
/* P5b158 汇总：$AE79 跳表派发器枚举＋表布局判定＋与 p157 的跨批互钉。
 * 判据（任一不成立即 throw，不产出"看着对"的汇总）：
 *  L0 带齐＋frames/boots；
 *  L1 落点守恒：disp.n == after.ok + after.nmi + Σafter.other，且 other 必须为空（非空＝某次派发没落到表所指处）；
 *  L2 跨批互钉：yTgt[$12][$b072] == p157 perBand[b].entry.n（p157＝闸门入边口径，本批＝派发器口径，两条通道）；
 *  L3 表布局：表基 $AE79、项＝小端 16 位、地址＝$AE79+Y ⇒ 逐个观测 Y 复核 prg[base+Y]|prg[base+1+Y]<<8 == tgt，且 Σtgt==disp.n；
 *  L4 窗口：sigHist 只有一个键且其第 2 槽＝5（p155 §③ 的 8K#5 恒挂 $a000 窗在此处复现）；
 *  L5 形状：Y 全偶（宿主 ASL A;TAY）、Y≤$22（读到的表项范围内）、三带 tableBytes 逐字节相同（防工具漂移）。
 * 用法：node p158_summarize.js <dir> <out.json> */
const fs=require("fs"),path=require("path");
const dir=process.argv[2],OUT=process.argv[3];
if(!dir||!OUT) throw new Error("用法 p158_summarize.js <dir> <out.json>");
const BANDS=(process.env.BANDS||"boss,over,pause").split(",");
const expect={boss:[60000,2],over:[20300,1],pause:[3600,1]};
const TABLE_BASE=0x0ae79, TBL_OFF=0x0ae78;   // tableBytes 自 $ae78 起（$ae78 本身是 JMP ($002B) 的操作数高字节）
const P157=JSON.parse(fs.readFileSync(path.resolve(__dirname,"../evidence/p5b157_gate12.json"),"utf8"));
const EXP_HOST_PROLOGUE="a0 00 b1 29 0a a8";  // $ae66 LDY #$00 / $ae68 LDA ($29),Y / $ae6a ASL A / $ae6b TAY
const EXP_HOST13="b9 79 ae 85 2b b9 7a ae 85 2c 6c 2b 00";   // $ae6c..$ae78 宿主（末条 JMP ($002B)）
const ST=require("./paramlife_static.js");
const bytesAt=(a,n)=>[...ST.prg.subarray(a,a+n)].map(x=>x.toString(16).padStart(2,"0")).join(" ");
const per={}; let tblRef=null;
for(const b of BANDS){ const f=path.join(dir,"p158_"+b+".jsonl");
  if(!fs.existsSync(f)) throw new Error("缺带件 "+f);
  const lines=fs.readFileSync(f,"utf8").trim().split("\n");
  const t=JSON.parse(lines[lines.length-1]);
  if(t.t!=="tail"||t.band!==b) throw new Error("tail 错位 "+f);
  if(t.frames!==expect[b][0]||t.boots!==expect[b][1]) throw new Error("L0 frames/boots 不符 "+b);
  if(t.nmiVec!=="$ff60") throw new Error("L1 NMI 向量读数漂移 "+b+" "+t.nmiVec);
  // L1
  const osum=Object.values(t.after.other).reduce((a,x)=>a+x,0);
  if(t.disp.n!==t.after.ok+t.after.nmi+osum) throw new Error("L1 落点不守恒 "+b);
  if(osum!==0) throw new Error("L1 有未归属落点 "+b+" "+JSON.stringify(t.after.other));
  // L2
  const p=P157.perBand[b]; if(!p) throw new Error("L2 p157 无此带 "+b);
  const cnt72=(t.disp.yTgt["12"]||{})["$b072"]||0;
  if(cnt72!==p.entry.n) throw new Error("L2 $b072 笔数≠p157 入边 n "+b+" "+cnt72+" vs "+p.entry.n);
  // L3 表布局
  const tb=t.static.tableBytes.split(" ").map(x=>parseInt(x,16));
  if(tblRef===null) tblRef=t.static.tableBytes; else if(t.static.tableBytes!==tblRef) throw new Error("L5 三带 tableBytes 漂移 "+b);
  // 最终字节门 J4：static 形状（读窗加长与末项补全发生在工具字节里）
  if(t.static.schema!=="dd2-dispatch-static/v2") throw new Error("J4 static.schema 非 v2（旧工具字节？）"+b+" "+t.static.schema);
  if(t.static.tableRange!=="ph$0ae78-ph$0aea0") throw new Error("J4 tableRange 非 41 字节读窗（旧工具字节？）"+b+" "+t.static.tableRange);
  // 静态第二通道：表区/宿主/前奏字节由本工具直接从 ROM 图读，与带件里工具转抄的 tableBytes 对拍
  if(ST.prg.subarray(TBL_OFF,TBL_OFF+tb.length).toString("hex")!==tb.map(x=>x.toString(16).padStart(2,"0")).join("")) throw new Error("L3 tableBytes≠ROM 图 "+b);
  if(bytesAt(0x0ae66,6)!==EXP_HOST_PROLOGUE) throw new Error("L3 选择子前奏字节漂移 "+b+" "+bytesAt(0x0ae66,6));
  if(bytesAt(0x0ae6c,13)!==EXP_HOST13) throw new Error("L3 宿主 13 字节漂移 "+b+" "+bytesAt(0x0ae6c,13));
  let sum=0; const layout={};
  for(const [yk,mp] of Object.entries(t.disp.yTgt)){ const Y=parseInt(yk,16);
    if(Y%2!==0) throw new Error("L5 Y 非偶 "+b+" $"+yk);
    if(Y>0x22) throw new Error("L5 Y 超出已读表项范围 "+b+" $"+yk);
    const lo=tb[1+Y], hi=tb[2+Y];                      // tb[0]＝$ae78
    const tgt=((hi<<8)|lo)>>>0;
    for(const [tk,c] of Object.entries(mp)){ sum+=c;
      if(tk!==("$"+tgt.toString(16))) throw new Error("L3 表项≠观测落点 "+b+" Y=$"+yk+" 表=$"+tgt.toString(16)+" 观测="+tk);
      layout[yk]={tgt:tk,n:c,entry:("$"+tgt.toString(16))}; } }
  if(sum!==t.disp.n) throw new Error("L3 Σtgt≠disp.n "+b+" "+sum+" vs "+t.disp.n);
  // L4
  const sigs=Object.keys(t.disp.sigHist);
  if(sigs.length!==1||sigs[0].split(",")[1]!=="5") throw new Error("L4 窗口签名 "+b+" "+JSON.stringify(t.disp.sigHist));
  per[b]={frames:t.frames,boots:t.boots,nmiVec:t.nmiVec,dispN:t.disp.n,after:t.after,
    yHist:t.disp.yHist,tgtHist:t.disp.tgtHist,layout,p157entryN:p.entry.n,nmi:t.after.nmi,sig:sigs[0]};
}
const tbArr=tblRef.split(" ").map(x=>parseInt(x,16));
const READ_ENTRIES=Array.from({length:20},(_,A)=>({A,Y:"$"+(2*A).toString(16).padStart(2,"0"),
  target:"$"+((((tbArr[2+2*A]<<8)|tbArr[1+2*A])>>>0).toString(16))}));
const doc={schema:"dd2-dispatcher/v1",generatedBy:"tools/p158_summarize.js",bands:BANDS,
 table:{base:"$AE79",stride:2,entry:"小端 16 位（低字节在 $AE79+Y，高字节在 $AE7A+Y）",
   note:"$AE78 是宿主末条 JMP ($002B) 的操作数高字节，不是表项；表紧接在宿主之后内联",
   readEntries:READ_ENTRIES,
   bytesFromAE78:tblRef,
   host:{ph:"ph$0ae6c",bytes:bytesAt(0x0ae6c,13)},
   selector:{ph:"ph$0ae66",bytes:bytesAt(0x0ae66,6),read:"LDY #$00 / LDA ($29),Y / ASL A / TAY ⇒ 选择子＝记录流首字节<<1（静态读字节，语义未判）"},
   byteSource:"tableBytes（带件内工具转抄）与 summarize 直读 ROM 图 两通道逐字节对拍（L3）"},
 perBand:per,
 claims:{
  L1:"落点守恒且零未归属：每次到达 $ae76 的派发，其后第一条以它为前驱的到达＝表所指目标（NMI 抢占单列，boss 带 2 笔）",
  L2:"跨批互钉：目标 $b072 的派发笔数＝p157 该片段入边笔数（94/42/3）——派发器口径与闸门入边口径两条通道同数",
  L3:"表布局已判定：表基 $AE79、项＝小端 16 位、步长＝Y（Y＝选择子<<1）；逐个观测 Y 的表项与实测落点 12/12 相等",
  L4:"派发时刻 PRG 窗口签名恒 `4,5,14,15`（第 2 槽＝5＝8K#5 恒挂 $a000）＝p155 §③ 在派发时刻的复现",
  scope:"选择子＝`LDA ($29),Y`（Y=0）的记录流首字节<<1（静态读字节，语义未判）；表 20 项里 A=1/8/11/14/15/16/18/19 在三带内零观测（未观测≠不可能）；各落点例程的领域含义本批一律不命名；R-MOVE-2/3 不命名"} };
fs.writeFileSync(OUT,JSON.stringify(doc,null,1)+"\n");
console.log("SUMMARIZE PASS ->",OUT);
for(const b of BANDS){ const p=per[b];
  console.log(b,"派发="+p.dispN,"落点ok="+p.after.ok,"nmi="+p.nmi,"$b072="+p.layout["12"].n+"(p157="+p.p157entryN+")","签名="+p.sig,"项数="+Object.keys(p.layout).length); }
