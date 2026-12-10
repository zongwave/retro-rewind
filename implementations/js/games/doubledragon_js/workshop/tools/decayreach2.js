"use strict";
/* P5b29 折半的**到达条件** 分析层（纯取证，零规则落地；不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden/idiom）。
 * 读 tools/decayreach.js 的 jsonl，回答三件事：
 *   [E1] 每一次折半是**新鲜到达**还是**留在原地**（park 自留）——同槽相邻两次折半之间 $43 有没有被站外写过；
 *   [E2] 每次新鲜到达之前**最后一次把路由写进该类的写手**归属（站外播种单列）；
 *   [E3] 一次到达（装载值 d）产生几次**非零折半**——尾巴形状；
 *   [E4] 倒计时 $55 的装载→逐 tick dec→到 0 触发改写腿，以及改写腿把路由带去哪里；
 *   [E5]/[E6] 与 P5b28 callerparam、v3 golden 的同帧窗交叉对拍；
 *   [L3] --diff/--forks 干预对照（剥 s/ic/lap/iv，IV 行单列）。
 * 判据纪律：**执行流顺序**优先于帧桶（臂事件跨 VBlank）；相关性只到「条件性」，因果只认干预。
 * 用法: node tools/decayreach2.js /tmp/p5b29/d_play1.jsonl [--golden tapes/trace_play1_v3.jsonl] [--xcheck other.jsonl]
 *       node tools/decayreach2.js --diff base.jsonl iv.jsonl | --forks base.jsonl iv.jsonl */
const fs=require("fs");
const SS=require("./selector_static.js");
const DR=require("./decayreach_static.js");
const argv=process.argv.slice(2);
const NL=String.fromCharCode(10);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const rd=(p)=>fs.readFileSync(p,"utf8").trim().split(NL).filter(Boolean).map((x)=>JSON.parse(x));
const ms=(a)=>JSON.stringify(Object.entries(a).sort());
const cnt=(a,k)=>a.reduce((m,x)=>{const v=typeof k==="function"?k(x):x[k];m[v]=(m[v]||0)+1;return m;},{});
/* 键一律 KEY5 归一化（P5b28 勘误⑫ 的同一口径）：静态层的 ph 是**数字**、动态层的 ip/site 是
 * **ph$81ce 这样四位十六进制的字符串**，两侧不统一归一化就永远不相交——首版 KEY5 只认字符串，
 * 于是 PARK/SELFLEAVE 两个集合里全是 "(非址:33239)"，park 写被当成站外写手、到达判定整体失真。*/
const KEY5=(ip)=>(typeof ip==="number")?("ph$"+ip.toString(16).padStart(5,"0"))
  :((typeof ip==="string"&&/^ph\$[0-9a-f]+$/.test(ip))
    ?("ph$"+parseInt(ip.slice(3),16).toString(16).padStart(5,"0")):("(非址:"+ip+")"));
const topS=(m,n)=>{ const e=Object.entries(m).sort((a,b)=>b[1]-a[1]); const head=e.slice(0,n);
  const rest=e.slice(n); const rt=rest.reduce((p,x)=>p+x[1],0);
  return JSON.stringify(head)+(rest.length?("  …其余 "+rest.length+" 类共 "+rt+" 条"):""); };
const NSLOT=7, A3=0x43, A55=0x55, CD_STA=0x09957, TBL=0x9963, TBL_Y0=0x12;
const SITE_DECAY="ph$081ce", SITE_CD="ph$09959";   /* 比较一律过 KEY5：[D] 事件里的 site 写作 ph$81ce */
const l7=(v)=>v&0x7f;
const clsOf=(v)=>l7(v)===0?"decay":((l7(v)>=96&&l7(v)<=101)?"countdown":"other");
const wantCls=(site)=>KEY5(site)===SITE_DECAY?"decay":"countdown";
const inCls=(c,w)=>c===w;

/* ── [L3] 干预对照 ─────────────────────────────────────────────────────────── */
if(argv.includes("--diff")||argv.includes("--forks")){
  const mode=argv.includes("--diff")?"diff":"forks"; const i0=argv.indexOf("--"+mode);
  const Aa=rd(argv[i0+1]), Bb0=rd(argv[i0+2]);
  const IVs=Bb0.filter((x)=>x.t==="IV"), Bb=Bb0.filter((x)=>x.t!=="IV");
  console.log("# P5b29 干预对照["+mode+"] base="+argv[i0+1]+"("+Aa.length+" 行)  iv="+argv[i0+2]+
    "("+Bb0.length+" 行，剥除 IV 行 "+IVs.length+")");
  console.log("  IV 明细="+IVs.slice(0,10).map((x)=>x.chan==="entry"
    ?("f"+x.f+" addr$"+x.addr.toString(16)+" s"+x.slot+" "+x.pre+"→"+x.post)
    :("f"+x.f+" "+(x.arr||"?")+" s"+x.slot+" @"+x.ip+" 想写"+x.from+"→拦成"+x.to)).join(" ; "));
  const STRIP=(x)=>{ const o={}; for(const k of Object.keys(x))
    if(k!=="s"&&k!=="ic"&&k!=="lap"&&k!=="iv"&&k!=="v43pre"&&k!=="l7pre"&&k!=="b7pre") o[k]=x[k];
    return o; };
  const A=Aa.filter((x)=>x.t!=="IV").map(STRIP), B=Bb.map(STRIP);
  let first=-1; const n=Math.max(A.length,B.length);
  for(let i=0;i<n;i++){ if(JSON.stringify(A[i])!==JSON.stringify(B[i])){ first=i; break; } }
  console.log("  逐位比较：A="+A.length+" 行 B="+B.length+" 行  首个差异位次="+(first<0?"无差异":first));
  if(first>=0){ console.log("    A@"+first+"="+(A[first]?JSON.stringify(A[first]):"(无)"));
    console.log("    B@"+first+"="+(B[first]?JSON.stringify(B[first]):"(无)")); }
  const keyf=(x)=>x.t+"|"+x.f+"|"+(x.slot===undefined?"-":x.slot)+"|"+JSON.stringify(STRIP(x));
  const mm=(a)=>{const m={};for(const x of a){const k=keyf(x);m[k]=(m[k]||0)+1;}return m;};
  const ma=mm(A), mb=mm(B);
  const only=(m1,m2)=>{const r=[];for(const k of Object.keys(m1)){const d=(m1[k]||0)-(m2[k]||0);if(d>0)r.push([d,k]);}return r;};
  const oa=only(ma,mb), ob=only(mb,ma);
  console.log("  多重集差额：仅 base="+oa.reduce((p,x)=>p+x[0],0)+" 条  仅 iv="+ob.reduce((p,x)=>p+x[0],0)+" 条");
  if(oa.length) console.log("    仅 base 抽样="+JSON.stringify(oa.slice(0,6).map((x)=>"×"+x[0]+" "+x[1].slice(0,120))));
  if(ob.length) console.log("    仅 iv   抽样="+JSON.stringify(ob.slice(0,6).map((x)=>"×"+x[0]+" "+x[1].slice(0,120))));
  const fA=new Map(A.filter((x)=>x.t==="F").map((x)=>[x.f,x])), fB=new Map(B.filter((x)=>x.t==="F").map((x)=>[x.f,x]));
  const forks=[]; for(const [f,a] of fA){ const b=fB.get(f); if(!b){ forks.push("f"+f+" 仅 base 有帧末快照"); continue; }
    const d=[]; for(const q of ["q43","q55","q316","q6c"]) for(let i=0;i<NSLOT;i++)
      if(a[q][i]!==b[q][i]) d.push(q+"["+i+"]:"+a[q][i]+"→"+b[q][i]);
    if(d.length) forks.push("f"+f+" "+d.join(",")); }
  for(const f of fB.keys()) if(!fA.has(f)) forks.push("f"+f+" 仅 iv 有帧末快照");
  console.log("  帧末分叉帧数="+forks.length+"/"+fA.size+(mode==="forks"?(NL+forks.slice(0,60).join(NL)):"  前 6 帧="+JSON.stringify(forks.slice(0,6))));
  process.exit(0); }

/* ── 主分析 ───────────────────────────────────────────────────────────────── */
const FILE=argv[0];
if(!FILE){ console.error("用法: node tools/decayreach2.js <jsonl> [--golden f] [--xcheck f] | --diff base iv | --forks base iv");
  process.exit(1); }
const L=rd(FILE).sort((a,b)=>a.s-b.s);
const by=(t)=>L.filter((x)=>x.t===t);
const S=by("S"),H=by("H"),D=by("D"),K=by("K"),K0=by("K0"),A=by("A"),P=by("P"),T=by("T"),Y=by("Y"),C=by("C"),F=by("F");
/* 槽号一律按**物理地址**重算：采集器的 slot 是物理槽、slotI 才是写指令自身基址给出的语义槽
 * （bank4 的 sta $45,X 写 $45/$46＝同一批槽数组的槽 2/3，P5b26 A4）。这里再算一遍，
 * 使本层对两种历史口径的 jsonl 都给出同一个答案（旧 jsonl 复用也不会错位）。*/
for(const e of P.concat(T)){ const phys=e.t==="P"?(e.addr-A3):(e.addr-A55);
  if(!(phys>=0&&phys<NSLOT)) throw new Error("总线写落进监视窗口却算不出槽：t="+e.t+" addr=$"+e.addr.toString(16));
  if(e.slot!==phys) e.slotRenorm=(e.slot===undefined?"undef":e.slot);
  e.slot=phys; }
console.log("# 槽号重算：采集器 slot 与物理槽不符而被改写的总线写="+(P.concat(T).filter((e)=>e.slotRenorm!==undefined).length)+
  " 条（这些全是别名索引站，语义槽见 slotI）");
const fLo=F.length?F[0].f:-1, fHi=F.length?F[F.length-1].f:-1;
console.log("# P5b29 折半的到达条件 分析层  输入="+FILE+"("+L.length+" 行,帧 "+fLo+"-"+fHi+")");

/* ── [E0] 口径自检 ────────────────────────────────────────────────────────── */
console.log(NL+"## [E0] 口径自检（量具自身，先于任何结论）");
console.log("  事件计数="+ms(cnt(L,"t")));
/* RMW 折叠：沿用 paramleg2 的签名（相邻＋同站同槽同帧同 pc＋第一条假写＝原值、第二条原值一致），
 * 折叠后取第二条的终值；同时与采集器标的腿号（rmw=1 首腿／2 终值腿）交叉核对。 */
function foldRMW(W){ const list=W.slice().sort((a,b)=>a.s-b.s); const out=[]; let pairs=0,broken=0;
  for(let i=0;i<list.length;i++){ const w=list[i];
    if(w.rmw===1){ const b=list[i+1];
      if(b&&b.ip===w.ip&&b.slot===w.slot&&b.f===w.f&&b.pc===w.pc&&b.s===w.s+1&&
         w.v===w.vpre&&b.vpre===w.vpre){ out.push(Object.assign({},w,{v:b.v,folded:2})); pairs++; i++; continue; }
      broken++; }
    if(w.rmw===2) continue;    /* 没配上对的终值腿：宁可报 broken 也不静默计数 */
    out.push(w); }
  return {out,pairs,broken}; }
const FP=foldRMW(P), FT=foldRMW(T);
console.log("  RMW 折叠：[P] 总线写 "+P.length+" → 执行 "+FP.out.length+"（配对 "+FP.pairs+
  " 对，未配对 "+FP.broken+"）  [T] 总线写 "+T.length+" → 执行 "+FT.out.length+
  "（配对 "+FT.pairs+" 对，未配对 "+FT.broken+"）");
console.log("  与采集器腿号核对：[P] 首腿 "+P.filter((x)=>x.rmw===1).length+" 条／终值腿 "+
  P.filter((x)=>x.rmw===2).length+" 条（两者之差="+
  (P.filter((x)=>x.rmw===1).length-P.filter((x)=>x.rmw===2).length)+"，非 0 ⇒ 有半截 RMW 落在帧窗外）"+
  "  [T] 首腿 "+T.filter((x)=>x.rmw===1).length+"／终值腿 "+T.filter((x)=>x.rmw===2).length);
{ const bad=P.filter((x)=>x.own===1&&!DR.SITES43.some((y)=>KEY5(y.ph)===KEY5(x.ip)));
  const badP=new Set(bad.map((x)=>KEY5(x.ip)));
  const bad2=P.filter((x)=>x.own===1&&!DR.SITES43_PROVEN.some((y)=>KEY5(y.ph)===KEY5(x.ip)));
  console.log("  选择子写手归属：带内 own=1 写手中不在**全 ROM 形态普查**的站="+badP.size+
    "（写次 "+bad.length+"）  不在**已证且对齐**子集的站="+new Set(bad2.map((x)=>KEY5(x.ip))).size);
  const tbad=FT.out.filter((x)=>x.own===1&&!DR.SITES55.some((y)=>KEY5(y.ph)===KEY5(x.ip)));
  console.log("  倒计时写手归属：带内 own=1 折叠后写手中不在形态普查的站="+new Set(tbad.map((x)=>KEY5(x.ip))).size);
  console.log("  （P5b29 新形态判据把 zp,X/STY/ASL zp/INC zp,X/间接全部纳入 ⇒ 这里应为 0；"+
    "非 0 即普查形态仍有缺口，本批结论不能引「写手已穷举」）"); }
{ const noRoute=[]; const lastS=[]; const gap={};
  for(const e of L){ if(e.t==="S") lastS[e.slot]=e;
    else if(e.t==="D"){ const r=lastS[e.slot];
      if(!r||!inCls(r.cls,wantCls(e.site))) noRoute.push("D@"+e.f+" s"+e.slot+" site="+e.site+
        " 最近路由现场="+(r?("f"+r.f+" cls="+r.cls):"无"));
      else gap["Δf="+(e.f-r.f)]=(gap["Δf="+(e.f-r.f)]||0)+1; } }
  console.log("  折半现场的路由一致性：折半执行 "+D.length+" 次，最近路由现场的 cls 不是本站点路由类="+
    noRoute.length+(noRoute.length?" 明细前 6="+JSON.stringify(noRoute.slice(0,6)):""));
  console.log("  折半与最近一次同槽路由现场的帧差分布="+ms(gap)+
    "（Δf>0 是跨 VBlank 的长链：路由在上一视频帧发生、handler 在本帧才跑到折半站，"+
    "与 P5b28 记的 [A] 臂事件跨 VBlank 同一机理 ⇒ 判据只认 cls，不认同帧）");
  console.log("    （非 0 有两种解释：折半站被扫描环之外的控制流执行；或路由现场与折半之间 $43 又被改写。"+
    "两种都必须单列，不能并入到达统计。）");
  console.log("  折半站 caller（栈顶返回址）="+ms(cnt(D,(x)=>x.c0&&x.c0.own?x.c0.own:"(null)"))); }

/* ── [E1] 到达 vs 持续 ────────────────────────────────────────────────────── */
/* 站内 $43 写站＝该例程 spans 内的写站。两类要分开：
 *   park＝折半/倒计时例程自己的 ora #$80 写回（bit7 不改 l7 ⇒ 幂等自留）
 *   selfleave＝改写腿 ph$09957（表 $9963,Y 的 sta $43,X，真的能换路由）*/
const PARK=new Set(DR.SITES43_PROVEN.filter((x)=>DR.ROUTES[x.routine]&&x.ph!==CD_STA).map((x)=>KEY5(x.ph)));
const SELFLEAVE=new Set([KEY5(CD_STA)]);
console.log(NL+"## [E1] 每次折半是**新鲜到达**还是**留在原地**（同槽相邻两次折半之间 $43 有没有被站外改写）");
console.log("  站内 park 写站（不计入到达）="+JSON.stringify([...PARK])+
  "  selfleave（改写腿，计入到达）="+JSON.stringify([...SELFLEAVE]));
const wkey=(x)=>(x.ownR||x.ip||"?");
const eps=[]; const st=[]; const anom=[];
/* 路由快照（本批勘误，判据级）：到达的因只能是**路由之前**的写手。
 * 倒计时例程的 init 腿 `jsr $a026` 会在**路由之后、折半之前**写 $43,X（ora #$80 ⇒ 0xe5），
 * 首版按「折半之前最后一次非 park 写」找因，把这一下站内调用当成了到达写手，
 * 于是 ph$9959 的 4 段倒计时全部记成「slot_reset_deactivate_a026 让它到达」——
 * 因果方向正好颠倒（是它自己走到那儿，不是有人把它送到那儿）。
 * ⇒ 每个槽在**路由现场**留一份写手快照，到达判据只看快照里的写手。 */
for(let i=0;i<NSLOT;i++) st.push({ext:null,leave:null,lastD:null,ep:null,atRoute:null});
for(const e of L){
  if(e.t==="S"){ const s0=st[e.slot];
    s0.atRoute={ext:s0.ext,leave:s0.leave,s:e.s,f:e.f,cls:e.cls,v43:e.v43}; continue; }
  if(e.t==="P"){ const k=KEY5(e.ip);        /* 到达判据看**物理写入**：own=0（同址异变量）同样能换路由 */
    if(PARK.has(k)) continue;
    const rec={s:e.s,f:e.f,ip:k,owner:wkey(e),txt:e.txt,v:e.v,l7v:e.l7v,clsV:e.clsV,
      own:e.own,variant:e.own===1?"普查站(基址$43)":("别名索引(基址"+(e.base||"?")+")")};
    if(SELFLEAVE.has(k)) st[e.slot].leave=rec; else st[e.slot].ext=rec; continue; }
  if(e.t!=="D") continue;
  const s0=st[e.slot], want=wantCls(e.site);
  const bs=s0.atRoute||s0;   /* 只认最近一次路由**之前**的写手 */
  const lo=bs.ext&&bs.leave&&bs.leave.s>bs.ext.s?bs.leave:bs.ext;
  const sinceLast=lo&&(!s0.lastD||lo.s>s0.lastD.s);
  let kind;
  if(sinceLast&&inCls(lo.clsV,want)) kind=lo===s0.leave?"selfleave":"fresh";
  else if(sinceLast&&!inCls(lo.clsV,want)) kind="anom";
  else if(!sinceLast&&s0.lastD) kind="persist";
  else kind="seed";
  if(kind==="anom") anom.push("D@"+e.f+" s"+e.slot+" 最近站外写手把路由写成 cls="+lo.clsV+"（要 "+want+"）却仍折半");
  if(kind==="fresh"||kind==="selfleave"||kind==="seed"||!s0.ep){
    if(s0.ep) eps.push(s0.ep);
    s0.ep={slot:e.slot,site:e.site,kind,writer:kind==="seed"?null:lo,chain:[],f0:e.f}; }
  else if(s0.ep&&s0.ep.site!==e.site){ if(s0.ep) eps.push(s0.ep);
    s0.ep={slot:e.slot,site:e.site,kind:"switch",writer:lo,chain:[],f0:e.f}; }
  if(s0.ep) s0.ep.chain.push({f:e.f,pre:e.pre,post:e.post,half:e.half,lap:e.lap});
  s0.lastD={s:e.s,f:e.f}; }
for(const s0 of st) if(s0.ep) eps.push(s0.ep);
console.log("  折半执行 "+D.length+" 次 ⇒ 归并进 "+eps.length+" 个「到达段」（一次路由进该类＝一段）");
console.log("  到达段首事件的归类="+ms(cnt(eps,"kind")));
console.log("  归类判据：fresh＝同槽上一次折半之后有站外写手把 $43 写成本段路由类；"+
  "persist＝期间无人改写（＝park 自留，逐 tick 再进同一条例程）；seed＝窗口起点之前播的种；"+
  "selfleave＝改写腿 ph$09957 自己把路由带回倒计时类；anom＝写手写出别的类却仍折半（必须单列）");
if(anom.length) console.log("  ⚠ anom "+anom.length+" 条 前 6="+JSON.stringify(anom.slice(0,6)));
console.log("  每段长度（该段内折半执行次数）分布="+ms(cnt(eps,(x)=>x.chain.length)));
console.log("  按站点的到达段归类="+JSON.stringify(Object.entries(
  eps.reduce((m,x)=>{const k=x.site+" "+x.kind;m[k]=(m[k]||0)+1;return m;},{})).sort()));
console.log("  按槽的到达段数与首段归类="+ms(cnt(eps,(x)=>"s"+x.slot+" "+x.kind)));
console.log("  折半执行按 pre 形态="+ms(cnt(D,(x)=>x.owner+" "+(x.pre===0?(x.post===0?"0→0":"0→"+x.post):(x.post===0?">0→0":">0→"+x.post)))));

/* ── [E2] 新鲜到达的写手归属 ──────────────────────────────────────────────── */
console.log(NL+"## [E2] 每次新鲜到达之前**最后一次把路由写进该类**的写手（＝到达的因）");
const wr=eps.filter((x)=>x.writer&&x.kind!=="seed");
console.log("  有写手可归因的到达段="+wr.length+"/"+eps.length+"  带外播种="+eps.filter((x)=>x.kind==="seed").length);
console.log("  写手分布（例程@站 → 写后的 l7）：");
const wm={}; for(const x of wr){ const k=x.writer.owner+" @"+x.writer.ip+" "+(x.writer.txt||"")+
  " →v=0x"+(x.writer.v||0).toString(16)+"(l7="+l7(x.writer.v||0)+") ["+x.writer.variant+"] 段="+x.site;
  wm[k]=(wm[k]||0)+1; }
{ const we=Object.entries(wm).sort((a,b)=>b[1]-a[1]);
  for(const [k,n] of we.slice(0,25)) console.log("    ×"+String(n).padStart(4)+"  "+k);
  if(we.length>25) console.log("    …其余 "+(we.length-25)+" 类共 "+we.slice(25).reduce((p,x)=>p+x[1],0)+" 段"); }
console.log("  到达写手的语义归属分档="+ms(cnt(wr,(x)=>x.writer.variant)));
console.log("  写手→首次折半的间隔分布（帧）="+ms(cnt(eps.filter((x)=>x.writer),(x)=>"Δf="+(x.f0-x.writer.f))));
console.log("  （间隔 0 帧＝同帧内写完就折半；正数＝写完等下一次路由。这一段是本批要的新证据，"+
  "旧口径只能看到「折半发生了」。）");

/* ── [E3] 尾巴形状：一次到达产生几次非零折半 ─────────────────────────────── */
console.log(NL+"## [E3] 一次到达（装载值＝段首折半的 pre）产生几次**非零折半**");
const tails=eps.map((x)=>{ const nz=x.chain.filter((c)=>c.pre>0); const zz=x.chain.filter((c)=>c.pre===0);
  const mono=x.chain.every((c,i)=>i===0||c.pre===x.chain[i-1].post);
  return {kind:x.kind,site:x.site,head:x.chain[0].pre,nz:nz.length,zz:zz.length,mono:mono?1:0,
    badHalf:x.chain.filter((c)=>!c.half).length}; });
console.log("  段首 pre（＝本次装载的运动距离）→ 非零折半次数 的联合分布="+
  ms(cnt(tails,(x)=>"head="+x.head+" nz="+x.nz+" zz="+x.zz)));
console.log("  非零折半次数分布="+ms(cnt(tails,"nz")));
console.log("  链条自洽：pre 不等于上一次 post 的段="+tails.filter((x)=>!x.mono).length+
  "  post≠(pre>>1) 的折半条数="+tails.reduce((p,x)=>p+x.badHalf,0)+
  "  （两者非 0 说明折半之外还有别的 $0316 写手插在段内，本批的段划分就要重做）");
console.log("  0→0 的占比（P5b28 已知：折半站多数时候只是在熄灭一个已经为零的参数）="+
  D.filter((x)=>x.zero2zero).length+"/"+D.length);
{ const per=new Map(); for(const x of D){ per.set(x.slot,(per.get(x.slot)||0)+1); }
  console.log("  按槽的折半执行="+ms(Object.fromEntries(per))+
    "（槽 0 与槽 2/3 的分工见 P5b26/P5b27：bank2 环与 bank4 环各管一段）"); }

/* ── [E4] 倒计时与改写腿 ──────────────────────────────────────────────────── */
console.log(NL+"## [E4] 倒计时 $55,x：装载→逐 tick dec→到 0 触发改写腿→路由去哪里");
const leg=Y.filter((x)=>x.k==="leg"), ysta=Y.filter((x)=>x.k==="sta");
console.log("  [C]dec 执行="+C.length+" 条  [Y]改写腿入口="+leg.length+"  [Y]表改写 sta="+ysta.length+
  "  ⇒ 表项为 0 被 beq 跳过="+(leg.length-ysta.length)+" 次（＝选择子原样留着，自留在 96–101）");
if(C.length){ const z=C.filter((x)=>x.zero===1);
  console.log("  dec 到 0 的次数="+z.length+"  dec 分布="+ms(cnt(C,(x)=>x.pre+"→"+x.post)));
  const loads=FT.out.filter((x)=>x.own===1&&x.v>0&&x.vpre===0);
  console.log("  $55 装载（0→非零，折叠后）="+loads.length+" 次，装载值分布="+ms(cnt(loads,"v"))+
    "  写手="+ms(cnt(loads,(x)=>(x.ownR||x.ip))));
  /* 段级归属（勘误两则）：① 首版按「该槽最后一次装载」查表，而 dl 存的是**整带**最后一次
   * 装载的事件序，任何早于它的 dec 都配不上 ⇒ advL3 217 条 dec 全部报「未配对」，
   * 装载→dec 的距离分布因此恒为空；② 更根本的是 $55,x 是**多例程共用的计时数组**
   * （本带内 ph$8219/ph$8ab5 inc、ph$9f98/ph$97f2/ph$87ad 与本站 ph$9948 dec、
   * ph$8223/ph$9fba/ph$a02e sta …六个以上站轮写它），跨站做「装载→dec」配对这件事本身
   * 不成立。⇒ 正确口径＝按**同一 dec 站的连续段**读：一次 dec 之前同槽最近的一条 $55 写
   * 若仍是本站的 dec ⇒ 同一次倒数的后续圈；若是别的站 ⇒ 本次倒数从那个站手里接参数。 */
  const tw=FT.out.slice().sort((a,b)=>a.s-b.s);
  const csorted=C.slice().sort((a,b)=>a.s-b.s);
  const srcCnt={}, gaps=[]; let cont=0;
  for(const e of csorted){ let w=null;
    for(let i=tw.length-1;i>=0;i--){ if(tw[i].s<e.s&&tw[i].slot===e.slot){ w=tw[i]; break; } }
    if(!w){ srcCnt["窗口内该槽此前无 $55 写（带外播种）"]=(srcCnt["窗口内该槽此前无 $55 写（带外播种）"]||0)+1; continue; }
    if(KEY5(w.ip)==="ph$09948"){ cont++; continue; }
    const k=(w.ownR||w.ip)+" "+w.txt+" →v="+w.v+" 槽="+e.slot;
    srcCnt[k]=(srcCnt[k]||0)+1; gaps.push(e.s-w.s); }
  console.log("  dec 总数="+csorted.length+"  其中「上一次 $55 写＝本站 dec」（＝同一次倒数的后续圈）="+cont);
  console.log("  倒数的参数来自谁（每段倒数之前最近的一条非同站 $55 写）：");
  for(const [k,n] of Object.entries(srcCnt).sort((a,b)=>b[1]-a[1]).slice(0,10))
    console.log("    ×"+String(n).padStart(4)+"  "+k);
  console.log("  装载→第一次 dec 的事件距离（抽样前 8）="+JSON.stringify(gaps.slice(0,8))); }
if(leg.length){ const tb=DR.tableOf(TBL);
  console.log("  静态表 $9963 定界="+(tb?tb.bound:"未知（值域待动态）")+" 长度="+(tb?tb.length:0));
  const ob=[],mis=[],ok=[]; for(const g of leg){ const yv=(g.vbf-TBL_Y0)&0xff;
    if(tb&&g.vbf<TBL_Y0) ob.push("f"+g.f+" s"+g.slot+" $bf=0x"+g.vbf.toString(16)+"<$12 ⇒ Y 回绕成 "+yv);
    if(tb&&yv>=tb.length) ob.push("f"+g.f+" s"+g.slot+" Y="+yv+" 越出定界 "+tb.length+" ⇒ 读到下一条例程的指令字节");
    if(tb&&yv<tb.length&&tb[yv]!==g.tbl) mis.push("f"+g.f+" Y"+yv+" 动态读到="+g.tbl+" 静态="+tb[yv]);
    ok.push("f"+g.f+" s"+g.slot+" $bf=0x"+g.vbf.toString(16)+" Y="+yv+" 表值="+(g.tbl===null?"?":"0x"+g.tbl.toString(16))+
      " l7="+g.l7+" $55="+g.v55); }
  console.log("  改写腿入口现场：动态表读 vs 静态表 不符="+mis.length+"  $bf/Y 越界="+ob.length);
  if(ob.length) console.log("    越界明细前 6="+JSON.stringify(ob.slice(0,6)));
  if(mis.length) console.log("    不符明细前 6="+JSON.stringify(mis.slice(0,6)));
  console.log("    抽样="+JSON.stringify(ok.slice(0,4)));
  console.log("  改写腿 sta：pre→post 的 l7 迁移（这才是「怎么离开 96–101」）="+
    ms(cnt(ysta,(x)=>x.l7pre+"→"+x.l7post+"(b7post="+x.b7post+")")));
  console.log("    表值分布="+ms(cnt(ysta,(x)=>"0x"+((x.tblv===null||x.tblv===undefined)?"?":x.tblv.toString(16))))+
    "  表值≠写后选择子低 7 位的条数="+ysta.filter((x)=>x.tblv!==undefined&&l7(x.tblv)!==x.l7post).length);
  console.log("    （表值 0 的项根本不会走到 sta ⇒ 与上面的 beq 跳过数互为镜像，两个口径必须能对上）"); }
else console.log("  本带内改写腿 0 次（play1 带内路由从不落进 96–101，与 P5b28 的「第七站 217 次只在 advL3」同形 ⇒ 负面证据）");

/* ── [E5] 内核侧的旁证：折半现场与内核现场的距离参数 ───────────────────────── */
console.log(NL+"## [E5] 内核侧旁证（到达是否真的改变了运动）");
console.log("  [K] 内核入口="+K.length+"  其中现场 d=0（早返）="+K.filter((x)=>x.zero===1).length+
  "  [K0] 显式早返="+K0.length+"  [A] 四臂="+A.length+"（预期 A==K(d>0)："+
  (A.length===K.filter((x)=>x.zero===0).length?"成立":"不成立")+"）");
console.log("  内核现场的 l7 分布="+ms(cnt(K,"cls"))+"  折半 idx 的内核入口="+
  K.filter((x)=>x.cls==="decay"||x.cls==="countdown").length);
console.log("  臂事件的 d 分布="+ms(cnt(A,"d"))+"（非零折半的 d 只会越来越小 ⇒ 尾巴形状在臂事件一侧的独立投影）");

/* ── [E6] 交叉对拍 ────────────────────────────────────────────────────────── */
const GOLD=arg("--golden",null);
if(GOLD){ const rows=rd(GOLD); let n=0,bad=[];
  for(const f of F){ const g=rows[f.f]; if(!g) continue;
    for(let i=0;i<NSLOT;i++){ n++; const want=parseInt(g.dist.substr(i*2,2),16);
      if(want!==f.q316[i]&&bad.length<6) bad.push("f"+f.f+" s"+i+" golden="+want+" 快照="+f.q316[i]); } }
  console.log(NL+"## [E6a] 帧末 $0316 与 v3 golden 对拍：比较 "+n+" 个(帧,槽) 失配 "+bad.length+
    (bad.length?" "+JSON.stringify(bad):""));
  const gK=[]; let gArm=0;
  for(const g of rows){ if(!g.mev||g.f<fLo||g.f>fHi) continue;
    for(const p of g.mev.split(";").filter(Boolean)){ const m=p.match(/^K(\d+):([0-9a-f]{2})([0-9a-f]{2})$/);
      if(m){ gK.push({f:g.f,slot:+m[1],th:parseInt(m[2],16),d:parseInt(m[3],16)}); continue; }
      if(/^T\d+:/.test(p)){ gArm++; continue; } console.log("    ⚠ mev 未识别段："+p); } }
  const kf=(x)=>"f"+x.f+" s"+x.slot+" θ="+(x.th&0x3f).toString(16)+" d="+x.d;
  const ma=cnt(gK,kf), mb=cnt(K,kf);
  const only=(m1,m2)=>{const r=[];for(const k of Object.keys(m1)){const d=(m1[k]||0)-(m2[k]||0);if(d>0)r.push([d,k]);}return r;};
  const oa=only(ma,mb), ob=only(mb,ma);
  console.log("  golden K 多重集（执行流序，不按帧桶）：golden="+gK.length+" 本机="+K.length+
    "  仅 golden="+oa.reduce((p,x)=>p+x[0],0)+"  仅本机="+ob.reduce((p,x)=>p+x[0],0)+
    "  golden 轴写 T="+gArm+" vs 本机 [A]="+A.length+"（预期 T=2×A）"); }
const XC=arg("--xcheck",null);
if(XC){ const Bb=rd(XC); const fB=Bb.filter((x)=>x.t==="F");
  const lo=Math.max(fLo,Math.min(...fB.map((x)=>x.f))), hi=Math.min(fHi,Math.max(...fB.map((x)=>x.f)));
  const inW=(e)=>e.f>=lo&&e.f<=hi;
  console.log(NL+"## [E6b] 与 P5b28 callerparam 交叉对拍  B="+XC+"  同帧窗="+lo+"-"+hi);
  const ka=S.filter(inW), kb=Bb.filter((x)=>x.t==="S"&&inW(x));
  const kf=(x)=>"f"+x.f+" s"+x.slot+" $43="+x.v43+" $0316="+x.v316;
  const only=(m1,m2)=>{const r=[];for(const k of Object.keys(m1)){const d=(m1[k]||0)-(m2[k]||0);if(d>0)r.push([d,k]);}return r;};
  let bad=0; const out=[];
  const rep2=(a,b,label)=>{ const ma=cnt(a,kf), mb2=cnt(b,kf);
    const oa=only(ma,mb2), ob=only(mb2,ma); const sa=oa.reduce((p,x)=>p+x[0],0), sb=ob.reduce((p,x)=>p+x[0],0);
    out.push("  "+label+"：A="+a.length+" B="+b.length+" 仅 A="+sa+" 仅 B="+sb);
    if(oa.length) out.push("    仅 A 抽样="+JSON.stringify(oa.slice(0,4).map((x)=>"×"+x[0]+" "+x[1])));
    if(ob.length) out.push("    仅 B 抽样="+JSON.stringify(ob.slice(0,4).map((x)=>"×"+x[0]+" "+x[1])));
    return sa+sb; };
  bad+=rep2(ka,kb,"[S] 路由现场四元组(f,slot,$43,$0316)");
  bad+=rep2(K.filter(inW),Bb.filter((x)=>x.t==="K"&&inW(x)),"[K] 内核现场四元组(f,slot,θ,d)");
  const fa2=new Map(F.filter(inW).map((x)=>[x.f,x])), fb2=new Map(fB.filter(inW).map((x)=>[x.f,x]));
  let nc=0,ns=0; for(const [f,a] of fa2){ const b=fb2.get(f); if(!b) continue;
    for(let i=0;i<NSLOT;i++){ nc++; if(a.q316[i]!==b.q316[i]) ns++; if(a.q43[i]!==b.q43[i]) ns++; } }
  out.push("  帧末 q316/q43 逐槽：比较 "+nc+" 槽次  不等="+ns); bad+=ns;
  /* 装载一侧：B 侧有 $0316 逐次总线写，本量具只有折半现场 ⇒ 用「段首 pre 必有一次装载写」互校 */
  const Wb=Bb.filter((x)=>x.t==="W"&&x.own===1&&inW(x));
  const missHead=[]; for(const ep of eps){ const h=ep.chain[0];
    if(!h) continue; const w=Wb.find((x)=>x.slot===ep.slot&&x.v===h.pre&&x.s<D.find((q)=>q.f===h.f&&q.slot===ep.slot).s);
    if(!w&&h.pre>0&&ep.kind!=="seed") missHead.push("段首 f"+h.f+" s"+ep.slot+" pre="+h.pre+" 在 B 侧找不到装载写"); }
  out.push("  到达段首的装载配对：段 "+eps.length+" 个，段首 pre>0 却在 B 侧找不到同值装载写="+missHead.length+
    (missHead.length?" 前 4="+JSON.stringify(missHead.slice(0,4)):"")+"（找得到＝装载与折半是两套量具看到的同一件事）");
  console.log(out.join(NL));
  console.log("  双向缺失合计="+bad+(bad===0?"（两套独立量具在同一帧窗、同一监视面上给出同一份事实）":""));
  /* [E6c] 段链条断裂处的那个非零 pre 是谁写进来的。两套量具的 seq 空间不同 ⇒ 只能在**帧区间**里找，
   * 取该槽在 (上一次折半帧, 本次折半帧] 内最后一条 v==pre 的 $0316 写入；bank 由 phys 判。*/
  console.log(NL+"## [E6c] 段链条断裂处的装载写手（B 侧 $0316 逐次写入给的答案）");
  const W316=Bb.filter((x)=>x.t==="W"&&x.own===1&&inW(x));
  const brk=[]; for(const ep of eps) for(let i=1;i<ep.chain.length;i++){ const a=ep.chain[i-1], b=ep.chain[i];
    if(b.pre!==a.post) brk.push({slot:ep.slot,fA:a.f,fB:b.f,post:a.post,pre:b.pre,site:ep.site}); }
  console.log("  断裂点="+brk.length+" 处（＝段内除折半之外还有别的 $0316 写手插进来）");
  const bw={}; const notf=[];
  for(const x of brk){ const cands=W316.filter((w)=>w.slot===x.slot&&w.f>x.fA&&w.f<=x.fB&&w.v===x.pre);
    const w=cands.length?cands[cands.length-1]:null;
    if(!w){ notf.push("s"+x.slot+" f"+x.fA+"→f"+x.fB+" pre="+x.pre); continue; }
    const ph=parseInt(String(w.ip).slice(3),16); const bank=ph>=0x18000?"bk6":(ph>=0x10000?"bk4":"bk2");
    const k=w.ownR+" @"+KEY5(w.ip)+" ["+w.txt+"] bank="+bank; bw[k]=(bw[k]||0)+1; }
  console.log("  断裂处装载写手分布="+topS(bw,14));
  console.log("  在 B 侧找不到同值装载写的断裂点="+notf.length+(notf.length?" 前 6="+JSON.stringify(notf.slice(0,6)):"")+
    "（帧窗切割或写手在 B 侧监视面之外，单列不并入）"); }

/* ── [E7] 小结 ────────────────────────────────────────────────────────────── */
console.log(NL+"## [E7] 小结（折半的到达条件）");
console.log("  静态侧（tools/decayreach_static.js [W1]）：两条折半站在各自例程内**无条件**执行 ⇒ 问题只在路由怎么进这两个 idx、怎么留在那儿。");
console.log("  动态侧本层给三段：到达 vs 持续 [E1]、到达的写手 [E2]、尾巴形状 [E3]，以及离开 96–101 的改写腿 [E4]。");
console.log("  零规则落地：候选派发模型仍不命名 R-MOVE-2，Game::tick() 不连接；调度/槽扫描门/运动派发候选/选择子与参数生命周期/运动数值(R-MOVE-1) 五层继续分开。");
