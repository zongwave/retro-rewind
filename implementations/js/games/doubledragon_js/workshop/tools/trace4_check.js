"use strict";
/* P5b53 分析层：dd2-trace/v4 两条新通道的可证伪判据（只读 golden，不经机器运行时）。
 * 通道口径见 tools/domain_trace.js 的 v4 注与 evidence/p5b53_trace_v4_channels.md。
 * 判据：
 *   C0 采集自检  每行三键齐全＋事件形态合法（查原始行）＋写手反解失败(na)=0（查喂进判据的数据）
 *   C1 写手名册恒等  逐站写次数与 P5b8 已发表名册逐站相等（全带 6000 帧，879 笔/19 站），名册外=0
 *   C2 派发钉值  窗口内 rd 总数与槽位侧 bit7 分布＝P5b52 已发表读数（另一台采集器的同址读数）
 *   C3 帧末⇄事件闭合  每槽每帧帧末 dist 改变 ⇒ 本帧必有该槽 W 事件，且本帧末笔 W 的 post＝帧末值
 *   C4 观察  写事件笔数 vs 帧末改变数（＝「帧末通道数不出装载次数」的量化）
 *   C5 观察  同帧同槽「最后一次派发读数 vs 帧末 rt」不等率（＝帧末 rt 不能当决策现场的量化）
 *   C6 观察  值域与装载站的 post 谱
 * 变异开关（喂坏数据看判据是否变红，供证据电池用）：
 *   --mv-dropR n 丢窗口内前 n 条 rd（只丢 f>=FROM 的行，否则 C2 的钉值看不见）／ --mv-dropW n 丢前 n 条 W ／ --mv-flipW n 把前 n 笔 W 的 post 高位置 1
 *   --mv-dropC n 把前 n 行的 W 事件清空 ／ --mv-na n 把前 n 笔 W 的写手改成 na
 *   --mv-prechg n 把前 n 笔 W 的 pre 改 1 位（计数不变⇒只有链式恒等会红）
 *   --mv-distflip n 把第 1..n 行槽 0 的帧末 dist 翻 1 位（⇒帧末⇄事件闭合会红）
 *   --mv-stale n 把前 n 行的 rt 改成上一行的值 ／ --mv-dropall 清空三通道
 * 用法: node tools/trace4_check.js tapes/trace_play1_v4.jsonl [--from 3227] [--label 名] */
const fs=require("fs");
const argv=process.argv.slice(2), arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const VALOPT=new Set(["--from","--label","--mv-dropR","--mv-dropW","--mv-flipW","--mv-dropC","--mv-na","--mv-stale","--mv-prechg","--mv-distflip"]);
let file=null; for(let i=0;i<argv.length;i++){ if(argv[i].startsWith("--")){ if(VALOPT.has(argv[i]))i++; continue; } file=argv[i]; break; }
if(!file||!fs.existsSync(file)) throw new Error("用法: trace4_check.js <v4 golden jsonl> [--from 3227] [--label 名]");
const LABEL=arg("--label",file), FROM=NUM(arg("--from","3227"));
const mv={dropR:NUM(arg("--mv-dropR","0")),dropW:NUM(arg("--mv-dropW","0")),flipW:NUM(arg("--mv-flipW","0")),
  dropC:NUM(arg("--mv-dropC","0")),na:NUM(arg("--mv-na","0")),stale:NUM(arg("--mv-stale","0")),
  prechg:NUM(arg("--mv-prechg","0")),distflip:NUM(arg("--mv-distflip","0")),
  dropAll:arg("--mv-dropall",null)!==null};
const rdRE=/^R([0-6]):([0-9a-f]{2})$/, weRE=/^W([0-6]):(ph\$[0-9a-f]+|na):([0-9a-f]{2})>([0-9a-f]{2})$/;
const hex7=(s)=>[0,1,2,3,4,5,6].map(k=>parseInt(s.substr(k*2,2),16));
const lines=fs.readFileSync(file,"utf8").trim().split("\n");
if(!lines.length) throw new Error("空输入");
const rows=lines.map(l=>JSON.parse(l));
const missKey=[]; for(const r of rows) for(const k of ["rt","rd","we","dist"])
  if(r[k]===undefined) missKey.push({f:r.f,why:"缺键 "+k});
if(missKey.length) throw new Error("不是 dd2-trace/v4 golden："+JSON.stringify(missKey.slice(0,3)));
const out=(s)=>console.log(s); const FAIL=[], OBS=[];

/* ── 变异注入（只动喂进判据的内存数据，不改文件）────────────────────── */
let used={dropR:0,dropW:0,flipW:0,na:0,prechg:0};
const data=rows.map((r,ri)=>{
  let rd=(r.rd||"").split(";").filter(x=>rdRE.test(x)).map(x=>{const mm=rdRE.exec(x);return {slot:+mm[1],b:mm[2]};});
  let we=(r.we||"").split(";").map(x=>weRE.exec(x)).filter(Boolean)
        .map(x=>({slot:+x[1],site:x[2],pre:x[3],post:x[4]}));
  let rtv=r.rt;
  if(mv.dropAll){ rd=[]; we=[]; }
  if(mv.dropR&&used.dropR<mv.dropR&&r.f>=FROM){ const n=Math.min(mv.dropR-used.dropR,rd.length); rd.splice(0,n); used.dropR+=n; }
  while(mv.dropW&&used.dropW<mv.dropW&&we.length){ we.shift(); used.dropW++; }
  if(mv.dropC&&ri<mv.dropC) we=[];
  while(mv.flipW&&used.flipW<mv.flipW&&we.length){ const e=we.find(e=>!e.flipped); if(!e)break;
    e.post=((parseInt(e.post,16)|0x80)&0xff).toString(16).padStart(2,"0"); e.flipped=1; used.flipW++; }
  while(mv.na&&used.na<mv.na&&we.length){ const e=we.find(e=>e.site!=="na"&&!e.naed); if(!e)break;
    e.site="na"; e.naed=1; used.na++; }
  while(mv.prechg&&used.prechg<mv.prechg&&we.length){ const e=we.find(e=>!e.chg); if(!e)break;
    e.pre=((parseInt(e.pre,16)^0x01)&0xff).toString(16).padStart(2,"0"); e.chg=1; used.prechg++; }
  let dist=hex7(r.dist);
  if(mv.distflip&&ri>0&&ri<=mv.distflip) dist[0]=(dist[0]^0x02)&0xff;
  if(mv.stale&&ri>0&&ri<mv.stale) rtv=rows[ri-1].rt;
  return {f:r.f,rt:rtv,rtD:hex7(rtv),rd,we,dist};
});

/* ── C0 采集自检 ─────────────────────────────────────────────── */
{ let shapeBad=0, lenBad=0, naTot=0;
  for(const r of rows){ if((r.rt||"").length!==14) lenBad++;
    for(const e of (r.rd||"").split(";").filter(x=>x)) if(!rdRE.test(e)) shapeBad++;
    for(const e of (r.we||"").split(";").filter(x=>x)) if(!weRE.test(e)) shapeBad++; }
  for(const r of data) for(const e of r.we) if(e.site==="na") naTot++;   // na 看 data 视图：看原始 lines 则变异不可见（P5b53 电池 BAD 之一）
  out(`  C0 采集自检 rt 行长异常=${lenBad} 事件形态异常=${shapeBad} 写手反解失败(na)=${naTot}`);
  if(lenBad+shapeBad+naTot) FAIL.push(`C0(${lenBad}/${shapeBad}/${naTot})`); }

/* ── C1 写手名册恒等（P5b8 evidence/p5b8_motion_param_lifetime.md §2，全带 6000 帧）── */
const P5B8={ "ph$081ce":724,"ph$08204":69,"ph$08c94":13,"ph$08674":12,"ph$0826e":10,
  "ph$1fd7b":7,"ph$08774":7,"ph$08749":6,"ph$08d9d":5,"ph$087ce":4,"ph$08e5a":4,
  "ph$086e0":3,"ph$08726":3,"ph$08703":3,"ph$086bb":3,"ph$08812":3,
  "ph$083b9":1,"ph$083db":1,"ph$09250":1 };
const P5B8_SLOT={0:232,2:368,3:275,1:1,4:1,5:1,6:1};
{ const by={}, bySlot={}; let tot=0, unknown=0;
  for(const r of data) for(const e of r.we){ if(e.site==="na")continue;
    by[e.site]=(by[e.site]||0)+1; bySlot[e.slot]=(bySlot[e.slot]||0)+1; tot++;
    if(!(e.site in P5B8)) unknown++; }
  const diffs=[]; for(const k of Object.keys(P5B8)) if((by[k]||0)!==P5B8[k]) diffs.push(`${k}:${by[k]||0}≠${P5B8[k]}`);
  for(const k of Object.keys(by)) if(!(k in P5B8)) diffs.push(`名册外 ${k}=${by[k]}`);
  const slotDiff=[]; for(const s of Object.keys(P5B8_SLOT)) if((bySlot[s]||0)!==P5B8_SLOT[s]) slotDiff.push(`槽${s}:${bySlot[s]||0}≠${P5B8_SLOT[s]}`);
  out(`  C1 写手名册恒等(全带) 总笔数=${tot}(钉 879) 站数=${Object.keys(by).length}(钉 19) 名册外笔数=${unknown} 逐站失配=${diffs.length}${diffs.length?" 明细="+JSON.stringify(diffs.slice(0,8)):""}`);
  out(`      槽分布=${JSON.stringify(bySlot)} 失配=${slotDiff.length}${slotDiff.length?" "+JSON.stringify(slotDiff):""}`);
  if(tot!==879||Object.keys(by).length!==19||unknown||diffs.length||slotDiff.length)
    FAIL.push(`C1(tot=${tot}/sites=${Object.keys(by).length}/out=${unknown}/diff=${diffs.length}/slot=${slotDiff.length})`); }

/* ── C2 派发钉值（P5b52 已发表读数，窗口 f>=FROM）──────────────────── */
{ let rdN=0; const b7={}; for(const r of data){ if(r.f<FROM)continue;
    for(const e of r.rd){ rdN++; (b7[e.slot]=b7[e.slot]||{"0":0,"1":0})[((parseInt(e.b,16)>>7)&1)]++; } }
  const PIN_RD=2361, PIN0="86/701", PIN2="73/714";
  const f0=b7[0]?b7[0]["0"]+"/"+b7[0]["1"]:"0/0", f2=b7[2]?b7[2]["0"]+"/"+b7[2]["1"]:"0/0";
  out(`  C2 派发钉值(窗口 f>=${FROM}) rd 总数=${rdN}(钉 ${PIN_RD}) 槽0 bit7 0/1=${f0}(钉 ${PIN0}) 槽2 bit7 0/1=${f2}(钉 ${PIN2})`);
  if(rdN!==PIN_RD||f0!==PIN0||f2!==PIN2) FAIL.push(`C2(${rdN}/${f0}/${f2})`); }

/* ── C3 帧末⇄事件闭合 ＋ C4 计数 ─────────────────────────────── */
let CHG_WIN=0;
{ let chg=0, missEv=0, valDiff=0; const ex=[];
  for(let s=0;s<7;s++){ let prev=data[0].dist[s];
    for(let i=1;i<data.length;i++){ const v=data[i].dist[s];
      if(v!==prev){ chg++; if(data[i].f>=FROM) CHG_WIN++;
        const evs=data[i].we.filter(e=>e.slot===s);
        if(!evs.length){ missEv++; if(ex.length<5)ex.push({f:data[i].f,slot:s,why:"帧末改变无写事件",from:prev,to:v}); }
        else { const last=parseInt(evs[evs.length-1].post,16);
          if(last!==v){ valDiff++; if(ex.length<5)ex.push({f:data[i].f,slot:s,why:"末笔 post≠帧末值",last,to:v}); } } }
      prev=v; } }
  out(`  C3 帧末 dist 改变=${chg}(窗口内 ${CHG_WIN}) 缺写事件=${missEv} 末笔 post≠帧末值=${valDiff}${ex.length?" 首例="+JSON.stringify(ex.slice(0,2)):""}`);
  if(missEv||valDiff) FAIL.push(`C3(miss=${missEv}/val=${valDiff})`); }

/* ── C4 观察 ────────────────────────────────────────────────── */
{ let wN=0, wWin=0; for(const r of data){ wN+=r.we.length; if(r.f>=FROM) wWin+=r.we.length; }
  out(`  C4 观察 全带写事件=${wN} 窗口写事件=${wWin} 窗口帧末改变=${CHG_WIN} ⇒ 帧末通道把窗口内 ${wWin} 次写压成 ${CHG_WIN} 次可见改变`);
  OBS.push(`C4:win_w=${wWin}/chg=${CHG_WIN}`); }

/* ── C5 观察：同帧同槽「最后一次派发读数 vs 帧末 rt」 ─────────────── */
{ let n=0, diff=0; const ex=[];
  for(const r of data){ const last=new Map(); for(const e of r.rd) last.set(e.slot,parseInt(e.b,16));
    for(const [s,v] of last){ n++; const rtv=r.rtD[s];
      if(rtv!==v){ diff++; if(ex.length<5)ex.push({f:r.f,slot:s,rd:v.toString(16),rt:rtv.toString(16)}); } } }
  out(`  C5 观察 同帧同槽 派发末次读数 vs 帧末 rt：样本=${n} 不等=${diff}${ex.length?" 首例="+JSON.stringify(ex.slice(0,3)):""}`);
  OBS.push(`C5:${diff}/${n}`); }

/* ── C7 链式恒等：同槽相邻写事件 前一笔 post ＝ 后一笔 pre，且首笔 pre＝f0 帧末初值
 *    这是「写事件流没漏笔」的独立证人：漏掉中间一笔，两侧计数仍然自洽（C1 不红），
 *    只有链会断。（--mv-prechg 就是专给这条腿配的牙。）──────────────── */
{ let evN=0, chainBad=0, initBad=0; const ex=[];
  for(let s=0;s<7;s++){ let prev=null;
    for(const r of data){ for(const e of r.we){ if(e.slot!==s)continue; evN++;
      const pre=parseInt(e.pre,16), post=parseInt(e.post,16);
      if(prev===null){ if(pre!==data[0].dist[s]){ initBad++;
          if(ex.length<5)ex.push({f:r.f,slot:s,why:"首笔 pre≠f0 帧末初值",pre,init:data[0].dist[s]}); } }
      else if(pre!==prev){ chainBad++; if(ex.length<5)ex.push({f:r.f,slot:s,why:"链断",pre,prev}); }
      prev=post; } } }
  out(`  C7 写事件链式恒等 事件=${evN} 链断=${chainBad} 首笔 pre≠f0 帧末初值=${initBad}${ex.length?" 首例="+JSON.stringify(ex.slice(0,2)):""}`);
  if(chainBad||initBad) FAIL.push(`C7(chain=${chainBad}/init=${initBad})`); }

/* ── C8 观察：rt 帧末值本身在本批没有独立证人（$43,x 写事件流未入通道）── */
{ const by={}; let b7={0:0,1:0};
  for(const r of data) r.rtD.forEach((v,s)=>{ const k="ph"+s; by[k]=by[k]||{}; by[k][v]=(by[k][v]||0)+1; b7[(v>>7)&1]++; });
  out(`  C8 观察 帧末 rt：bit7 计数 0/1=${b7[0]}/${b7[1]} 逐槽值种数=${JSON.stringify(Object.fromEntries(Object.entries(by).map(([k,v])=>[k,Object.keys(v).length])))}`);
  OBS.push("C8:rt 无独立证人（$43,x 写事件未入 v4 通道，见证据文 §6）"); }

/* ── C6 观察：值域与装载站的 post 谱 ──────────────────────────── */
{ const dv={}, pv={}; const bySitePost={};
  for(const r of data){ for(const s of r.dist) dv[s]=(dv[s]||0)+1;
    for(const e of r.we){ const p=parseInt(e.post,16); pv[p]=(pv[p]||0)+1;
      const t=bySitePost[e.site]=bySitePost[e.site]||{}; t[p]=(t[p]||0)+1; } }
  out(`  C6 观察 帧末 dist 值域=${JSON.stringify(Object.keys(dv).map(Number).sort((a,b)=>a-b))} 写事件 post 值域=${JSON.stringify(Object.keys(pv).map(Number).sort((a,b)=>a-b))}`);
  for(const k of ["ph$087ce","ph$08812","ph$08e5a","ph$083b9","ph$083db"])
    out(`      装载站 ${k} 的 post 全谱=${JSON.stringify(bySitePost[k]||{})}`); }

out(`  结论行：FAIL=${JSON.stringify(FAIL)}`);
if(!FAIL.length) out(`      观察量=${JSON.stringify(OBS)}`);
process.exit(FAIL.length?1:0);
