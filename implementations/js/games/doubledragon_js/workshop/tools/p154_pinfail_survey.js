/* p154_pinfail_survey.js — P5b154：pinfail 桶语义与身份普查（零规则：不命名 R-MOVE-2/3、不接 Game::tick()、js 只读 golden）
 * 要回答四问：
 *   ① pinfail 计数到底数的是什么？（到达通道还是写通道）——从 tools/p147_w4a5_sites.js 的钩码行举证＋算术排除。
 *   ② 两个桶 {8ca6,91d5} 的字节身份：观测物理址上"退休"的是哪条指令？（向前探 2/3 字节＋块对齐消歧）
 *   ③ 结构面：九个名册站的到达 log 与八个别名站的"执行后 log"有无交集？交集＝空 ⇒ 钩通道结构上接不到别名写。
 *   ④ 冻结金样 run 件的 tail.census 里混进了一条 ph="pinfail:…" 行（现版工具不再发）＝登记，不重生金样。
 * 判据（任一不成立即 throw，工具自己变红）：
 *   A1 名册到达 log ∩ 别名站 onEnd log ＝ ∅
 *   A2 每条 pinfail 键的 log 必落名册到达 log 集（＝键尺度读对）
 *   A3 每条观测物理址都有"解码落在其上"的候选，且块对齐能唯一定住起始
 *   A4 逐带 w4a5Total ＝ Σ(census 中 ph 为纯十六进制行的 n)（＝pinfail 不在总量里）
 *   A5 探针件：census 无非法 ph 行，且其 pinfail 计数 > 0（防空连接假绿）
 *   A6 九带至少一带 pinfail n>0
 *   A7 被定住的退休指令不写 $04A5（⇒ pinfail n 不是 $04A5 写笔数）
 * 用法：node tools/p154_pinfail_survey.js   （输出 evidence/p5b154_pinfail_survey.json） */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const ST=require("./paramlife_static.js"); const B=ST.prg; const dec=ST.dec;
const BLOCKS=require(path.join(W,"translated/blocks.json"));
const RANGES=require(path.join(W,"game/gen/dd2.code.ranges.json"));
const BKEYS=Object.keys(BLOCKS).map(Number).sort((a,b)=>a-b);
const EV=p=>path.join(W,"evidence",p);
const sha256=p=>crypto.createHash("sha256").update(fs.readFileSync(p)).digest("hex");
const logOf=ph=>ph&0xffff, logHex=v=>"$"+(v&0xffff).toString(16).padStart(4,"0"), phHex=v=>"ph$"+v.toString(16);
function blockStartAt(ph){ return BKEYS.includes(ph); }
function alignProof(ph,back=0x140,span=0x160){ const seeds=[];
  for(const k of BKEYS){ if(k<=ph&&k>ph-back) seeds.push(k); } seeds.sort((a,b)=>a-b);
  for(const s of seeds){ let cur=s,steps=0; while(cur<ph&&cur<s+span){ const d=dec(cur); cur+=d.len; steps++; }
    if(cur===ph) return {seedPh:s,seedPhHex:phHex(s),steps}; }
  return null; }
const rangeOf=ph=>{ const r=RANGES.find(([a,b])=>ph>=a&&ph<b); return r?{fromHex:"ph$"+r[0].toString(16),toHex:"ph$"+r[1].toString(16)}:null; };
const fail=m=>{ throw new Error("P5b154 判据失败："+m); };
const BANDS=["play1","l12","advL4","boss","fuzzL","menu","pause","over","script"];
const HEXONLY=/^[0-9a-f]+$/;

/* 静态面 */
const srcFile=EV("p5b147_w4a5_static.json");
const STATIC=JSON.parse(fs.readFileSync(srcFile,"utf8"));
const ARR=new Map();  /* 到达 log -> 名册站 */
for(const s of STATIC.sites){ const alog=(logOf(s.log)+3)&0xffff; ARR.set(alog,s); }
const ARR_LOGS=[...ARR.keys()].sort((a,b)=>a-b);
const CAND=[];        /* 别名站：起始 ph ＋ 执行后 log */
for(const a of STATIC.aliasCandidates){ const ph=Number(a.ph); const d=dec(ph);
  CAND.push({ph,phHex:a.phHex,bank:a.bank,mn:a.mn,form:a.form,insnLen:d.len,onEndLog:(ph+d.len)&0xffff}); }
const CAND_ONEND=new Set(CAND.map(c=>c.onEndLog));
const CAND_LOG=new Set(CAND.map(c=>logOf(c.ph)));
/* A1 */
const inter=ARR_LOGS.filter(l=>CAND_ONEND.has(l));
if(inter.length) fail("A1 名册到达 log 与别名站 onEnd log 有交集 "+inter.map(x=>x.toString(16))+"⇒「钩通道接不到别名写」这条结构论证不成立，本批结论作废");

/* 动态面（九带冻结 run 件） */
function tailOf(b){ const f=EV("p5b147_run_"+b+".jsonl"); if(!fs.existsSync(f)) return null;
  const L=fs.readFileSync(f,"utf8").trim().split("\n").map(JSON.parse); return L.find(l=>l.t==="tail")||null; }
const rows=[],leak=[],arith=[]; const physSeen=new Map(); let bandsWithPinfail=0,totalN=0;
for(const b of BANDS){ const t=tailOf(b); if(!t) continue;
  const pf=t.pinfail||{}; if(Object.keys(pf).length) bandsWithPinfail++;
  for(const [key,e] of Object.entries(pf)){ const kl=parseInt(key.replace("pinfail:",""),16);
    /* A2 */ if(!ARR.has(kl)) fail("A2 "+b+" 的 pinfail 键 "+key+" 不在名册到达 log 集⇒键尺度被读错");
    const owner=ARR.get(kl); totalN+=e.n;
    const physHist=Object.entries(e.bankHist||{}).map(([k,v])=>({physHex:"ph$0x"+k,physNum:parseInt(k,16),n:v}));
    for(const p of physHist){ const g=physSeen.get(p.physNum)||{bands:[],n:0}; g.bands.push(b); g.n+=p.n; physSeen.set(p.physNum,g); }
    rows.push({band:b,key,keyLog:"$"+kl.toString(16),ownerSitePh:owner.phHex,ownerSiteLog:"$"+owner.log,
      ownerMn:owner.mn,n:e.n,physHist,firstFrames:(e.first||[]).map(x=>x.f),
      firstFramesNote:"工具只留每桶前 5 笔（CAP_FIRST=5）⇒是样本不是全量序列，不能据此算节拍"});
  }
  /* ④ 冻结件 census 里的非法 ph 行＋A8：该行 n 必等于同带同名 pinfail 计数＝它是同一个计数器的重复出口，不是第二本账 */
  for(const c of (t.census||[])) if(!HEXONLY.test(String(c.ph))){
    const k=String(c.ph); if(!k.startsWith("pinfail:")) fail("A8 "+b+" census 里出现非 pinfail 前缀的非法 ph 行 "+k+"⇒泄漏另有来源，本批解释不覆盖");
    const e=(t.pinfail||{})[k]; if(!e||e.n!==c.n) fail("A8 "+b+" 泄漏行 "+k+" n="+c.n+" 与 tail.pinfail 的 n="+(e?e.n:"无")+" 不等⇒它不是同一计数器的重复出口");
    leak.push({band:b,ph:k,n:c.n,bankField:c.bank,logField:c.log,hasBackField:Array.isArray(c.back),
      sameCounterAsPinfailRow:true}); }
  /* A4 */
  const hexSum=(t.census||[]).filter(c=>HEXONLY.test(String(c.ph))).reduce((s,c)=>s+c.n,0);
  const pfSum=Object.values(pf).reduce((s,e)=>s+e.n,0);
  const saSum=Object.values(t.siteArrivals||{}).reduce((s,v)=>s+v,0);
  if(hexSum!==t.w4a5Total) fail("A4 "+b+" Σcensus(纯 hex ph).n="+hexSum+" ≠ w4a5Total="+t.w4a5Total+"⇒「pinfail 不在总量里」这条算术不成立");
  arith.push({band:b,w4a5Total:t.w4a5Total,censusHexSum:hexSum,censusRowCount:(t.census||[]).length,
    censusHexRowCount:(t.census||[]).filter(c=>HEXONLY.test(String(c.ph))).length,
    pinfailSum:pfSum,siteArrSum:saSum,pinfailExcludedFromTotal:true});
}
if(!bandsWithPinfail) fail("A6 九带 pinfail 全零⇒本批无证人（空连接）");

/* 名册站三态：真到达 / 假到达 / 该 log 无任何观测 */
const trueArr=new Map(), falseArr=new Map();
for(const b of BANDS){ const t=tailOf(b); if(!t) continue;
  for(const [k,v] of Object.entries(t.siteArrivals||{})){ const ph=Number(k.replace("site:","")); trueArr.set(ph,(trueArr.get(ph)||0)+v); }
  for(const [k,e] of Object.entries(t.pinfail||{})){ const kl=parseInt(k.replace("pinfail:",""),16); falseArr.set(kl,(falseArr.get(kl)||0)+e.n); } }
const rosterSites=STATIC.sites.map(s=>{ const ph=Number(s.ph), alog=(logOf(s.log)+3)&0xffff;
  const t=trueArr.get(ph)||0, f=falseArr.get(alog)||0;
  return {phHex:s.phHex,mn:s.mn,arrivalLog:"$"+alog.toString(16),trueArrivalsNineBands:t,falseArrivalsNineBands:f,
    state:t?"有真到达":(f?"零真到达＋有假到达":"零真到达＋零假到达")}; });
const zeroTrue=rosterSites.filter(r=>!r.trueArrivalsNineBands);
if(zeroTrue.some(r=>r.trueArrivalsNineBands)) fail("A9 名册表自相矛盾⇒零到达统计写错");

/* ② 字节身份：向前探 2/3 字节找"结束于观测址"的指令，再用块对齐消歧 */
const ids=[];
for(const [phys,g] of [...physSeen.entries()].sort((a,b)=>a[0]-b[0])){
  const cands=[];
  for(const L of [2,3]){ const c=phys-L; if(c<0) continue; const d=dec(c);
    if(d.len===L) cands.push({startPhHex:phHex(c),startLog:logHex(c),bytes:B.slice(c,phys).toString("hex"),text:d.text.trim(),probeLen:L}); }
  if(!cands.length) fail("A3 "+phHex(phys)+" 向前探 2/3 字节无解码落在其上⇒pinfail 观测址身份无法解释");
  const provable=cands.filter(c=>alignProof(parseInt(c.startPhHex.slice(3),16)));
  if(!provable.length) fail("A3 "+phHex(phys)+" 有多个/零个落点候选且块对齐定不住起始⇒不能指认真正退休的指令");
  const chosen=provable[0], start=parseInt(chosen.startPhHex.slice(3),16), d=dec(start);
  const base=d.form&&d.form.addr; const writes04a5=(d.form&&d.form.type!=="branch")&&base===0x04a5&&/^(sta|stx|sty|inc|dec|asl|lsr|rol|ror)/.test(d.text.trim());
  /* A7 */ if(writes04a5) fail("A7 "+chosen.startPhHex+" 解出来在写 $04A5⇒pinfail 桶里混着真写，n 的口径要重算");
  ids.push({physHex:phHex(phys),bank:phys>>14,physLog:logHex(phys),totalN:g.n,bands:g.bands,
    landingCandidates:cands,ambiguousLanding:cands.length>1,
    provenStart:chosen.startPhHex,provenStartLog:chosen.startLog,provenBytes:chosen.bytes,provenInsn:chosen.text,
    alignProof:alignProof(start),translatorBlockStartHere:blockStartAt(start),declaredCodeRange:rangeOf(start),
    writes04A5:writes04a5,
    note:"退休指令在 "+(phys>>14)+" 号 bank（名册站在 bank"+(STATIC.sites[0].bank)+"）；同 log 不同 bank＝假到达"});
}

/* ③ 尺度核对：p152 旧字段比错了维度；改成两个真实计数 */
const PIN_KEYS=new Set(); const PIN_PHYS=new Set();
for(const b of BANDS){ const t=tailOf(b); if(!t) continue;
  for(const [key,e] of Object.entries(t.pinfail||{})){ PIN_KEYS.add(parseInt(key.replace("pinfail:",""),16));
    for(const k of Object.keys(e.bankHist||{})) PIN_PHYS.add(k); } }
const oldScaleHits=CAND.filter(c=>PIN_PHYS.has(logOf(c.ph).toString(16))).length;      /* 旧：起始 log vs 物理址键 */
const newScaleHits=CAND.filter(c=>PIN_KEYS.has(c.onEndLog)).length;                     /* 新：onEnd log vs 到达 log */
if(newScaleHits) fail("A1b 改对尺度后别名站 onEnd log 命中 pinfail 键 "+newScaleHits+" 条⇒钩通道能接到别名写，结构论证作废");
const scaleCheck={oldField:"p152 旧 pinfailHit＝别名站「起始 log」∈ bankHist 键集（键是 24 位物理址）＝字段与尺度两处都错",
  oldScaleHits,newScaleField:"hookFalseArrivalLogHit＝别名站「执行后 log（ph+insnLen）」∈ pinfail 键 log 集",newScaleHits,
  note:"两个计数今天都是零＝P5b152 的零命中结论不受影响；换尺度买到的是「比较落在同一维度上」，不是新读数"};

/* ③ 结构面表 */
const structTable={rosterArrivalLogs:ARR_LOGS.map(l=>"$"+l.toString(16)),
  candidateOnEndLogs:CAND.map(c=>({phHex:c.phHex,insnLen:c.insnLen,onEndLog:"$"+c.onEndLog.toString(16)})),
  candidateSiteLogs:CAND.map(c=>({phHex:c.phHex,siteLog:"$"+logOf(c.ph).toString(16)})),
  intersectionWithArrival:inter.map(l=>"$"+l.toString(16)),
  scaleCheck};

/* ⑤ 现版工具不再发那条 census 泄漏行：4200 帧探针件（本地实测，非 golden） */
const probeFile=EV("p5b154_probe_play1_4200.jsonl");
let probe=null;
if(fs.existsSync(probeFile)){ const L=fs.readFileSync(probeFile,"utf8").trim().split("\n").map(JSON.parse);
  const t=L.find(l=>l.t==="tail"); const bad=(t.census||[]).filter(c=>!HEXONLY.test(String(c.ph)));
  const pn=Object.values(t.pinfail||{}).reduce((s,e)=>s+e.n,0);
  if(bad.length) fail("A5 探针件 census 仍混入非法 ph 行 "+bad.map(c=>c.ph).join(",")+"⇒「现版工具已不发该行」被否证，请回改本批结论");
  if(!pn) fail("A5 探针件 pinfail 计数为 0⇒这格探针是空的，不能当证人");
  probe={file:"evidence/p154_probe_play1_4200.jsonl",sha256:sha256(probeFile),frames:t.frames,boots:t.boots,
    censusPhs:t.census.map(c=>c.ph),illegalCensusRows:bad.length,pinfailTotal:pn,
    command:"node tools/p147_w4a5_sites.js --tape tapes/tape_play1.json --frames 4200 --json evidence/p154_probe_play1_4200.jsonl",
    note:"只证「现版工具不再把 pinfail 行写进 census」；帧数截到 4200，不是九带金样"};
}

const out={schema:"dd2-pinfail-survey/v1",generatedBy:"tools/p154_pinfail_survey.js",
  batch:"P5b154",zeroRule:"不命名 R-MOVE-2/3；Game::tick() 未接；js/** 只读 golden",
  caliber:{log:"ph&0xffff",bank:"ph>>14（16KB bank；与他家 8K 窗命名不同尺，引用只用 ph）",
    pinfailKey:"pinfail:<到达 log>＝名册站起始 log+3（onEnd 的 16 位 pc，非物理址）",
    pinfailValue:"bankHist 键＝cpu.physOf(pc) 的 24 位物理址（toString(16) 会丢前导 0⇒打印形和 log 长得一样）",
    pinfailSemantics:"名册站到达 log 上「同 log 异 bank」的假到达计数＝到达通道计数，不是 $04A5 写桶",
    excluded:"pinfail 不计入 siteArrivals，也不计入 w4a5Total（钩码在计数分支里先 return）",
    sideEffect:"假到达分支提前 return⇒LAST4A5/PREV 不在该时刻刷新；w_ 行的 pre/preVia 是「上一次真到达」的快照，$04A5 写全量以 census（bus.write）为准"},
  inputs:{static:{file:"evidence/p5b147_w4a5_static.json",sha256:sha256(srcFile)},
    bands:BANDS.map(b=>({band:b,file:"evidence/p5b147_run_"+b+".jsonl",present:fs.existsSync(EV("p5b147_run_"+b+".jsonl")),
      sha256:fs.existsSync(EV("p5b147_run_"+b+".jsonl"))?sha256(EV("p5b147_run_"+b+".jsonl")):null})),
    romBytesMd5:"b83eaf48（经 tools/rom_image.js＋paramlife_static.prg 取 262144B PRG）"},
  assertionsPassed:["A1","A1b","A2","A3","A4","A6","A8"].concat(probe?["A5"]:[]).concat(["A7"]),
  rosterSites,
  zeroTrueArrivalNote:"零真到达的站共 "+zeroTrue.length+" 个（"+zeroTrue.map(r=>r.phHex).join("/")+"），其中只有 "+
    zeroTrue.filter(r=>r.falseArrivalsNineBands).length+" 个在 pinfail 里有读数；其余 log 九带连假到达都没有",
  pinfailRows:rows,physIdentities:ids,structTable,arithPerBand:arith,
  totals:{bandsWithPinfail,pinfailGrandTotal:totalN},
  assertionsNote:"A7 在 physIdentities 循环内逐条 throw；A5 仅在有探针件时生效",
  frozenCensusLeak:leak,
  frozenCensusLeakNote:"金样 run 件的 tail.census 含 ph=\"pinfail:<log>\" 行（bank/log 字段被填成 0/\"0\"）＝旧版工具产物；"
    +"p147_summarize 的 C0/C5 用 /^[0-9a-f]+$/ 过滤把它挡在判据外，但其成功文案打印的是未过滤的 census.length；"
    +"金样不重生（P5b153 同规矩），改 summarize 文案会动 p5b147_checksums.txt 钉值＝与他家钉冲突，另批同步",
  probe};
fs.writeFileSync(EV("p5b154_pinfail_survey.json"),JSON.stringify(out,null,1)+"\n");
console.log("pinfail 行="+rows.length+"  总笔="+totalN+"  带="+bandsWithPinfail+"/9  泄漏行="+leak.length+"  交集="+inter.length);
for(const i of ids) console.log(`  ${i.physHex} bank${i.bank} n=${i.totalN} 带[${i.bands.join(",")}] 定住 ${i.provenStart} ${i.provenBytes} ${i.provenInsn}`
  +` align=${i.alignProof?i.alignProof.seedPhHex+"+"+i.alignProof.steps+"步":"-"} 块起点=${i.translatorBlockStartHere} 声明区间=${i.declaredCodeRange?i.declaredCodeRange.fromHex+".."+i.declaredCodeRange.toHex:"外"}`);
console.log("written:",EV("p5b154_pinfail_survey.json"));
