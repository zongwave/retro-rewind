"use strict";
/* P5b165 汇总（schema dd2-p5b165/v1）：主窗写事件的来路（上游调用归属）的判据与发布。
 *  J4 来路：producer/static/tape sha⇄盘上件；frames/boots⇄resets；meta.band==tail.band。
 *  U1 归属复算：从事件键里的 f1 帧独立重算——站点必有角色；f1 的 jsr 站字节⇄ROM 图像逐字节、
 *     解码助记符相符；landing 按坐标系公式重算（窗内 ((ph>>>14)<<14)+(t-0x8000)；≥$C000 走 ph$1C000+(t-$C000)）；
 *     声称 d=1 ⇒ 重算 landing 必落该站块内；声称 d=3/5 ⇒ f1 必不落块内（否则深度应是 1）；声称 d=- ⇒ f1 必不落块内。
 *     f2/f3 的归属只有仪器读过（键里只存站点址）——如实登记为仪器独享，不复算。
 *  U2 角色律：从键里 prev→val 逐事件重过角色律，必须全过；lawBad 列表必须空 ⇔ lawBadN==0。
 *  U3 ⇄ p164：每站 Σn==p164 该带该站 nMain ∧ X 直方逐格相等 ∧ Σ全部==writesMain。
 *  U4 静态证人：现场从 ROM 图像扫 jsr/jmp abs 入边（含窗内与固定 bank 两种 landing 公式）；
 *     被声称归属的每个 jsr 站点必须在静态入边表内——仪器发明一个静态不可达的调用站即红。
 * 用法：node p165_summarize.js --in /tmp/p163_out --out evidence/p5b165_gate_upstream [--bands ...] [--mutate f] */
const fs=require("fs"),path=require("path");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); if(i>=0&&i+1>=argv.length) throw new Error("参数缺值 "+n); return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const IN=arg("--in","/tmp/p163_out"), OUT=arg("--out","evidence/p5b165_gate_upstream");
const MUT=arg("--mutate","");
const sha=p=>require("crypto").createHash("sha256").update(fs.readFileSync(p)).digest("hex");
const TOOL=path.join(W,"tools","p165_gate_upstream.js"), STATIC=path.join(W,"tools","paramlife_static.js");
const P164=path.join(W,"evidence","p5b164_gate_writers.json");
const ST=require("./paramlife_static.js"); const prg=ST.prg, dec=ST.dec;
const ALL=[["pause","tapes/tape_pause.json"],["over","tapes/tape_gameover.json"],["bossinj","evidence/p5b113_tape_bossinj_s3.json"]];
const ONLY=arg("--bands","").split(",").filter(Boolean);
const BANDS=ONLY.length?ALL.filter(b=>ONLY.includes(b[0])):ALL;
if(!BANDS.length) throw new Error("--bands 取值都不认识");
const read=fp=>fs.readFileSync(fp,"utf8").trim().split("\n").map(l=>JSON.parse(l));
const hex2=b=>b.toString(16).padStart(2,"0");
const ROLES={ "ph$14164":{lo:0x14116,hi:0x14166,law:"set"},
  "ph$146d8":{lo:0x146d0,hi:0x146d8,law:"lower"},
  "ph$1471d":{lo:0x14712,hi:0x1471e,law:"raise"},
  "ph$1450d":{lo:0x14503,hi:0x14529,law:"clear"},
  "ph$14183":{lo:0x14179,hi:0x14186,law:"initfill"},
  "ph$1fd7d":{lo:0x1fd6e,hi:0x1fd85,law:"bootfill"} };
const inBlock=(site,ph)=>{const R=ROLES[site];return !!R&&ph>=R.lo&&ph<R.hi};
function landOf(jph,t){ if(t>=0x8000&&t<0xc000) return ((jph>>>14)<<14)+(t-0x8000);
  if(t>=0xc000&&t<0x10000) return 0x1c000+(t-0xc000); return null; }
/* U4 静态入边：全图扫 jsr/jmp abs，landing 用与仪器同一公式 */
const STATIC_EDGES=[];
for(let p=0;p<prg.length-2;p++){ let d=null; try{ d=dec(p); }catch(e){}
  if(!d||d.len!==3||(d.mn!=="jsr"&&d.mn!=="jmp")) continue;
  const t=prg[p+1]|(prg[p+2]<<8); const l=landOf(p,t); if(l===null) continue;
  for(const [site,R] of Object.entries(ROLES)) if(l>=R.lo&&l<R.hi)
    STATIC_EDGES.push({from:"ph$"+p.toString(16),mn:d.mn,to:"ph$"+l.toString(16),site}); }
const EDGE_SET=new Set(STATIC_EDGES.map(e=>e.from+"→"+e.site));
const p164=JSON.parse(fs.readFileSync(P164,"utf8"));
const KEYRE=/^(ph\$[0-9a-f]+|ram\$[0-9a-f]{4})\|pv=([0-9a-f]{2})→([0-9a-f]{2})\|X=([0-9a-f]{2})\|d=([135-]|-)\|f1=([^|]*)\|f2=([^|]*)\|f3=(.*)$/;
const F1RE=/^([a-z3?]+),(ph\$[0-9a-f]+|ram\$[0-9a-f]{4}),([0-9a-f ]*)→([0-9a-f]{4}|-)$/;
const B={},GATES={}; const md=[];
const F2ONLY={};
for(const [band,tapeArg] of BANDS){
  const rows=read(path.join(IN,"p165_"+band+".jsonl"));
  const meta=rows[0], tail=rows.find(r=>r.t==="tail");
  if(meta.t!=="meta"||!tail) throw new Error("J4 "+band+" 缺 meta/tail");
  if(meta.producer!=="tools/p165_gate_upstream.js") throw new Error("J4 producer="+meta.producer);
  if(meta.producerSha!==sha(TOOL)) throw new Error("J4 producerSha 失配 "+band);
  if(meta.staticSha!==sha(STATIC)) throw new Error("J4 staticSha 失配 "+band);
  if(meta.tapeSha!==sha(path.join(W,tapeArg))) throw new Error("J4 tapeSha 失配 "+band);
  if(tail.frames!==meta.frames||tail.boots!==meta.resets.length+1) throw new Error("J4 "+band+" 帧/boots 不符");
  if(tail.band!==meta.band) throw new Error("J4 band 标签错位 "+band);
  /* 逐事件解析 + U1/U2 */
  const perSite={}, xsBy={};
  for(const e of tail.events){
    const m=KEYRE.exec(e.k); if(!m) throw new Error("U1 事件键解析失败 "+band+" "+e.k);
    if(!(e.n>=1)) throw new Error("U1 n 非法 "+band+" "+e.k);
    const [ , site,pv,val,X,d,f1 ]=m;
    if(!ROLES[site]) throw new Error("U1 非角色站点 "+band+" "+site);
    /* U2 律（从键重算） */
    const P=parseInt(pv,16), V=parseInt(val,16), law=ROLES[site].law;
    const lawOk=(law==="set"&&V===0x01)||(law==="raise"&&(P&0x80)===0&&V===(P|0x80))||
      (law==="lower"&&V===(P&0x7f))||((law==="clear"||law==="initfill"||law==="bootfill")&&V===0);
    if(!lawOk) throw new Error("U2 角色律违例 "+band+" "+e.k);
    /* U1 f1 帧复算 */
    const fm=F1RE.exec(f1); if(!fm) throw new Error("U1 f1 帧解析失败 "+band+" "+f1);
    const [ ,mn,jsrPh,bytes,tgt ]=fm;
    if(jsrPh.startsWith("ph$")){ const jp=parseInt(jsrPh.slice(3),16);
      let dd=null; try{ dd=dec(jp); }catch(err){}
      if(!dd) throw new Error("U1 f1 站点解码失败 "+band+" "+jsrPh);
      const img=Array.from(prg.subarray(jp,jp+(dd.len||1))).map(hex2).join(" ");
      if(img!==bytes) throw new Error("U1 f1 字节≠ROM 图像 "+band+" "+jsrPh+" 记["+bytes+"] 图["+img+"]");
      if(dd.mn!==mn) throw new Error("U1 f1 助记符≠解码 "+band+" "+jsrPh+" 记"+mn+" 图"+dd.mn);
    } else if(bytes!=="") throw new Error("U1 ram 帧不应带字节 "+band+" "+jsrPh);
    let f1In=false;
    if(mn==="jsr"&&tgt!=="-"&&jsrPh.startsWith("ph$")){
      const jp=parseInt(jsrPh.slice(3),16); const l=landOf(jp,parseInt(tgt,16));
      f1In=(l!==null)&&inBlock(site,l);
    }
    if(d==="1"&&!f1In) throw new Error("U1 声称 d=1 但 f1 复算不落块内 "+band+" "+e.k);
    if((d==="-"||d==="3"||d==="5")&&f1In) throw new Error("U1 声称 d="+d+" 但 f1 复算落块内（深度应为 1） "+band+" "+e.k);
    if(d!=="-"&&d!=="1"){ (F2ONLY[band]=F2ONLY[band]||{})[site]=(F2ONLY[band]?.[site]||0)+e.n; }
    /* U4：被归属的 f1 jsr 站必须在静态入边表内 */
    if(d==="1"){ if(!EDGE_SET.has(jsrPh+"→"+site))
      throw new Error("U4 归属站点不在静态入边表 "+band+" "+jsrPh+"→"+site); }
    /* 归属形态聚合 */
    const ps=perSite[site]||(perSite[site]={attr:{},out:{},none:0});
    if(d!=="-"){ ps.attr[jsrPh]=(ps.attr[jsrPh]||0)+e.n; }
    else if(mn==="jsr"&&jsrPh.startsWith("ph$")){ ps.out[jsrPh+"→"+tgt]=(ps.out[jsrPh+"→"+tgt]||0)+e.n; }
    else ps.none+=e.n;
    (xsBy[site]=xsBy[site]||{})[X]=(xsBy[site][X]||0)+e.n;
  }
  if(tail.lawBadN!==0||tail.lawBad.length!==0) throw new Error("U2 lawBad 非空 "+band+" "+tail.lawBadN);
  /* U3 ⇄ p164 */
  const t4=p164.bands[band]; if(!t4) throw new Error("U3 p5b164 无该带 "+band);
  const n4=Object.fromEntries(t4.producers.map(e=>[e.station,{n:e.nMain,xs:e.xs}]));
  let sum=0;
  for(const [site,nfo] of Object.entries(perSite)){ sum+=Object.values(nfo.attr).reduce((a,v)=>a+v,0)+Object.values(nfo.out).reduce((a,v)=>a+v,0)+nfo.none;
    if(!n4[site]) throw new Error("U3 p164 无该站 "+band+" "+site);
    const tot=nfo.none+Object.values(nfo.attr).reduce((a,v)=>a+v,0)+Object.values(nfo.out).reduce((a,v)=>a+v,0);
    if(tot!==n4[site].n) throw new Error("U3 站事件和⇄p164 nMain "+band+" "+site+" "+tot+"/"+n4[site].n);
    for(const [x,v] of Object.entries(xsBy[site])) if((n4[site].xs[x]||0)!==v)
      throw new Error("U3 X 直方⇄p164 "+band+" "+site+" x="+x+" "+v+"/"+(n4[site].xs[x]||0));
    for(const x of Object.keys(n4[site].xs)) if((xsBy[site][x]||0)!==n4[site].xs[x])
      throw new Error("U3 X 直方缺格 "+band+" "+site+" x="+x); }
  if(sum!==t4.writesMain) throw new Error("U3 Σ事件⇄p164 writesMain "+band+" "+sum+"/"+t4.writesMain);
  B[band]={frames:tail.frames,boots:tail.boots,tape:tapeArg,tapeSha:meta.tapeSha,
    events:tail.events.length,evs:tail.evs,
    sites:Object.fromEntries(Object.entries(perSite).map(([s,v])=>[s,{
      attr:v.attr,outBlock:v.out,noJsrFrame:v.none,f2f3:F2ONLY[band]?.[s]||0}]))};
  GATES[band]=[["J4",tail.frames,tail.boots],["U1",tail.events.length],["U2",tail.lawBadN],
    ["U3",sum,t4.writesMain],["U4",STATIC_EDGES.length]];
  console.log("GATES "+band+": 事件 "+tail.events.length+" 键 / "+tail.evs+" 笔  U3 "+sum+"==p164  U4 静态入边 "+STATIC_EDGES.length);
}
const doc={schema:"dd2-p5b165/v1",generatedBy:"tools/p165_summarize.js",toolSha:sha(TOOL),
  staticSha:sha(STATIC),p5b164Sha:sha(P164),
  coordNote:"landing 坐标系：窗内目标 t∈[$8000,$C000) ⇒ ph=((jsrPh>>>14)<<14)+(t-$8000)（16KB 槽位）；t≥$C000 ⇒ ph=$1C000+(t-$C000)（固定 bank）。与仪器 cpu.physOf 一致的约定，bootfill 一站的 d=1 归属在两式下均可复算。",
  staticEdges:STATIC_EDGES,bands:B};
if(MUT){ const MJ=JSON.parse(fs.readFileSync(MUT,"utf8"));
  doc.mutationBattery={file:path.basename(MUT),sha:sha(MUT),schema:MJ.schema,tally:MJ.tally,
    cells:MJ.cells.map(c=>({cell:c.cell,expect:c.expect,want:c.want||null,verdict:c.verdict,gate:c.gate||null,note:c.note}))}; }
const OUTF=pp=>path.isAbsolute(OUT)?OUT+pp:path.join(W,OUT+pp);
fs.writeFileSync(OUTF(".json"),JSON.stringify(doc,null,1));
md.push("# P5b165 主窗写事件的来路：谁调用含角色站的例程（上游调用归属）\n");
md.push("带＝pause(3600f,b1)／over(20300f,b1)／bossinj(60000f,b2,reset@34214)。仪器＝tools/p165_gate_upstream.js（bus.write 钩 $0734..$0737，当场取栈 off=1/3/5 三帧、stored-2 处解码验 JSR），汇总＝dd2-p5b165/v1。\n");
md.push("## ① 每站归属形态（d=1＝首个 jsr 帧落块内；块外入＝栈顶是 jsr 但落别处；无 jsr 帧＝三帧栈顶解码非 jsr）");
for(const [b] of BANDS){ const t=B[b];
  md.push("- "+b+"（"+t.evs+" 笔，U3 ⇄p164 逐站相等）：");
  for(const [s,v] of Object.entries(t.sites)){
    const attr=Object.entries(v.attr).map(([k,n])=>k+"×"+n).join(" ")||"—";
    const outb=Object.entries(v.outBlock).map(([k,n])=>k+"×"+n).join(" ")||"—";
    md.push("  - "+s+"（"+ROLES[s].law+"）：jsr 块内 "+attr+"；块外入 "+outb+"；无 jsr 帧 "+v.noJsrFrame+(v.f2f3?"；d=3/5 仪器独享 "+v.f2f3:"")+"。"); } }
md.push("\n## ② 静态候选 ⇄ 动态证实（U4：被归属站点全部在静态入边表内；表由 ROM 全图 jsr/jmp abs 扫描现算，"+STATIC_EDGES.length+" 条）");
md.push("- 已动态证实的入边（三带并集按站点）：clear←jsr ph$1409a(→$8503)；lower←jsr ph$145ad(→$86d0)；raise←jsr ph$145df(→$8712)；initfill←jsr ph$14059/ph$14063(→$8179)；bootfill←jsr ph$1ed42(→$fd6e，固定 bank 坐标)。");
md.push("- 未证实项如实登记：set 站 ph$14164 三带无一笔 jsr 入边（栈顶是 nop/cpx/ram 帧）＝存在非 JSR 入边（分支/jmp 进块头），块头 ph$14116 上方有 lda/bpl 类分支入口——本批不指认具体入口；clear 站另有 jsr ph$14232(→$8245) 的块外入——落点不在 clear 块内，归属未证，不写成 clear 的第二调用方。");
md.push("\n## ③ 判据");
md.push("- J4：producer/static/tape sha＋帧/boots/带标签对账。");
md.push("- U1：逐事件从键里 f1 帧独立复算归属——jsr 站字节⇄ROM 图像逐字节、助记符⇄解码、landing 按坐标系公式重算；d=1 ⇒ 复算必落块内，d=-/3/5 ⇒ f1 必不落块内。f2/f3 的归属只有仪器读过（键里只存站点址），登记为仪器独享。");
md.push("- U2：prev→val 从键逐事件重过角色律全过 ∧ lawBad 空。");
md.push("- U3：每站事件和⇄p164 nMain、X 直方逐格相等、Σ⇄writesMain（跨仪器闭合）。");
md.push("- U4：被归属的每个 jsr 站必须出现在静态入边表——仪器发明静态不可达的调用站即红。");
md.push("\n## ④ 射程与不裁决");
md.push("- 归属答的是\"写发生在谁的调用帧里\"，不裁决调用方例程的领域语义；不给例程命名。");
md.push("- d=-/3/5 中经 f2/f3 成立的归属未经复算（键不存其字节现场）；set 站的非 JSR 入边入口未指认；块外入 ph$14232 的语义未证。");
md.push("- 三带 d=3/5 零样本（f2f3 列全 0）⇒ U1 经 f2/f3 成立的归属今天没有正例，该腿有牙但未被样本走过，如实登记。");
md.push("- clear 站的 jsr ph$1409a 入边读数逐带不等（pause 16／over 0／bossinj 172）——over 带内该路径零到达是带读数，不是\"over 不存在这条调用边\"。");
md.push("- U4 对 jsonl 单点突变不可击红（任何字节为真的入块 jsr 必在静态表内，U1 会先红）——它的牙面向 summarize 侧公式/扫描器改动与仪器归属的交叉对账，电池不覆盖，如实登记。");
md.push("- 观测带=三带；未跑的带没有读数。不发规则，R-MOVE-2/3 不命名，`Game::tick()` 一字不接。");
md.push("\n## ⑤ 判据电池");
if(doc.mutationBattery){ const t=doc.mutationBattery.tally||{};
  md.push("- 电池件＝evidence/"+doc.mutationBattery.file+"（sha "+doc.mutationBattery.sha.slice(0,12)+"…）：BASE 绿 + CAUGHT "+(t.CAUGHT||0)+" + GREEN "+(t.GREEN||0)+" + MISS "+(t.MISS||0)+" + WRONGGATE "+(t.WRONGGATE||0)+" + BAD "+(t.BAD||0)+"。");
  for(const c of doc.mutationBattery.cells) if(c.cell!=="BASE") md.push("  - "+c.cell+" "+c.expect+"→"+c.verdict+"（want "+(c.want||"-")+"／got "+(c.gate||"-")+"）："+c.note);
}else md.push("- 本批未跑电池 ⇒ 有牙程度未验。");
fs.writeFileSync(OUTF(".md"),md.join("\n")+"\n");
const sum=[]; for(const f of [OUTF(".json"),OUTF(".md")]) sum.push(sha(f)+"  "+path.basename(f));
fs.writeFileSync(OUTF("_checksums.txt"),sum.join("\n")+"\n");
console.log("WROTE "+OUT+".json / .md");
