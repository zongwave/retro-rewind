"use strict";
/* P5b54 分析层：dd2-trace/v5 的 $43,x 写事件通道（只读 golden，不经机器运行时）。
 * 通道口径见 tools/domain_trace.js 的 v5 注与 evidence/p5b54_route_index_writes.md。
 * 本批主题＝给帧末 rt 配独立证人：P5b53 登记过 rt 无证人（电池 stale 是真无牙）。
 * 判据：
 *   C0  采集自检  每行 rt 行长＋I 事件形态合法＋写手反解失败(na)=0（na 查喂进判据的数据）
 *   C9  帧末 rt ⇄ I 闭合  每槽每帧帧末 rt 改变 ⇒ 本帧必有该槽 I 事件，且本帧末笔 I 的 post＝帧末 rt 值
 *       ＝rt 的独立证人：改坏 rt 必须被抓（P5b53 的 stale 无牙在此闭合）
 *   C10 I 链式恒等  同槽相邻写事件 前一笔 post＝后一笔 pre；首笔 pre＝f0 帧末 rt 初值
 *   C11 跨仪器钉值  窗口写手归属对 **P5b52 已发表钉档**（evidence/p5b52_pin_b0_r1.json，运行时读入）：
 *       总线写总笔数 counts.B／名册内 bIn／名册外 bOut／未反解 unresB／名册外站点全表 bOutBy（站点＋写形态＋宿主名逐项）
 *   C12 跨仪器钉值  位侧四形态 set/clr/swap/same 对同一钉档的 Y 层读数 yChg 求和，并用两条派生恒等：
 *       ① B 层 set ＝ Y 层 set 之和（名册外不贡献置位）
 *       ② B 层 clr ＝ Y 层 clr 之和 ＋ bOut（名册外 115 笔全是清除）
 *       ③ B 层(swap＋same) ＝ Y 层 same 之和 ＋ (名册内总线写－Y 执行数)（RMW 一次执行两笔总线写）
 *   C14 逐站因子恒等  名册内每站 B 笔数＝Y 执行数×因子，因子∈{1,2} 且只有 RMW（inc/dec）站取 2
 *   C13 观察  决策现场 rd 读数 vs 同帧同槽「最近一次 I 的 post」
 * 口径自检：钉档的 band／tape／frames／S0 必须与本次运行一致，否则比较无意义，直接抛。
 * 变异开关：--mv-dropI n ／ --mv-flipI n ／ --mv-rtchg n ／ --mv-stale n ／ --mv-prechgI n
 *          ／ --mv-naI n ／ --mv-siteSwap n ／ --mv-dropall
 * 用法: node tools/trace5_check.js tapes/trace_play1_v5.jsonl [--from 3227] [--pin 钉档] [--label 名] */
const fs=require("fs"), path=require("path");
const argv=process.argv.slice(2), arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const VALOPT=new Set(["--from","--label","--pin","--mv-dropI","--mv-flipI","--mv-rtchg","--mv-stale","--mv-prechgI","--mv-naI","--mv-siteSwap"]);
let file=null; for(let i=0;i<argv.length;i++){ if(argv[i].startsWith("--")){ if(VALOPT.has(argv[i]))i++; continue; } file=argv[i]; break; }
if(!file||!fs.existsSync(file)) throw new Error("用法: trace5_check.js <v5 golden jsonl> [--from 3227] [--label 名]");
const LABEL=arg("--label",file), FROM=NUM(arg("--from","3227"));
const mv={dropI:NUM(arg("--mv-dropI","0")),flipI:NUM(arg("--mv-flipI","0")),rtchg:NUM(arg("--mv-rtchg","0")),
  stale:NUM(arg("--mv-stale","0")),prechgI:NUM(arg("--mv-prechgI","0")),naI:NUM(arg("--mv-naI","0")),
  siteSwap:NUM(arg("--mv-siteSwap","0")),dropAll:arg("--mv-dropall",null)!==null};
const I_RE=/^I([0-6]):(ph\$[0-9a-f]+|na):([0-9a-f]{2})>([0-9a-f]{2})$/, rdRE=/^R([0-6]):([0-9a-f]{2})$/;
const hex7=(s)=>[0,1,2,3,4,5,6].map(k=>parseInt(s.substr(k*2,2),16));
const H5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const WS=path.dirname(__dirname), SS=require(path.join(WS,"tools","selector_static.js"));
// 钉档＝运行时读来的已发表工件（不是抄进代码的数字）
const PINFILE=arg("--pin", path.join(WS,"evidence","p5b52_pin_b0_r1.json"));
if(!fs.existsSync(PINFILE)) throw new Error("钉档不存在："+PINFILE);
const PIN=JSON.parse(fs.readFileSync(PINFILE,"utf8"));
if(PIN.band!==0||PIN.tape!=="tape_play1"||PIN.frames!==6000||PIN.S0!==FROM)
  throw new Error(`钉档口径不符（band=${PIN.band} tape=${PIN.tape} frames=${PIN.frames} S0=${PIN.S0}），与本次 --from ${FROM} 不可比`);
const SNAP=require(path.join(WS,"evidence","p5b51_static.json")).writers43;
const ROSTER=new Map(SNAP.map(o=>[H5(o.ph),o]));
const lines=fs.readFileSync(file,"utf8").trim().split("\n");
const rows=lines.map(l=>JSON.parse(l));
const missKey=[]; for(const r of rows) for(const k of ["rt","rd","we","rw","dist"])
  if(r[k]===undefined) missKey.push({f:r.f,why:"缺键 "+k});
if(missKey.length) throw new Error("不是 dd2-trace/v5 golden："+JSON.stringify(missKey.slice(0,3)));
const out=(s)=>console.log(s); const FAIL=[], OBS=[];

/* ── 变异注入 ─────────────────────────────────────────────────── */
let used={dropI:0,flipI:0,prechgI:0,naI:0,siteSwap:0};
const data=rows.map((r,ri)=>{
  let rw=(r.rw||"").split(";").map(x=>I_RE.exec(x)).filter(Boolean)
        .map(x=>({slot:+x[1],site:x[2],pre:x[3],post:x[4]}));
  let rtv=r.rt;
  if(mv.dropAll) rw=[];
  if(mv.dropI&&used.dropI<mv.dropI&&r.f>=FROM){ const n=Math.min(mv.dropI-used.dropI,rw.length); rw.splice(0,n); used.dropI+=n; }
  while(mv.flipI&&used.flipI<mv.flipI&&rw.length){ const e=rw.find(e=>!e.fl); if(!e)break;
    e.post=((parseInt(e.post,16)^0x01)&0xff).toString(16).padStart(2,"0"); e.fl=1; used.flipI++; }
  while(mv.prechgI&&used.prechgI<mv.prechgI&&rw.length){ const e=rw.find(e=>!e.cg); if(!e)break;
    e.pre=((parseInt(e.pre,16)^0x01)&0xff).toString(16).padStart(2,"0"); e.cg=1; used.prechgI++; }
  while(mv.naI&&used.naI<mv.naI&&rw.length){ const e=rw.find(e=>e.site!=="na"&&!e.na); if(!e)break;
    e.site="na"; e.na=1; used.naI++; }
  if(mv.siteSwap&&used.siteSwap<mv.siteSwap&&r.f>=FROM){      // 名册外站冒充名册内置位站 ⇒ 归属与位侧明细都要变
    // 只在窗口内动手：首版与 P5b53 的 dropR 同错（配额在窗口外就消耗完，钉值判据看不见变异）
    let k=0; while(used.siteSwap<mv.siteSwap&&k<rw.length){ const e=rw[k++];
      if(e.site==="na"||e.sw||ROSTER_HAS(e.site))continue;
      e.site="ph$0a02a"; e.sw=1; used.siteSwap++; } }
  if(mv.rtchg&&ri>0&&ri<=mv.rtchg){ const a=hex7(rtv); a[0]=(a[0]^0x02)&0xff; rtv=a.map(v=>v.toString(16).padStart(2,"0")).join(""); }
  if(mv.stale&&ri>0&&ri<mv.stale) rtv=rows[ri-1].rt;
  return {f:r.f,rt:rtv,rtD:hex7(rtv),rw,rd:(r.rd||"").split(";").filter(x=>rdRE.test(x)).map(x=>{const m=rdRE.exec(x);return {slot:+m[1],b:m[2]};})};
});
function ROSTER_HAS(s){ return ROSTER.has(s); }
const eqMap=(got,want,tag,bad)=>{ for(const k of Object.keys(want)) if((got[k]||0)!==want[k]) bad.push(`${tag} ${k}:${got[k]||0}≠${want[k]}`);
  for(const k of Object.keys(got)) if(!(k in want)) bad.push(`${tag} 多 ${k}=${got[k]}`); };

/* ── C0 采集自检 ─────────────────────────────────────────────── */
{ let shapeBad=0, lenBad=0, naTot=0;
  for(const r of rows){ if((r.rt||"").length!==14) lenBad++;
    for(const e of (r.rw||"").split(";").filter(x=>x)) if(!I_RE.test(e)) shapeBad++; }
  for(const r of data) for(const e of r.rw) if(e.site==="na") naTot++;   // na 看 data 视图（P5b53 勘正的沿用）
  out(`[${LABEL}] C0 采集自检 rt 行长异常=${lenBad} I 形态异常=${shapeBad} 写手反解失败(na)=${naTot} 变异消耗=${JSON.stringify(used)}`);
  if(lenBad+shapeBad+naTot) FAIL.push(`C0(${lenBad}/${shapeBad}/${naTot})`); }

/* ── C9 帧末 rt ⇄ I 闭合（rt 的独立证人）─────────────────────── */
{ let chg=0, missEv=0, valDiff=0; const ex=[];
  for(let s=0;s<7;s++){ let prev=data[0].rtD[s];
    for(let i=1;i<data.length;i++){ const v=data[i].rtD[s];
      if(v!==prev){ chg++;
        const evs=data[i].rw.filter(e=>e.slot===s);
        if(!evs.length){ missEv++; if(ex.length<5)ex.push({f:data[i].f,slot:s,why:"帧末 rt 改变无 I 事件",from:prev,to:v}); }
        else { const last=parseInt(evs[evs.length-1].post,16);
          if(last!==v){ valDiff++; if(ex.length<5)ex.push({f:data[i].f,slot:s,why:"末笔 post≠帧末 rt",last,to:v}); } } }
      prev=v; } }
  out(`  C9 帧末 rt 改变=${chg} 缺 I 事件=${missEv} 末笔 post≠帧末 rt=${valDiff}${ex.length?" 首例="+JSON.stringify(ex.slice(0,2)):""}`);
  if(missEv||valDiff) FAIL.push(`C9(miss=${missEv}/val=${valDiff})`); }

/* ── C10 I 链式恒等 ──────────────────────────────────────────── */
{ let evN=0, chainBad=0, initBad=0; const ex=[];
  for(let s=0;s<7;s++){ let prev=null;
    for(const r of data){ for(const e of r.rw){ if(e.slot!==s)continue; evN++;
      const pre=parseInt(e.pre,16), post=parseInt(e.post,16);
      if(prev===null){ if(pre!==data[0].rtD[s]){ initBad++;
          if(ex.length<5)ex.push({f:r.f,slot:s,why:"首笔 pre≠f0 帧末 rt 初值",pre,init:data[0].rtD[s]}); } }
      else if(pre!==prev){ chainBad++; if(ex.length<5)ex.push({f:r.f,slot:s,why:"链断",pre,prev}); }
      prev=post; } } }
  out(`  C10 I 链式恒等 事件=${evN} 链断=${chainBad} 首笔 pre≠f0 帧末 rt 初值=${initBad}${ex.length?" 首例="+JSON.stringify(ex.slice(0,2)):""}`);
  if(chainBad||initBad) FAIL.push(`C10(chain=${chainBad}/init=${initBad})`); }

/* ── C11 写手归属对 P5b52 钉档 ───────────────────────────────── */
const PIN_OUT={}; for(const k of Object.keys(PIN.bOutBy)) PIN_OUT[k.split(" ")[0]]=PIN.bOutBy[k];
let inn=0, outn=0, naN=0; const os={}, is={};
for(const r of data){ if(r.f<FROM)continue; for(const e of r.rw){
  if(e.site==="na"){ naN++; continue; }
  if(ROSTER.has(e.site)){ inn++; is[e.site]=(is[e.site]||0)+1; } else { outn++; os[e.site]=(os[e.site]||0)+1; } } }
{ const bad=[]; const tot=inn+outn+naN;
  if(tot!==PIN.counts.B) bad.push(`总笔数 ${tot}≠counts.B ${PIN.counts.B}`);
  if(inn!==PIN.bIn) bad.push(`名册内 ${inn}≠bIn ${PIN.bIn}`);
  if(outn!==PIN.bOut) bad.push(`名册外 ${outn}≠bOut ${PIN.bOut}`);
  if(naN!==PIN.unresB) bad.push(`未反解 ${naN}≠unresB ${PIN.unresB}`);
  eqMap(os,PIN_OUT,"名册外站点",bad);
  // 站点名与写形态由本仪器自己的表反查，逐项对已发表钉档的键（"ph$x 写形态 宿主名"）
  const nameBad=[]; for(const k of Object.keys(PIN.bOutBy)){
    const mm=/^(ph\$[0-9a-f]+)\s+(.+?)\s+(\S+)$/.exec(k);      // 写形态本身含空格（"sta $45,X"），不能按空格三段切
    if(!mm){ nameBad.push(`钉档键形态解析不出 ${k}`); continue; }
    const [,site,txt,own]=mm;
    const d=SS.dec(parseInt(site.slice(3),16)); const rn=(SS.routineAt(parseInt(site.slice(3),16))||{}).name||null;
    if(!d||d.text.replace(/\s+/g,"").toLowerCase()!==txt.replace(/\s+/g,"").toLowerCase()) nameBad.push(`${site} 形态 ${d&&d.text}≠${txt}`);
    if(String(rn)!==String(own)&&own!=="null"&&rn!==null) nameBad.push(`${site} 宿主 ${rn}≠${own}`); }
  if(nameBad.length) bad.push(`名册外站点名/形态 ${nameBad.length} 项不符：${JSON.stringify(nameBad.slice(0,4))}`);
  out(`  C11 写手归属(窗口 f>=${FROM}，对 P5b52 钉档 ${path.basename(PINFILE)}) 总=${tot}(钉 ${PIN.counts.B}) 名册内=${inn}(钉 ${PIN.bIn}) 名册外=${outn}(钉 ${PIN.bOut}) 未反解=${naN}(钉 ${PIN.unresB}) 名册外站点数=${Object.keys(os).length}(钉 ${Object.keys(PIN_OUT).length}) 失配=${bad.length}${bad.length?" 明细="+JSON.stringify(bad.slice(0,8)):""}`);
  if(bad.length) FAIL.push(`C11(${tot}/${inn}/${outn}/diff=${bad.length})`);
  OBS.push(`C11:out_sites=${Object.keys(os).length}/in_sites=${Object.keys(is).length}`); }

/* ── C12 位侧四形态对 Y 层读数＋三条派生恒等 ─────────────────── */
const Y={set:0,clr:0,same:0,swap:0}; const Y_SET_SITE={};
for(const k of Object.keys(PIN.yChg)){ const [site,tag]=k.split(" "); const v=PIN.yChg[k];
  Y[tag]=(Y[tag]||0)+v; if(tag==="set") Y_SET_SITE[site]=v; }
{ let set=0,clr=0,swap=0,same=0; const ss={};
  for(const r of data){ if(r.f<FROM)continue; for(const e of r.rw){
    const p=parseInt(e.pre,16),q=parseInt(e.post,16),bp=(p>>7)&1,bq=(q>>7)&1;
    if(!bp&&bq){ set++; ss[e.site]=(ss[e.site]||0)+1; }
    else if(bp&&!bq) clr++;
    else if((p&0x7f)!==(q&0x7f)) swap++; else same++; } }
  const bad=[];
  if(set!==Y.set) bad.push(`set ${set}≠Y 层 set 和 ${Y.set}`);
  if(clr!==Y.clr+PIN.bOut) bad.push(`clr ${clr}≠Y 层 clr 和 ${Y.clr}＋bOut ${PIN.bOut}=${Y.clr+PIN.bOut}`);
  const ySum=Object.values(PIN.yBySite).reduce((a,b)=>a+b,0), extra=inn-ySum;
  if(swap+same!==Y.same+extra) bad.push(`swap+same ${swap+same}≠Y 层 same 和 ${Y.same}＋RMW 追加笔 ${extra}`);
  eqMap(ss,Y_SET_SITE,"set 站点",bad);
  out(`  C12 位侧四形态(窗口) set=${set}(Y 层钉 ${Y.set}) clr=${clr}(钉 Y.clr+bOut=${Y.clr+PIN.bOut}) swap=${swap} same=${same}(钉 Y.same+RMW 追加=${Y.same+extra}) set 站点明细=${JSON.stringify(ss)}(钉 ${JSON.stringify(Y_SET_SITE)}) 失配=${bad.length}${bad.length?" 明细="+JSON.stringify(bad.slice(0,6)):""}`);
  if(bad.length) FAIL.push(`C12(${set}/${clr}/${swap}/${same}/diff=${bad.length})`);
  OBS.push(`C12:rmw_extra_writes=${extra}`); }

/* ── C14 逐站因子恒等（名册内）───────────────────────────────── */
{ const bad=[]; let sites=0;
  for(const site of Object.keys(PIN.yBySite)){ const y=PIN.yBySite[site], b=is[site]||0;
    const mn=(ROSTER.get(site)||{}).mn||(SS.dec(parseInt(site.slice(3),16))||{}).mn; sites++;
    const f=y?b/y:0;
    if(!(f===1||f===2)) bad.push(`${site} B=${b} Y=${y} 因子 ${f}`);
    else if(f===2&&!/^(inc|dec)$/.test(mn||"")) bad.push(`${site} 因子 2 但写形态 ${mn} 非 RMW`);
    else if(f===1&&/^(inc|dec)$/.test(mn||"")) bad.push(`${site} RMW 却只有 1 笔总线写（Y=${y} B=${b}）`); }
  // 本仪器看到的名册内站点必须与钉档的 Y 层站点集合一致（不多不少）
  const extraSites=Object.keys(is).filter(s=>!(s in PIN.yBySite)); if(extraSites.length) bad.push(`名册内站点多 ${JSON.stringify(extraSites.slice(0,6))}`);
  out(`  C14 逐站因子恒等(窗口) 钉档 Y 层站点=${sites} 本仪器名册内站点=${Object.keys(is).length} 因子集合违规=${bad.length}${bad.length?" 明细="+JSON.stringify(bad.slice(0,6)):""}`);
  if(bad.length) FAIL.push(`C14(sites=${sites}/diff=${bad.length})`); }

/* ── C13 帧内次序：派发读数必须落在本帧该槽写序列的某个「界」上 ────
 * 对每个 (帧,槽)：取本帧该槽的写序列 [pre>post, ...] 与派发末次读数 v。
 *   界＝首笔的 pre 或任一笔的 post。读数落在界外＝本通道的写序列解释不了这次读数。
 * 另钉一条不变量：读数＝本帧末笔 post 的样本数＝0（＝同帧里派发永远读在本槽最后一次改写之前）。
 * 注意这是「写序列能否解释读数」的判据，不是帧内事件序号的直证：本通道不给事件编号。*/
{ let n=0, hasW=0, off=0, eqLast=0, noWr=0; const ex=[];
  for(const r of data){ const seq=new Map();
    for(const e of r.rw){ const o=seq.get(e.slot)||[]; o.push({pre:parseInt(e.pre,16),post:parseInt(e.post,16)}); seq.set(e.slot,o); }
    const lastRd=new Map(); for(const e of r.rd) lastRd.set(e.slot,parseInt(e.b,16));
    for(const [s,v] of lastRd){ n++; const vals=seq.get(s);
      if(!vals){ noWr++; continue; }              // 本帧没写过＝读的是历史值，不参与界判定
      hasW++;
      const on = v===vals[0].pre || vals.some(x=>x.post===v);
      if(v===vals[vals.length-1].post) eqLast++;
      if(!on){ off++; if(ex.length<5)ex.push({f:r.f,slot:s,rd:v.toString(16),seq:vals.map(x=>x.pre.toString(16)+">"+x.post.toString(16)).join(",")}); } } }
  out(`  C13 帧内次序 派发样本=${n} 本帧无写=${noWr} 同帧有写=${hasW} 读数落在写序列界外=${off} 读数＝本帧末笔post=${eqLast}(钉 0)${ex.length?" 界外首例="+JSON.stringify(ex.slice(0,3)):""}`);
  if(off||eqLast) FAIL.push(`C13(off=${off}/eqLast=${eqLast})`);
  OBS.push(`C13:界内 ${hasW-off}/${hasW}`); }

out(`  结论行：FAIL=${JSON.stringify(FAIL)}`);
if(!FAIL.length) out(`      观察量=${JSON.stringify(OBS)}`);
process.exit(FAIL.length?1:0);
