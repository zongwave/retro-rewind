"use strict";
/* P5b163 汇总（schema dd2-p5b163/v1）：尾跳块体闸门的判据与发布。
 * 判据（每条可证伪；正/反样本见 tools/p163_mutate.py）：
 *  J4  来路：meta.producerSha⇄盘上产器／tapeSha⇄盘上带／staticSha⇄paramlife_static.js；
 *      frames/boots⇄resets；meta.block.bytecheck 逐条⇄ROM 图像字节。
 *  E1  划分恒等：entries==early+output ∧ Σpath==entries ∧ Σentry.n==entries ∧ path 两类的 early/output 分量⇄计数。
 *  E2  预测⇄观测逐笔全等：pathMismatch/predPortBad/predByteBad/gateNonZeroButOutput/gateZeroButEarly/
 *      xGe4Early/storedUnknown 全 0 ∧ orphans/unresolved/pendingInterrupted/pendingAtEnd 全 0。
 *  E3  蹦床回归钉：output==trampExec ∧ trampExec⇄p5b162 已发布 rxe ∧ early⇄p5b162 的 tailEntSum−rxe 差额
 *      （p162 发布的 341/5833/9346 是否**全部**＝这条 BNE 早返——本批的主问题）。
 *  E4  写手账：块体 STA 站（写后 PC ph$14837）笔数==staInWindow ∧ staInWindow+staOutOfWindow==entries
 *      ∧ 每个 producer 站点能按 ROM 宽度回推出**存储类**写指令起始 ∧ cells⊆[$07CE,$07DE]
 *      ∧ boot 站 ph$1fd7d 覆盖 17 格且笔数是 17 的倍数、≥17×boots。块外生产者逐带发布，不并集。
 *  E5  直方同一：Σgatev==entries ∧ Σxpath==Σport==Σoutval==output ∧ Σport 逐端口⇄蹦床写（p162 trampW 已由 p162 L4 判过，这里只判内部和）。
 * 只登记不判：xa/ya/outval 直方、producer 的 vals/ctx、嵌套与抢占样本（空也照登）。
 * 静态漏斗（形状，不是闭合）：ROM 全扫存储类指令中操作数落进/可能落进 $07CE..$07DE 的站点集合；
 * 间接存储（如 boot 填充用的 sta ($04),y）静态不可达 ⇒ 动态见到、静态漏斗没有，是预期内，不判。
 * 用法：node p163_summarize.js --in /tmp/p163_out --out evidence/p5b163_gate [--bands pause,over,bossinj] */
const fs=require("fs"),path=require("path");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); if(i>=0&&i+1>=argv.length) throw new Error("参数缺值 "+n); return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const IN=arg("--in","/tmp/p163_out"), OUT=arg("--out","evidence/p5b163_gate");
const MUT=arg("--mutate","");
const sha=p=>require("crypto").createHash("sha256").update(fs.readFileSync(p)).digest("hex");
const TOOL=path.join(W,"tools","p163_gate.js"), STATIC=path.join(W,"tools","paramlife_static.js");
const P162=path.join(W,"evidence","p5b162_callers.json");
const ST=require("./paramlife_static.js"); const prg=ST.prg, dec=ST.dec;
const ALL=[["pause","tapes/tape_pause.json"],["over","tapes/tape_gameover.json"],["bossinj","evidence/p5b113_tape_bossinj_s3.json"]];
const ONLY=arg("--bands","").split(",").filter(Boolean);
const BANDS=ONLY.length?ALL.filter(b=>ONLY.includes(b[0])):ALL;
if(!BANDS.length) throw new Error("--bands 取值都不认识");
const read=fp=>fs.readFileSync(fp,"utf8").trim().split("\n").map(l=>JSON.parse(l));
const BLOCK_STA_POST="ph$14837";   // 写指令 ph$14834 的下一条（写后 PC 口径）
const BOOT_STATION="ph$1fd7d";
const STORE_MN=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
/* 写后 PC ⇒ 写指令起始：station 往前 1..6 字节逐宽度试解码，宽度吻合且助记符是存储类才算归属成功 */
function storeStart(stationPh){
  for(let w=1;w<=6;w++){ const p=stationPh-w; if(p<0) continue; const d=dec(p); if(!d||d.len!==w) continue;
    if(STORE_MN.has(d.mn)) return {start:"ph$"+p.toString(16),mn:d.mn,bytes:d.bytes||null}; }
  return null;
}
/* 静态漏斗：存储类操作数落进/重叠 $07CE..$07DE */
function staticFunnel(){
  const direct=[],indexed=[];
  const ABS={0x8d:"sta",0x8e:"stx",0x8c:"sty",0xee:"inc",0xfe:"dec",0x0e:"asl",0x2e:"rol",0x4e:"lsr",0x6e:"ror"};
  const ABXY={0x9d:"sta",0x99:"sta",0x9e:"stx",0x9c:"sty",0xde:"inc",0xfe:"dec"}; // fe 归 ABS；dec abs,Y 无此编码，剔除
  delete ABXY[0xfe];
  for(let i=0;i+3<=prg.length;i++){ const op=prg[i];
    if(ABS[op]){ const a=prg[i+1]|(prg[i+2]<<8); if(a>=0x07ce&&a<=0x07de) direct.push({ph:"ph$"+i.toString(16),mn:ABS[op],addr:"$"+a.toString(16)}); }
    else if(ABXY[op]){ const b=prg[i+1]|(prg[i+2]<<8); if(b<=0x07de&&b+0xff>=0x07ce) indexed.push({ph:"ph$"+i.toString(16),mn:ABXY[op],base:"$"+b.toString(16)}); } }
  return {direct,indexed};
}
const FUNNEL=staticFunnel();
const p162=JSON.parse(fs.readFileSync(P162,"utf8"));
const gates={}, B={}; const md=[];
for(const [band,tapeArg] of BANDS){
  const rows=read(path.join(IN,"p163_"+band+".jsonl"));
  const meta=rows[0], tail=rows.find(r=>r.t==="tail");
  if(meta.t!=="meta"||!tail) throw new Error("J4 "+band+" 缺 meta/tail");
  /* J4 */
  if(meta.producer!=="tools/p163_gate.js") throw new Error("J4 producer="+meta.producer);
  if(meta.producerSha!==sha(TOOL)) throw new Error("J4 producerSha 失配 "+band);
  if(meta.staticSha!==sha(STATIC)) throw new Error("J4 staticSha 失配 "+band);
  if(meta.tapeSha!==sha(path.join(W,tapeArg))) throw new Error("J4 tapeSha 失配 "+band);
  if(tail.frames!==meta.frames||tail.boots!==meta.resets.length+1) throw new Error("J4 "+band+" 帧/boots 不符");
  for(const bc of meta.block.bytecheck){ const want=bc.bytes.split(" ");
    const ph=parseInt(bc.ph.replace("ph$",""),16);
    const got=[...prg.subarray(ph,ph+want.length)].map(x=>x.toString(16).padStart(2,"0")).join(" ");
    if(got!==want.join(" ")) throw new Error("J4 bytecheck "+band+" "+bc.ph+" 期望 "+want.join(" ")+" 实得 "+got); }
  /* E1 */
  const {entries,early,output}=tail;
  if(entries!==early+output) throw new Error("E1 entries!=early+output "+band+" "+entries+"!="+early+"+"+output);
  const sumPath=tail.path.reduce((a,e)=>a+e[1],0);
  if(sumPath!==entries) throw new Error("E1 Σpath "+band+" "+sumPath+"/"+entries);
  const sumEntry=tail.entry.reduce((a,e)=>a+e.n,0);
  if(sumEntry!==entries) throw new Error("E1 Σentry "+band+" "+sumEntry+"/"+entries);
  const pEarly=tail.path.filter(e=>/\/early$/.test(e[0])).reduce((a,e)=>a+e[1],0);
  const pOut=tail.path.filter(e=>/\/output$/.test(e[0])).reduce((a,e)=>a+e[1],0);
  if(pEarly!==early||pOut!==output) throw new Error("E1 path 分量 "+band+" "+pEarly+"/"+early+"/"+pOut+"/"+output);
  /* E2 */
  for(const k of ["pathMismatch","predPortBad","predByteBad","gateNonZeroButOutput","gateZeroButEarly","xGe4Early","storedUnknown","orphans","unresolved","pendingInterrupted","pendingAtEnd"])
    if(tail[k]!==0) throw new Error("E2 "+k+"!=0 "+band+" "+tail[k]);
  /* E3 */
  const ref=p162.bands[band];
  if(!ref) throw new Error("E3 p5b162 无该带 "+band);
  if(output!==tail.trampExec) throw new Error("E3 output!=trampExec "+band);
  if(tail.trampExec!==ref.rxe) throw new Error("E3 trampExec⇄p162 rxe "+band+" "+tail.trampExec+"/"+ref.rxe);
  const refEarly=ref.tailEntSum-ref.rxe;
  if(early!==refEarly) throw new Error("E3 early⇄p162 差额 "+band+" "+early+"/"+refEarly);
  /* E4 */
  const prod={}; for(const e of tail.producer) prod[e.station]=e;
  if(tail.staInWindow+tail.staOutOfWindow!==entries) throw new Error("E4 in+out!=entries "+band);
  const blockWr=prod[BLOCK_STA_POST];
  if(!blockWr) throw new Error("E4 块体 STA 站缺席 "+band);
  if(blockWr.n!==tail.staInWindow) throw new Error("E4 块体 STA 笔数 "+band+" "+blockWr.n+"/"+tail.staInWindow);
  const starts={};
  for(const e of tail.producer){ const ss=storeStart(parseInt(e.station.replace("ph$",""),16));
    if(!ss) throw new Error("E4 站点回推不到存储类起始 "+band+" "+e.station);
    starts[e.station]=ss;
    for(const c of Object.keys(e.cells)){ const a=parseInt(c,16); if(!(a>=0x07ce&&a<=0x07de)) throw new Error("E4 cell 越窗 "+band+" "+e.station+" "+c); } }
  const boot=prod[BOOT_STATION];
  if(boot){ if(Object.keys(boot.cells).length!==17) throw new Error("E4 boot 站格数 "+band+" "+Object.keys(boot.cells).length);
    if(boot.n%17!==0||boot.n<17*tail.boots) throw new Error("E4 boot 站笔数 "+band+" n="+boot.n+" boots="+tail.boots); }
  else throw new Error("E4 boot 站缺席 "+band);
  /* E5 */
  const sumGatev=tail.gatev.reduce((a,e)=>a+e[1],0);
  if(sumGatev!==entries) throw new Error("E5 Σgatev "+band+" "+sumGatev+"/"+entries);
  for(const k of ["xpath","port","outval"]){ const s=tail[k].reduce((a,e)=>a+e[1],0);
    if(s!==output) throw new Error("E5 Σ"+k+" "+band+" "+s+"/"+output); }
  gates[band]=[["J4",tail.frames,tail.boots],["E1",entries,early,output,sumPath,sumEntry],
    ["E2","all-zero"],["E3",tail.trampExec,ref.rxe,early,refEarly],
    ["E4",blockWr.n,tail.staInWindow,tail.staOutOfWindow,tail.producer.length],
    ["E5",sumGatev,tail.port.length]];
  B[band]={frames:tail.frames,boots:tail.boots,tape:tapeArg,tapeSha:meta.tapeSha,
    entries,early,output,trampExec:tail.trampExec,
    path:Object.fromEntries(tail.path),entry:tail.entry,
    gatev:Object.fromEntries(tail.gatev),xpath:Object.fromEntries(tail.xpath),
    xa:Object.fromEntries(tail.xa),ya:Object.fromEntries(tail.ya),outval:Object.fromEntries(tail.outval),
    port:Object.fromEntries(tail.port),
    staInWindow:tail.staInWindow,staOutOfWindow:tail.staOutOfWindow,
    producers:tail.producer.map(e=>({station:e.station,n:e.n,start:starts[e.station],
      cells:e.cells,vals:e.vals,ctx:e.ctx})),
    counters:{pathMismatch:tail.pathMismatch,predPortBad:tail.predPortBad,predByteBad:tail.predByteBad,
      gateNonZeroButOutput:tail.gateNonZeroButOutput,gateZeroButEarly:tail.gateZeroButEarly,
      xGe4Early:tail.xGe4Early,storedUnknown:tail.storedUnknown,orphans:tail.orphans,
      unresolved:tail.unresolved,pendingInterrupted:tail.pendingInterrupted,pendingAtEnd:tail.pendingAtEnd},
    samples:{nested:tail.nestedSamples,interrupted:tail.interruptedSamples},
    ref:{rxe:ref.rxe,tailEntSum:ref.tailEntSum,early:refEarly}};
  console.log("GATES "+band+": E1 "+entries+"="+early+"+"+output+"  E3 tramp="+tail.trampExec+"/"+ref.rxe+" early="+early+"/"+refEarly+"  E4 block="+blockWr.n+" in="+tail.staInWindow+" out="+tail.staOutOfWindow+" prod="+tail.producer.length);
}
const doc={schema:"dd2-p5b163/v1",generatedBy:"tools/p163_summarize.js",toolSha:sha(TOOL),
  staticSha:sha(STATIC),p5b162Sha:sha(P162),
  block:{log:"$8832..$8851",phys:"ph$14832..ph$14851",idiomName:"entities.js player_cmd_dispatch entryPhys 0x14832",
    gate:"lda $0734,x / bne $8851（仅 X<4 支被读）",table:"sta $07ce,y（每笔进入恰一次，早于闸门）",
    output:"jmp $07f0 蹦床（sta $4000+port; rts）",
    producerStationSemantics:"写后 PC；起始写指令由汇总器按 ROM 宽度回推（storeStart）"},
  staticFunnel:{note:"形状漏斗非闭合：间接存储/别名不可静态判（boot 填充站 ph$1fd7b＝sta ($04),y 的证人）",...FUNNEL},
  gates,bands:B};
if(MUT){ const MJ=JSON.parse(fs.readFileSync(MUT,"utf8"));
  doc.mutationBattery={file:path.basename(MUT),sha:sha(MUT),schema:MJ.schema,tally:MJ.tally,
    cells:MJ.cells.map(c=>({cell:c.cell,expect:c.expect,want:c.want||null,verdict:c.verdict,gate:c.gate||null,note:c.note}))}; }
const OUTF=pp=>path.isAbsolute(OUT)?OUT+pp:path.join(W,OUT+pp);
fs.writeFileSync(OUTF(".json"),JSON.stringify(doc,null,1));
const hx=o=>Object.entries(o).map(([k,v])=>k+":"+v).join(" ");
md.push("# P5b163 尾跳块体的闸门：早返由谁产生、被吃掉多少、$07CE 表的值从哪来\n");
md.push("带＝pause(3600f,b1)／over=tape_gameover(20300f,b1)／bossinj=p5b113_tape_bossinj_s3(60000f,b2,reset@34214)。");
md.push("仪器＝tools/p163_gate.js（逐指令钩＋块内装载站当场取值＋bus.write 写手 census），汇总＝tools/p163_summarize.js（dd2-p5b163/v1）。\n");
md.push("块体（ROM 字节自检后逐指令）：$8832 `lda $01`（内部入口支）→ $8834 `sta $07ce,y`（写表，先于一切分支）→ $8837 `cpx #$04`/$8839 `bcs` → $883b `lda $0734,x`/$883e `bne $8851`（★闸门，仅 X<4 支被读）→ 端口装载（X<4：`sty $7f1` 整字节；X≥4：`tya/and #$0f/sta $7f1`）→ $884b `lda $07ce,y` → $884e `jmp $07f0`（蹦床）；$8851 `rts`＝早返出口。\n");
const bootStartOf=band=>{ const e=B[band].producers.find(x=>x.station===BOOT_STATION); return e.start.start+" = "+e.start.bytes+" = sta ($"+parseInt(e.start.bytes.split(" ")[1],16).toString(16)+"),y 间接存储"; };
md.push("## ① 划分恒等（E1）与闸门规模（E3⇄p162 差额闭合）");
for(const [b] of BANDS){ const t=B[b];
  md.push("- "+b+"：进入 "+t.entries+" ＝ 早返 "+t.early+" ＋ 输出 "+t.output+"（穷尽，违例 0）；蹦床独立计数 "+t.trampExec+"＝输出＝p162 发布 rxe "+t.ref.rxe+"；早返⇄p162 差额 tailEntSum−rxe＝"+t.ref.early+"（相等）。"); }
md.push("- ⇒ p162 留下的差额 341/5833/9346（bossinj 见上表）**全部**＝$883e 这条 `bne` 早返；输出侧一笔不差回到蹦床。");
md.push("\n## ② 逐笔预测⇄观测（E2）：不是统计相关");
for(const [b] of BANDS){ const t=B[b];
  md.push("- "+b+"：路径/端口/写值三类预测违例全 0；闸门反例（非零却输出、为零却早返、X≥4 却早返）全 0；孤儿/嵌套/抢占/收尾悬挂全 0。预测律＝X≥4 必输出且端口=Y&$0F；X<4 端口=Y 整字节、$0734,x==0 才输出；写值＝STA 当场那个 A（装载站现场取，不跨遍历读 RAM）。"); }
for(const [b] of BANDS){ const t=B[b]; const gv=Object.entries(t.gatev);
  const earlyGates=gv.filter(([k])=>k.startsWith("early")).map(([k,v])=>k.replace("early/","")+"×"+v);
  md.push("- "+b+" 闸门字节实测（早返侧）："+earlyGates.join("、")+"；输出侧 x<4 全部 gate=00。"); }
md.push("- 诚实口径：$0734,x 是仪器直读 RAM；X≥4 那支机器根本不读它，该支 gate 值只作对照（gatev 里 output/x≥4 行的非零 gate 与此一致）。");
md.push("\n## ③ $07CE..$07DE 写手账（E4）");
for(const [b] of BANDS){ const t=B[b];
  const ext=t.producers.filter(e=>e.station!==BLOCK_STA_POST&&e.station!==BOOT_STATION);
  md.push("- "+b+"：块体 STA 站（写后 PC ph$14837／起始 ph$14834）写 "+t.producers.find(e=>e.station===BLOCK_STA_POST).n+" 笔＝落窗进入数 "+t.staInWindow+"（另有 "+t.staOutOfWindow+" 笔进入因 Y>$10 写到 $07DE 之外，钩窗不可见——staInWindow+staOutOfWindow＝entries 已判）；boot 站 ph$1fd7d（起始 "+bootStartOf(b)+"，静态漏斗不可达的现成证人）覆盖 17 格；块外生产者 "+ext.map(e=>e.station+"("+e.start.mn+"@"+e.start.start+")×"+e.n).join("、")+"。"); }
md.push("- 站点口径：producer 键＝bus.write 时刻的 cpu.pc＝**写后 PC**；写指令起始由汇总器按 ROM 宽度回推且必须是存储类助记符（E4 判据），两类地址分开记，不混。");
md.push("- 静态漏斗（形状非闭合）：直接落窗 "+FUNNEL.direct.length+" 站、abs,X/Y 基址重叠窗 "+FUNNEL.indexed.length+" 站；间接存储与别名不在漏斗内（ph$1fd7b 就是证人）⇒ 动态多出静态没有＝预期内，不判。");
md.push("\n## ④ 语义读数（提请 idiom 线裁定，本批不命名）");
md.push("- idiom 名 player_cmd_dispatch（entities.js entryPhys 0x14832）的字节行为＝**写 $07CE 表 ＋ 条件写 APU 端口**：每笔进入先 `sta $07ce,y`，闸门只决定要不要写 $4000+port。块体自己也在改零页表（$07CE,Y），不是纯派发。");
for(const [b] of BANDS){ const t=B[b];
  const eg=[...new Set(Object.keys(t.gatev).filter(k=>k.startsWith("early")).map(k=>k.split("gate=")[1]))].sort();
  const og4=new Set(Object.keys(t.gatev).filter(k=>k.startsWith("output")&&parseInt(k.split("x=")[1].split(",")[0],16)>=4).map(k=>k.split("gate=")[1]));
  md.push("- "+b+"：早返侧闸门字节实测集合 {"+eg.map(x=>"$"+x).join(",")+"}（全部 x<4 支）；输出侧 x≥4 的 gate 对照值 "+og4.size+" 个（对照用，该支从不读 $0734,x，明细在 json gatev）。"); }
md.push("\n## ⑤ 只登记不判");
for(const [b] of BANDS){ const t=B[b];
  md.push("- "+b+"：X 直方 "+hx(t.xa)+"；输出写值直方 Top5 "+Object.entries(t.outval).sort((a,b)=>b[1]-a[1]).slice(0,5).map(([k,v])=>"$"+k+"×"+v).join("、")+"；嵌套/抢占样本 "+t.samples.nested.length+"/"+t.samples.interrupted.length+" 条。"); }
md.push("- 不判 $07CE 表值的声效/命令语义；不裁决闸门 $0734,x 的写入方（那是下一批：$0734 的写手 census）；不说 Y>$10 的越窗写入无害或有害。");
md.push("\n## ⑥ 射程（这些不成立）");
md.push("- 三带之外不外推：X≥4 支在本三带的 Y 是否总 >$10 未知，只说本批带内越窗笔数。");
md.push("- 不裁决 player_cmd_dispatch 命名对错（idiom 线）；不发 R-MOVE 类规则；`Game::tick()` 一字不接。");
md.push("- 静态漏斗不是写手全集，动态 census 也不是 ROM 事实（未跑的带没有读数）。");
md.push("\n## ⑦ 判据电池（正/反对照）");
if(doc.mutationBattery){ const t=doc.mutationBattery.tally||{};
  md.push("- 电池件＝evidence/"+doc.mutationBattery.file+"（sha "+doc.mutationBattery.sha.slice(0,12)+"…）：BASE 绿 + CAUGHT "+(t.CAUGHT||0)+" + GREEN "+(t.GREEN||0)+" + MISS "+(t.MISS||0)+" + WRONGGATE "+(t.WRONGGATE||0)+" + BAD "+(t.BAD||0)+"。");
  md.push("- 口径：突变＝就地改值不是追加行；红必须红在声明的那条判据。");
  for(const c of doc.mutationBattery.cells) if(c.cell!=="BASE") md.push("  - "+c.cell+" "+c.expect+"→"+c.verdict+"（want "+(c.want||"-")+"／got "+(c.gate||"-")+"）："+c.note);
}else md.push("- **本批未跑电池**（缺 --mutate）⇒ 上面 J4/E1..E5 的有牙程度未验。");
fs.writeFileSync(OUTF(".md"),md.join("\n")+"\n");
const sum=[]; for(const f of [OUTF(".json"),OUTF(".md")]) sum.push(sha(f)+"  "+path.basename(f));
fs.writeFileSync(OUTF("_checksums.txt"),sum.join("\n")+"\n");
console.log("WROTE "+OUT+".json / .md  bands="+BANDS.map(b=>b[0]).join(","));
