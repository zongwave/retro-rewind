"use strict";
/* P5b162 汇总（schema dd2-p5b162/v1）：蹦床调用方闭合的判据与发布。
 * 判据（每条都可证伪，正/反样本见 tools/p162_mutate.py）：
 *  J4  来路：meta.producerSha⇄盘上产器／tapeSha⇄盘上带／staticSha⇄paramlife_static.js；帧数与 boots⇄resets。
 *  L1  回归钉⇄p5b161_ramcode.json 已发布值：rxe／entries／补丁两站／安装站（换带或换机器跑歪会红）。
 *  L2  落点闭合：landBad==0（RTS 落点 PC==弹栈值+1，逐笔）∧ Σland==rxe ∧ 每个落点的上一帧解码 mn=="jsr"
 *      ∧ 落点 phys 不落 RAM（落进 RAM 的返回＝另一回事，这里没有）。
 *  L3  唯一前驱：pred 单站 ph$1484e 且笔数==rxe（"上一条已执行指令"口径，与 p161 的 ENTRIES/CTRL 口径不同源）
 *      ∧ busTramp==busFromRts==rxe（bus 侧第二台仪器）。
 *  L4  端口⇄地址：Σport==rxe ∧ ΣtrampW==rxe ∧ 每个端口 p 的笔数==trampW["40"+p] ∧ trampW 地址集合⊆[$4000,$4010)。
 *  L5  安装闭合⇄静态：ΣinstEnt==installs==ΣinstRet ∧ instRet 全部是 jsr $8179 ∧ 落点==caller+3
 *      ∧ instEnt 键集合==ROM 现搜 `20 79 81` 命中集合（静态通道⇄动态通道，各自独立算）。
 *  L6  尾跳块入口归属：外部入口键（ctx[0].target=="$8834"）逐键落在 ROM 现搜 `jsr/jmp $8834` 命中集合内
 *      ∧ 内部入口键只允许 ROM 里跳转目标==$8832 的那两条相对分支 ∧ 集合差（静态有、带内无）如实发布。
 *  L7  两级链闭合：Σup==rxe；非 jsr 的上级帧如实发布不判。
 * 只登记不判：trampV（写值直方，值来源＝$07CE,Y 表 ⇒ 语义归属另批）；instUp（安装例程的上一帧不是可读返回址）。
 * 用法：node p162_summarize.js --in /tmp/p162_out --out evidence/p5b162_callers [--bands pause,bossinj,over] */
const fs=require("fs"),path=require("path");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const IN=arg("--in","/tmp/p162_out"), OUT=arg("--out","evidence/p5b162_callers");
const MUT=arg("--mutate","");   // 电池件（tools/p162_mutate.py 产出）；不传＝如实发布"电池未跑"
const sha=p=>require("crypto").createHash("sha256").update(fs.readFileSync(p)).digest("hex");
const TOOL=path.join(W,"tools","p162_callers.js"), STATIC=path.join(W,"tools","paramlife_static.js");
const P161=path.join(W,"evidence","p5b161_ramcode.json");
const ST=require("./paramlife_static.js"); const prg=ST.prg, dec=ST.dec;
const ALL=[["pause","tapes/tape_pause.json"],["bossinj","evidence/p5b113_tape_bossinj_s3.json"],["over","tapes/tape_gameover.json"]];
const ONLY=arg("--bands","").split(",").filter(Boolean);
const BANDS=ONLY.length?ALL.filter(b=>ONLY.includes(b[0])):ALL;
if(!BANDS.length) throw new Error("--bands 取值都不认识");
const read=fp=>fs.readFileSync(fp,"utf8").trim().split("\n").map(l=>JSON.parse(l));
const hex4=w=>(w&0xffff).toString(16).padStart(4,"0");
/* 静态通道：ROM 现搜，不读任何动态产物 */
function scanBytes(pat){ const h=[]; for(let i=0;i+pat.length<=prg.length;i++){ let ok=true;
  for(let j=0;j<pat.length;j++) if(prg[i+j]!==pat[j]){ ok=false; break; } if(ok) h.push(i); } return h; }
const STATIC_INSTALL=scanBytes([0x20,0x79,0x81]).map(p=>"ph$"+p.toString(16)).sort();
const STATIC_TAIL=scanBytes([0x20,0x34,0x88]).concat(scanBytes([0x4c,0x34,0x88])).map(p=>"ph$"+p.toString(16)).sort();
const BR=new Set([0x10,0x30,0x50,0x70,0x80,0x90,0xb0,0xd0,0xf0]);
const STATIC_BR8832=[];
for(let i=0x14000;i<0x18000;i++){ if(BR.has(prg[i])){ const off=prg[i+1]<128?prg[i+1]:prg[i+1]-256;
  if((((0x8000+(i-0x14000))+2+off)&0xffff)===0x8832) STATIC_BR8832.push("ph$"+i.toString(16)); } }
const p161=JSON.parse(fs.readFileSync(P161,"utf8"));
const gates={}, B={}; const md=[];
for(const [band,tapeArg] of BANDS){
  const rows=read(path.join(IN,"p162_"+band+".jsonl"));
  const meta=rows[0], tail=rows.find(r=>r.t==="tail");
  if(meta.t!=="meta"||!tail) throw new Error(band+" 缺 meta/tail");
  if(meta.producer!=="tools/p162_callers.js") throw new Error(band+" meta.producer="+meta.producer);
  if(meta.producerSha!==sha(TOOL)) throw new Error("J4 producerSha 失配 "+band);
  if(meta.staticSha!==sha(STATIC)) throw new Error("J4 staticSha 失配 "+band);
  if(meta.tapeSha!==sha(path.join(W,tapeArg))) throw new Error("J4 tapeSha 失配 "+band);
  if(tail.frames!==meta.frames||tail.boots!==meta.resets.length+1) throw new Error(band+" 帧/boots 不符");
  const g=[];
  /* L1 回归钉 */
  const ref=p161.bands[band];
  if(!ref) throw new Error("p5b161 无该带 "+band);
  if(!(tail.rxe===ref.identity.rxe&&tail.tailJmp===ref.identity.entries)) throw new Error("L1 rxe/entries "+band+" rxe="+tail.rxe+" ref="+ref.identity.rxe+" tailJmp="+tail.tailJmp);
  if(!(tail.sty===ref.patchSum.sty&&tail.sta===ref.patchSum.sta)) throw new Error("L1 补丁两站 "+band);
  const instRef=ref.installs[0][1];
  if(tail.installs!==instRef) throw new Error("L1 安装数 "+band+" got="+tail.installs+" ref="+instRef);
  if(tail.instEnt.reduce((a,e)=>a+e.n,0)!==tail.installs) throw new Error("L1 instEnt!=installs "+band);
  g.push(["L1",tail.rxe,tail.tailJmp,tail.sty,tail.sta,tail.installs,instRef]);
  /* L2 落点闭合 */
  const sumLand=tail.land.reduce((a,e)=>a+e.n,0);
  if(tail.landBad!==0) throw new Error("L2 landBad!=0 "+band+" "+tail.landBad);
  if(sumLand!==tail.rxe) throw new Error("L2 Σland!=rxe "+band+" "+sumLand+"/"+tail.rxe);
  const badMn=tail.land.filter(e=>e.jsrMn!=="jsr").reduce((a,e)=>a+e.n,0);
  if(badMn!==0) throw new Error("L2 落点上一帧不是 jsr "+band+" "+badMn);
  const ramLand=tail.land.filter(e=>e.phys.startsWith("ram$"));
  if(ramLand.length) throw new Error("L2 落点落进 RAM "+band+" "+JSON.stringify(ramLand));
  g.push(["L2",sumLand,tail.land.length,badMn,ramLand.length]);
  /* L3 唯一前驱 + bus 第二仪器 */
  if(tail.pred.length!==1||tail.pred[0][0]!=="ph$1484e"||tail.pred[0][1]!==tail.rxe)
    throw new Error("L3 pred 非单站 "+band+" "+JSON.stringify(tail.pred));
  if(tail.busTramp!==tail.rxe||tail.busFromRts!==tail.rxe) throw new Error("L3 bus 计数 "+band+" "+tail.busTramp+"/"+tail.busFromRts);
  if(tail.preempt.length) throw new Error("L3 蹦床内被抢占 "+band+" "+tail.preempt.length);
  if(Object.keys(tail.pre).sort().join()!=="sta,sty") throw new Error("L3 补丁联挂 "+band+" "+JSON.stringify(tail.pre));
  g.push(["L3",tail.pred[0][0],tail.pred[0][1],tail.busTramp,tail.busFromRts,JSON.stringify(tail.pre)]);
  /* L4 端口⇄地址 */
  const pw={}; for(const [k,v] of tail.trampW) pw[k]=v;
  const sumPort=tail.port.reduce((a,e)=>a+e[1],0);
  if(sumPort!==tail.rxe) throw new Error("L4 Σport "+band+" "+sumPort+"/"+tail.rxe);
  const sumW=tail.trampW.reduce((a,e)=>a+e[1],0);
  if(sumW!==tail.rxe) throw new Error("L4 ΣtrampW "+band+" "+sumW+"/"+tail.rxe);
  const outside=tail.trampW.filter(([k])=>{ const a=parseInt(k,16); return !(a>=0x4000&&a<0x4010); });
  if(outside.length) throw new Error("L4 端口越出 $4000..$400f "+band+" "+JSON.stringify(outside));
  for(const [pk,v] of tail.port){ const p=parseInt(pk.split("=")[1],16); const ak=hex4(0x4000+p);
    if(pw[ak]!==v) throw new Error("L4 端口笔数!=总线笔数 "+band+" port="+pk+" bus="+ak+" "+v+"/"+pw[ak]); }
  g.push(["L4",sumPort,sumW,tail.port.length,outside.length]);
  /* L5 安装闭合⇄静态 */
  const sumRet=tail.instRet.reduce((a,e)=>a+e.n,0);
  if(sumRet!==tail.installs) throw new Error("L5 ΣinstRet "+band);
  for(const e of tail.instRet){ if(e.jsrMn!=="jsr"||e.jsrTarget!=="$8179") throw new Error("L5 安装返回不是 jsr $8179 "+band+" "+JSON.stringify(e));
    const c=e.jsr.replace("ph$","0x"); if(e.landLog.toLowerCase()!==("$"+hex4((parseInt(c,16)-0x14000)+0x8000+3))) throw new Error("L5 安装落点!=caller+3 "+band+" "+JSON.stringify(e)); }
  if(tail.instLandBad!==0) throw new Error("L5 instLandBad "+band);
  const dynInst=tail.instEnt.map(e=>e.caller).sort();
  if(dynInst.join()!==STATIC_INSTALL.join()) throw new Error("L5 安装入口⇄静态不等 "+band+" dyn="+dynInst.join()+" static="+STATIC_INSTALL.join());
  g.push(["L5",sumRet,STATIC_INSTALL.length,dynInst.join()]);
  /* L6 尾跳块入口归属 */
  const extKeys=[], intKeys=[];
  for(const e of tail.tailEnt){ const t=e.ctx&&e.ctx[0]?e.ctx[0].target:null;
    if(t==="$8834") extKeys.push(e.prev); else intKeys.push(e.prev); }
  for(const k of extKeys) if(!STATIC_TAIL.includes(k)) throw new Error("L6 外部入口键不在 ROM jsr/jmp $8834 命中集 "+band+" "+k);
  for(const k of intKeys) if(!STATIC_BR8832.includes(k)) throw new Error("L6 内部入口键不是跳向 $8832 的分支 "+band+" "+k);
  const missing=STATIC_TAIL.filter(k=>!extKeys.includes(k));
  const sumTail=tail.tailEnt.reduce((a,e)=>a+e.n,0);
  if(sumTail<tail.rxe) throw new Error("L6 ΣtailEnt<rxe "+band+" "+sumTail+"/"+tail.rxe);
  g.push(["L6",extKeys.length,intKeys.length,STATIC_TAIL.length,missing.join()||"-",sumTail]);
  /* L7 两级链 */
  const sumUp=tail.up.reduce((a,e)=>a+e.n,0);
  if(sumUp!==tail.rxe) throw new Error("L7 Σup!=rxe "+band+" "+sumUp);
  const upNonJs=tail.up.filter(e=>e.jsrMn!=="jsr").reduce((a,e)=>a+e.n,0);
  const farSum=tail.up.filter(e=>e.inFarWrap==="yes").reduce((a,e)=>a+e.n,0);
  g.push(["L7",sumUp,upNonJs,farSum,tail.up.length]);
  gates[band]=g;
  B[band]={frames:tail.frames,boots:tail.boots,tape:tapeArg,tapeSha:meta.tapeSha,rxe:tail.rxe,
    landSites:tail.land.length,land:tail.land,upSites:tail.up.length,up:tail.up,
    pred:tail.pred,pre:tail.pre,port:Object.fromEntries(tail.port),trampW:Object.fromEntries(tail.trampW),
    trampV:Object.fromEntries(tail.trampV),installs:tail.installs,
    instEnt:tail.instEnt,instRet:tail.instRet,instUp:tail.instUp,
    tailEnt:tail.tailEnt,tailEntSum:sumTail,tailMissing:missing,
    static:{install:STATIC_INSTALL,tail:STATIC_TAIL,br8832:STATIC_BR8832},
    preempt:tail.preempt.length,busTramp:tail.busTramp,busFromRts:tail.busFromRts};
  console.log("GATES "+band+": "+g.map(x=>x[0]+"="+x.slice(1).join("/")).join("  "));
}
const doc={schema:"dd2-p5b162/v1",generatedBy:"tools/p162_summarize.js",toolSha:sha(TOOL),
  staticSha:sha(STATIC),p5b161Sha:sha(P161),staticChannels:{installSites:STATIC_INSTALL,tailSites:STATIC_TAIL,branchTo8832:STATIC_BR8832},
  trampoline:{phys:{sta:0x1484e,entry:0x14832,altEntry:0x14834,patchSty:0x14840,patchSta:0x14848,installRts:0x14195},
    log:{tailJmp:"$884e",entry:"$8832/$8834",install:"$8179",installBody:"$8186..$8195"},
    body:"$07f0: 8d <port lo> 40 (sta $4000+port) + $07f3: 60 (rts)",
    idiomName:"entities.js player_cmd_dispatch entryPhys 0x14832 span[0x14832,0x14852)"},
  gates, bands:B};
if(MUT) doc.mutationBattery={file:path.basename(MUT),sha:sha(MUT),schema:null,tally:null,cells:null};
let MJ=null;
if(MUT){ MJ=JSON.parse(fs.readFileSync(MUT,"utf8"));   // 数字全部读自电池件，不在这里手写
  doc.mutationBattery.schema=MJ.schema; doc.mutationBattery.tally=MJ.tally;
  doc.mutationBattery.cells=MJ.cells.map(c=>({cell:c.cell,expect:c.expect,want:c.want||null,
    verdict:c.verdict,gate:c.gate||null,note:c.note})); }
const OUTF=pp=>path.isAbsolute(OUT)?pp.replace(/^\.\//,"")&&path.join(path.isAbsolute(OUT)?"":W,OUT+pp):path.join(W,OUT+pp);
const jp=OUTF(".json"), mp=OUTF(".md");
fs.writeFileSync(jp,JSON.stringify(doc,null,1));
md.push("# P5b162 零页蹦床的调用方：谁进安装例程、谁进尾跳、RTS 落到哪儿\n");
md.push("带＝pause(3600f,b1)／bossinj=p5b113_tape_bossinj_s3(60000f,b2,reset@34214)／over=tape_gameover(20300f,b1)。");
md.push("仪器＝tools/p162_callers.js（逐指令钩＋弹栈两级＋bus.write 第二仪器），汇总＝tools/p162_summarize.js（dd2-p5b162/v1）。\n");
md.push("坐标系勘正：bank5 的逻辑窗是 **$8000 起 16KB**（idiom/banking.js 契约＋窗基址 ph$14000 实证 `jmp $8026`/`jmp $8196` 两个跳表槽），");
md.push("⇒ 尾跳 ph$1484e＝log **$884e**、安装体 ph$14186＝log **$8186**。上一批记的\u201c$A186/$A84E 无静态入边\u201d是坐标系错，作废。\n");
md.push("## ① 执行与唯一前驱（L1/L3）");
for(const [b] of BANDS) md.push("- "+b+"：执行 "+B[b].rxe+" 笔；上一条已执行指令只有 ph$1484e(`jmp $07f0`) 一站，笔数相等；bus 侧 ram$07f3 写笔数相等；补丁联挂 "+JSON.stringify(B[b].pre)+"（每笔执行前恰一站改 $7f1）。");
md.push("\n## ② RTS 落点（L2）：全部回到某个 JSR 的 +3");
for(const [b] of BANDS){ const l=B[b].land; md.push("- "+b+"："+l.length+" 个落点、Σ="+B[b].rxe+"、落点违例 0、上一帧非 jsr 0 笔、落进 RAM 0 笔。Top3："+l.slice(0,3).map(e=>e.ret+"("+e.n+")←jsr "+e.jsrTarget).join("、")+"。"); }
md.push("- 语义：蹦床体只有 `sta $4000+port`＋`rts`，返回的是**调用 player_cmd_dispatch 的那一侧**；没有观测到任何\u201c落到 handler 续跑\u201d的入口 ⇒ idiom 注里\u201c出 span 派发续跑\u201d这句在这条路上没有对应读数。");
md.push("\n## ③ 两级调用链（L7）");
for(const [b] of BANDS){ const f=B[b].up.filter(e=>e.inFarWrap==="yes").reduce((a,e)=>a+e.n,0);
  md.push("- "+b+"：上级帧 Σ="+B[b].rxe+"，其中来自 $FCxx 远调用包装（far_wrap_bank5_8003 的 `jsr $8003`）"+f+" 笔＝"+(100*f/B[b].rxe).toFixed(1)+"%；其余是 bank5 内部 jsr（attrstream 发射族 $8712/$8736/$8789/$85e8…）。非 jsr 的上级帧 "+B[b].up.filter(e=>e.jsrMn!=="jsr").reduce((a,e)=>a+e.n,0)+" 笔。"); }
md.push("\n## ④ 端口＝APU 寄存器窗口（L4）");
for(const [b] of BANDS){ const a=Object.keys(B[b].trampW).map(k=>parseInt(k,16)); md.push("- "+b+"：端口 16 个（$00..$0f），总线写地址全部落在 $4000..$400f，端口笔数⇄总线笔数逐端口相等；Σ="+B[b].rxe+"。$4000-$4017 在本机＝APU/I/O 寄存器区（boards/dd2/memory.js:167 → apu.writeReg）。"); }
md.push("- 只登记不判：写进去的字节＝$07CE,Y 表回读值（trampV 全量发布）；这些寄存器各自的声音语义归属不在本批。");
md.push("\n## ⑤ 安装例程（L5）：静态搜与动态记录两个通道同一集合");
for(const [b] of BANDS) md.push("- "+b+"：入口 "+B[b].instEnt.map(e=>e.caller+"("+e.n+")").join("、")+"＝ROM 现搜 `jsr $8179` 命中集合 {ph$14059,ph$14063}；rts 落点＝caller+3；安装组 "+B[b].installs+" 次。");
md.push("- 只登记不判：安装例程的上一帧（instUp）解码是 `nop`/非法⇒栈上更深处的字节不是返回址，说明调用安装例程的那条路没有压返回址（跳转进入），要闭合得先看它的入口块 ph$14055(log $8055) 从哪儿被跳进。");
md.push("\n## ⑥ 尾跳块入口归属（L6）");
for(const [b] of BANDS) md.push("- "+b+"：外部入口站 "+B[b].tailEnt.filter(e=>e.ctx[0]&&e.ctx[0].target==="$8834").length+" 站（全部∈ROM 现搜 17 站＝7×`jsr $8834`+10×`jmp $8834`）＋内部入口 2 条（ph$1482f `bne`/ph$14828 `bmi`，ROM 里跳转目标都是 $8832）；带内未见的静态站："+(B[b].tailMissing.join()||"无")+"。");
md.push("- idiom 已登记的入口 entryPhys=0x14832($8832) 只被那两条内部分支命中，17 个外部站全部跳 $8834（跳过首条 `lda $01`）⇒ 双入口在动态上成立。");
md.push("\n## ⑦ 仪器自纠（三条，全在 v2 抓到，都会改变读数）");
md.push("- F1 输入通道：这三带的 frames 是手柄位掩码（要 `bus.setButtons(1,mask)`）；v1 抄了别的产器的 `tf.w` 写内存循环⇒一个按键没喂，pause 的蹦床执行数 11067→16519（机器跑成另一段行为）。喂错带比算错数更隐蔽。");
md.push("- F2 弹栈口径：rts 弹的是 JSR 压入的 caller+2 ⇒ 落点＝值+1、JSR 操作码在 值-2；且 rts 之后本机栈顶指针已前进，直接返回址在 m[sp-1]/m[sp]，m[sp+1]/m[sp+2] 是**上一帧**。v1 按\u201c值＝返回址、JSR 在 值-3\u201d⇒ 11067 笔全判成落点违例。修正后两级链同时到手（直接帧 L2＋上级帧 L7）。");
md.push("- F3 收尾没刷缓冲：out() 只在 >64KB 时落盘，产物 0 字节却打印 PASS。任何\u201cPASS\u201d之前先看产物字节数。");
md.push("\n## ⑧ 射程（这些不成立）");
md.push("- 不裁决 $4000+port 各寄存器的声音语义，也不说这条链＝音效系统（只说写地址落在 APU 区）。");
md.push("- 不说 player_cmd_dispatch 的命名错了（命名归属＝idiom 线）；只发读数：17 个外部站跳 $8834、双入口动态成立、RTS 回到调用侧。");
md.push("- 不说远调用包装是唯一入口（其余 "+(BANDS.length&&"bank5 内部 jsr")+" 有笔数）；带内未见的静态站（如 ph$146fa）只说\u201c该带未命中\u201d，不说 ROM 不可达。");
md.push("- instUp 的解码垃圾不解释成\u201c无调用方\u201d。");
md.push("\n## ⑨ 判据电池（正/反对照：判据到底有没有牙）");
if(MJ){ const t=MJ.tally||{};
  md.push("- 电池件＝evidence/p5b162_mutate.json（sha "+sha(MUT).slice(0,12)+"…），带＝"+MJ.band
    +"：BASE 绿 + CAUGHT "+(t.CAUGHT||0)+" + GREEN 对照 "+((t.GREEN||0)-1)
    + " + MISS "+(t.MISS||0)+" + WRONGGATE "+(t.WRONGGATE||0)+" + BAD "+(t.BAD||0)+"。");
  md.push("- 口径：突变＝就地改值，**不是追加行**（追加只撞形状门⇒整组腿一起红，量不到判据本身）；红还必须红在声明的那条判据上，红在别的腿＝WRONGGATE＝两腿耦合。");
  for(const c of MJ.cells) if(c.cell!=="BASE") md.push("  - "+c.cell+" "+c.expect+"→"+c.verdict+"（want "+(c.want||"-")+"／got "+(c.gate||"-")+"）："+c.note);
}else md.push("- **本批未跑电池**（缺 --mutate）⇒ 上面 J4/L1..L7 的有牙程度未验，别把绿读成有证据。");
fs.writeFileSync(mp,md.join("\n")+"\n");
const sum=[]; for(const f of [jp,mp]) sum.push(sha(f)+"  "+path.basename(f));
fs.writeFileSync(OUTF("_checksums.txt"),sum.join("\n")+"\n");
console.log("WROTE "+OUT+".json / .md  bands="+BANDS.map(b=>b[0]).join(","));
