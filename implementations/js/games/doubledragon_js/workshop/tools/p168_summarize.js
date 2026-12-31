"use strict";
/* P5b168 汇总（schema dd2-p5b168/v1）：p166 门族（8 个编译表门）跨 boot 同族勘正＝两档同字节 A/B。
 * 输入＝三带 × {fixed,legacy} 两条运行流 ＋ 探针 tools/p168_probe_hookchain.js 的两档输出（--probe2/--probe3）。
 *  J4 来路：producer/static/tape/p5b166/p5b167 sha⇄盘上件；带标签与 mode 字段（两档各查）；frames⇄meta⇄钉；
 *     boots⇄resets；depmiss 行站点白名单；产物内 8 门名册⇄本件门名册逐门等。
 *  S1 静态腿：8 门的 idiom 成员资格＝**冻结字面名册** ⇄ **运行时 idiom 名册推导** ⇄ **仪器 meta 读数**，逐门核（三方一致才算）。
 *  L1 复算腿（legacy 档＝p166 那台仪器的安装口径）：evs / perSite(n·fr·par·xs) / events 键账 / depCnt / depMiss / d317
 *     ⇄ p5b166_entry_paths.json 对应带**逐字段等**＝先钉住"legacy 档就是 p166 的读数面"。
 *  L2 锚定腿：legacy.gates 八个门 ⇄ p5b166 发布 gates 逐门等。
 *  C 守恒腿（两档各跑）：逐门 ΣgatesByBoot==tail.gates ∧ gatesByBoot 行数⇄boots ∧ ΣrawDepth==到站数。
 *  F 结构腿（fixed 档）：installChain 恒 1；installDepth boot1 全 0／boot≥2 非 idiom 门 1、idiom 门 0；nested 恒空；
 *     rawDepth 只有一层（RAWDEP[g][1]==gates[g]，无 2 层样本）；origKind 全 pristine（下一层永不是自家钩）。
 *  D 算术腿（两档互算，逐门逐带）：boot1 增量两档逐字等 ∧ idiom 门两档逐字等 ∧
 *     非 idiom 门 inflate==legacy−fixed==boot≥2 到站数==legacy nested==legacy rawDepth[2]==legacy origKind.hooked ∧
 *     pristine==fixed.gates ∧ 差额全在 boot≥2（boot1 差额为 0）；corrected＝fixed.gates，idiom 门 inflate 恒 0。
 *     （nested 与 rawDepth 同源 NESTACT＝同一计数的两种呈现；origKind 另判"下一层是谁"，与 GC 差、栈态都不同源。）
 *  X 交叉对读（转写≠第二仪器）：与 p5b167 已发布的 corrected/legacy.gates 逐门等（共有门 g263/g26d/g317/gnmi）。
 *  I 零触动腿：两档间 events 键账/perSite/d317/depCnt/depMiss/depmiss 行数全等 ⇒ p166 的 V 判据输入零改动；
 *     pause/over（boots=1）两档 gates 逐字等。
 *  PIN：逐带 14 键实测钉（--dump-pin 回填），挡住"判据全摘也绿"。
 *  只登记不作判据：depmiss 现场快照、events ctx 的 g 快照（门计数本身）、par 直方、rawDepth 的 >2 层形态（本批未出现）。
 * 用法：node p168_summarize.js --in DIR --legacy-in DIR --probe2 f --probe3 f [--out base] [--bands ..] [--dump-pin] [--mutate f] */
const fs=require("fs"),path=require("path");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); if(i>=0&&i+1>=argv.length) throw new Error("参数缺值 "+n); return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const IN=arg("--in","/tmp/p168_v1/r1"), IN2=arg("--legacy-in","/tmp/p168_v1/legacy1");
const PROBE2=arg("--probe2",""), PROBE3=arg("--probe3","");
const OUT=arg("--out","evidence/p5b168_gate_family");
const MUT=arg("--mutate",""), DUMPPIN=argv.includes("--dump-pin");
/* 摘判据开关（电池专用 REGISTER 格用）：P168_SKIP=L2 摘掉 p166 gates 锚定，L1 摘掉 p166 读数面复算，
 *  X 摘掉 p167 交叉对读，NEST 摘掉 nested 恒等判据，ORIG 摘掉 legacy origKind 恒等判据。 */
const SKIP=new Set((process.env.P168_SKIP||"").split(",").filter(Boolean));
const sha=p=>require("crypto").createHash("sha256").update(fs.readFileSync(p)).digest("hex");
const TOOL=path.join(W,"tools","p168_gate_family.js"), STATIC=path.join(W,"tools","paramlife_static.js");
const PROBE_TOOL=path.join(W,"tools","p168_probe_hookchain.js");
const P166=path.join(W,"evidence","p5b166_entry_paths.json"), P167=path.join(W,"evidence","p5b167_dispatch_ingress.json");
const hex5=b=>"ph$"+b.toString(16);
/* S1 的冻结字面名册（p5b168 立档）：门名→物理入口＋idiom 成员资格＋idiom 例程名（非 idiom＝null） */
const ROSTER={
  g245:{ph:0x14245,idiom:true ,routine:"player_move_gate"},
  g263:{ph:0x14263,idiom:true ,routine:"player_stream_fetch"},
  g26d:{ph:0x1426d,idiom:false,routine:null},
  g317:{ph:0x14317,idiom:true ,routine:"script_dispatch_jmpi_8317"},
  g503:{ph:0x14503,idiom:true ,routine:"slot_flag20_reset_8503"},
  g110:{ph:0x14110,idiom:false,routine:null},
  g116:{ph:0x14116,idiom:true ,routine:"spawn_record_init_8116"},
  gnmi:{ph:0x1ec26,idiom:false,routine:null}};
const NAMES=Object.keys(ROSTER);
const IDIOM_NAMES={};   // 运行时名册推导（不抄字面）
for(const mod of require(path.join(W,"..","idiom","index.js")))
  for(const rt of (mod.routines||[])) IDIOM_NAMES[rt.entryPhys]=rt.name||"?";
const IS_IDIOM=n=>ROSTER[n].idiom===true;
const POST_GATES=NAMES.filter(n=>!ROSTER[n].idiom);       // 跨 boot 有遗留钩件风险的门
const ALLB=[["pause","tapes/tape_pause.json",3600],["over","tapes/tape_gameover.json",20300],
  ["bossinj","evidence/p5b113_tape_bossinj_s3.json",60000]];
const ONLY=arg("--bands","").split(",").filter(Boolean);
const BANDS=ONLY.length?ALLB.filter(b=>ONLY.includes(b[0])):ALLB;
if(!BANDS.length) throw new Error("--bands 取值都不认识");
const read=fp=>fs.readFileSync(fp,"utf8").trim().split("\n").map(l=>JSON.parse(l));
const p166=JSON.parse(fs.readFileSync(P166,"utf8")), p167=JSON.parse(fs.readFileSync(P167,"utf8"));
const normH=o=>o===undefined?"undef":JSON.stringify(Object.keys(o||{}).sort().map(k=>
  [k,typeof o[k]==="object"&&o[k]!==null?normH(o[k]):o[k]]));
const KEYRE=/^(ph\$[0-9a-f]+|ram\$[0-9a-f]{4})\|pv=([0-9a-f]{2})→([0-9a-f]{2})\|X=([0-9a-f]{2})\|par=([01])\|fr=(.*)$/;
const sumv=o=>Object.values(o||{}).reduce((a,b)=>a+b,0);
/* 未填哨兵＝不可能出现的字符串（p5b167 自纠在册：null 是合法实测值，不能兼任"未填"） */
const UNPIN="__UNPINNED__";
const PINKEYS=["fixedGates","legacyGates","fixedByBoot","legacyByBoot","fixedNested","legacyNested",
  "fixedDepth","legacyDepth","fixedChain","legacyChain","fixedRawDepth","legacyRawDepth",
  "fixedOrigKind","legacyOrigKind","corrected","inflate"];
// PIN 由 --dump-pin 实测回填（仪器＝/tmp/p168_v2/r1 与 legacy1，三带两档各两跑逐字节相同 cmp 6/6；probe_v2/probe_v3）
// 键＝16：14 读数面＋fixedOrigKind/legacyOrigKind（「下一层是谁」直方，非 idiom 门 legacy 档含 hooked 桶）
const PIN={
 "pause": {
  "fixedGates": {"g245":2663,"g263":2663,"g26d":1188,"g317":1188,"g503":80,"g110":52,"g116":54,"gnmi":5695},
  "legacyGates": {"g245":2663,"g263":2663,"g26d":1188,"g317":1188,"g503":80,"g110":52,"g116":54,"gnmi":5695},
  "fixedByBoot": [{"b":1,"g245":2663,"g263":2663,"g26d":1188,"g317":1188,"g503":80,"g110":52,"g116":54,"gnmi":5695}],
  "legacyByBoot": [{"b":1,"g245":2663,"g263":2663,"g26d":1188,"g317":1188,"g503":80,"g110":52,"g116":54,"gnmi":5695}],
  "fixedNested": {},
  "legacyNested": {},
  "fixedDepth": [{"b":1,"ph$14245":0,"ph$14263":0,"ph$1426d":0,"ph$14317":0,"ph$14503":0,"ph$14110":0,"ph$14116":0,"ph$1ec26":0}],
  "legacyDepth": [{"b":1,"ph$14245":0,"ph$14263":0,"ph$1426d":0,"ph$14317":0,"ph$14503":0,"ph$14110":0,"ph$14116":0,"ph$1ec26":0}],
  "fixedChain": [{"b":1,"ph$14245":1,"ph$14263":1,"ph$1426d":1,"ph$14317":1,"ph$14503":1,"ph$14110":1,"ph$14116":1,"ph$1ec26":1}],
  "legacyChain": [{"b":1,"ph$14245":1,"ph$14263":1,"ph$1426d":1,"ph$14317":1,"ph$14503":1,"ph$14110":1,"ph$14116":1,"ph$1ec26":1}],
  "fixedRawDepth": {"g245":{"1":2663},"g263":{"1":2663},"g26d":{"1":1188},"g317":{"1":1188},"g503":{"1":80},"g110":{"1":52},"g116":{"1":54},"gnmi":{"1":5695}},
  "legacyRawDepth": {"g245":{"1":2663},"g263":{"1":2663},"g26d":{"1":1188},"g317":{"1":1188},"g503":{"1":80},"g110":{"1":52},"g116":{"1":54},"gnmi":{"1":5695}},
  "fixedOrigKind": {"g245":{"pristine":2663},"g263":{"pristine":2663},"g26d":{"pristine":1188},"g317":{"pristine":1188},"g503":{"pristine":80},"g110":{"pristine":52},"g116":{"pristine":54},"gnmi":{"pristine":5695}},
  "legacyOrigKind": {"g245":{"pristine":2663},"g263":{"pristine":2663},"g26d":{"pristine":1188},"g317":{"pristine":1188},"g503":{"pristine":80},"g110":{"pristine":52},"g116":{"pristine":54},"gnmi":{"pristine":5695}},
  "corrected": {"g245":2663,"g263":2663,"g26d":1188,"g317":1188,"g503":80,"g110":52,"g116":54,"gnmi":5695},
  "inflate": {"g245":0,"g263":0,"g26d":0,"g317":0,"g503":0,"g110":0,"g116":0,"gnmi":0}
 },
 "over": {
  "fixedGates": {"g245":26495,"g263":26495,"g26d":14084,"g317":14084,"g503":785,"g110":668,"g116":681,"gnmi":37395},
  "legacyGates": {"g245":26495,"g263":26495,"g26d":14084,"g317":14084,"g503":785,"g110":668,"g116":681,"gnmi":37395},
  "fixedByBoot": [{"b":1,"g245":26495,"g263":26495,"g26d":14084,"g317":14084,"g503":785,"g110":668,"g116":681,"gnmi":37395}],
  "legacyByBoot": [{"b":1,"g245":26495,"g263":26495,"g26d":14084,"g317":14084,"g503":785,"g110":668,"g116":681,"gnmi":37395}],
  "fixedNested": {},
  "legacyNested": {},
  "fixedDepth": [{"b":1,"ph$14245":0,"ph$14263":0,"ph$1426d":0,"ph$14317":0,"ph$14503":0,"ph$14110":0,"ph$14116":0,"ph$1ec26":0}],
  "legacyDepth": [{"b":1,"ph$14245":0,"ph$14263":0,"ph$1426d":0,"ph$14317":0,"ph$14503":0,"ph$14110":0,"ph$14116":0,"ph$1ec26":0}],
  "fixedChain": [{"b":1,"ph$14245":1,"ph$14263":1,"ph$1426d":1,"ph$14317":1,"ph$14503":1,"ph$14110":1,"ph$14116":1,"ph$1ec26":1}],
  "legacyChain": [{"b":1,"ph$14245":1,"ph$14263":1,"ph$1426d":1,"ph$14317":1,"ph$14503":1,"ph$14110":1,"ph$14116":1,"ph$1ec26":1}],
  "fixedRawDepth": {"g245":{"1":26495},"g263":{"1":26495},"g26d":{"1":14084},"g317":{"1":14084},"g503":{"1":785},"g110":{"1":668},"g116":{"1":681},"gnmi":{"1":37395}},
  "legacyRawDepth": {"g245":{"1":26495},"g263":{"1":26495},"g26d":{"1":14084},"g317":{"1":14084},"g503":{"1":785},"g110":{"1":668},"g116":{"1":681},"gnmi":{"1":37395}},
  "fixedOrigKind": {"g245":{"pristine":26495},"g263":{"pristine":26495},"g26d":{"pristine":14084},"g317":{"pristine":14084},"g503":{"pristine":785},"g110":{"pristine":668},"g116":{"pristine":681},"gnmi":{"pristine":37395}},
  "legacyOrigKind": {"g245":{"pristine":26495},"g263":{"pristine":26495},"g26d":{"pristine":14084},"g317":{"pristine":14084},"g503":{"pristine":785},"g110":{"pristine":668},"g116":{"pristine":681},"gnmi":{"pristine":37395}},
  "corrected": {"g245":26495,"g263":26495,"g26d":14084,"g317":14084,"g503":785,"g110":668,"g116":681,"gnmi":37395},
  "inflate": {"g245":0,"g263":0,"g26d":0,"g317":0,"g503":0,"g110":0,"g116":0,"gnmi":0}
 },
 "bossinj": {
  "fixedGates": {"g245":49822,"g263":49822,"g26d":22146,"g317":22146,"g503":1434,"g110":906,"g116":928,"gnmi":111263},
  "legacyGates": {"g245":49822,"g263":49822,"g26d":32252,"g317":22146,"g503":1434,"g110":1349,"g116":928,"gnmi":160116},
  "fixedByBoot": [{"b":1,"g245":27516,"g263":27516,"g26d":12040,"g317":12040,"g503":843,"g110":463,"g116":474,"gnmi":62410},{"b":2,"g245":22306,"g263":22306,"g26d":10106,"g317":10106,"g503":591,"g110":443,"g116":454,"gnmi":48853}],
  "legacyByBoot": [{"b":1,"g245":27516,"g263":27516,"g26d":12040,"g317":12040,"g503":843,"g110":463,"g116":474,"gnmi":62410},{"b":2,"g245":22306,"g263":22306,"g26d":20212,"g317":10106,"g503":591,"g110":886,"g116":454,"gnmi":97706}],
  "fixedNested": {},
  "legacyNested": {"g110":443,"g26d":10106,"gnmi":48853},
  "fixedDepth": [{"b":1,"ph$14245":0,"ph$14263":0,"ph$1426d":0,"ph$14317":0,"ph$14503":0,"ph$14110":0,"ph$14116":0,"ph$1ec26":0},{"b":2,"ph$14245":0,"ph$14263":0,"ph$1426d":1,"ph$14317":0,"ph$14503":0,"ph$14110":1,"ph$14116":0,"ph$1ec26":1}],
  "legacyDepth": [{"b":1,"ph$14245":0,"ph$14263":0,"ph$1426d":0,"ph$14317":0,"ph$14503":0,"ph$14110":0,"ph$14116":0,"ph$1ec26":0},{"b":2,"ph$14245":0,"ph$14263":0,"ph$1426d":1,"ph$14317":0,"ph$14503":0,"ph$14110":1,"ph$14116":0,"ph$1ec26":1}],
  "fixedChain": [{"b":1,"ph$14245":1,"ph$14263":1,"ph$1426d":1,"ph$14317":1,"ph$14503":1,"ph$14110":1,"ph$14116":1,"ph$1ec26":1},{"b":2,"ph$14245":1,"ph$14263":1,"ph$1426d":1,"ph$14317":1,"ph$14503":1,"ph$14110":1,"ph$14116":1,"ph$1ec26":1}],
  "legacyChain": [{"b":1,"ph$14245":1,"ph$14263":1,"ph$1426d":1,"ph$14317":1,"ph$14503":1,"ph$14110":1,"ph$14116":1,"ph$1ec26":1},{"b":2,"ph$14245":1,"ph$14263":1,"ph$1426d":2,"ph$14317":1,"ph$14503":1,"ph$14110":2,"ph$14116":1,"ph$1ec26":2}],
  "fixedRawDepth": {"g245":{"1":49822},"g263":{"1":49822},"g26d":{"1":22146},"g317":{"1":22146},"g503":{"1":1434},"g110":{"1":906},"g116":{"1":928},"gnmi":{"1":111263}},
  "legacyRawDepth": {"g245":{"1":49822},"g263":{"1":49822},"g26d":{"1":22146,"2":10106},"g317":{"1":22146},"g503":{"1":1434},"g110":{"1":906,"2":443},"g116":{"1":928},"gnmi":{"1":111263,"2":48853}},
  "fixedOrigKind": {"g245":{"pristine":49822},"g263":{"pristine":49822},"g26d":{"pristine":22146},"g317":{"pristine":22146},"g503":{"pristine":1434},"g110":{"pristine":906},"g116":{"pristine":928},"gnmi":{"pristine":111263}},
  "legacyOrigKind": {"g245":{"pristine":49822},"g263":{"pristine":49822},"g26d":{"pristine":22146,"hooked":10106},"g317":{"pristine":22146},"g503":{"pristine":1434},"g110":{"pristine":906,"hooked":443},"g116":{"pristine":928},"gnmi":{"pristine":111263,"hooked":48853}},
  "corrected": {"g245":49822,"g263":49822,"g26d":22146,"g317":22146,"g503":1434,"g110":906,"g116":928,"gnmi":111263},
  "inflate": {"g245":0,"g263":0,"g26d":10106,"g317":0,"g503":0,"g110":443,"g116":0,"gnmi":48853}
 }
};
function rowsOf(rows,key){ return rows.map(row=>{ const o={b:row.b};
  for(const n of NAMES){ const ph=hex5(ROSTER[n].ph); if(!(ph in row)) throw new Error(key+" 缺门 "+ph); o[ph]=row[ph]; } return o; }); }
function evSig(t){ // events 签名：键＋笔数＋ctx 的 f/b/sp/frs/dep（**不含 g 快照**＝门计数本身，两档本就不同）
  const sig=[];
  for(const e of (t.events||[])){ const m=KEYRE.exec(e.k); if(!m) throw new Error("L1 事件键解析失败 "+e.k);
    sig.push([e.k,e.n,(e.ctx||[]).map(c=>[c.f,c.b,c.sp,JSON.stringify(c.frs),JSON.stringify(c.dep)])]); }
  return JSON.stringify(sig); }
function gateRow(t){ const o={}; for(const n of NAMES){ if(!(n in t.gates)) throw new Error("L1 tail.gates 缺门 "+n); o[n]=t.gates[n]; } return o; }
function load(dir,band,tapeArg,FRAMES,modeTag){
  const fp=path.join(dir,"p168_"+band+".jsonl");
  if(!fs.existsSync(fp)) throw new Error("J4 缺运行流 "+fp);
  const R=read(fp), meta=R[0], tail=R.find(r=>r.t==="tail");
  if(meta.t!=="meta"||!tail) throw new Error("J4 "+band+" 缺 meta/tail");
  if(meta.producer!=="tools/p168_gate_family.js") throw new Error("J4 producer="+meta.producer);
  if(meta.producerSha!==sha(TOOL)) throw new Error("J4 producerSha 失配 "+band+" "+dir);
  if(meta.staticSha!==sha(STATIC)) throw new Error("J4 staticSha 失配 "+band+" "+dir);
  if(meta.tapeSha!==sha(path.join(W,tapeArg))) throw new Error("J4 tapeSha 失配 "+band+" "+dir);
  if(meta.p5b166Sha!==sha(P166)) throw new Error("J4 p5b166Sha 失配 "+band+" "+dir);
  if(meta.p5b167Sha!==sha(P167)) throw new Error("J4 p5b167Sha 失配 "+band+" "+dir);
  if(meta.mode!==modeTag) throw new Error("J4 mode="+meta.mode+"≠"+modeTag+" "+band+" "+dir);
  if(tail.mode!==modeTag) throw new Error("J4 tail.mode 错位 "+band+" "+dir);
  if(tail.band!==meta.band||tail.band!==band) throw new Error("J4 带标签错位 "+band);
  if(tail.frames!==meta.frames||tail.frames!==FRAMES) throw new Error("J4 帧数错位 "+band);
  if(tail.boots!==meta.resets.length+1) throw new Error("J4 boots≠resets+1 "+band);
  if(R.filter(r=>r.t==="boot").length!==tail.boots-1) throw new Error("J4 boot 行数≠boots−1 "+band+" "+dir);
  for(const r of R) if(r.t==="depmiss"&&r.site!=="ph$14164"&&r.site!=="ph$1450d")
    throw new Error("J4 depmiss 站点越白名单 "+band+" "+dir+" "+r.site);
  /* S1 静态腿：冻结名册 ⇄ 运行时名册 ⇄ 仪器 meta 读数（三方一致） */
  for(const n of NAMES){ const ph=hex5(ROSTER[n].ph), rtName=IDIOM_NAMES[ROSTER[n].ph]||null;
    if(!!IDIOM_NAMES[ROSTER[n].ph]!==ROSTER[n].idiom)
      throw new Error("S1 名册失配（冻结⇄运行时）"+n+" 冻结 idiom="+ROSTER[n].idiom+" 运行时 "+(rtName||"(不在名册)"));
    if(rtName!==ROSTER[n].routine)
      throw new Error("S1 例程名失配（冻结⇄运行时）"+n+" 冻结 "+ROSTER[n].routine+" 运行时 "+rtName);
    if(meta.gateClass[ph]!==(ROSTER[n].idiom?"idiom-entry":"native"))
      throw new Error("S1 仪器 gateClass 读数失配 "+n+" "+ph+"="+meta.gateClass[ph]+" 名册 "+(ROSTER[n].idiom?"idiom-entry":"native"));
    if(meta.gateRoutine[ph]!==ROSTER[n].routine)
      throw new Error("S1 仪器 gateRoutine 读数失配 "+n+" "+ph+"="+meta.gateRoutine[ph]); }
  if(Object.keys(meta.gateClass).sort().join(",")!==NAMES.map(n=>hex5(ROSTER[n].ph)).sort().join(","))
    throw new Error("S1 仪器门名册与本件门名册不同 "+band+" "+dir);
  /* 事件键账独立复算（不信任仪器预聚合） */
  const agg={};
  for(const e of tail.events){ const m=KEYRE.exec(e.k); if(!m) throw new Error("L1 事件键解析失败 "+band+" "+dir+" "+e.k);
    const [ , st,pv,val,X,par,fr ]=m;
    const A=agg[st]||(agg[st]={n:0,fr:{},par:{},xs:{}});
    A.n+=e.n; A.fr[fr]=(A.fr[fr]||0)+e.n; A.par[par]=(A.par[par]||0)+e.n; A.xs[X]=(A.xs[X]||0)+e.n; }
  if(Object.values(agg).reduce((a,x)=>a+x.n,0)!==tail.evs) throw new Error("L1 events 和≠evs "+band+" "+dir);
  for(const st in agg){ const P=tail.perSite[st];
    if(!P||P.n!==agg[st].n) throw new Error("L1 预聚合 n 失配 "+band+" "+dir+" "+st);
    if(normH(P.fr)!==normH(agg[st].fr)) throw new Error("L1 预聚合 fr 失配 "+band+" "+dir+" "+st);
    if(normH(P.par)!==normH(agg[st].par)) throw new Error("L1 预聚合 par 失配 "+band+" "+dir+" "+st); }
  if(normH(Object.keys(tail.perSite).sort().map(k=>[k,tail.perSite[k].n]))!==normH(Object.keys(agg).sort().map(k=>[k,agg[k].n])))
    throw new Error("L1 perSite 站点集≠events 站点集 "+band+" "+dir);
  /* C 守恒腿：逐门 ΣgatesByBoot==tail.gates ∧ 行数⇄boots ∧ RAW 直方求和⇄到站数 */
  const gb=tail.gatesByBoot||[];
  if(gb.length!==tail.boots) throw new Error("C gatesByBoot 行数≠boots "+band+" "+dir+" "+gb.length+"≠"+tail.boots);
  for(let i=0;i<gb.length;i++) if(gb[i].b!==i+1) throw new Error("C gatesByBoot boot 序号错位 "+band+" "+dir);
  for(const n of NAMES){ let acc=0; for(const row of gb) acc+=row[n]||0;
    if(acc!==tail.gates[n]) throw new Error("C ΣgatesByBoot≠gates "+band+" "+dir+" "+n+" "+acc+"≠"+tail.gates[n]);
    if(sumv(tail.rawDepth[n]||{})!==tail.gates[n]) throw new Error("C ΣrawDepth≠gates "+band+" "+dir+" "+n+" "+sumv(tail.rawDepth[n]||{})+"≠"+tail.gates[n]); }
  /* F 结构腿：装前遗留层数／装后我的层数／自嵌套／RAW 深度 */
  const depth=rowsOf(tail.installDepth,"installDepth"), chain=rowsOf(tail.installChain,"installChain");
  if(depth.length!==tail.boots||chain.length!==tail.boots) throw new Error("F 层数行数≠boots "+band+" "+dir);
  for(let i=0;i<depth.length;i++){ const d=depth[i],ch=chain[i];
    if(d.b!==i+1||ch.b!==i+1) throw new Error("F 层数行 boot 序号错位 "+band+" "+dir);
    for(const n of NAMES){ const ph=hex5(ROSTER[n].ph), idi=IS_IDIOM(n);
      const expPre=(i===0||idi)?0:1;
      if(d[ph]!==expPre) throw new Error("F 装前遗留层数不符 "+band+" "+dir+" boot"+d.b+" "+ph+"="+d[ph]+" 预期 "+expPre);
      const expChain=(modeTag==="fixed"||i===0||idi)?1:2;
      if(ch[ph]!==expChain) throw new Error("F 装后我的层数不符 "+band+" "+dir+" boot"+ch.b+" "+ph+"="+ch[ph]+" 预期 "+expChain); } }
  if(modeTag==="fixed"){
    if(Object.keys(tail.nested||{}).length!==0) throw new Error("F fixed 档 nested 非空 "+band+" "+JSON.stringify(tail.nested));
    for(const n of NAMES){ const rh=tail.rawDepth[n]||{};
      if(normH(rh)!==normH({1:tail.gates[n]})) throw new Error("F fixed 档 rawDepth 出现第二层 "+band+" "+n+" "+normH(rh)+"≠{1:"+tail.gates[n]+"}");
      const ok=tail.origKind[n]||{};
      if(normH(ok)!==normH({pristine:tail.gates[n]}))
        throw new Error("F fixed 档 origKind 非全 pristine "+band+" "+n+" "+normH(ok)+"≠{pristine:"+tail.gates[n]+"}"); } }
  return {rows:R,meta,tail,agg,depth,chain,missRows:R.filter(r=>r.t==="depmiss").length,
    evSig:evSig(tail),gates:gateRow(tail)};
}
/* 探针腿 P1（不跑带） */
function probe(file,style,wantChainNonIdiom){
  if(!file||!fs.existsSync(file)) throw new Error("P1 缺探针输出 "+(file||"(未给 --probe)"));
  const txt=fs.readFileSync(file,"utf8");
  if(!txt.startsWith("PROBE_PASS ")) throw new Error("P1 探针输出不是 PROBE_PASS "+file);
  const p=JSON.parse(txt.slice("PROBE_PASS ".length).trim());
  if(p.style!==style) throw new Error("P1 style="+p.style+"≠"+style);
  if(p.sameCompiledTable!==true) throw new Error("P1 A 腿：两次 boot 不是同一张 compiled 表");
  for(const n of NAMES){ const ph=hex5(ROSTER[n].ph), idi=IS_IDIOM(n), e=p.boot2pre[ph];
    if(!e) throw new Error("P1 探针缺门 "+ph);
    if(e.idiomEntry!==idi) throw new Error("P1 idiom 归类⇄冻结名册不符 "+ph+" 探针 "+e.idiomEntry+" 名册 "+idi);
    if((e.routine||null)!==ROSTER[n].routine) throw new Error("P1 例程名⇄冻结名册不符 "+ph+" 探针 "+e.routine);
    if(e.leftoverHook!==!idi) throw new Error("P1 遗留钩件身份不符 "+ph+" "+JSON.stringify(e));
    if(e.layers!==(idi?0:1)) throw new Error("P1 boot2 装前层数不符 "+ph+" "+e.layers); }
  for(const n of NAMES){ const ph=hex5(ROSTER[n].ph), idi=IS_IDIOM(n);
    const want=idi?1:wantChainNonIdiom;
    if(p.afterBoot2Install.chain[ph]!==want) throw new Error("P1 装后层数不符 "+ph+"="+p.afterBoot2Install.chain[ph]+" 预期 "+want+" style="+style); }
  for(const n of POST_GATES){ const d=(p.afterBoot2Install.dispatch||{})[n];
    const want=style==="v2"?{fires:2,nested:1}:{fires:1,nested:0};
    if(!d) throw new Error("P1 探针缺一次派发腿 "+n);
    if(d.fires!==want.fires||d.nested!==want.nested)
      throw new Error("P1 一次派发读数不符 style="+style+" 门="+n+" "+JSON.stringify(d)+" 预期 "+JSON.stringify(want)); }
  for(const n of POST_GATES){ const c=(p.controlPristine||{})[n];
    if(!c||c.fires!==1||c.nested!==0) throw new Error("P1 单层对照读数不符 "+n+" "+JSON.stringify(c)); }
  return {style,file,fileSha:sha(file),parsed:p};
}
const PR2=probe(PROBE2,"v2",2), PR3=probe(PROBE3,"v3",1);
const B={},MD=[],PROPOSED={};
for(const [band,tapeArg,FRAMES] of BANDS){
  const F=load(IN,band,tapeArg,FRAMES,"fixed");
  const L=load(IN2,band,tapeArg,FRAMES,"legacy-doublewrap");
  /* L1：legacy 档复算 p166 发布面（逐字段） */
  const pub=p166.bands[band];
  if(!SKIP.has("L1")){
    if(L.tail.evs!==pub.evs) throw new Error("L1 evs⇄p5b166 失配 "+band+" "+L.tail.evs+"≠"+pub.evs);
    if(normH(L.agg)!==normH(pub.perSite)) throw new Error("L1 perSite(n/fr/par/xs)⇄p5b166 失配 "+band+" "+normH(L.agg)+"≠"+normH(pub.perSite));
    if(normH(L.tail.depCnt)!==normH(pub.depCnt)) throw new Error("L1 depCnt⇄p5b166 失配 "+band);
    if(normH(L.tail.depMiss)!==normH(pub.depMiss)) throw new Error("L1 depMiss⇄p5b166 失配 "+band);
    if(normH(L.tail.d317)!==normH(pub.d317)) throw new Error("L1 d317⇄p5b166 失配 "+band);
    if(L.tail.frames!==pub.frames||L.tail.boots!==pub.boots) throw new Error("L1 帧数/boots⇄p5b166 失配 "+band);
    if(L.missRows!==sumv(pub.depMiss)) throw new Error("L1 depmiss 行数≠p5b166 depMiss 之和 "+band+" "+L.missRows+"≠"+sumv(pub.depMiss)); }
  /* L2：legacy 档 gates ⇄ p166 发布 gates 逐门 */
  if(!SKIP.has("L2")) for(const n of NAMES) if(L.tail.gates[n]!==pub.gates[n])
    throw new Error("L2 legacy.gates."+n+"⇄p5b166 失配 "+band+" "+L.tail.gates[n]+"≠"+pub.gates[n]);
  /* I 零触动腿：p166 的 V 判据输入两档逐字等 */
  if(normH(F.agg)!==normH(L.agg)) throw new Error("I perSite⇄两档失配 "+band);
  if(F.evSig!==L.evSig) throw new Error("I events 键账⇄两档失配 "+band);
  if(normH(F.tail.depCnt)!==normH(L.tail.depCnt)) throw new Error("I depCnt⇄两档失配 "+band);
  if(normH(F.tail.depMiss)!==normH(L.tail.depMiss)) throw new Error("I depMiss⇄两档失配 "+band);
  if(normH(F.tail.d317)!==normH(L.tail.d317)) throw new Error("I d317⇄两档失配 "+band);
  if(F.missRows!==L.missRows) throw new Error("I depmiss 行数⇄两档失配 "+band);
  if(F.tail.boots===1&&normH(F.gates)!==normH(L.gates)) throw new Error("I boots=1 带两档 gates 不等 "+band);
  /* D 算术腿（逐门逐带） */
  const boot=n=>{ const row=(F.tail.gatesByBoot||[])[n-1]; if(!row) return 0; return row[n]||0; };
  const bootAt=(rows,b,g)=>{ const row=(rows||[]).find(r=>r.b===b); return row?(row[g]||0):0; };
  const bootGE=(t,g)=>{ let s=0; for(const row of (t.gatesByBoot||[])) if(row.b>=2) s+=row[g]||0; return s; };
  const corrected={},inflate={};
  for(const n of NAMES){
    corrected[n]=F.tail.gates[n]; inflate[n]=L.tail.gates[n]-F.tail.gates[n];
    if(inflate[n]<0) throw new Error("D legacy<fixed（不可能方向）"+band+" "+n);
    const b1F=bootAt(F.tail.gatesByBoot,1,n), b1L=bootAt(L.tail.gatesByBoot,1,n);
    if(b1F!==b1L) throw new Error("D boot1 增量两档不等 "+band+" "+n+" fixed "+b1F+"≠legacy "+b1L);
    const postF=bootGE(F.tail,n), postL=bootGE(L.tail,n);
    const okF=F.tail.origKind[n]||{}, okL=L.tail.origKind[n]||{};
    if((okF.hooked||0)!==0||(okF.pristine||0)!==F.tail.gates[n])
      throw new Error("D fixed 档 origKind 非全 pristine "+band+" "+n+" "+JSON.stringify(okF));
    if(IS_IDIOM(n)){
      if(inflate[n]!==0) throw new Error("D idiom 门出现膨胀 "+band+" "+n+"="+inflate[n]);
      if(postF!==postL) throw new Error("D idiom 门 boot≥2 增量两档不等 "+band+" "+n);
      if(!SKIP.has("ORIG")&&((okL.hooked||0)!==0||(okL.pristine||0)!==L.tail.gates[n]))
        throw new Error("D idiom 门 legacy origKind 出现双包装 "+band+" "+n+" "+JSON.stringify(okL)); }
    else {
      if(inflate[n]!==postF) throw new Error("D 非 idiom 门膨胀≠fixed boot≥2 到站数 "+band+" "+n+" "+inflate[n]+"≠"+postF);
      if(postL!==postF+inflate[n]) throw new Error("D legacy boot≥2 增量≠fixed+膨胀 "+band+" "+n);
      if(!SKIP.has("NEST")){ const nst=(L.tail.nested||{})[n]||0;
        if(nst!==inflate[n]) throw new Error("D legacy nested≠膨胀 "+band+" "+n+" "+nst+"≠"+inflate[n]); }
      const r2=((L.tail.rawDepth||{})[n]||{})[2]||0;
      if(r2!==inflate[n]) throw new Error("D legacy rawDepth 第二层≠膨胀 "+band+" "+n+" "+r2+"≠"+inflate[n]);
      const r1=((L.tail.rawDepth||{})[n]||{})[1]||0;
      if(r1!==L.tail.gates[n]-inflate[n]) throw new Error("D legacy rawDepth 第一层≠单笔笔数 "+band+" "+n);
      if(!SKIP.has("ORIG")){
        if((okL.hooked||0)!==inflate[n]) throw new Error("D legacy origKind.hooked≠膨胀 "+band+" "+n+" "+(okL.hooked||0)+"≠"+inflate[n]);
        if((okL.pristine||0)!==F.tail.gates[n]) throw new Error("D legacy origKind.pristine≠fixed 到站数 "+band+" "+n+" "+(okL.pristine||0)+"≠"+F.tail.gates[n]); } } }
  if(F.tail.boots===1) for(const n of NAMES) if(inflate[n]!==0) throw new Error("D boots=1 带出现膨胀 "+band+" "+n);
  /* X 交叉对读（转写≠第二仪器）：与 p5b167 已发布值逐门对读 */
  const x167={}, pb7=p167.bands[band];
  for(const n of ["g263","g26d","g317","gnmi"]){
    const row={p168Fixed:F.tail.gates[n],p168Legacy:L.tail.gates[n],
      p167Corrected:pb7.corrected?pb7.corrected[n]:null,p167Legacy:pb7.legacy&&pb7.legacy.gates?pb7.legacy.gates[n]:null};
    if(!SKIP.has("X")){
      if(row.p168Fixed!==row.p167Corrected) throw new Error("X fixed.gates."+n+"⇄p5b167 corrected 失配 "+band+" "+row.p168Fixed+"≠"+row.p167Corrected);
      if(row.p168Legacy!==row.p167Legacy) throw new Error("X legacy.gates."+n+"⇄p5b167 legacy.gates 失配 "+band+" "+row.p168Legacy+"≠"+row.p167Legacy); }
    x167[n]=row; }
  const meas={ fixedGates:F.gates, legacyGates:L.gates, fixedByBoot:F.tail.gatesByBoot, legacyByBoot:L.tail.gatesByBoot,
    fixedNested:F.tail.nested, legacyNested:L.tail.nested, fixedDepth:F.depth, legacyDepth:L.depth,
    fixedChain:F.chain, legacyChain:L.chain, fixedRawDepth:F.tail.rawDepth, legacyRawDepth:L.tail.rawDepth,
    fixedOrigKind:F.tail.origKind, legacyOrigKind:L.tail.origKind,
    corrected, inflate };
  PROPOSED[band]=meas;
  if(!DUMPPIN){
    for(const k of PINKEYS) if(PIN[band][k]===UNPIN||PIN[band][k]===undefined) throw new Error("PIN 未填 "+band+"."+k);
    for(const k of PINKEYS){ const v=meas[k];
      if(normH(v)!==normH(PIN[band][k])) throw new Error("PIN 失配 "+band+"."+k+" 实测 "+normH(v)+"≠钉 "+normH(PIN[band][k])); } }
  B[band]={frames:F.tail.frames,boots:F.tail.boots,
    fixed:{gates:F.gates,gatesByBoot:F.tail.gatesByBoot,nested:F.tail.nested,
      installDepth:F.depth,installChain:F.chain,rawDepth:F.tail.rawDepth,origKind:F.tail.origKind},
    legacy:{gates:L.gates,gatesByBoot:L.tail.gatesByBoot,nested:L.tail.nested,
      installDepth:L.depth,installChain:L.chain,rawDepth:L.tail.rawDepth,origKind:L.tail.origKind},
    corrected,inflate,p166Gates:pub.gates,xP5b167:x167,
    vInputs:{evs:F.tail.evs,evsEqual:F.tail.evs===L.tail.evs,perSiteEqual:normH(F.agg)===normH(L.agg),
      d317Equal:normH(F.tail.d317)===normH(L.tail.d317),depCntEqual:normH(F.tail.depCnt)===normH(L.tail.depCnt),
      depMissEqual:normH(F.tail.depMiss)===normH(L.tail.depMiss),depmissRowsEqual:F.missRows===L.missRows,
      eventsSigEqual:F.evSig===L.evSig}};
  MD.push(`| ${band} | ${F.tail.frames} | ${F.tail.boots} | ${NAMES.map(n=>F.tail.gates[n]).join("/")} | ${NAMES.map(n=>L.tail.gates[n]).join("/")} | ${NAMES.map(n=>inflate[n]).join("/")} |`);
}
if(DUMPPIN){ console.log(JSON.stringify(PROPOSED,null,1)); process.exit(0); }
const doc={schema:"dd2-p5b168/v1",generatedBy:"tools/p168_summarize.js",toolSha:sha(__filename),
  instrumentSha:sha(TOOL),staticSha:sha(STATIC),probeToolSha:sha(PROBE_TOOL),
  p5b166Sha:sha(P166),p5b167Sha:sha(P167),idiomRosterSha:sha(path.join(W,"..","idiom","index.js")),
  roster:Object.fromEntries(NAMES.map(n=>[n,{ph:hex5(ROSTER[n].ph),kind:ROSTER[n].idiom?"idiom-entry":"native",routine:ROSTER[n].routine}])),
  note:"fixed＝每 boot 解链到首轮原件再装钩（幂等单层，装后层数≠1 启动即抛）；legacy-doublewrap＝逐字复现 p166 的 base=cpu.compiled[ph] 安装口径。膨胀只发生在非 idiom 入口门×boot≥2。",
  probe:{v2:{style:PR2.style,fileSha:PR2.fileSha,readings:PR2.parsed},v3:{style:PR3.style,fileSha:PR3.fileSha,readings:PR3.parsed}},
  pins:PIN,bands:B};
if(MUT){ fs.writeFileSync(MUT,JSON.stringify(doc,null,1)); console.log("MUT_OUT ok"); process.exit(0); }
fs.writeFileSync(OUT+".json",JSON.stringify(doc,null,1)+"\n");
const hd=["| 带 | 帧 | boots | fixed gates（g245/g263/g26d/g317/g503/g110/g116/gnmi） | legacy gates（同序） | 膨胀量（同序） |",
  "|---|---|---|---|---|---|"];
const ledger=[];
for(const band of Object.keys(B)){ const b=B[band];
  for(const n of NAMES) if(b.inflate[n]!==0) ledger.push(`| ${band} | ${n} | ${hex5(ROSTER[n].ph)} | ${b.legacy.gates[n]} | ${b.corrected[n]} | ${b.inflate[n]} |`); }
const md=["# P5b168 p166 门族跨 boot 同族勘正（schema dd2-p5b168/v1）","",
 "同一份仪器字节跑两档：`fixed`＝每 boot 把表项解链到首轮原件再装钩（幂等恒单层，装完数自己层数≠1 启动即抛）；",
 "`legacy-doublewrap`＝逐字复现 p166 的安装口径 `base=cpu.compiled[ph]`（boot≥2 时 base 就是自家上一轮钩件）。","",
 ...hd,...MD,"",
 "## 勘正账（p166 发布数字里含二次计数的门）",
 "| 带 | 门 | 入口 | p166 发布值 | 校正值 | 膨胀量 |",
 "|---|---|---|---|---|---|",
 ...(ledger.length?ledger:["| （无） | — | — | — | — | — |"]),"",
 "- 逐门结论：膨胀只可能出现在**非 idiom 入口门 × boot≥2**（`installDepth` 证人：boot≥2 时只有非 idiom 门表项还是首轮钩件）。",
 "- p5b167 已结的两个门（g26d/gnmi）本批**独立复现同一校正值**（X 腿＝两件出版物互洽，属转写，不冒充第二台仪器）。",
 "- **不受影响的发布面**：p166 的 V1..V7 判据输入（evs／perSite(n·fr·par·xs)／events 键账／depCnt／depMiss／d317）两档**逐字等**（I 腿），",
 "  因 p166 的依赖判据只看 DEPTH 的 truthy 值，双层包装不改真假 ⇒ **p166 的 V 判据零触动**，本批只动发布数字里的门计数。",
 "- pause/over 两带 boots=1 ⇒ 两档 gates 逐字等（I 腿），p166 这两带的数字**不受影响**。","",
 "## 判据",
 "J4 sha 族（producer/static/tape/p5b166/p5b167）＋带标签＋帧数＋boots⇄resets＋mode 字段（两档各查）＋depmiss 站点白名单＋产物内门名册⇄本件名册；",
 "S1 静态腿：8 门 idiom 成员资格与例程名＝冻结字面名册⇄运行时 idiom 名册⇄仪器 meta 读数，三方逐门核；",
 "L1/L2 复算腿：legacy 档 evs/perSite/events 键账/depCnt/depMiss/d317 与八个门 gates ⇄ p5b166 发布件逐字段等；",
 "C 守恒腿（两档各跑）：逐门 ΣgatesByBoot＝tail.gates ∧ 行数⇄boots ∧ ΣrawDepth＝到站数；",
 "F 结构腿：fixed 档 installChain 恒 1、nested 恒空、rawDepth 只有一层、origKind 全 pristine；装前遗留层数 boot1 全 0、boot≥2 非 idiom 门 1／idiom 门 0；",
 "D 算术腿：boot1 增量两档逐字等；idiom 门两档逐字等且膨胀恒 0（legacy origKind 也全 pristine）；非 idiom 门 膨胀＝legacy−fixed＝fixed 的 boot≥2 到站数＝legacy nested＝legacy rawDepth 第二层＝legacy origKind.hooked，且 pristine＝fixed 到站数；",
 "X 交叉对读：共有门 g263/g26d/g317/gnmi 的 fixed/legacy ⇄ p5b167 已发布 corrected/legacy.gates 逐门等；",
 "I 零触动腿＋PIN 表（"+PINKEYS.length+" 键×"+Object.keys(B).length+" 带，--dump-pin 实测回填）。","",
 "## 只登记不作判据（声明盲区）",
 "depmiss 现场快照（frs/sp/pc/g）只登记不判据；events ctx 的 g 快照＝门计数本身，两档本就不同 ⇒ 不入 I 腿签名；",
 "par 直方只作两档自洽，不对玩法下结论；rawDepth 的 >2 层形态本批未出现（未出现≠不可能）；",
 "S1 只证「这一门在不在 idiom 名册里」，不证 idiom shell 语义的正确性。"];
fs.writeFileSync(OUT+".md",md.join("\n")+"\n");
console.log("SUMMARIZE ok bands="+Object.keys(B).join(","));
