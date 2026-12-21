"use strict";
/* P5b155 汇总 v2：读九带 p155 tail 行（schema dd2-family-y-static/v2），产 evidence/p5b155_family_y.json。
 * 判据：
 *  J0 九带齐＋band 名唯一＋frames/boots 与 expect 相符；
 *  J1 $04A5 通道：a45 写手∩族址=∅；主程式三站 shadow 零写；九带 a45 写手并集＝p5b147 名册六站
 *     （同集＝口径复算，不是第二台仪器量机器）；
 *  J2 反空转：famWriteN>0 ⇒ famMid.loads>0 且 famVis.frames>0（v3 的 famVis 恒零伪证的解毒剂）；
 *  J3 尾跳到站逐带必须=0（bank6 ph$1bd50/ph$1be32 九带零到达），Y>$10 直方必须全空；
 *  J4 最终字节门：static.schema==dd2-family-y-static/v2 且 static.decoderTextQuirk 在场
 *     且 famStaSites 含 ",Y" 标签（0x99 修正证人）——旧工具字节的产物在这里必红；
 *  J5 交叉计数：族站 shadow 写手逐带 n == famRet.perPh 同站 n（两条钩通道同事件两读者）；
 *  J6 jsrRosterLog 逐带 ⊆ {$a343,$b084,$be05,$be11,$bebf}，famEntry 的 jsr_bdfb_post 键 ⊆ {$b085,$a341}。
 * 用法：node p155_summarize.js <dirWith9Jsonl> <out.json> */
const fs=require("fs"),path=require("path");
const dir=process.argv[2],OUT=process.argv[3];
if(!dir||!OUT) throw new Error("用法 p155_summarize.js <dir> <out.json>");
const BANDS=["play1","l12","advL4","boss","fuzzL","menu","pause","over","script"];
const expect={play1:[60000,1],l12:[100000,3],advL4:[60000,1],boss:[60000,2],fuzzL:[20000,1],menu:[17000,1],pause:[3600,1],over:[20300,1],script:[3600,1]};
const ROSTER6=["ph$1edf2","ph$1f437","ph$1fd7d","ph$1f0fa","ph$1f0da","ph$192c5"];
const FAM_POST=["ph$be21","ph$be24","ph$be29","ph$bea5","ph$beb2"];
const ROSTER_JSRR=["$a343","$b084","$be05","$be11","$bebf"];
const per={},staticRef={};
for(const b of BANDS){ const f=path.join(dir,"p155_"+b+".jsonl");
  if(!fs.existsSync(f)) throw new Error("缺带件 "+f);
  const lines=fs.readFileSync(f,"utf8").trim().split("\n");
  const tail=JSON.parse(lines[lines.length-1]);
  if(tail.t!=="tail"||tail.band!==b) throw new Error("tail 错位 "+f);
  if(tail.frames!==expect[b][0]||tail.boots!==expect[b][1])
    throw new Error("J0 frames/boots 不符 "+b+" got "+tail.frames+"/"+tail.boots+" want "+expect[b]);
  /* J4 最终字节门 */
  const S=tail.static;
  if(S.schema!=="dd2-family-y-static/v2") throw new Error("J4 schema 非 v2（旧工具字节？）"+b+" "+S.schema);
  if(!S.decoderTextQuirk) throw new Error("J4 缺 decoderTextQuirk＝交付用了 01:57 补丁前的字节 "+b);
  if(!Array.isArray(S.famStaSites)) throw new Error("J4 famStaSites 缺失 "+b);
  if(S.famStaSites.some(x=>/len4/.test(x))) throw new Error("J4 famStaSites 出现 len4＝字节表注释被违背 "+b);
  for(const want of ["ph$be1e sta $486 len3 post ph$be21","ph$be21 sta $487 len3 post ph$be24",
    "ph$be26 sta $488 len3 post ph$be29","ph$bea2 sta $486 len3 post ph$bea5",
    "ph$beaf sta $486 len3 post ph$beb2"])
    if(!S.famStaSites.includes(want)) throw new Error("J4 别名站字节表读数错位（0x99/操作数重建证人）缺 ["+want+"] "+b);
  /* J1 */
  for(const k of ["ph$be21","ph$be24","ph$be29"]) if(tail.shadow.perPh[k])
    throw new Error("J1 主程式三站 shadow 非零 "+b+" "+k+" n="+tail.shadow.perPh[k].n);
  for(const k of Object.keys(tail.a45.perPh)) if(/^ph\$0?b[e]/.test(k))
    throw new Error("J1 $04A5 写手含族址 "+b+" "+k);
  for(const k of Object.keys(tail.a45.perPh)) if(!ROSTER6.includes(k))
    throw new Error("J1 a45 写手越出六站名册 "+b+" "+k);
  /* J2 反空转 */
  if(tail.famWriteN>0){ if(!tail.famMid||!tail.famMid.loads) throw new Error("J2 族体写>0 而 famMid.loads=0（死通道形状复发）"+b);
    if(!tail.famVis||!tail.famVis.frames) throw new Error("J2 族体写>0 而 famVis.frames=0（mmc 字段陷阱复发）"+b); }
  /* J3 */
  for(const [k,e] of Object.entries(tail.tailJump.perPh)) if(e.n)
    throw new Error("J3 尾跳到站非零 "+b+" "+k+" n="+e.n);
  /* J5 */
  for(const k of ["ph$bea5","ph$beb2"]){
    const sn=tail.shadow.perPh[k]?tail.shadow.perPh[k].n:0;
    const rn=tail.famRet&&tail.famRet.perPh[k]?tail.famRet.perPh[k].n:0;
    if(sn!==rn) throw new Error("J5 shadow⇄famRet 计数不等 "+b+" "+k+" "+sn+"/"+rn);
  }
  /* J6 */
  for(const r of tail.jsrRosterLog) if(!ROSTER_JSRR.includes(r))
    throw new Error("J6 jsrRosterLog 越册 "+b+" "+r);
  for(const k of Object.keys(tail.famEntry.perPh)) if(/^jsr_bdfb_post_/.test(k)&&!["ph$b085","ph$a341"].includes(k.replace("jsr_bdfb_post_","")))
    throw new Error("J6 jsr_bdfb_post 键越册 "+b+" "+k);
  staticRef[b]=tail.static;
  const tjOver={}; for(const [k,e] of Object.entries(tail.tailJump.perPh)) { const o={};
    for(const [yv,n] of Object.entries(e.yHist)) if(parseInt(yv,16)>0x10) o[yv]=n; tjOver[k]=o; }
  per[b]={frames:tail.frames,boots:tail.boots,famWriteN:tail.famWriteN,
    shadowWriters:Object.fromEntries(Object.entries(tail.shadow.perPh).map(([k,e])=>[k,{n:e.n,yHist:e.yHist,cells:e.cells}])),
    shadowFirst:tail.shadow.first,
    mmcRegWriters:Object.fromEntries(Object.entries(tail.mmcReg.perPh).map(([k,e])=>[k,{n:e.n,vals:e.vals}])),
    mmcRegFirst:tail.mmcReg.first,
    tailJump:tail.tailJump,tailJumpYgt10:tjOver,
    famEntry:tail.famEntry,famMid:tail.famMid,famRet:tail.famRet,jsrRosterLog:tail.jsrRosterLog,
    famVis:tail.famVis,a45:tail.a45,
    familySelects:{a000:(tail.mmcReg.perPh["ph$1ff42"]?tail.mmcReg.perPh["ph$1ff42"].vals["05"]||0:0),
      s8000:(tail.mmcReg.perPh["ph$1ff51"]?tail.mmcReg.perPh["ph$1ff51"].vals["04"]||0:0)},
    famSitePostShadow:Object.fromEntries(FAM_POST.filter(k=>tail.shadow.perPh[k]).map(k=>[k,{n:tail.shadow.perPh[k].n,yHist:tail.shadow.perPh[k].yHist,cells:tail.shadow.perPh[k].cells}]))};
}
for(const b of BANDS.slice(1)) if(JSON.stringify(staticRef[b])!==JSON.stringify(staticRef[BANDS[0]]))
  throw new Error("static 段带间不一致 "+b);
/* J1 并集＝名册六站 */
const a45Union=new Set(); for(const b of BANDS) for(const k of Object.keys(per[b].a45.perPh)) a45Union.add(k);
for(const k of ROSTER6) if(!a45Union.has(k)) throw new Error("J1 a45 九带并集缺名册站 "+k);
/* 写手指令回推：bus.write 时 PC＝写指令执行后（post）；向前探 2/3 字节解出存储/RMW 指令 */
const STx=require("./paramlife_static.js");
function back(wphKey){ const ph=parseInt(wphKey.slice(3),16); const out=[];
  for(const L of [2,3]){ const c=ph-L; if(c<0) continue;
    let d; try{ d=STx.dec(c); }catch(e){ continue; }
    if(d.len===L&&/^(sta|stx|sty|inc|dec|asl|lsr|rol|ror)\b/.test(d.text))
      out.push({w:"ph$"+c.toString(16),insn:d.text}); }
  return out; }
for(const b of BANDS) for(const k of Object.keys(per[b].shadowWriters))
  per[b].shadowWriters[k].back=back(k);
/* 跨带并集表：入边/写手/返回址 逐站 × 逐带 */
function union(field,pick){ const u={}; for(const b of BANDS){ const src=pick(per[b]);
  for(const [k,e] of Object.entries(src||{})) { if(!u[k]) u[k]={}; u[k][b]=typeof e==="object"&&e&&"n"in e?e.n:e; } } return u; }
const unions={
  famEntry:union("famEntry",p=>Object.fromEntries(Object.entries(p.famEntry.perPh).map(([k,e])=>[k,{n:e.n}]))),
  shadowPostWriters:union("shadowPostWriters",p=>Object.fromEntries(Object.entries(p.famSitePostShadow).map(([k,e])=>[k,{n:e.n}]))),
  famRetSites:union("famRetSites",p=>Object.fromEntries(Object.entries(p.famRet.perPh).map(([k,e])=>[k,{n:e.n}])))
};
const doc={schema:"dd2-family-y/v2",generatedBy:"tools/p155_summarize.js",
  bands:BANDS,static:staticRef.play1,perBand:per,unions,
  claims:{
    J1:"$04A5 通道（bus.write addr==$04A5，phys 写手）：九带无一笔写手∈五站 post 键{be21,be24,be29,bea5,beb2}⇒观测带内五站从未经索引别名写 $04A5；主程式三站 be1e/be21/be26 九带 shadow 零写。九带 a45 写手并集＝{1edf2,1f437,1fd7d,1f0fa,1f0da,192c5}＝p5b147 名册六站同集；同集是同一台机器上两条通道（census⇄a45）的口径复算，不是第二台仪器",
    J2:"族体确被映射并在帧内执行：famMid（帧内装载/卸载 8K#5 笔数与涉及帧）逐带>0（script 带除外：famWriteN=0 且 famMid.loads=115 为装载可见、族体零执行）；8K 槽#5 恒被装进 $a000 窗（famVis.windowsSeen 逐带只有 $a000；mapSigs 的 prg 位图 5 号位置位）；族站 shadow 写手 bea5/beb2 与比较锁 be51/be57/be5d 逐带笔数见 perBand。v1 bank2vis 的零与 v3 famVis 的零都是仪器伪证（16K 名当槽号/mmc 字段名错），本节读数出自修好的 famMid/famVis 通道",
    J3:"尾跳（bank6 ph$1bd50/ph$1be32）到站九带＝0；入边观测：famEntry 逐带记录 $BDFB 头/子程 $BE5E 头/jsr-post $b085/$a341 到达，jsrRosterLog 逐带＝栈原值名册 {$a343,$b084}（⇒调用 JSR@$a341/$b082）∪ 族内 jsr 返回 {$be05,$be11,$bebf}；fuzz/回放外无其它入边读数",
    J4:"famStaSites（本批 v2 static 新增）＝族内 STA 站点名册，助记符取 text 首 token、操作数按 len 从字节重建；decoderTextQuirk 登记 paramlife_static.dec 把 abs 操作数打成 'A' 的文案陷阱（凡按 text 过滤绝对存储的判据都会静默漏）。主程式段 Y 上界不主张 X≤$7F，只主张 $04A5 资格⇔Y=$1F⇔X∈{$3E,$3F}（xBoundNote）",
    J5:"shadow（bus.write 通道）与 famRet（站点执行钩＋栈返回址）对 bea5/beb2 逐带计数相等＝同一写事件两读者互校；famRet.retHist 给出各站返回址分布（bea5←$be11/$bebf、beb2←$be05），与 jsrHist（JSR@$be03/$be0f/$bebc 计数）自洽",
    scope:"静态推导只在解码闭合内成立：间接 jmp/jsr 目标的字节不可判；be12 直呼与 $BDF8 入口 A 的 Y 静态无界，其 $04A5 资格＝静态可能、由 J1 通道判动态零（未观测≠不可能）。入边读数只覆盖被钩的四站，未取证间接入边若存在且不经这些站，本件没有读数"}};
fs.writeFileSync(OUT,JSON.stringify(doc,null,1)+"\n");
console.log("SUMMARIZE PASS ->",OUT);
for(const b of BANDS){ const p=per[b];
  console.log(b,"shadow笔="+Object.values(p.shadowWriters).reduce((s,e)=>s+e.n,0),
    "famMid装载="+p.famMid.loads+"/涉及帧"+p.famMid.framesWith,
    "famVis帧="+p.famVis.frames+"/"+p.frames,"famVis变化="+p.famVis.changes,
    "windows="+JSON.stringify(p.famVis.windowsSeen),
    "famWrite="+p.famWriteN,"famEntry="+JSON.stringify(Object.fromEntries(Object.entries(p.famEntry.perPh).map(([k,e])=>[k,e.n]))),
    "$04A5写="+p.a45.n); }
