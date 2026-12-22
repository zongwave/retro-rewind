"use strict";
/* P5b166 汇总（schema dd2-p5b166/v1）：主窗写入口路径动态验证的判据与发布。
 *  J4 来路：producer/static/tape sha⇄盘上件；frames/boots⇄resets；meta.band==tail.band；depmiss 行站点白名单。
 *  V1 clear 块头到达＝写数：gates.g503 == p164 该带 ph$1450d nMain。
 *  V2 表项19 派发＝块外入：d317["19"] == p165 该带 clear outBlock 之和。
 *  V3 余额＝jsr 直入：V1−V2 == p165 该带 clear attr(ph$1409a) 之和。
 *  V4 栈顶归属恒等：perSite["ph$1450d"].fr 格集合逐带钉（over attr=0 时无 ph$1409a 格），fr[ph$14232]=V2、fr[ph$1409a]=V3（仅 attr>0 带）；set 站 fr 格集合逐带钉（pause/over={ph$1fc2c}；bossinj 另含 ph$141b4=1＝jsr $8026→ph$14026 栈顶回落，登记不解释），格值和=该站写数。
 *  V5 最内层在途（全量非抽样）：depCnt["ph$1450d"].g503==V1 ∧ ph$1450d 无 depmiss ∧
 *     depCnt["ph$14164"].g116 == set 写数 − depMiss["ph$14164"]。
 *  V6 链路计数恒等：Σd317==g317 ∧ g245==g263 全带；g26d==g317 仅 pause/over 钉（bossinj 派发器另有入边来源，未取证只登记）。
 *  V7 X 直方⇄p164：每站 events 键重算 X 直方 ⇄ p164 producers 该站 xs 逐格相等。
 *  只登记不作判据：par 直方／gnmi／g110,g116 派发数与块内回跳差额／depmiss 现场快照。
 * 用法：node p166_summarize.js --in /tmp/p163_out --out evidence/p5b166_entry_paths [--bands ..] [--mutate f] */
const fs=require("fs"),path=require("path");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); if(i>=0&&i+1>=argv.length) throw new Error("参数缺值 "+n); return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const IN=arg("--in","/tmp/p163_out"), OUT=arg("--out","evidence/p5b166_entry_paths");
const MUT=arg("--mutate","");
const sha=p=>require("crypto").createHash("sha256").update(fs.readFileSync(p)).digest("hex");
const TOOL=path.join(W,"tools","p166_entry_paths.js"), STATIC=path.join(W,"tools","paramlife_static.js");
const P164=path.join(W,"evidence","p5b164_gate_writers.json"), P165=path.join(W,"evidence","p5b165_gate_upstream.json");
const ALL=[["pause","tapes/tape_pause.json"],["over","tapes/tape_gameover.json"],["bossinj","evidence/p5b113_tape_bossinj_s3.json"]];
const ONLY=arg("--bands","").split(",").filter(Boolean);
const BANDS=ONLY.length?ALL.filter(b=>ONLY.includes(b[0])):ALL;
if(!BANDS.length) throw new Error("--bands 取值都不认识");
const read=fp=>fs.readFileSync(fp,"utf8").trim().split("\n").map(l=>JSON.parse(l));
const p164=JSON.parse(fs.readFileSync(P164,"utf8")), p165=JSON.parse(fs.readFileSync(P165,"utf8"));
if(p165.p5b164Sha!==sha(P164)) throw new Error("J4 p165 自声明的 p5b164Sha ⇄ 盘上 p164 失配");
const KEYRE=/^(ph\$[0-9a-f]+|ram\$[0-9a-f]{4})\|pv=([0-9a-f]{2})→([0-9a-f]{2})\|X=([0-9a-f]{2})\|par=([01])\|fr=(.*)$/;
const sumv=o=>Object.values(o||{}).reduce((a,b)=>a+b,0);
const B={},MD=[];
for(const [band,tapeArg] of BANDS){
  const rows=read(path.join(IN,"p166_"+band+".jsonl"));
  const meta=rows[0], tail=rows.find(r=>r.t==="tail");
  if(meta.t!=="meta"||!tail) throw new Error("J4 "+band+" 缺 meta/tail");
  if(meta.producer!=="tools/p166_entry_paths.js") throw new Error("J4 producer="+meta.producer);
  if(meta.producerSha!==sha(TOOL)) throw new Error("J4 producerSha 失配 "+band);
  if(meta.staticSha!==sha(STATIC)) throw new Error("J4 staticSha 失配 "+band);
  if(meta.tapeSha!==sha(path.join(W,tapeArg))) throw new Error("J4 tapeSha 失配 "+band);
  if(tail.frames!==meta.frames||tail.boots!==meta.resets.length+1) throw new Error("J4 "+band+" 帧/boots 不符");
  if(tail.band!==meta.band) throw new Error("J4 band 标签错位 "+band);
  const missRows=rows.filter(r=>r.t==="depmiss");
  for(const r of missRows) if(r.site!=="ph$14164"&&r.site!=="ph$1450d") throw new Error("J4 depmiss 站点越白名单 "+band+" "+r.site);
  /* 从 events 键独立重算聚合（不信任仪器预聚合） */
  const agg={};
  for(const e of tail.events){
    const m=KEYRE.exec(e.k); if(!m) throw new Error("V0 事件键解析失败 "+band+" "+e.k);
    const [ , st,pv,val,X,par,fr ]=m; // KEYRE 六组：st/pv/val/X/par/fr
    const A=agg[st]||(agg[st]={n:0,fr:{},par:{},xs:{}});
    A.n+=e.n; A.fr[fr]=(A.fr[fr]||0)+e.n; A.par[par]=(A.par[par]||0)+e.n; A.xs[X]=(A.xs[X]||0)+e.n;
  }
  const evSum=Object.values(agg).reduce((a,x)=>a+x.n,0);
  if(evSum!==tail.evs) throw new Error("V0 events 和≠evs "+band+" "+evSum+"≠"+tail.evs);
  for(const st in agg) for(const key of ["n","fr","par"]) for(const kk in (key==="n"?{}:agg[st][key])){}
  /* ⇄ 仪器预聚合自洽 */
  for(const st in agg){ const P=tail.perSite[st];
    if(!P||P.n!==agg[st].n) throw new Error("V0 预聚合 n 失配 "+band+" "+st);
    for(const fr in agg[st].fr) if((P.fr||{})[fr]!==agg[st].fr[fr]) throw new Error("V0 预聚合 fr 失配 "+band+" "+st+" "+fr); }
  const n164={}, x164={};
  for(const pr of p164.bands[band].producers){ n164[pr.station]=pr.nMain; x164[pr.station]=pr.xs; }
  if(tail.evs!==p164.bands[band].writesMain) throw new Error("V0 evs≠p164 writesMain "+band);
  /* V1..V3 */
  const g503=tail.gates.g503, d19=tail.d317["19"]||0;
  const s50d=p165.bands[band].sites["ph$1450d"];
  const ob=sumv(s50d.outBlock), at=sumv(s50d.attr);
  if(g503!==n164["ph$1450d"]) throw new Error("V1 g503≠p164 clear nMain "+band+" "+g503+"≠"+n164["ph$1450d"]);
  if(d19!==ob) throw new Error("V2 d317[19]≠p165 outBlock "+band+" "+d19+"≠"+ob);
  if(g503-d19!==at) throw new Error("V3 余额≠p165 attr "+band+" "+(g503-d19)+"≠"+at);
  /* V4 栈顶恒等 */
  const frC=agg["ph$1450d"].fr, frS=agg["ph$14164"].fr;
  const CLR_CELLS={pause:["ph$1409a","ph$14232"],over:["ph$14232"],bossinj:["ph$1409a","ph$14232"]};
  const keysC=Object.keys(frC).sort().join(",");
  if(keysC!==(CLR_CELLS[band]||[]).join(",")) throw new Error("V4 clear fr 格集合≠逐带钉 "+band+" ["+keysC+"]");
  if(frC["ph$14232"]!==d19) throw new Error("V4 clear fr[ph$14232]≠V2 "+band);
  if(at>0){ if(frC["ph$1409a"]!==at) throw new Error("V4 clear fr[ph$1409a]≠V3 "+band); }
  else if("ph$1409a" in frC) throw new Error("V4 clear attr=0 带出现 ph$1409a 格 "+band);
  const SET_CELLS={pause:["ph$1fc2c"],over:["ph$1fc2c"],bossinj:["ph$141b4","ph$1fc2c"]};
  const ksS=Object.keys(frS).sort();
  const wantS=(SET_CELLS[band]||[]).join(",");
  if(ksS.join(",")!==wantS) throw new Error("V4 set fr 格集合≠逐带钉 "+band+" ["+ksS.join(",")+"]");
  if(Object.values(frS).reduce((a,b)=>a+b,0)!==agg["ph$14164"].n) throw new Error("V4 set fr 格值和≠写数 "+band);
  if(band==="bossinj"&&frS["ph$141b4"]!==1) throw new Error("V4 bossinj set fr[ph$141b4]≠1 got "+frS["ph$141b4"]);
  /* V5 最内层在途 */
  const dm=tail.depMiss||{}, dmS=missRows.length;
  if((dm["ph$1450d"]||0)!==0||missRows.some(r=>r.site==="ph$1450d")) throw new Error("V5 clear 出现 depmiss "+band);
  if((tail.depCnt["ph$1450d"]||{}).g503!==g503) throw new Error("V5 depCnt clear.g503≠V1 "+band);
  const setN=agg["ph$14164"].n, dmSet=dm["ph$14164"]||0;
  if((tail.depCnt["ph$14164"]||{}).g116!==setN-dmSet) throw new Error("V5 depCnt set.g116≠写数−depMiss "+band);
  if(dmSet!==dmS) throw new Error("V5 depMiss 计数≠depmiss 行数 "+band);
  /* V6 链路恒等 */
  if(band!=="bossinj"&&tail.gates.g26d!==tail.gates.g317) throw new Error("V6 g26d≠g317 "+band);
  // bossinj 带 g26d=32252>g317=22146（差 10106）：派发器入边不止 ph$1426d 一路，机制未取证＝只登记。
  if(sumv(tail.d317)!==tail.gates.g317) throw new Error("V6 Σd317≠g317 "+band);
  if(tail.gates.g245!==tail.gates.g263) throw new Error("V6 g245≠g263 "+band);
  /* V7 X 直方 ⇄ p164 逐格 */
  for(const st in agg){ const X1=agg[st].xs, X2=x164[st]||{};
    for(const k in X1) if(X2[k]!==X1[k]) throw new Error("V7 X 直方失配 "+band+" "+st+" x="+k+" "+X1[k]+"≠"+X2[k]);
    for(const k in X2) if(X1[k]!==X2[k]) throw new Error("V7 X 直方失配(反向) "+band+" "+st+" x="+k); }
  B[band]={frames:tail.frames,boots:tail.boots,band:tail.band,tape:tapeArg,tapeSha:meta.tapeSha,
    evs:tail.evs,gates:tail.gates,depCnt:tail.depCnt,depMiss:tail.depMiss,d317:tail.d317,
    perSite:agg,
    reg:{parBySite:Object.fromEntries(Object.entries(agg).map(([s,a])=>[s,a.par])),
      g110:tail.gates.g110,g116:tail.gates.g116,gnmi:tail.gates.gnmi,
      setInsideBlockJumps:setN-((tail.depCnt["ph$14164"]||{}).g116||0)-dmSet}};
  MD.push(`| ${band} | ${tail.frames} | ${tail.boots} | ${tail.evs} | g503=${g503} d317[19]=${d19} 余额=${g503-d19} | set n=${setN} g110=${tail.gates.g110} g116=${tail.gates.g116} depMiss=${dmSet} |`);
}
const doc={schema:"dd2-p5b166/v1",generatedBy:"tools/p166_summarize.js",toolSha:sha(__filename),
  instrumentSha:sha(TOOL),staticSha:sha(STATIC),p5b164Sha:sha(P164),p5b165Sha:sha(P165),bands:B};
if(MUT){ fs.writeFileSync(MUT,JSON.stringify(doc,null,1)); console.log("MUT_OUT ok"); process.exit(0); }
fs.writeFileSync(OUT+".json",JSON.stringify(doc,null,1)+"\n");
const md=["# P5b166 主窗写入口路径动态验证（schema dd2-p5b166/v1）","",
 "| 带 | 帧 | boots | evs | clear：g503＝p164 nMain｜d317[19]＝p165 块外入｜余额＝p165 attr | set：写数｜g110/g116 派发｜depMiss |",
 "|---|---|---|---|---|---|",...MD,"",
 "判据：J4 sha 族＋depmiss 白名单；V1 g503＝p164 clear nMain；V2 d317[19]＝p165 outBlock；V3 余额＝p165 attr；",
 "V4 clear/set fr 格集合逐带钉（clear：over attr=0 无 ph$1409a 格；set：bossinj 另含 ph$141b4=1＝jsr $8026→ph$14026 栈顶回落，登记不解释）；V5 全量最内层在途（clear g503 100%、set g116＝写数−depMiss、clear 零 depmiss）；",
 "V6 Σd317＝g317∧g245＝g263 全带，g26d＝g317 仅 pause/over（bossinj g26d−g317＝10106 未取证只登记）；V7 每站 X 直方⇄p164 逐格。","",
 "只登记不作判据：par 直方、gnmi、g110/g116 派发数（钩＝编译块入口外部派发口径，块内回跳不重触发⇒派发数<写数是本设计预期），depmiss 现场快照。","",
 "depmiss 机理假设（登记为假设不承重）：中断落在块体内指令边界⇒引擎返回宿主循环（外层钩 finally 退栈）⇒RTI 后从落点重新 dispatch。"];
fs.writeFileSync(OUT+".md",md.join("\n")+"\n");
console.log("SUMMARIZE ok bands="+Object.keys(B).join(","));
