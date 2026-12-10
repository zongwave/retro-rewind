"use strict";
/* P5b29 折半的**到达条件** 动态层采集器（纯取证，零规则落地；不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden/idiom）。
 *
 * P5b28 留下一条未闭合：**折半的到达条件**。静态层（tools/decayreach_static.js）已证
 * 两条折半站（ph$081ce sta $0316,X / ph$09959 lsr $0316,X）在各自例程内**无条件**执行
 * （删站后入口到不了任何出口），所以「什么状态才折半」等价于「路由选择子 $43,x 怎么落进
 * idx0 与 idx96–101，以及怎么留在那儿」。本量具把这三条独立观测通道放进同一条事件流：
 *   ① 选择子 $43..$49 的**每一次总线写入**（写手指令址＋归属例程＋pre/post）＝到达的因；
 *   ② 两条折半站的**逐次执行**（pre→post，含 0→0）＝到达的果；
 *   ③ 倒计时 $55..$5b 的每一次写入 ＋ 改写腿（ph$0994c 腿入口／ph$09957 sta）＝离开的条件。
 * 与 P5b28 callerparam 的分工：那边记「参数怎么写」，这边记「选择子怎么写＋折半站跑没跑」；
 * 两边共有 [S]/[K] 两层，用于同帧窗交叉对拍（不是重复采集，是两套量具互相制衡）。
 * 事件层：
 *   [S] 路由现场＝bank2 扫描环 ph$08065(jsr $80ad) 之前的该槽现场（含 l7/b7/$55/$6c）
 *   [H] 128 个 handler 入口（向量表去重）现场
 *   [D] 折半站逐次执行：ph$081ce(sta $0316,X) 与 ph$09959(lsr $0316,X)，记 pre→post
 *   [K] 内核 $9E38 入口（槽=$19）＋ caller；[K0] $9E3F 早返；[A] 四臂
 *   [P] $43..$49 每一次总线写入；[T] $55..$5b 每一次总线写入
 *   [Y] 改写腿：ph$0994c 腿入口（记 $bf 与 Y）；ph$09957 表改写 sta 真执行（记表值）
 *   [F] 帧末七槽快照（q43/q55/q316/q6c）——独立于总线写钩的第二观测通道
 * 用法: node tools/decayreach.js [--tape tape_play1] --frames 6000 --win 3227-6000 --json /tmp/d.jsonl
 *       干预：--wkeep <写手phys> [--wframe F]（写手冻结）／
 *             --fld <基址> --at F --slot S --and|--or|--mov 0x.. [--each|--band|--ge]
 *             （--ge＝落在 frame>=F 的第一个该槽路由现场；不加则要求精确帧，帧号落在
 *              该槽未被路由的帧上会**静默不触发**——P5b30 勘误） */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const N=parseInt(arg("--frames","6000"),10);
const [S0,S1]=arg("--win","3227-6000").split("-").map((v)=>parseInt(v,10));
const inWin=(f)=>f>=S0&&f<S1;
const TAPE=arg("--tape","tape_play1");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const DR=require("./decayreach_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const logs=[],miss=[]; let seq=0, ic=0;
const NSLOT=7, D316=0x0316, A3=0x43, A55=0x55, A6C=0x6c, ABF=0xbf, C3C=0x3c;
const SCAN_JS=0x08065, KER=SS.MOTION_KERNEL, K0=0x9e3f, ARMS=[0x09ecb,0x09ed2,0x09ed9,0x09ee0];
const DECAY=[{ph:0x081ce,owner:"slot_decay_tail_81ca",form:"lda/lsr/sta（1 条总线写）"},
             {ph:0x09959,owner:"state60_65_countdown_9933",form:"lsr $0316,X（真 RMW，2 条总线写）"}];
const CD_LEG=0x0994c, CD_STA=0x09957, CD_DEC=0x09948;      /* 改写腿入口／表改写 sta／倒计时 dec */
const TBL=0x9963, TBL_Y0=0x12;                              /* 表 $9963,Y，Y=$bf,x−$12 */
const l7=(v)=>v&0x7f, b7=(v)=>(v&0x80)?1:0;
const clsOf=(v)=>l7(v)===0?"decay":((l7(v)>=96&&l7(v)<=101)?"countdown":"other");
/* ── 静态侧自检：挂点必须落在预期指令上 ─────────────────────────────────────── */
{ const chk=(ph,want)=>{ const d=SS.dec(ph);
    if(!(d.len>0&&d.mn===want)) throw new Error("挂点自检失败 ph$"+ph.toString(16)+" 应为 "+want+"，实为 "+(d.text||"?")); };
  chk(SCAN_JS,"jsr"); chk(KER,"ldy"); chk(CD_DEC,"dec"); chk(CD_LEG,"lda"); chk(CD_STA,"sta");
  for(const q of DECAY) chk(q.ph,q.ph===0x081ce?"sta":"lsr");
  for(const a of ARMS) if(!(SS.dec(a).len>0)) throw new Error("四臂挂点自检失败 ph$"+a.toString(16));
  if(DR.MOTION_IDX_SET===undefined) throw new Error("静态层未导出 MOTION_IDX_SET"); }
/* ── 挂钩 ＋ lap（tick 轴口径同 P5b12/P5b28）───────────────────────────────── */
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ miss.push({neg:"no_compiled_shell",ph:"ph$"+ph.toString(16)}); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
let frame=0, lap=-1; const oe=cpu.onEnd;
cpu.onEnd=()=>{ ic++; if(cpu.pc===0xed88&&cpu.physOf(cpu.pc)===0x10000+cpu.pc) lap++; if(oe) oe(); };
const callInfo=(lv)=>{ const sp=cpu.sp&0xff;
  const r=(m[0x100|((sp+2+2*lv)&0xff)]<<8)|m[0x100|((sp+1+2*lv)&0xff)]; if(!r) return null;
  const jsrPh=cpu.physOf((r-2)&0xffff);   /* JSR 返回址＝JSR 址+2（P5b28 勘误②） */
  return {r:r.toString(16),ph:jsrPh>=0?"ph$"+jsrPh.toString(16):null,
    own:jsrPh>=0?((SS.routineAt(jsrPh)||{}).name||null):null}; };
const snap=(X)=>({v43:m[A3+X],b7:b7(m[A3+X]),l7:l7(m[A3+X]),cls:clsOf(m[A3+X]),
  v316:m[D316+X],v55:m[A55+X],v6c:m[A6C+X],vbf:m[ABF+X],v3c:m[C3C+X]});
/* ── [S] 路由现场（＋入口字段干预）──────────────────────────────────────────── */
const IV=(arg("--fld",null)===null)?null:{base:NUM(arg("--fld",String(A3))),at:NUM(arg("--at","0")),
  slot:NUM(arg("--slot","0")),ge:argv.includes("--ge"),and:arg("--and",null)===null?null:NUM(arg("--and","0xff")),
  or:arg("--or",null)===null?null:NUM(arg("--or","0")),mov:arg("--mov",null)===null?null:NUM(arg("--mov","0")),
  each:argv.includes("--each"),band:argv.includes("--band")};
let ivFired=0;
function applyIv(X){ if(!IV||X!==IV.slot) return null;
  /* 勘误（P5b30）：--at F 是**精确帧**，而路由现场只在该槽真被扫描环读到时才存在。
   * 某带某槽只在奇数帧被路由时，--at 一个偶数帧会让干预**静默不触发**：六条「干预」跑出来
   * 是六份相同的基线（sha 全同），且假手术照样全绿＝假通过。故加 --ge＝落在 frame>=F 的
   * 第一个该槽路由现场，并在末尾对 ivFired==0／wfltHit==0 显式报警。 */
  if(!IV.band&&(IV.ge?frame<IV.at:frame!==IV.at)) return null;
  if(!IV.each&&!IV.band&&ivFired) return null;
  const addr=IV.base+X, pre=m[addr]; let post=pre;
  if(IV.and!==null) post=pre&IV.and; else if(IV.or!==null) post=pre|IV.or; else post=IV.mov;
  post&=0xff; m[addr]=post; ivFired++;
  logs.push({s:seq++,t:"IV",f:frame,lap,ic,slot:X,addr,pre,post,chan:"entry"});
  return {pre,post}; }
let sEv=0;
hook(SCAN_JS,(c,orig)=>{ const Y=c.y, es=seq++, sn=inWin(frame)?snap(Y):null;
  const iv=sn?applyIv(Y):null; orig(c); if(!sn) return; sEv++;
  logs.push({s:es,t:"S",f:frame,lap,ic,slot:Y,X:c.x,...sn,
    v43post:m[A3+Y],l7post:l7(m[A3+Y]),...(iv?{iv:1}:{})}); });
/* ── [H] handler 入口现场 ───────────────────────────────────────────────────── */
const seenH=new Set(); let hEv=0;
for(let h=0;h<128;h++){ const log=SS.handlerEntry(h);
  if(log<0x8000||log>=0xa000||seenH.has(log)) continue; seenH.add(log);
  const ok=hook(log,(c,orig)=>{ const X=c.x, es=seq++, sn=inWin(frame)?snap(X):null;
    const ci0=inWin(frame)?callInfo(0):null; orig(c); if(!sn) return; hEv++;
    logs.push({s:es,t:"H",f:frame,lap,ic,h,hph:"ph$"+log.toString(16),slot:X,...sn,c0:ci0}); });
  if(!ok) miss.push({neg:"H_hook_fail",h,ph:"ph$"+log.toString(16)}); }
/* ── [D] 折半站逐次执行（本批核心：果的一侧）───────────────────────────────── */
let dEv=0; const dCnt={};
for(const q of DECAY){ const ok=hook(q.ph,(c,orig)=>{ const X=c.x, es=seq++;
    const pre=inWin(frame)?m[D316+X]:0; orig(c); if(!inWin(frame)) return;
    const post=m[D316+X]; dEv++; dCnt[q.ph]=(dCnt[q.ph]||0)+1;
    logs.push({s:es,t:"D",f:frame,lap,ic,site:"ph$"+q.ph.toString(16),owner:q.owner,form:q.form,
      slot:X,pre,post,half:(post===((pre>>1)&0xff))?1:0,zero2zero:(pre===0&&post===0)?1:0,
      v43:m[A3+X],l7:l7(m[A3+X]),cls:clsOf(m[A3+X]),v55:m[A55+X],v6c:m[A6C+X],c0:callInfo(0)}); });
  if(!ok) miss.push({neg:"D_hook_fail",ph:"ph$"+q.ph.toString(16)}); }
/* ── [Y] 倒计时改写腿（离开 96–101 的唯一静态通道）──────────────────────────── */
let yLeg=0,ySta=0;
hook(CD_DEC,(c,orig)=>{ const es=seq++, X=c.x, pre=m[A55+X]; orig(c); if(!inWin(frame)) return;
  logs.push({s:es,t:"C",f:frame,lap,ic,slot:X,pre,post:m[A55+X],zero:m[A55+X]===0?1:0}); });
hook(CD_LEG,(c,orig)=>{ const es=seq++, X=c.x, bf=m[ABF+X]; orig(c); if(!inWin(frame)) return; yLeg++;
  logs.push({s:es,t:"Y",f:frame,lap,ic,k:"leg",slot:X,vbf:bf,y:(bf-TBL_Y0)&0xff,
    tbl:(TBL+((bf-TBL_Y0)&0xff))<0x10000?SS.P[TBL+((bf-TBL_Y0)&0xff)]:null,   /* bank2 phys==log，不再减 0x8000 */
    l7:l7(m[A3+X]),v55:m[A55+X]}); });
hook(CD_STA,(c,orig)=>{ const es=seq++, X=c.x, v=c.a;   /* ph$09957 sta $43,X ⇒ 待写值＝挂点时刻的 A（勘误：首版误取 m[0x3e]）*/
  /* 勘误（本批）：pre/l7pre 必须在 orig 之前取。首版整条记录都在 orig 之后读内存，
   * 于是 pre==post、l7pre==l7post，「改写腿怎么离开 96–101」这条最想要的迁移
   * 一旦真发生也会被读成「没有迁移」。两带 sta=0 条 ⇒ 已入库计数与 sha 不受此影响。 */
  const pre43=m[A3+X], l7p=l7(m[A3+X]); orig(c); if(!inWin(frame)) return; ySta++;
  logs.push({s:es,t:"Y",f:frame,lap,ic,k:"sta",slot:X,pre:pre43,tblv:v,
    l7pre:l7p,l7post:l7(m[A3+X]),b7post:b7(m[A3+X]),vbf:m[ABF+X]}); });
/* ── [K]/[K0]/[A] 内核与四臂（与 P5b28 同判据，供交叉对拍）────────────────── */
let kEv=0,k0Ev=0,aEv=0;
hook(KER,(c,orig)=>{ const es=seq++, sl=m[0x19], d=m[D316+sl], ci0=callInfo(0);
  orig(c); if(!inWin(frame)) return; kEv++;
  logs.push({s:es,t:"K",f:frame,lap,ic,slot:sl,d,th:m[0x030f+sl],zero:d===0?1:0,
    v43:m[A3+sl],l7:l7(m[A3+sl]),cls:clsOf(m[A3+sl]),v55:m[A55+sl],v6c:m[A6C+sl],c0:ci0}); });
hook(K0,(c,orig)=>{ const es=seq++, sl=m[0x19]; orig(c); if(!inWin(frame)) return; k0Ev++;
  logs.push({s:es,t:"K0",f:frame,lap,ic,slot:sl,d:m[D316+sl],th:m[0x030f+sl]}); });
for(const a of ARMS){ hook(a,(c,orig)=>{ const es=seq++, sl=m[0x19], dd=m[D316+sl];
    orig(c); if(!inWin(frame)) return; aEv++;
    logs.push({s:es,t:"A",f:frame,lap,ic,slot:sl,arm:"ph$"+a.toString(16),d:dd,th:m[0x030f+sl],
      xlo:m[0xa4+sl],xhi:m[0x77+sl],xh:m[0x80+sl]}); }); }
/* ── [P]/[T] 选择子与倒计时的总线写入 ＋ 写手冻结 ───────────────────────────── */
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
function resolveAt(ph,addr,x,y){ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue;
    const d=SS.dec(ip); if(!d||d.len!==l||!d.mn||!WR.has(d.mn)) continue;
    const md=d.md; let ea=null;
    if(md==="z") ea=d.zp; else if(md==="X"||md==="Z") ea=(d.zp+x)&0xff; else if(md==="Y") ea=(d.zp+y)&0xff;
    else if(md==="a") ea=d.abs; else if(md==="A") ea=(d.abs+x)&0xffff; else if(md==="B") ea=(d.abs+y)&0xffff;
    if(ea===null||((ea&0xffff)!==addr)) continue;
    const base=(md==="a"||md==="A"||md==="B")?d.abs:d.zp;
    const idx=(md==="X"||md==="Z")?"X":(md==="Y"?"Y":"");
    return {ip,txt:d.text,mn:d.mn,md,base,idx}; }
  return null; }
const RMW=/^(lsr|asl|rol|ror|inc|dec)$/;
const WFLT=[];
for(let i=0;i<argv.length;i++) if(argv[i]==="--wkeep"){ const nxt=argv.indexOf("--wkeep",i+1);
  const seg=argv.slice(i,nxt<0?argv.length:nxt); const k=seg.indexOf("--wframe");
  WFLT.push({ph:NUM(seg[1]),frame:k>=0?NUM(seg[k+1]):null}); }
let pEv=0,tEv=0,unresP=0,unresT=0,siteMissP=0,siteMissT=0,wfltHit=0,ownP=0,ownT=0,rmwPairP=0,rmwPairT=0;
const missByP={},missByT={},unresByP={};
let lastWPh=-1,lastWTs=-1;
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  const inF=inWin(frame);
  const isP=inF&&addr>=A3&&addr<A3+NSLOT, isT=inF&&addr>=A55&&addr<A55+NSLOT;
  if(!isP&&!isT) return ow(addr,value);
  const pc=cpu.pc, ph=cpu.physOf(pc), r=resolveAt(ph,addr,cpu.x,cpu.y), ip=r?r.ip:null;
  const ownR=ip!==null?(SS.routineAt(ip)||{}).name:null;
  let v=value;
  const wf=(WFLT.length&&ip!==null)?WFLT.find((x)=>x.ph===ip&&(x.frame===null||x.frame===frame)):null;
  if(wf){ if(v!==m[addr]){ wfltHit++;
      logs.push({s:seq++,t:"IV",f:frame,lap,ic,ip:"ph$"+ip.toString(16),addr,
        slot:isP?addr-A3:addr-A55,arr:isP?"43":"55",pre:m[addr],from:value,to:m[addr],
        keep:true,chan:"wfilter"}); }
    v=m[addr]; }
  const baseR=r?r.base:null, ownArr=(isP&&baseR===A3)||(isT&&baseR===A55);
  /* 两个槽号必须分开记：slotI＝**写指令自身基址**给出的槽（语义归属，P5b28 勘误③），
   * slot＝**物理地址减数组基址**（＝这一格真的是哪个槽）。本钩子只在两段地址窗口内触发 ⇒ psl 恒在 0..6。
   * 首版只有一个 slot 且按自身基址算，于是 bank4 的 sta $45,X 写 $45/$46（P5b26 A4 已证＝同一批槽数组、
   * 索引＝槽−2，即物理槽 2/3）被记成槽 0/1，路由到达的按槽归属整体错位。*/
  const slotI=Number.isInteger(baseR)?(addr-baseR):(isP?addr-A3:addr-A55);
  const slot=isP?(addr-A3):(addr-A55);
  /* RMW 回写腿（P5b28 勘误①）：同一条指令在同一次执行里连写两次 ⇒ 第二条不算新事件 */
  const isRmw=!!(r&&RMW.test(r.mn||""));
  /* RMW 回写腿（P5b28 勘误①）：同一次指令执行连写两条总线写（第一条把读回的原值假写回去）。
   * 本层只标腿号：leg=1 首腿（值＝原值，假写）／leg=2 终值腿；执行数＝leg=1 的条数。
   * 折叠判据与取值一律交给分析器（沿用 paramleg2.foldRMW 的签名，避免两处口径分家）。*/
  let rmwLeg=0;
  if(isRmw){ if(ip===lastWPh&&ic===lastWTs){ rmwLeg=2; } else { rmwLeg=1; lastWPh=ip; lastWTs=ic;
      if(isP)rmwPairP++; else rmwPairT++; } }
  const L={s:seq++,t:isP?"P":"T",f:frame,lap,ic,slot,addr,vpre:m[addr],v,
    slotI,pc:ph>=0?("ph$"+ph.toString(16)):null,a:cpu.a,x:cpu.x,y:cpu.y,ownR:ownR||null,
    ip:ip!==null?("ph$"+ip.toString(16)):"?",txt:r?r.txt:"(未反解)",
    mn:r?(r.mn||""):"",rmw:rmwLeg,
    base:Number.isInteger(baseR)?("0x"+baseR.toString(16)):"?",own:ownArr?1:0,idx:r?(r.idx||""):""};
  /* 勘误：这三个字段在 ow() 之前取，是**写前**现场；首版命名成 v43slot/l7/b7，
   * 读起来像「这个站写出的值是 l7=0」，而本批的整个问题恰恰是「谁把路由**写成**折半 idx」——
   * 反向解读会直接造出假结论。改名成 *pre 并补上写入值自身的 l7v/b7v/clsV（到达判据只能用后者）。*/
  if(isP){ L.v43pre=m[A3+slot]; L.l7pre=l7(m[A3+slot]); L.b7pre=b7(m[A3+slot]);
    L.l7v=l7(v); L.b7v=b7(v); L.clsV=clsOf(v); }
  if(isT){ L.clsV=clsOf(v); }
  if(!ownArr){ /* 同址异变量：基址不是本数组 ⇒ 不算选择子/倒计时写入（P5b28 勘误③） */ }
  else if(!r){ if(isP){unresP++; const k="pc ph$"+ph.toString(16)+" addr$"+addr.toString(16);
      unresByP[k]=(unresByP[k]||0)+1; } else unresT++; }
  else if(!siteArrHas(isP,isT,ip)){ if(isP){siteMissP++; const k="ip ph$"+ip.toString(16)+" routine "+(ownR||"?");
      missByP[k]=(missByP[k]||0)+1; } else {siteMissT++;
      const k="ip ph$"+ip.toString(16)+" routine "+(ownR||"?"); missByT[k]=(missByT[k]||0)+1; } }
  L.c0=callInfo(0); L.c1=callInfo(1);
  if(isP){ pEv++; if(ownArr) ownP++; } else { tEv++; if(ownArr) ownT++; }
  logs.push(L); return ow(addr,v); };
/* 静态普查集合（键一律 KEY5 归一化：ph$81eb 与 ph$081eb 是同一把键） */
const KEY5=(ph)=>"ph$"+ph.toString(16).padStart(5,"0");
const SITES43=new Set(DR.SITES43.map((x)=>KEY5(x.ph)));
const SITES55=new Set(DR.SITES55.map((x)=>KEY5(x.ph)));
const PROV43=new Set(DR.SITES43_PROVEN.map((x)=>KEY5(x.ph)));
const PROV55=new Set(DR.SITES55_PROVEN.map((x)=>KEY5(x.ph)));
function siteArrHas(isP,isT,ip){ if(ip===null) return false; const k=KEY5(ip);
  return isP?SITES43.has(k):SITES55.has(k); }
if(!DR.SITES43.length||!DR.SITES55.length) throw new Error("静态层普查为空");
if(!(DR.MOTION_IDX_SET.has(0)&&DR.MOTION_IDX_SET.has(96)))
  throw new Error("MOTION_IDX_SET 不含折半 idx0/96，静态层导出与预期不符");
/* ── [F] 帧末快照 ＋ 主循环 ─────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f);
  if(pk) for(const [a,v] of pk){ if(inWin(f)&&((a>=A3&&a<A3+NSLOT)||(a>=A55&&a<A55+NSLOT)))
      logs.push({s:seq++,t:"PK",f,lap,ic,addr:a,vpre:m[a],v,slot:(a>=A3?a-A3:a-A55),
        arr:(a>=A3?"43":"55")});
    m[a]=v; }
  ours.frame();
  if(inWin(f)){ const q43=[],q55=[],q16=[],q6c=[]; for(let i=0;i<NSLOT;i++){ q43.push(m[A3+i]);
      q55.push(m[A55+i]); q16.push(m[D316+i]); q6c.push(m[A6C+i]); }
    logs.push({s:seq++,t:"F",f,lap,ic,q43,q55,q316:q16,q6c}); } }
logs.sort((a,b)=>a.s-b.s);
const out=arg("--json","/tmp/decayreach.jsonl");
fs.writeFileSync(out,logs.map((l)=>JSON.stringify(l)).join("\n")+"\n");
const cs={}; for(const l of logs) cs[l.t]=(cs[l.t]||0)+1;
const callerCnt={}; for(const l of logs) if(l.t==="K"){ const k=(l.c0&&l.c0.r)?("ret$"+l.c0.r+"@"+(l.c0.ph||"?")):"(null)";
  callerCnt[k]=(callerCnt[k]||0)+1; }
const dSiteCnt={}; for(const l of logs) if(l.t==="D") dSiteCnt[l.site]=(dSiteCnt[l.site]||0)+1;
const dCls={}; for(const l of logs) if(l.t==="D"){ const k=l.owner+" cls="+l.cls; dCls[k]=(dCls[k]||0)+1; }
const wCls={}; for(const l of logs) if(l.t==="P"&&l.own===1){ const k=(l.ownR||l.ip)+" 写后l7="+l.l7v; wCls[k]=(wCls[k]||0)+1; }
console.log("tape="+TAPE+" frames="+N+" win="+S0+"-"+S1+"（上界开区间）"+
  (IV?"  干预[entry]=$"+IV.base.toString(16)+" f"+IV.at+" s"+IV.slot+" "+(IV.and!==null?"and=":IV.or!==null?"or=":"mov=")+
    "0x"+((IV.and!==null?IV.and:(IV.or!==null?IV.or:IV.mov)).toString(16))+(IV.band?" 整带":(IV.each?" 每圈":" 单次")):"")+
  (WFLT.length?"  干预[writer]="+WFLT.map((x)=>"ph$"+x.ph.toString(16)+(x.frame!==null?"@f"+x.frame:" 整带")).join(" "):""));
console.log("  事件计数="+JSON.stringify(Object.entries(cs).sort()));
console.log("  挂钩缺失="+miss.length+(miss.length?" "+JSON.stringify(miss.slice(0,8)):""));
console.log("  [S]路由="+sEv+"  [H]handler入口="+hEv+"（去重 "+seenH.size+" 址）  [D]折半站执行="+dEv+
  " "+JSON.stringify(Object.entries(dSiteCnt).sort())+"  [K]内核="+kEv+"  [K0]早返="+k0Ev+"  [A]四臂="+aEv);
console.log("  [C]倒计时 dec="+logs.filter((l)=>l.t==="C").length+"  [Y]改写腿入口="+yLeg+"  [Y]表改写 sta="+ySta+
  "（腿入口−sta＝表项为 0 被 beq 跳过的次数 "+(yLeg-ySta)+"）");
console.log("  [P]$43 总线写="+pEv+"（基址＝$43 的选择子写入 "+ownP+"／同址异变量 "+(pEv-ownP)+
  "）未反解="+unresP+" 站点不在静态普查="+siteMissP+"  RMW 执行数(首腿)/总线写条数="+rmwPairP+
  "  普查站点 "+DR.SITES43.length+" 条（已证对齐 "+DR.SITES43_PROVEN.length+" 条）");
console.log("  [T]$55 总线写="+tEv+"（基址＝$55 的倒计时写入 "+ownT+"／同址异变量 "+(tEv-ownT)+
  "）未反解="+unresT+" 站点不在静态普查="+siteMissT+"  RMW 执行数(首腿)="+rmwPairT);
console.log("  折半站执行按 cls="+JSON.stringify(Object.entries(dCls).sort()));
console.log("  干预写入次数="+wfltHit+"  入口干预触发="+ivFired);
if(IV&&ivFired===0) console.log("  !!警告 入口干预从未触发（该槽在请求帧没有路由现场；改用 --ge 落在下一个路由现场）⇒ 本批 L3 不成立");
if(WFLT.length&&wfltHit===0) console.log("  !!警告 写手冻结从未命中（写手址或 --wframe 不对）⇒ 本批 L3 不成立");
if(Object.keys(missByP).length) console.log("  [P]站点未登记明细="+JSON.stringify(Object.entries(missByP).sort((a,b)=>b[1]-a[1]).slice(0,12)));
if(Object.keys(missByT).length) console.log("  [T]站点未登记明细="+JSON.stringify(Object.entries(missByT).sort((a,b)=>b[1]-a[1]).slice(0,12)));
if(Object.keys(unresByP).length) console.log("  [P]未反解明细="+JSON.stringify(Object.entries(unresByP).sort((a,b)=>b[1]-a[1]).slice(0,8)));
console.log("  caller 分布(K 的栈顶返回址)="+JSON.stringify(Object.entries(callerCnt).sort((a,b)=>b[1]-a[1])));
const gapP=new Map(),gapT=new Map();
for(const l of logs){ if(l.t!=="P"&&l.t!=="T") continue; if(!l.own) continue;
  if(typeof l.ip!=="string"||!l.ip.startsWith("ph$")) continue;
  const kk="ph$"+parseInt(l.ip.slice(3),16).toString(16).padStart(5,"0");   /* L.ip 是字符串，须按 16 进制解析并 KEY5 归一化 */
  const g=l.t==="P"?gapP:gapT; if(l.t==="P"?PROV43.has(kk):PROV55.has(kk)) continue;
  g.set(kk,(g.get(kk)||0)+1); }
console.log("  带内写手站中不在**已证且对齐**子集＝[P]"+gapP.size+" 站/写 "+gapP.size+" 站 "+
  JSON.stringify([...gapP.entries()].sort())+"  [T]"+gapT.size+" 站 "+JSON.stringify([...gapT.entries()].sort()));
console.log("  $43 写手分布(前 14)="+JSON.stringify(Object.entries(wCls).sort((a,b)=>b[1]-a[1]).slice(0,14)));
