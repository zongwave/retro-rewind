"use strict";
/* P5b55 分析层：dd2-trace/v6 的帧内事件序号线（只读 golden，不经机器运行时）。
 * 动机：P5b53/P5b54 的帧内先后全靠「值能否被写序列解释」间接推断。v6 给 mev/rd/we/rw 每条事件
 *       一个全局单调序号 @n（入桶时刻领取，钩子按真实发生顺序触发），先后从此可比数字，不比位置。
 * 口径要点：行内事件按**键**分组串接（mev|rd|we|rw），所以文件序只在同一键内等于时间序；
 *       跨键的先后必须比序号。自检据此＝全局唯一＋无空洞＋键内严格递增（mev 里 K 与 T 同组）。
 * 判据：
 *   C20 序号线自检＋通道计数钉值  缺序号／重复／键内非递增／空洞＝0；
 *       四路计数对已发表读数 rd=2479／we=879／rw=500／K(d>0)=911／T=1822
 *   C21 派发 rd vs 索引改写 rw     逐条 rd：同帧同槽无写／早于全部／夹中间／晚于全部
 *   C22 派发 rd vs 距离装载 we     同分类（观察量：本帧装载稀少，只给分布）
 *   C23 内核调用 K vs 派发 rd      逐条 K：晚于本帧同槽全部派发＝不变量，早于或夹中间应为 0
 *   C25 派发读数的值口径       rd 的值 == 最近先于它的同帧同槽 rw.post（无先行者＝首笔 pre）
 *   C26 夹中间派发的下一笔     前后都有改写的 rd，紧随其后的改写应为置 bit7 的那一站
 *   C24 内核调用 K vs rw／K vs we  分布观察（索引换人与内核调用的先后）
 *   C24 内核调用 K vs rw／K vs we  分布观察（索引换人与内核调用的先后）
 * 变异开关（序号互换类改动保持全局唯一与无空洞，是单变量次序改动）：
 *   --mv-dropord n 抹掉文件序前 n 条事件的 @n ／ --mv-dupord n 把前 n 条序号改成与前一条同值
 *   --mv-rdlate n  窗口内把 n 条 rd 与本帧最大序号互换（＝把派发挪到帧尾）
 *   --mv-kearly n  窗口内把 n 条 K 与同帧同槽最早那条 rd 互换（＝把内核调用挪到派发之前）
 *   --mv-dropW n   删掉窗口内前 n 条 we
 *   --mv-rdval n   窗口内把 n 条「本帧同槽有改写」的 rd 值改动（＝派发读数不再等于先行改写的 post）
 *   --mv-setval n  窗口内把 n 笔「派发之后的置 bit7 改写」的 post 去掉 bit7
 * 档位：缺省＝band0 已发表分布（输出与 P5b55 归档逐字节相同）；--pin 档读别带的分布；
 *       --observe 档＝首观测（分布只记录不比较，配 --pinout 落盘），不变量在任何档位都判：
 *       序号线自检、C23 早于/夹中间/无对照=0、C25 违例=0。
 *       C26 位侧「下一笔必是 0→1 置位」也不是跨带不变量（带 2 有 3 例下一笔是 ph$08a5a 的 25>00）：
 *       钉档里有 bitOther 字段 ⇒ 位侧按钉值比；缺省档（P5b55 已发表钉值无该字段）保留旧行为＝位侧不符判红。
 *       （C21 的「晚于全部」与 C26 的站点归属是分带观测，不是跨带不变量：带 2/3 各有 3 例派发晚于本帧全部改写。）
 * 用法: node tools/trace6_order.js <v6 golden> [--label 名] [--from 帧] [--pin 档.json]
 *       [--observe [--pinout 档.json]] */
const fs=require("fs");
const argv=process.argv.slice(2), arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const VALOPT=new Set(["--label","--mv-dropord","--mv-dupord","--mv-rdlate","--mv-kearly","--mv-dropW","--mv-rdval","--mv-setval","--from","--pin","--pinout"]);
let file=null; for(let i=0;i<argv.length;i++){ if(argv[i].startsWith("--")){ if(VALOPT.has(argv[i]))i++; continue; } file=argv[i]; break; }
if(!file||!fs.existsSync(file)) throw new Error("用法: trace6_order.js <v6 golden jsonl> [--label 名]");
const LABEL=arg("--label",file);
const mv={dropord:NUM(arg("--mv-dropord","0")),dupord:NUM(arg("--mv-dupord","0")),
  rdlate:NUM(arg("--mv-rdlate","0")),kearly:NUM(arg("--mv-kearly","0")),dropW:NUM(arg("--mv-dropW","0")),
  rdval:NUM(arg("--mv-rdval","0")),setval:NUM(arg("--mv-setval","0"))};
const FROM=NUM(arg("--from","3227"));               // 窗口起点（默认 band0＝play1 f>=3227，口径同 P5b52..P5b55）
/* 钉值档位：缺省＝band0 已发表观测分布；--pin 档＝读别的带的分布；--observe 档＝首观测，
 * 只记录分布不做分布比较（不变量照判），配 --pinout 把本档观测落成 json 供后续批次钉住。 */
const FIRST=argv.includes("--observe");
const PININ=arg("--pin",null), PINOUT=arg("--pinout",null);
const PIN=PININ?JSON.parse(fs.readFileSync(PININ,"utf8"))
  :{label:"band0",from:3227,counts:{rd:2479,we:879,rw:500,kd:911,t:1822},
    c21:{none:2150,before:320,mid:9,after:0},c23:{after:1601,neighbor:22,before:0,mid:0,none:0},
    c26:{mid:9,site:{"ph$0a02a":9}}};
if(PININ&&!FIRST&&PIN.from!==FROM) throw new Error(`钉档口径不符：--pin 记的 from=${PIN.from}，本次 --from=${FROM}`);
let CNT=null, T21=null, T23=null, T26=null;          // 供 --pinout 落盘
const out=(s)=>console.log(s); const FAIL=[], OBS=[];
const KEYF=["mev","rd","we","rw"];
let rows=fs.readFileSync(file,"utf8").trim().split("\n").map(l=>JSON.parse(l));
for(const r of rows) for(const k of KEYF.concat(["rt","dist"]))
  if(r[k]===undefined) throw new Error("不是 dd2-trace/v6 golden：f"+r.f+" 缺键 "+k);
const used={dropord:0,dupord:0,rdlate:0,kearly:0,dropW:0,rdval:0,setval:0};
/* ── 字符串级变异（先于解析，使「缺序号线」「重复序号」能被采集自检看见）── */
if(mv.dropord||mv.dupord){ let last=0;
  for(const r of rows) for(const k of KEYF){ const a=String(r[k]||"").split(";").filter(x=>x); if(!a.length)continue;
    r[k]=a.map(t=>{ const m=/^(.*)@([0-9]+)$/.exec(t); if(!m)return t; const n=+m[2];
      if(mv.dropord&&used.dropord<mv.dropord){ used.dropord++; return m[1]; }
      if(mv.dupord&&used.dupord<mv.dupord&&last){ used.dupord++; return m[1]+"@"+last; }
      last=n; return t; }).join(";"); } }
/* ── 取值类变异（先于解析；只注入判据真正读取的样本域，避免构造性空变异）── */
const fsKeys=new Set(), rdOrdsPre=new Map(), rwOrdsPre=new Map();
if(mv.rdval||mv.setval){
  for(const r of rows){ for(const t of String(r.rw||"").split(";").filter(x=>x)){ const m=/^I([0-6]):(ph\$[0-9a-f]+|na):([0-9a-f]{2})>([0-9a-f]{2})@([0-9]+)$/.exec(t); if(!m) continue;
      const k=r.f+"|"+m[1]; fsKeys.add(k); const a=rwOrdsPre.get(k)||[]; a.push(+m[5]); rwOrdsPre.set(k,a); }
    for(const t of String(r.rd||"").split(";").filter(x=>x)){ const m=/^R([0-6]):([0-9a-f]{2})@([0-9]+)$/.exec(t); if(!m) continue;
      const k=r.f+"|"+m[1]; const a=rdOrdsPre.get(k)||[]; a.push(+m[3]); rdOrdsPre.set(k,a); } } }
if(mv.rdval){ for(const r of rows){ if(r.f<FROM||used.rdval>=mv.rdval) continue;
  const a=String(r.rd||"").split(";").filter(x=>x); if(!a.length) continue;
  r.rd=a.map(t=>{ if(used.rdval>=mv.rdval) return t; const m=/^R([0-6]):([0-9a-f]{2})@([0-9]+)$/.exec(t); if(!m) return t;
      if(!fsKeys.has(r.f+"|"+m[1])) return t; used.rdval++;
      const v=((parseInt(m[2],16)^1)>>>0).toString(16).padStart(2,"0");
      return "R"+m[1]+":"+v+"@"+m[3]; }).join(";");
  if(used.rdval>=mv.rdval) break; } }
if(mv.setval){ const SETS=new Set(["ph$0a02a","ph$081d7","ph$08d99"]);
  for(const r of rows){ if(r.f<FROM||used.setval>=mv.setval) continue;
  const a=String(r.rw||"").split(";").filter(x=>x); if(!a.length) continue;
  r.rw=a.map(t=>{ if(used.setval>=mv.setval) return t;
      const m=/^I([0-6]):(ph\$[0-9a-f]+):([0-9a-f]{2})>([0-9a-f]{2})@([0-9]+)$/.exec(t); if(!m) return t;
      if(!SETS.has(m[2])) return t; if((parseInt(m[3],16)>>7)&1) return t; if(!((parseInt(m[4],16)>>7)&1)) return t;
      // 注入域＝C26 真正读的那笔：本帧同槽里「派发之后紧跟的第一笔改写」，且它下面还有一笔改写（＝夹中间样本）
      const k=r.f+"|"+m[1], o0=+m[5];
      const below=(rwOrdsPre.get(k)||[]).filter(x=>x<o0).sort((x,y)=>x-y).pop();
      if(below===undefined) return t;
      if(!(rdOrdsPre.get(k)||[]).some(o=>o>below&&o<o0)) return t;
      used.setval++;
      const v=((parseInt(m[4],16)&0x7f)>>>0).toString(16).padStart(2,"0");
      return "I"+m[1]+":"+m[2]+":"+m[3]+">"+v+"@"+m[5]; }).join(";");
  if(used.setval>=mv.setval) break; } }
/* ── 解析 ───────────────────────────────────────────────────── */
const RE={rd:/^R([0-6]):([0-9a-f]{2})@([0-9]+)$/, we:/^W([0-6]):(ph\$[0-9a-f]+|na):([0-9a-f]{2})>([0-9a-f]{2})@([0-9]+)$/,
  rw:/^I([0-6]):(ph\$[0-9a-f]+|na):([0-9a-f]{2})>([0-9a-f]{2})@([0-9]+)$/,
  K:/^K([0-6]):([0-9a-f]{4})@([0-9]+)$/, T:/^T([0-6]):([XY][+-]):([0-9a-f]{4}):(-?[0-9]+)@([0-9]+)$/};
const raw={rd:[],we:[],rw:[],K:[],T:[]}; const grp={mev:[],rd:[],we:[],rw:[]};
let noOrd=0, tokTot=0, shapeBad=[];
for(const r of rows) for(const k of KEYF) for(const t of String(r[k]||"").split(";").filter(x=>x)){
  tokTot++;
  let kind=k, m=null;
  if(k==="mev"){ m=RE.K.exec(t); if(m) kind="K"; else { m=RE.T.exec(t); if(m) kind="T"; } }
  else m=RE[k].exec(t);
  if(!m){ if(!/@[0-9]+$/.test(t)) noOrd++; else shapeBad.push(t); continue; }
  grp[k].push(+m[m.length-1]);
  if(kind==="rd") raw.rd.push({kind,f:r.f,slot:+m[1],b:m[2],ord:+m[3]});
  else if(kind==="we") raw.we.push({kind,f:r.f,slot:+m[1],site:m[2],pre:m[3],post:m[4],ord:+m[5]});
  else if(kind==="rw") raw.rw.push({kind,f:r.f,slot:+m[1],site:m[2],pre:m[3],post:m[4],ord:+m[5]});
  else if(kind==="K") raw.K.push({kind,f:r.f,slot:+m[1],thd:m[2],ord:+m[3]});
  else raw.T.push({kind,f:r.f,slot:+m[1],axis:m[2],thd:m[3],d:+m[4],ord:+m[5]}); }
/* 契约守卫：整份事件都没有 @n 序号线＝拿的是 v1..v5 golden，启动即抛（静默降级会让所有计数读成 0 却仍像一次运行）。
 * 只摘掉前几条序号（--mv-dropord）不算整份缺线，那条路归 C20 抓。 */
if(tokTot>0&&noOrd===tokTot) throw new Error("不是 dd2-trace/v6 golden：整份 "+tokTot+" 条事件都没有 @n 序号线");
/* ── 序号互换类变异（单变量：只换位置，不制造重复与空洞）──────── */
const byFrame=new Map(); for(const e of [...raw.rd,...raw.we,...raw.rw,...raw.K,...raw.T]){
  const a=byFrame.get(e.f)||[]; a.push(e); byFrame.set(e.f,a); }
if(mv.rdlate) for(const e of raw.rd){ if(used.rdlate>=mv.rdlate||e.f<FROM)continue;
  const fr=byFrame.get(e.f); const t=fr.reduce((mx,x)=>x.ord>mx.ord?x:mx,fr[0]);
  if(t===e||t.ord<=e.ord) continue; const o=e.ord; e.ord=t.ord; t.ord=o; used.rdlate++; }
if(mv.kearly) for(const e of raw.K){ if(used.kearly<mv.kearly&&false)break; if(used.kearly>=mv.kearly)break;
  const rds=raw.rd.filter(x=>x.f===e.f&&x.slot===e.slot&&x.ord<e.ord); if(!rds.length)continue;
  const t=rds.reduce((mn,x)=>x.ord<mn.ord?x:mn,rds[0]); const o=e.ord; e.ord=t.ord; t.ord=o; used.kearly++; }
let we=raw.we; if(mv.dropW){ let k=0; we=raw.we.filter(e=>{ if(e.f>=FROM&&k<mv.dropW){k++;used.dropW++;return false;} return true; }); }
const rd=raw.rd;

/* ── C20 ────────────────────────────────────────────────────── */
{ let dup=0, notInc=0, hi=0, tot=0; const seen=new Set();
  for(const k of KEYF){ let last=0; for(const n of grp[k]){ tot++;
      if(seen.has(n)) dup++; seen.add(n); if(n<=last) notInc++; last=n; if(n>hi) hi=n; } }
  const hole=hi-seen.size;
  const kd=raw.K.filter(e=>!/00$/.test(e.thd.slice(2))).length;
  const cnt={rd:rd.length,we:we.length,rw:raw.rw.length,kd,t:raw.T.length};
  const PINC=PIN.counts; const bad=[]; CNT=cnt;
  if(noOrd) bad.push(`缺序号线 ${noOrd}`); if(shapeBad.length) bad.push(`形态异常 ${shapeBad.length}（首例 ${shapeBad[0]}）`);
  if(notInc) bad.push(`键内非递增 ${notInc}`); if(dup) bad.push(`重复序号 ${dup}`); if(hole) bad.push(`序号空洞 ${hole}`);
  if(!FIRST) for(const k of Object.keys(PINC)) if(cnt[k]!==PINC[k]) bad.push(`${k}=${cnt[k]}≠已发表 ${PINC[k]}`);
  out(`[${LABEL}] C20 序号线自检 缺序号=${noOrd} 形态异常=${shapeBad.length} 键内非递增=${notInc} 重复=${dup} 空洞=${hole} `+
      `计数 ${[["rd","rd"],["we","we"],["rw","rw"],["kd","K(d>0)"],["t","T"]].map(([k,n])=>FIRST?`${n}=${cnt[k]}`:`${n}=${cnt[k]}(钉 ${PINC[k]})`).join(" ")} 变异消耗=${JSON.stringify(used)}`);
  if(bad.length) FAIL.push(`C20(${bad.join("；")})`); }

function classify(main, others){ if(!others.length) return "none";
  const lo=Math.min(...others.map(e=>e.ord)), hi=Math.max(...others.map(e=>e.ord));
  if(main.ord<lo) return "before"; if(main.ord>hi) return "after"; return "mid"; }
const bucket=new Map(); const addTo=(kind,list)=>{ for(const e of list){ const k=e.f+"|"+e.slot;
  const o=bucket.get(kind+"|"+k)||[]; o.push(e); bucket.set(kind+"|"+k,o); } };
addTo("rw",raw.rw); addTo("we",we); addTo("rd",rd);
const get=(kind,k)=>bucket.get(kind+"|"+k)||[];
function tally(mains,kind){ const t={none:0,before:0,mid:0,after:0};
  for(const m of mains){ const o=kind==="rd"?get("rd",m.f+"|"+m.slot):get(kind,m.f+"|"+m.slot); t[classify(m,o)]++; } return t; }
const j=(t)=>`无对照=${t.none} 早于全部=${t.before} 夹中间=${t.mid} 晚于全部=${t.after}`;
const PIN21=PIN.c21;                                  // 观测分布（分带钉值）；after 带 0/1＝0、带 2/3＝3 ⇒ 分带观测，不是跨带不变量
const PIN23=PIN.c23;                                  // 观测分布；before/mid/none=0 是不变量（内核调用永远晚于同槽派发）
{ const t=tally(rd,"rw"); T21=t;
  const d=FIRST?[]:Object.keys(PIN21).filter(k=>t[k]!==PIN21[k]).map(k=>`${k}:${t[k]}≠${PIN21[k]}`);
  out(`  C21 派发 rd vs 索引改写 rw（逐条 rd，共 ${rd.length}） ${j(t)}（${FIRST?"首观测":"钉 "+JSON.stringify(PIN21)}）失配=${d.length}${d.length?" 明细="+JSON.stringify(d):""}`);
  if(d.length) FAIL.push(`C21(${d.join("；")})`); }   // after 由分带钉值记账：带 0/1 为 0，带 2/3 各 3 例＝观测事实，不是跨带不变量
{ const t=tally(rd,"we"); out(`  C22 派发 rd vs 距离装载 we（逐条 rd） ${j(t)} ［分布观察］`); OBS.push(`C22:${JSON.stringify(t)}`); }
/* C23 逐条 K：同帧同槽有 rd → 分类；同帧无 rd → 查上一帧同槽（长链跨帧界时 RTS 帧归桶把派发留在 f-1、内核落在 f） */
{ const t={after:0,neighbor:0,before:0,mid:0,none:0}; const nbBad=[];
  for(const e of raw.K){ const same=get("rd",e.f+"|"+e.slot);
    if(same.length){ t[classify(e,same)]++; continue; }
    const nb=get("rd",(e.f-1)+"|"+e.slot);
    if(nb.length && Math.max(...nb.map(x=>x.ord))<e.ord) t.neighbor++;
    else { t.none++; nbBad.push(nb.length?`f${e.f}s${e.slot} 邻帧 rd 不早于 K`:`f${e.f}s${e.slot} 无邻帧同槽 rd`); } }
  T23=t;
  const d=FIRST?[]:Object.keys(PIN23).filter(k=>t[k]!==PIN23[k]).map(k=>`${k}:${t[k]}≠${PIN23[k]}`);
  out(`  C23 内核调用 K vs 派发 rd（逐条 K，共 ${raw.K.length}） 晚于本帧同槽全部派发=${t.after} 邻帧对照=${t.neighbor} `+
      `早于全部=${t.before} 夹中间=${t.mid} 无对照=${t.none}（${FIRST?"首观测":"钉 "+JSON.stringify(PIN23)}）失配=${d.length}${d.length?" 明细="+JSON.stringify(d):""}`);
  if(d.length) FAIL.push(`C23(${d.join("；")})`);
  if(nbBad.length) FAIL.push(`C23邻帧腿(${nbBad.slice(0,4).join("，")})`);
  // 首观测档没有分布钉值可比，不变量单独立判；缺省／钉值档的 before/mid/none 已由分布钉值钉住，不重复立判
  if(FIRST&&(t.before||t.mid)) FAIL.push(`C23不变量(内核早于或夹在本帧同槽派发之间 before=${t.before} mid=${t.mid}，应 0/0)`); }
/* C25 派发读数的值口径：rd 的值 == 最近先于它的同帧同槽 rw.post；无先行者时 == 本帧同槽首笔 rw.pre */
{ let chk=0; const bad=[];
  for(const e of rd){ const o=(bucket.get("rw|"+e.f+"|"+e.slot)||[]).slice().sort((a,b)=>a.ord-b.ord);
    if(!o.length) continue; chk++;
    const prev=o.filter(x=>x.ord<e.ord).pop();
    const want=prev?prev.post:o[0].pre;
    if(want!==e.b) bad.push(`f${e.f}s${e.slot} rd=${e.b} 期望 ${want}（先行改写 ${prev?prev.site+"@"+prev.ord:"无"}）`); }
  out(`  C25 派发读数＝派发时刻最近先行改写的 post（无先行者＝首笔 pre） 有对照=${chk}（共 ${rd.length}，无对照=${rd.length-chk}） 违例=${bad.length}${bad.length?" 明细="+JSON.stringify(bad.slice(0,4)):""}`);
  if(bad.length) FAIL.push(`C25(${bad.length})`); }
/* C26 夹中间的 rd（前后都有改写）：紧随其后的那笔改写是否正是置 bit7 的那一站（P5b52 已发表三 pure 置位站） */
{ const SETS=new Set(["ph$0a02a","ph$081d7","ph$08d99"]); const bit=(h)=>(parseInt(h,16)>>7)&1;
  let mid=0; const bySite={}; const bad=[]; let b01=0, bOther=0; const offSite=[];
  for(const e of rd){ const all=(bucket.get("rw|"+e.f+"|"+e.slot)||[]).slice().sort((a,b)=>a.ord-b.ord);
    const nx=all.filter(x=>x.ord>e.ord)[0], pv=all.filter(x=>x.ord<e.ord).pop();
    if(!nx||!pv) continue; mid++; bySite[nx.site]=(bySite[nx.site]||0)+1;
    if(bit(pv.post)===0&&bit(nx.post)===1) b01++; else { bOther++; bad.push(`f${e.f}s${e.slot} ${nx.site} ${pv.post}>${nx.post} 不是 0→1 置位`); }
    if(!SETS.has(nx.site)) offSite.push(`f${e.f}s${e.slot} ${nx.site}:${pv.post}>${nx.post}`); }
  const PIN26=PIN.c26; T26={mid,site:bySite,bit01:b01,bitOther:bOther,outOfSet:offSite.length};
  const d=FIRST?[]:Object.keys(PIN26.site).filter(k=>(bySite[k]||0)!==PIN26.site[k])
    .concat(Object.keys(bySite).filter(k=>!(k in PIN26.site)).map(k=>`${k}:${bySite[k]}≠0`))
    .concat(mid!==PIN26.mid?[`mid:${mid}≠${PIN26.mid}`]:[])
    .concat(PIN26.bitOther!==undefined&&bOther!==PIN26.bitOther?[`bitOther:${bOther}≠${PIN26.bitOther}`]:[]);
  // 缺省／钉值档的标签串与判据号保持 P5b55 已发表形态（该档下 bad 只可能是位侧不符，站点越出另立 C26站点），
  // 这样已归档的 band0 stdout 与 battery_out 仍逐字节可复算；首观测档打准确标签。
  out(`  C26 夹中间的派发：紧随其后的改写站点 夹中间=${mid} 站点分布=${JSON.stringify(bySite)}（${FIRST?"首观测":"钉 "+JSON.stringify(PIN26)}）${FIRST?"位侧不符":"非置位站或位侧不符"}=${bad.length}${bad.length?" 明细="+JSON.stringify(bad.slice(0,4)):""}`);
  // 位侧「0→1 置位」不是跨带不变量：带 2 有 3 例夹中间派发的下一笔是 ph$08a5a 的 25>00（整字节换人），
  // 所以钉档带 bitOther 字段时位侧走钉值比较（C26钉值），不再当不变量；缺省档（P5b55 已发表钉值里
  // 没有 bitOther）保留旧行为＝位侧不符判红，带 0 该值为 0，setval 那条牙不受影响。
  if(bad.length&&!FIRST&&PIN26.bitOther===undefined) FAIL.push(`C26(${bad.length})`);
  // 首观测档：站点越出 P5b52 三站集合＝记录成观察（带 2 见到 ph$08a5a），缺省／钉值档仍按站点钉值判红
  // 站点越出：首观测档记成观察量；缺省／钉值档由上面的站点钉值差异（C26钉值）负责，不重复立判
  if(FIRST){ OBS.push(`C26位侧:${JSON.stringify({bit01:b01,bitOther:bOther})}`);
    if(offSite.length) OBS.push(`C26越出三站集合:${JSON.stringify(offSite.slice(0,6))}`); }
  if(d.length) FAIL.push(`C26钉值(${d.join("；")})`); }
{ const t1=tally(raw.K,"rw"), t2=tally(raw.K,"we");
  out(`  C24a 内核调用 K vs 索引改写 rw（共 ${raw.K.length}） ${j(t1)}`);
  out(`  C24b 内核调用 K vs 距离装载 we（共 ${raw.K.length}） ${j(t2)}`);
  OBS.push(`C24a:${JSON.stringify(t1)}`); OBS.push(`C24b:${JSON.stringify(t2)}`); }

if(PINOUT) fs.writeFileSync(PINOUT, JSON.stringify(
  {label:LABEL, from:FROM, counts:CNT, c21:T21, c23:T23, c26:T26}, null, 1)+"\n");
out(`  结论行：FAIL=${JSON.stringify(FAIL)}`);
if(!FAIL.length) out(`      观察量=${JSON.stringify(OBS)}`);
process.exit(FAIL.length?1:0);
