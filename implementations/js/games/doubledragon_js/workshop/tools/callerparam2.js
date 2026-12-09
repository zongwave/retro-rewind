"use strict";
/* P5b28 caller 站参数生命周期 分析器（只读 callerparam.js 的 jsonl，零规则落地；
 * 不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden/idiom）。
 *
 * [D0] 输入自检＋影子重放：按 seq 施加全部监视面写入（含同址异变量与磁带 poke），
 *      与每个 [F] 帧末快照以及每个 [S]/[H]/[K] 现场逐槽比较＝参数面写事件完备
 * [D1] caller 归属恒等：K 的 caller 全部落在已发表六站＋逐站计数与 P5b12 对拍＋
 *      静态可达（站点→idx 集合）与动态 (h→caller) 不符数＋K0/A 两条守恒
 * [D2] 每个 caller 的 d 生命周期：d_scan→d_K 逐例归因（透传／装载／折半／清零／外族写），
 *      d_scan 自身的上游写手，UNPROVEN 必须=0
 * [D3] θ 同形状表＋θ 写手站首次成表（ip→例程/值来源/计数）
 * [D4] 内核之后的去向：同一 handler 执行区间内 K 之后是否还有本数组写（静态预测=0），
 *      以及 d 下一次改变由谁做（跨例程/跨 tick 的流向）
 * [D5] 「非运动 handler 但 d>0」逐例分类：静态有无写站资格 × 动态是否真写 × 参数下一个消费者
 * [D6] 与 v3 golden 的独立通道对拍＋与 P5b25 paramleg／P5b26 fardisp 的交叉对拍（同帧窗＋同监视面）
 * [D7] 三问小结：已答／未答分栏
 * [L3] 干预对照：--diff base iv（整行）／--forks base iv（多重集＋帧末分叉）
 * 用法: node tools/callerparam2.js /tmp/p5b28/c_play1.jsonl [--p5b12] [--golden tapes/trace_play1_v3.jsonl]
 *       node tools/callerparam2.js --xcheck /tmp/p5b28/c_play1.jsonl /tmp/p5b25/p_play1.jsonl
 *       node tools/callerparam2.js --diff  /tmp/p5b28/c_play1.jsonl /tmp/p5b28/c_iv.jsonl        */
const fs=require("fs");
const SS=require("./selector_static.js");
const CPS=require("./callerparam_static.js");
const argv=process.argv.slice(2);
const NL=String.fromCharCode(10);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const cnt=(a,k)=>a.reduce((m,x)=>{const v=typeof k==="function"?k(x):x[k];m[v]=(m[v]||0)+1;return m;},{});
const ms=(a)=>JSON.stringify(Object.entries(a).sort());
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const KEY5=(ip)=>(typeof ip==="string"&&/^ph\$[0-9a-f]+$/.test(ip))
  ?("ph$"+parseInt(ip.slice(3),16).toString(16).padStart(5,"0"))
  :("(非址:"+ip+")");
const NSLOT=7, D316=0x0316, D30F=0x030f;
const hex2=(h,i)=>parseInt(h.substr(i*2,2),16);
const rd=(p)=>fs.readFileSync(p,"utf8").trim().split(NL).filter(Boolean).map((x)=>JSON.parse(x));
const P5B12N={"ret$81ed":721,"ret$823b":612,"ret$8278":113,"ret$87fe":90,"ret$9fc7":64,"ret$83e6":20};

/* ── 静态侧：站点→可达它的 handler idx；站点→归属例程＋spans；kind=none 的 idx 的体内写站 ── */
const siteIdx={}, siteRoutine={};
for(let i=0;i<128;i++){ const r=CPS.kernelSitesOf(i);
  for(const ph of r.siteArr){ (siteIdx[ph]=siteIdx[ph]||[]).push(i); } }
/* 站点归属例程必须取自 [V1] 的普查（每条 jsr 的所属例程），不能取 kernelSitesOf 的 root.name：
 * 后者是**handler 入口例程**，同一个站点被多个 idx 可达时会被最后一次遍历覆盖，
 * 于是 ret$87fe 的归属印成 pose7_refresh2_88ff（应是 pose7scale_a_87bf）、
 * ret$9fc7 印成 state7e_pursuit_9d46（应是共享尾 triple_jsr_9fbf）——本会话踩过。*/
for(const x of CPS.KC.concat(CPS.T9C)) siteRoutine[x.ph]=x.r;
if(CPS.T9SITE!==null){ const r9=SS.routineAt(CPS.T9SITE); if(r9) siteRoutine[CPS.T9SITE]=r9.name; }
const ROUT=(nm)=>SS.routineByName.get(nm)||null;
const inSpans=(r,ph)=>!!r&&r.spans.some(([lo,hi])=>ph>=lo&&ph<hi);

/* ── [L3] 干预对照 ─────────────────────────────────────────────────────────── */
if(argv.includes("--diff")||argv.includes("--forks")){
  const mode=argv.includes("--diff")?"diff":"forks";
  const i0=argv.indexOf("--"+mode); diffMain(argv[i0+1],argv[i0+2],mode); process.exit(0); }
if(argv.includes("--xcheck")){ const i0=argv.indexOf("--xcheck"); xcheck(argv[i0+1],argv[i0+2]); process.exit(0); }
const FILE=argv[0];
if(!FILE){ console.error("用法: node tools/callerparam2.js <jsonl> [--golden f] [--p5b12] | --xcheck A B | --diff base iv | --forks base iv");
  process.exit(1); }
const L=rd(FILE).sort((a,b)=>a.s-b.s);
const by=(t)=>L.filter((x)=>x.t===t);
const S=by("S"),H=by("H"),K=by("K"),K0=by("K0"),A=by("A"),F=by("F"),IV=by("IV"),PK=by("PK");
const WW=by("W"),VV=by("V");
const own=(a)=>a.filter((x)=>x.own===1), foreign=(a)=>a.filter((x)=>x.own===0);
console.log("# P5b28 caller 站参数生命周期 动态层分析  jsonl="+FILE+"  行数="+L.length);

/* ── [D0] ─────────────────────────────────────────────────────────────────── */
console.log(NL+"## [D0] 输入自检＋影子重放（参数面写事件完备性）");
console.log("  事件计数="+ms(cnt(L,"t")));
const fmin=Math.min(...F.map((x)=>x.f)), fmax=Math.max(...F.map((x)=>x.f));
const fset=new Set(F.map((x)=>x.f)); let gap=0; for(let f=fmin;f<=fmax;f++) if(!fset.has(f)) gap++;
console.log("  帧末快照帧域="+fmin+"-"+fmax+" 共 "+F.length+" 条  覆盖缺口="+gap+"  重复="+(F.length-fset.size)+
  "  lap 值域="+Math.min(...L.map((x)=>x.lap))+".."+Math.max(...L.map((x)=>x.lap)));
for(const [tag,arr] of [["W($0316)",WW],["V($030F)",VV]]){
  console.log("  "+tag+" 总线写="+arr.length+"  本数组写入(指令基址＝数组基址)="+own(arr).length+
    "  同址异变量="+foreign(arr).length+
    "  写手指令未反解="+arr.filter((x)=>x.ip==="?").length+
    "  写手例程未归属="+arr.filter((x)=>!x.ownR).length+
    "  静态站点未登记="+arr.filter((x)=>x.own===1&&x.kind==="?").length);
  const pr=arr.filter((x)=>x.own===1&&x.pred!==undefined);
  /* RMW 回写腿：6502 的 lsr/asl/rol/ror/inc/dec abs,x 一次执行产生两条总线写，
     第一条把原值原样写回（v==vpre），第二条才写结果。逐总线写判预测会把第一条
     判成「不符」（advL3 的 ph$09959 因此虚报 4 条，且恰与该站 4 例 >0→0 同帧同槽）。
     判据取三条同时成立：助记符属 RMW＋下一条总线写与本条同址同 ip 且 vpre==本条 v
     ＋本条 v==vpre。 ⇒ 预测口径分「逐总线写」与「逐执行」两行列出，两者都不隐藏。*/
  const RMN3=new Set(["inc","dec","asl","lsr","rol","ror"]);
  const posOf=new Map(arr.map((x,i)=>[x.s,i]));
  const isWb=(e)=>{ const mn=String(e.txt||"").split(" ")[0].toLowerCase();
    if(!RMN3.has(mn)) return false;
    const b=arr[posOf.get(e.s)+1];
    return !!(b&&b.s===e.s+1&&b.addr===e.addr&&b.ip===e.ip&&b.vpre===e.v&&e.v===e.vpre); };
  const badP=pr.filter((x)=>x.ok===0), wbP=badP.filter(isWb);
  console.log("    预测可算="+pr.length+"  不符(逐总线写)="+badP.length+
    "（不可判定不进此列：kind=OTHER/UNKNOWN/ACC_OP 一律 pred=null）"+
    "  其中 RMW 回写腿伪影="+wbP.length+" ⇒ 不符(逐执行)="+(badP.length-wbP.length)+
    (badP.length?"  明细="+JSON.stringify(badP.slice(0,6).map((x)=>"f"+x.f+" s"+x.slot+" "+x.ip+" "+x.kind+
      (isWb(x)?"[回写腿]":"")+" 预测="+x.pred+" 实写="+x.v)):""));
  console.log("    值来源分布="+ms(cnt(own(arr),"kind"))+"  写手站分布="+ms(cnt(own(arr),(x)=>KEY5(x.ip))));
}
{ const seed=F[0]; const sh={q316:seed.q316.slice(),q30f:seed.q30f.slice()};
  let ncmp=0,bad=0,firstBad=null,started=false,expect=1;
  const cmp=(f,arr2,tag,slot)=>{ for(const k of ["q316","q30f"]){ const got=sh[k][slot]; const want=arr2[k==="q316"?"v316":"v30f"];
      ncmp++; if(want!==undefined&&want!==got){ bad++; if(!firstBad) firstBad=tag+" f"+f+" s"+slot+" "+k+" 重放="+got+" 现场="+want; } } };
  for(const e of L){ if(e.s<=seed.s) continue;
    if(e.t==="F"){ if(e.s===seed.s) continue;
      for(let i=0;i<NSLOT;i++) for(const k of ["q316","q30f"]){ ncmp++;
        if(sh[k][i]!==e[k][i]){ bad++; if(!firstBad) firstBad="F f"+e.f+" "+k+"["+i+"] 重放="+sh[k][i]+" 快照="+e[k][i]; } }
      expect++; continue; }
    if(e.t==="W"||e.t==="V"||e.t==="PK"){ const k=(e.addr>=D316&&e.addr<D316+NSLOT)?"q316"
        :((e.addr>=D30F&&e.addr<D30F+NSLOT)?"q30f":null);
      if(k) sh[k][e.addr-(k==="q316"?D316:D30F)]=e.v; continue; }
    if(!started) continue;
    if(e.t==="S"||e.t==="H") cmp(e.f,e,e.t,e.slot);
    else if(e.t==="K"){ ncmp+=2; if(sh.q316[e.slot]!==e.d){bad++;if(!firstBad)firstBad="K f"+e.f+" s"+e.slot+" 重放="+sh.q316[e.slot]+" 现场 d="+e.d;}
      if(sh.q30f[e.slot]!==e.th){bad++;if(!firstBad)firstBad="K f"+e.f+" s"+e.slot+" θ 重放="+sh.q30f[e.slot]+" 现场 th="+e.th;} } }
  console.log("  影子重放：比较 "+ncmp+" 项（自 f"+seed.f+" 快照播种，之后 7 槽×帧末快照＋每个路由/handler/内核现场）"+
    "  失配="+bad+(bad?"  首处："+firstBad:"（参数面完备：每个现场读到的值都能由写事件支撑）"));
  { const RMN2=new Set(["inc","dec","asl","lsr","rol","ror"]); let folded=0;
    for(let i=0;i+1<WW.length;){ const a=WW[i],b=WW[i+1];   /* 命中一次必须跳两条：
      * 逐格滑动会让**相邻两次**执行多算一对（第二次执行的 vpre 恰等于第一次的 v），
      * 本批第一次就因此把 advL3 的 655 条折成 279 次执行，与 P5b26 已发表的 438 差 159。*/
      const mn=String(a.txt).split(" ")[0].toLowerCase();
      if(RMN2.has(mn)&&b.addr===a.addr&&b.ip===a.ip&&b.vpre===a.v){ folded++; i+=2; continue; } i++; }
    console.log("  RMW 折叠：$0316 侧一次执行产生两条总线写的成对数="+folded+
      " ⇒ 执行次数="+(WW.length-folded)+"（跨量具对拍必须统一口径：本批两侧一律用**未折叠**三元组）"); }
  console.log("  注：带外（f<"+fmin+"）的写入本量具不入册 ⇒ 完备性断言范围＝带内；"+
    "同址异变量（如 ph$129b9 sta $0311,X）也必须施加，否则重放会凭空失配。"); }

/* ── [D1] caller 归属恒等 ─────────────────────────────────────────────────── */
console.log(NL+"## [D1] caller 归属恒等（K 的栈顶返回址＝JSR 址+2）");
const callerOf=(e)=>{ if(!e.c0||!e.c0.r) return "(null)";
  return "ret$"+e.c0.r+"@"+KEY5(e.c0.ph); };
const PUB=Object.keys(P5B12N).map((c)=>({caller:c,n:P5B12N[c],
  site:KEY5("ph$"+(parseInt(c.slice(4),16)-2).toString(16))}));
const PUBSITES=new Set(PUB.map((p)=>p.site));
{ const cc=cnt(K,callerOf);
  console.log("  K="+K.length+"  Σcaller="+Object.values(cc).reduce((a,b)=>a+b,0)+
    "  K0="+K0.length+"  K(d=0)="+K.filter((x)=>x.zero).length+"  A="+A.length+"  K(d>0)="+K.filter((x)=>!x.zero).length);
  console.log("  守恒：Σcaller==K? "+(Object.values(cc).reduce((a,b)=>a+b,0)===K.length?"是":"否")+
    "  K0==K(d=0)? "+(K0.length===K.filter((x)=>x.zero).length?"是":"否")+
    "  A==K(d>0)? "+(A.length===K.filter((x)=>!x.zero).length?"是":"否"));
  console.log("  逐站计数（括号＝P5b12 已发表）：");
  let outside=0,sum=0;
  for(const k of Object.keys(cc).sort((a,b)=>cc[b]-cc[a])){ const p=PUB.find((x)=>x.site===k.split("@")[1]);
    const pub=p?("P5b12="+p.n):"**不在六站**"; if(!p) outside+=cc[k]; sum+=cc[k];
    console.log("    "+k+"  本批="+cc[k]+"  "+pub); }
  console.log("  出六站的 K="+outside);
  if(argv.includes("--p5b12")){ const bad=PUB.filter((p)=>cc[p.caller+"@"+p.site]!==p.n);
    console.log("  与 P5b12 §3 逐站计数对拍：不符="+bad.length+(bad.length?" "+JSON.stringify(
      bad.map((p)=>p.site+" 表="+p.n+" 本批="+(cc[p.site]??"(无)"))):"（六站逐项相等）")); }
  /* 静态可达 vs 动态 (h→caller) */
  const lastH={}, lastS={}; let noH=0,mism=0,mismS=0; const samples=[];
  for(const e of L){ if(e.t==="H") lastH[e.slot]=e; else if(e.t==="S") lastS[e.slot]=e;
    else if(e.t==="K"){ const h=lastH[e.slot], s=lastS[e.slot];
      if(!h){ noH++; continue; }
      const site=parseInt((e.c0&&e.c0.ph?e.c0.ph:"0").slice(3),16);
      const idxs=siteIdx[site]||[];
      if(!idxs.includes(h.h)){ mism++; if(samples.length<8) samples.push("f"+e.f+" s"+e.slot+" h"+h.h+"→"+KEY5(site)+
        " 静态可达 idx="+(idxs.length?idxs.join(","):"(空)")); }
      if(!s||s.s>h.s) mismS++; } }
  console.log("  静态 [V2] 站点→idx 与动态 (h→caller) 不符="+mism+(mism?"\n    "+samples.join(NL+"    "):"（每一次 K 的 handler 索引都在该站点的静态可达集合里）"));
  console.log("  无 handler 现场的 K="+noH+"  K 之前最近路由现场晚于 handler 现场（＝非扫描环进入）="+mismS);
  console.log("  动态实际命中的站点数="+(new Set(K.map(callerOf)).size)+
    "  静态普查 jsr $9E38 站点="+CPS.KC.length+" 另有经 $9FBF 尾的调用="+CPS.T9C.length+
    "（静态清单≠运行清单）"); }

/* ── 每条 K 的上下文（S/H/W/V 区间切分），[D2][D3][D4][D5] 共用 ───────────────── */
function buildCtx(){
  const ctx=new Map(); const lastS={}, lastH={};
  const perSlotW={}, perSlotV={};
  for(const e of L){ const sl=e.slot;
    if(e.t==="S") lastS[sl]=e;
    else if(e.t==="H") lastH[sl]=e;
    else if(e.t==="W"||e.t==="V"){ const t=e.t==="W"?perSlotW:perSlotV; (t[sl]=t[sl]||[]).push(e); }
    else if(e.t==="K"){ ctx.set(e.s,{S:lastS[sl]||null,H:lastH[sl]||null,
      W:(perSlotW[sl]||[]).filter((x)=>x.s>e.s-1e15).slice(),V:(perSlotV[sl]||[]).slice()}); } }
  /* 上面的写法把全部历史写都带上；真正的区间筛选在这里按 (S.s, K.s) 做 */
  return ctx;
}
const CTX=buildCtx();
const seg=(arr,lo,hi,sl)=>arr.filter((x)=>x.slot===sl&&x.s>lo&&x.s<hi);
function lifecycle(KARR,arrScan,arrOwn){ /* arrScan=现场里的 v316/v30f 字段；arrOwn＝本数组写（指令基址＝数组基址）
   * 参考现场优先取路由现场 [S]，没有路由现场时退到 handler 入口 [H]（族 C 等入口不经 bank2 扫描环，
   * 拿上一圈的 [S] 当 d_scan 会把整圈的装载算进「区间内改写」，本会话踩过：口径必须写死）。*/
  const rows=[];
  for(const k of KARR){ const c=CTX.get(k.s)||{}; const s=c.S,h=c.H;
    const ref=s||h; const lo=ref?ref.s:(F.length?F[0].s:-1);
    rows.push({k,s,h,ref,refTag:s?"路由现场[S]":(h?"handler入口[H]":"无现场"),
      pre:seg(arrOwn,lo,k.s,k.slot),dScan:ref?ref[arrScan]:undefined,
      up:(arrOwn.filter((x)=>x.slot===k.slot&&x.s<lo).slice(-1)[0])||null}); }
  return rows;
}
function verdict(r,karr){ karr=karr||DK; const k=r.k, cur=karr(k);
  if(r.dScan===undefined) return {v:"带外（参考现场不在带内）",ok:true};
  if(!r.pre.length) return {v:"透传（区间内无本数组写）",ok:(cur===r.dScan)};
  const lastW=r.pre[r.pre.length-1];
  const nm=lastW.kind==="SELF_OP"?(lastW.pred==="pre>>1"?"折半":(lastW.txt||"自操作")):lastW.kind;
  return {v:"改写@"+KEY5(lastW.ip)+" "+nm,ok:(cur===lastW.v),site:KEY5(lastW.ip),kind:lastW.kind,txt:lastW.txt}; }
const DK=(k)=>k.d, TH=(k)=>k.th;
const CALL=(k)=>{ const key=callerOf(k); const p=PUB.find((x)=>x.site===key.split("@")[1]);
  return key+(p?"（"+(ROUT(siteRoutine[parseInt(p.site.slice(3),16)])||{})+"）":""); };

/* ── [D2] 每个 caller 的 d 生命周期 ───────────────────────────────────────── */
console.log(NL+"## [D2] 每个 caller 站的 d=$0316 生命周期（d_scan→d_K 逐例归因）");
const ctxTag=cnt(K,(x)=>{const c=CTX.get(x.s)||{};return c.S?"有路由现场":(c.H?"只有 handler 入口":"两者都无");});
console.log("  参考现场口径="+ms(ctxTag)+"（没有路由现场＝该次内核不是从 bank2 扫描环 jsr $80AD 进来的）");
{ const rows=lifecycle(K,"v316",own(WW));
  const byCaller={}; for(const r of rows){ const c=callerOf(r.k); (byCaller[c]=byCaller[c]||[]).push(r); }
  let unproven=0;
  for(const c of Object.keys(byCaller).sort((a,b)=>byCaller[b].length-byCaller[a].length)){
    const rs=byCaller[c]; const vd=cnt(rs,(x)=>verdict(x).v);
    const tr=cnt(rs,(x)=>(x.dScan===undefined?"d_scan=带外":(x.dScan===0?(x.k.d===0?"0→0":"0→>0（装载）"):(x.k.d===0?">0→0（清零）":(x.k.d<x.dScan?">0→变小":(x.k.d>x.dScan?"→变大":"=不变"))))));
    const up=cnt(rs.filter((x)=>x.dScan===0&&x.k.d>0),(x)=>x.up?(KEY5(x.up.ip)+" "+(x.up.txt||"")+" ["+(x.up.kind||"?")+"]"):"（带内无上游写手＝带外播种）");
    const bad=rs.filter((x)=>!verdict(x).ok);
    unproven+=bad.length;
    const site=KEY5(callerOf(rs[0].k).split("@")[1]);
    const rr=ROUT(siteRoutine[parseInt(site.slice(3),16)]);
    console.log("  ▸ "+c+"  例数="+rs.length+"  站点归属例程="+(rr?rr.name:"?")+"  静态可达 idx="+(siteIdx[parseInt(site.slice(3),16)]||[]).join(","));
    console.log("      归因="+ms(vd));
    console.log("      d_scan→d_K="+ms(tr));
    if(Object.keys(up).length) console.log("      其中 0→>0 的上游装载写手="+ms(up));
    console.log("      UNPROVEN="+bad.length+(bad.length?"  明细="+JSON.stringify(
      bad.slice(0,4).map((x)=>"f"+x.k.f+" s"+x.k.slot+" d_scan="+x.dScan+" d_K="+x.k.d+" 区间写="+x.pre.length)):""));
  }
  const pass=rows.filter((r)=>verdict(r).v.indexOf("透传")>=0);
  console.log("  透传例合计="+pass.length+"（其中 d_scan>0 = "+pass.filter((r)=>r.dScan>0).length+
    "，d_scan=0 且内核早退 = "+pass.filter((r)=>r.dScan===0&&r.k.d===0).length+"）");
  console.log("  全部 caller 的 UNPROVEN 合计="+unproven+"（判据：区间内有写则末条写的值必须等于 d_K；无写则 d_K 必须等于 d_scan）");
  const zeroIn=rows.filter((r)=>r.k.d===0).length;
  console.log("  内核入口 d=0 的例数="+zeroIn+"（＝K0 早返 "+K0.length+" 条，二者相等＝[D1] 守恒的逐例版本）"); }

/* ── [D3] θ 同形状表 ──────────────────────────────────────────────────────── */
console.log(NL+"## [D3] θ=$030F 生命周期（同一判据的 θ 侧）＋θ 写手站首次成表");
{ const rows=lifecycle(K,"v30f",own(VV));
  const vd=cnt(rows,(x)=>verdict(x,TH).v); const tr=cnt(rows,(x)=>(x.dScan===undefined?"θ_scan=带外":(x.dScan===x.k.th?"=不变":"变了")));
  let un=0; for(const r of rows) if(!verdict(r,TH).ok) un++;
  console.log("  归因="+ms(vd));
  console.log("  θ_scan→θ_K="+ms(tr)+"  UNPROVEN="+un);
  const t30={}; for(const v of own(VV)){ const kk=KEY5(v.ip); const o=t30[kk]=t30[kk]||{n:0,own:"?",kind:{},slots:{}};
    o.n++; o.own=v.ownR||o.own; o.kind[v.kind]=(o.kind[v.kind]||0)+1; o.slots[v.slot]=(o.slots[v.slot]||0)+1; }
  console.log("  θ 写手站表（带内实际执行过的）：");
  for(const [ip,o] of Object.entries(t30).sort((a,b)=>b[1].n-a[1].n))
    console.log("    "+ip+"  ×"+o.n+"  例程="+o.own+"  值来源="+ms(o.kind)+"  槽="+ms(o.slots));
  const unreg=own(VV).filter((x)=>x.kind==="?");
  console.log("  静态未登记的 θ 写手站（带内）="+unreg.length+
    (unreg.length?"  按 ip="+ms(cnt(unreg,(x)=>KEY5(x.ip)+" "+(x.ownR||"?"))):"（全部落在静态普查表内）")); }

/* ── [D4] 内核之后的去向 ──────────────────────────────────────────────────── */
console.log(NL+"## [D4] K 之后：同一 handler 执行区间内是否再写参数（静态预测＝0）＋参数的下一个消费者");
{ const sBySlot={},kBySlot={};
  for(const e of L){ if(e.t==="S"){ (sBySlot[e.slot]=sBySlot[e.slot]||[]).push(e); }
    else if(e.t==="K"){ (kBySlot[e.slot]=kBySlot[e.slot]||[]).push(e); } }
  const firstGT=(a,v,key)=>{ let lo=0,hi=a.length; while(lo<hi){ const mid=(lo+hi)>>1;
    if((key?key(a[mid]):a[mid])<=v) lo=mid+1; else hi=mid; } return lo; };
  const OW=own(WW).concat(own(VV)).sort((a,b)=>a.s-b.s);
  let postSame=0,postOther=0,noNext=0,consumed=0,notConsumed=0,zeroed=0,unchanged=0,changedLater=0;
  const where={},cons={},samples=[];
  for(const k of K){ const site=parseInt((k.c0&&k.c0.ph?k.c0.ph:"0").slice(3),16);
    const rr=ROUT(siteRoutine[site]);
    const sa=sBySlot[k.slot]||[]; const j=firstGT(sa,k.s,(x)=>x.s);
    const nx=j<sa.length?sa[j].s:null;
    const hi=nx===null?(L[L.length-1].s+1):nx;
    if(nx===null) noNext++;
    for(const e of OW){ if(e.s<=k.s) continue; if(e.s>=hi) break; if(e.slot!==k.slot) continue;
      const ip=parseInt(e.ip.slice(3),16);
      if(inSpans(rr,ip)){ postSame++; if(samples.length<6) samples.push("f"+k.f+" s"+k.slot+" K@"+KEY5(site)+
        " 之后站内写 "+KEY5(e.ip)+" "+e.txt); }
      else { postOther++; const kk=KEY5(e.ip)+" "+(e.ownR||"?"); where[kk]=(where[kk]||0)+1; } }
    if(nx!==null){ const ka=kBySlot[k.slot]||[]; const q=firstGT(ka,nx,(x)=>x.s);
      if(q<ka.length){ const nk2=ka[q]; consumed++; const ck=callerOf(nk2); cons[ck]=(cons[ck]||0)+1;
        if(nk2.d===0) zeroed++; else if(nk2.d===k.d) unchanged++; else changedLater++; }
      else notConsumed++; } }
  console.log("  K 之后、同槽下一圈路由现场之前这段执行区间内：站内（caller 例程 spans 内）本数组写="+postSame+
    (postSame?"  明细="+JSON.stringify(samples):"（静态 [V3] 每站「调用后＝0」在两带逐例成立）"));
  console.log("  同区间内的站外写="+postOther+(postOther?"  分布="+ms(where):""));
  console.log("  同槽下一圈路由缺失（走到带尾）="+noNext+"  此后再无该槽内核调用="+notConsumed);
  console.log("  参数下一个消费者（同槽下一条 K 的 caller）="+ms(cons));
  console.log("  该消费者读到：d=0（已清零或上游熄灭）="+zeroed+"  与本次相同="+unchanged+"  已变化="+changedLater); }

/* ── [D5] 非运动 handler 但 d>0 ───────────────────────────────────────────── */
console.log(NL+"## [D5] 「路由到不含运动尾的 handler 但 d>0」逐例分类（P5b12 §5 那 158 例的语义归属）");
{ const sEvents=L.filter((x)=>x.t==="S");
  const nextOfSlot=(sl,s0)=>{ for(const x of sEvents) if(x.slot===sl&&x.s>s0) return x; return null; };
  const hs=L.filter((x)=>x.t==="H");
  /* kind 四值：kernel（体内直调）／tail9（经 $9FBF 三连必到）／none（不含运动尾）／unattributed。
     * 「非运动 handler」只算 kind=none；把 tail9 一起算进去会凭空多出 61 例（idx56 knockback 一类），
     * 而它们其实**会**调内核——本会话踩过：过滤条件写成 kind!=="kernel" 时 158 变成 219。*/
  console.log("  d>0 的 handler 入口现场按运动尾 kind="+ms(cnt(hs.filter((x)=>x.v316>0),(x)=>SS.motionTailOf(x.h).kind)));
  const hit=hs.filter((x)=>SS.motionTailOf(x.h).kind==="none"&&x.v316>0);
  console.log("  非运动（kind=none）handler 入口现场且 d>0="+hit.length+"（对拍 P5b12 §5 已发表 158 例）");
  const cls={}; const perIdx={};
  for(const e of hit){ const nx=nextOfSlot(e.slot,e.s); const hi=nx?nx.s:(L[L.length-1].s+1);
    const w=own(WW).filter((x)=>x.slot===e.slot&&x.s>e.s&&x.s<hi);
    const r=SS.routineAt(parseInt(e.hph.slice(3),16));
    const [lo,sp]=CPS.hspanOf(e.h); const ownSites=[]; 
    for(const x of own(WW)){ const ip=parseInt(x.ip.slice(3),16); if(ip>=lo&&ip<sp) ownSites.push(KEY5(x.ip)); }
    const nk=L.find((x)=>x.t==="K"&&x.slot===e.slot&&x.s>e.s);
    const key=(ownSites.length?"体内有静态写站":"体内无写站（参数原样存活）")+" × "+
      (w.length?"动态真写了 d":"动态未写 d")+" × "+(nk?"下一个消费者＝"+callerOf(nk):"后续无内核调用");
    cls[key]=(cls[key]||0)+1;
    const pk="idx"+e.h+"@"+(r?r.name:"?"); perIdx[pk]=perIdx[pk]||{n:0,kinds:{}}; perIdx[pk].n++;
    perIdx[pk].kinds[key.replace(/ × .*/,"")]=(perIdx[pk].kinds[key.replace(/ × .*/,"")]||0)+1; }
  for(const [k,v] of Object.entries(cls).sort((a,b)=>b[1]-a[1])) console.log("    "+v+" 例  "+k);
  console.log("  按 handler 索引分布（前 12）="+JSON.stringify(Object.entries(perIdx).sort((a,b)=>b[1].n-a[1].n).slice(0,12)));
  const v6=hs.filter((x)=>SS.motionTailOf(x.h).kind==="none");
  console.log("  带内出现过的非运动 handler 入口="+new Set(v6.map((x)=>x.h)).size+" 个（静态 kind=none 共 79 个）"+
    "；其中体内无写站的例次＝参数原样存活到下一次路由（见上表第一类）"); }

/* ── [D6] golden 与交叉对拍 ───────────────────────────────────────────────── */
const GOLD=arg("--golden",null);
if(GOLD){ console.log(NL+"## [D6a] 与 dd2-trace/v3 golden 的独立通道对拍");
  const rows=rd(GOLD); let n=0,bad=[];
  for(const f of F){ const g=rows[f.f]; if(!g) continue;
    for(let i=0;i<NSLOT;i++){ n++; const want=hex2(g.dist,i);
      if(want!==f.q316[i]&&bad.length<6) bad.push("f"+f.f+" s"+i+" golden="+want+" 快照="+f.q316[i]); } }
  console.log("  帧末 dist 对拍：比较 "+n+" 个(帧,槽)，失配 "+bad.length+(bad.length?" "+JSON.stringify(bad):""));
  const gK=Array.from({length:NSLOT},()=>[]); const fLo=F[0].f, fHi=F[F.length-1].f; const pend={};
  let gArm=0;
  for(const g of rows){ if(!g.mev||g.f<fLo||g.f>fHi) continue;
    for(const p of g.mev.split(";").filter(Boolean)){ let m=p.match(/^K(\d+):([0-9a-f]{2})([0-9a-f]{2})$/);
      if(m){ gK[+m[1]].push({f:g.f,th:parseInt(m[2],16),d:parseInt(m[3],16)}); continue; }
      m=p.match(/^T(\d+):([XYZ][+-]):([0-9a-f]{2})([0-9a-f]{2}):(-?\d+)$/); if(m){ gArm++; continue; }
      console.log("    ⚠ mev 未识别段："+p); } }
  const mK=Array.from({length:NSLOT},()=>[]); for(const k of K) mK[k.slot].push(k);
  let kTot=0,kBad=0; const df={},det=[];
  for(let sl=0;sl<NSLOT;sl++){ const gg=gK[sl], mm=mK[sl];
    if(gg.length!==mm.length){ det.push("s"+sl+" 条数 golden="+gg.length+" 本机="+mm.length); continue; }
    for(let i=0;i<gg.length;i++){ kTot++; df[gg[i].f-mm[i].f]=(df[gg[i].f-mm[i].f]||0)+1;
      if((gg[i].th&0x3f)!==(mm[i].th&0x3f)||gg[i].d!==mm[i].d){ kBad++; if(det.length<6) det.push("s"+sl+"#"+i+
        " golden θ="+gg[i].th.toString(16)+" d="+gg[i].d+" 本机 θ="+mm[i].th.toString(16)+" d="+mm[i].d); } } }
  console.log("  golden K 多重集对拍（执行流序，不按帧桶）：比较 "+kTot+" 条  θ+d 失配="+kBad+
    "  帧归属差分布="+ms(df)+(det.length?"  明细="+JSON.stringify(det):""));
  console.log("  golden 坐标轴写（T）总数="+gArm+"  本机四臂 [A]=" +A.length+"（每次有效内核恰好一条臂、两轴各一写 ⇒ 预期 T=2×A）"); }

function mult(arr,keyf){ const m={}; for(const x of arr){ const k=keyf(x); m[k]=(m[k]||0)+1; } return m; }
function bidir(ma,mb,label,out){ const only=(m1,m2)=>{ const r=[]; for(const k of Object.keys(m1)){ const d=(m1[k]||0)-(m2[k]||0); if(d>0) r.push([d,k]); } return r; };
  const oa=only(ma,mb), ob=only(mb,ma); const sa=oa.reduce((p,x)=>p+x[0],0), sb=ob.reduce((p,x)=>p+x[0],0);
  out.push("  "+label+"：A="+Object.values(ma).reduce((a,b)=>a+b,0)+"  B="+Object.values(mb).reduce((a,b)=>a+b,0)+
    "  A 独有="+sa+"  B 独有="+sb);
  if(oa.length&&out.length<40) out.push("    A 独有抽样="+JSON.stringify(oa.slice(0,4).map((x)=>"×"+x[0]+" "+x[1])));
  if(ob.length&&out.length<40) out.push("    B 独有抽样="+JSON.stringify(ob.slice(0,4).map((x)=>"×"+x[0]+" "+x[1])));
  return sa+sb; }
function xcheck(fa,fb){ const Aa=rd(fa).sort((a,b)=>a.s-b.s), Bb=rd(fb);
  const fOf=(a)=>{ const F=a.filter((x)=>x.t==="F"); return [Math.min(...F.map((x)=>x.f)),Math.max(...F.map((x)=>x.f))]; };
  const [loA,hiA]=fOf(Aa), [loB,hiB]=fOf(Bb);
  console.log("# P5b28 交叉对拍  A="+fa+"("+Aa.length+" 行,帧 "+loA+"-"+hiA+")  B="+fb+"("+Bb.length+" 行,帧 "+loB+"-"+hiB+")");
  const lo=Math.max(loA,loB), hi=Math.min(hiA,hiB);
  console.log("  同帧窗="+lo+"-"+hi+"（跨量具对拍除同帧窗外还必须同监视面）");
  const inW=(e)=>e.f>=lo&&e.f<=hi;
  const ka=Aa.filter((x)=>x.t==="K"&&inW(x)), kb=Bb.filter((x)=>x.t==="K"&&inW(x));
  const hasTh=kb.some((x)=>x.th!==undefined);
  const out=[]; let bad=0;
  bad+=bidir(mult(ka,(x)=>"f"+x.f+" s"+x.slot+" d="+x.d+(hasTh?" th="+x.th:"")),
             mult(kb,(x)=>"f"+x.f+" s"+x.slot+" d="+x.d+(hasTh?" th="+x.th:"")),"K 内核入口四元组(执行流序按值多重集)",out);
  /* 写面：只取两侧都监视的段（$0316 数组），且两侧一律用未折叠三元组 */
  const wb=Bb.filter((x)=>x.t==="W"&&inW(x));
  const ka2=Aa.filter((x)=>x.t==="W"&&x.own===1&&inW(x)), kb2=wb.filter((x)=>x.own!==0);
  bad+=bidir(mult(ka2,(x)=>"f"+x.f+" s"+x.slot+" "+KEY5(x.ip)+" →"+x.v),
             mult(kb2,(x)=>"f"+x.f+" s"+x.slot+" "+KEY5(x.ip)+" →"+x.v),"$0316 未折叠写三元组(仅双方共同监视段)",out);
  /* 帧末快照 q316 逐槽 */
  const fa2=mult(Aa.filter((x)=>x.t==="F"&&inW(x)),(x)=>x.f), fb2=new Map(Bb.filter((x)=>x.t==="F"&&inW(x)).map((x)=>[x.f,x]));
  let ncmp=0,ns=0; for(const f of Aa.filter((x)=>x.t==="F"&&inW(x))){ const b=fb2.get(f.f); if(!b) continue;
    for(let i=0;i<NSLOT;i++){ ncmp++; if(f.q316[i]!==b.q316[i]) ns++; } }
  out.push("  帧末 $0316 逐槽：比较 "+ncmp+" 槽次  不等="+ns);
  bad+=ns;
  console.log(out.join(NL));
  console.log("  双向缺失合计="+bad+(bad===0?"（两套独立量具在同一帧窗、同一监视面上给出同一份参数生命周期）":""));
  process.exit(0); }

/* ── [D7] 三问小结 ────────────────────────────────────────────────────────── */
console.log(NL+"## [D7] 三问小结（哪个 handler 从哪取参数／为什么改／改完流向哪里）");
console.log("  逐站明细见 [D2]（d 一侧）与 [D3]（θ 一侧），流向见 [D4]，非运动 handler 见 [D5]。");
console.log("  零规则落地：候选派发模型仍不命名 R-MOVE-2，Game::tick() 不连接；五层继续分开。");

/* ── [L3] 实现 ────────────────────────────────────────────────────────────── */
function diffMain(baseF,ivF,mode){ const Aa=rd(baseF), Bb0=rd(ivF);
  const IVs=Bb0.filter((x)=>x.t==="IV"), Bb=Bb0.filter((x)=>x.t!=="IV");
  console.log("# P5b28 干预对照["+mode+"] base="+baseF+"("+Aa.length+" 行)  iv="+ivF+"("+Bb0.length+" 行，剥除 IV 行 "+IVs.length+")");
  console.log("  IV 明细="+IVs.slice(0,8).map((x)=>x.chan==="entry"?("f"+x.f+" addr$"+x.addr.toString(16)+" s"+x.slot+" "+x.pre+"→"+x.post)
    :("f"+x.f+" "+x.arr+" s"+x.slot+" @"+x.ip+" 想写"+x.from+"→拦成"+x.to)).join(" ; "));
  /* 口径：IV 事件本身占一个 seq ⇒ 之后每条事件的 s 全部 +1；
     * 注入成功还会在触发它的那条现场事件上盖 iv:1。两者都不是行为差异，
     * 第一次跑假手术时把它们算成了 11811 行差异——剥 IV 行之外还必须剥 s/ic/lap/iv。*/
  const drop=new Set(["s","ic","lap","iv"]);
  const mkk=(x)=>{ const o={}; for(const k of Object.keys(x).sort()) if(!drop.has(k)) o[k]=x[k]; return x.t+"|"+JSON.stringify(o); };
  const mult2=(arr)=>{ const m={}; for(const x of arr){ const k=mkk(x); m[k]=(m[k]||0)+1; } return m; };
  const nIv=(arr)=>arr.filter((x)=>x.iv===1).length;
  console.log("  被盖 iv:1 标记的事件条数 base="+nIv(Aa)+"  iv="+nIv(Bb)+"（比较时已剥除该标记）");
  const seqDiff=(()=>{ let i=0,j=0,first=null,n=0; const A=Aa.map(mkk),B=Bb.map(mkk);
    while(i<A.length||j<B.length){ if(i>=A.length||j>=B.length){ n+=Math.max(A.length-i,B.length-j); break; }
      if(A[i]===B[j]){ i++; j++; continue; } n++; if(!first) first={i,j,a:A[i],b:B[j]}; i++; j++; }
    return {n,first}; })();
  const ma=mult2(Aa), mb=mult2(Bb);
  const only=(m1,m2)=>{ const r=[]; for(const k of Object.keys(m1)){ const d=(m1[k]||0)-(m2[k]||0); if(d>0) r.push([d,k]); } return r; };
  const oa=only(ma,mb), ob=only(mb,ma);
  console.log("  整行顺序差（剥 IV 后逐位比较）="+(Aa.length-Bb.length===0?seqDiff.n:"行数已不等 "+Aa.length+" vs "+Bb.length)+
    (seqDiff.first?"  首位 base="+String(seqDiff.first.a).slice(0,180)+NL+"            iv  ="+String(seqDiff.first.b).slice(0,180):""));
  console.log("  多重集（忽略 s/ic/lap）：base 独有="+oa.reduce((p,x)=>p+x[0],0)+" 条  iv 独有="+ob.reduce((p,x)=>p+x[0],0)+" 条");
  const byt=(a)=>ms(a.reduce((m,x)=>{const t=x[1].split("|")[0];m[t]=(m[t]||0)+x[0];return m;},{}));
  if(oa.length) console.log("    base 独有按类型="+byt(oa)+"  抽样："+oa.slice(0,4).map((x)=>"×"+x[0]+" "+x[1].slice(0,190)).join(NL+"      "));
  if(ob.length) console.log("    iv 独有按类型="+byt(ob)+"  抽样："+ob.slice(0,4).map((x)=>"×"+x[0]+" "+x[1].slice(0,190)).join(NL+"      "));
  const fa=new Map(Aa.filter((x)=>x.t==="F").map((x)=>[x.f,x])), fb=new Map(Bb.filter((x)=>x.t==="F").map((x)=>[x.f,x]));
  const KEYS=["q316","q30f","q43","q3c"]; const forks=[];
  for(const f of [...fa.keys()].sort((a,b)=>a-b)){ const a=fa.get(f), b=fb.get(f); if(!b) continue;
    const d=KEYS.filter((k)=>JSON.stringify(a[k])!==JSON.stringify(b[k])); if(d.length) forks.push({f,d,a,b}); }
  console.log("  帧末快照分叉帧数="+forks.length+"/"+fa.size+"  首帧="+(forks.length?"f"+forks[0].f:"(无)"));
  for(const x of forks.slice(0,14)){ const cells=[];
    for(const k of x.d) for(let i=0;i<Math.min(x.a[k].length,x.b[k].length);i++)
      if(x.a[k][i]!==x.b[k][i]) cells.push(k+"["+i+"]:"+x.a[k][i]+"→"+x.b[k][i]);
    console.log("    f"+x.f+"  字段="+x.d.join(",")+"  单元="+cells.join(" ")); }
  if(forks.length>14) console.log("    …其余 "+(forks.length-14)+" 帧略");
  console.log("  注：帧末快照按 NMI/扫描线计时，抽掉一次执行会让帧边界移位；单变量口径只到「该次事件翻转＋首个帧末分叉恰在被干预对象」为止。"); }
