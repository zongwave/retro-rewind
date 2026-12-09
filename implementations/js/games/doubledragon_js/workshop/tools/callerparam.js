"use strict";
/* P5b28 运动内核 **caller 站参数生命周期** 动态层采集器（纯取证，零规则落地；
 * 不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden/idiom）。
 *
 * 只答一件事：**每一次内核调用，它的距离参数 d=$0316 与角度参数 θ=$030F 是从哪里来的**——
 * 把「路由现场 → handler 入口 → 中途的参数写入 → 内核入口（含 caller）→ 内核之后」放进同一条事件流，
 * 每条参数写入都带写手指令址、归属例程、静态值来源与**按该来源当场算出的预测值**。
 * P5b13 的 motion_paramlife 已经做过 d 一侧的「写手＋值来源＋预测值」，本量具的增量是：
 *   ① θ=$030F 一侧同形状入册（P5b13 只有 d 与 $43，角度从未有写手表）；
 *   ② 内核入口记 **caller**（栈顶返回址＋该 JSR 的 phys 与归属例程），caller 用静态层的 ret−2 换算；
 *   ③ 每一次写入带 c0/c1 硬件返回址链，供「这次写发生在哪个 handler 的执行区间内」归因；
 *   ④ 帧末快照同时给 d/θ/$43/$3c 七槽，影子重放与 [S]/[H]/[K] 现场三方对拍；
 *   ⑤ 干预口两条：写手冻结（--wkeep，裁决「这条装载是不是必需」）与入口字段注入（--fld，
 *      裁决「换一个 handler 索引会怎样」），各配一次假手术先立口径。
 * 事件层（各记各的，谁也不给谁代证）：
 *   [S] 路由现场＝bank2 扫描环 ph$08065(jsr $80ad) **之前**的该槽现场（orig 之前取，P5b23 勘误①）
 *   [H] 128 个 handler 入口（$80CA 向量表去重；索引×2 定标，P5b9 勘正）现场
 *   [K] 内核 $9E38 入口（槽号=$19；d/θ 在 orig 之前取）＋ caller；[K0] $9E3F 早返落点
 *   [A] 四臂 $9ECB/$9ED2/$9ED9/$9EE0（＝内核没早退、真做了坐标写回的机器见证）
 *   [W] $0316 每一次总线写入；[V] $030F 每一次总线写入（两条数组同判据、分开计数）
 *   [F] 帧末七槽快照（独立于总线写钩的第二观测通道）；[PK] 磁带 poke
 * 用法: node tools/callerparam.js [--tape tape_play1] --frames 6000 --win 3227-6000 --json /tmp/c.jsonl
 *       干预：--wkeep <写手phys> [--wframe F] ／ --wfilter <phys> --wclear <掩码> --wset <掩码>
 *             --fld 0x43 --at F --slot S --and 0x7f（或 --or 0x80）[--each|--band] */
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
const PL=require("./paramleg_static.js");
const CPS=require("./callerparam_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const logs=[],miss=[]; let seq=0, ic=0;
const NSLOT=7, D316=0x0316, D30F=0x030f, A3=0x43, C3C=0x3c, SCAN_JS=0x08065;
const KER=SS.MOTION_KERNEL, K0=0x9e3f, ARMS=[0x09ecb,0x09ed2,0x09ed9,0x09ee0];
/* ── 静态侧自检：量具挂点必须落在预期的指令上 ───────────────────────────────── */
{ const d=SS.dec(SCAN_JS); if(!(d.len>0&&d.mn==="jsr")) throw new Error("扫描环挂点自检失败 ph$08065");
  const dk=SS.dec(KER); if(!(dk.len>0&&dk.mn==="ldy")) throw new Error("内核入口挂点自检失败：$9E38 应为 LDY $19，实为 "+dk.text);
  for(const a of ARMS){ const da=SS.dec(a); if(!(da.len>0)) throw new Error("四臂挂点自检失败 ph$"+a.toString(16)); } }
/* 写手指令→静态站表（两张数组分开，键＝写指令 phys）。θ 侧用本批静态层的形态普查，
 * d 侧优先用 P5b25 的已证站表（与已发表口径同源），两侧都留 src.kind 供预测值复算。*/
const SITE316=new Map(PL.SITES.map((s)=>[s.ph,s]));
function site316At(ip){ const s=SITE316.get(ip); if(!s) return null;
  return {txt:s.txt,kind:s.src.kind,val:s.src.val,expr:s.src.expr,pred:s.src.pred,
    base:s.src.base,leg:s.leg,mode:s.mode,routine:s.routine,ip:"ph$"+ip.toString(16)}; }
const S30=CPS.formCensus(D30F).filter((x)=>x.aligned&&x.inProven);
const SITE30F=new Map(S30.map((x)=>{ const r=SS.routineByName.get(x.routine);
  const q=r?CPS_paramSrc(r,x.ph):null;
  return [x.ph,{txt:x.txt,kind:q?q.kind:"?",val:q?q.val:undefined,expr:q?(q.expr||""):"",
    pred:q?q.pred:undefined,base:q?q.base:undefined,vbase:q?q.vbase:undefined,vmd:q?q.vmd:undefined,
    routine:x.routine,ip:"ph$"+x.ph.toString(16)}]; }));
/* 值来源判据与静态层**共用同一个函数**（不能在这里另写一套，否则两张表的 kind 不是同一个东西）*/
function CPS_paramSrc(r,ph){ return CPS.srcOf(r,ph,D30F); }
function site30fAt(ip){ const s=SITE30F.get(ip); if(!s) return null;
  /* vbase/vmd 必须一路带到 predOf：漏抄会让 VAR 侧「永远不可判定」，
     * 预测覆盖率凭空少 46 条（play1 带实测），还会把「算不出」误读成「无法验证」。*/
  return {txt:s.txt,kind:s.kind,val:s.val,expr:s.expr,pred:s.pred,base:s.base,
    vbase:s.vbase,vmd:s.vmd,routine:s.routine,ip:s.ip}; }
/* ── 挂钩 ＋ lap（tick 轴：编译块内每条指令末尾触发一次 onEnd，口径同 P5b12）──────── */
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ miss.push({neg:"no_compiled_shell",ph:"ph$"+ph.toString(16)}); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
let frame=0, lap=-1; const oe=cpu.onEnd;
cpu.onEnd=()=>{ ic++; if(cpu.pc===0xed88&&cpu.physOf(cpu.pc)===0x10000+cpu.pc) lap++; if(oe) oe(); };
const callInfo=(lv)=>{ const sp=cpu.sp&0xff;
  const r=(m[0x100|((sp+2+2*lv)&0xff)]<<8)|m[0x100|((sp+1+2*lv)&0xff)]; if(!r) return null;
  const jsrPh=cpu.physOf((r-2)&0xffff);
  return {r:r.toString(16),ph:jsrPh>=0?"ph$"+jsrPh.toString(16):null,
    own:jsrPh>=0?((SS.routineAt(jsrPh)||{}).name||null):null}; };
const field=(X)=>({v316:m[D316+X],v30f:m[D30F+X],v43:m[A3+X],v3c:m[C3C+X],v4a:m[0x4a+X],
  v6c:m[0x6c+X],vbf:m[0x00bf+X],v55:m[0x55+X],vc7:m[0xc7+X]});
/* ── [S] 路由现场（＋入口字段干预）──────────────────────────────────────────── */
const ZPF={"316":D316,"30f":D30F,"43":A3,"3c":C3C,"4a":0x4a,"6c":0x6c};
const IV=(arg("--fld",null)===null)?null:{base:NUM(arg("--fld",String(A3))),at:NUM(arg("--at","0")),
  slot:NUM(arg("--slot","0")),and:arg("--and",null)===null?null:NUM(arg("--and","0xff")),
  or:arg("--or",null)===null?null:NUM(arg("--or","0")),mov:arg("--mov",null)===null?null:NUM(arg("--mov","0")),
  each:argv.includes("--each"),band:argv.includes("--band")};
let ivFired=0;
function applyIv(X){ if(!IV||X!==IV.slot) return null;
  if(!IV.band&&frame!==IV.at) return null;
  if(!IV.each&&!IV.band&&ivFired) return null;
  const addr=IV.base+X, pre=m[addr]; let post=pre;
  if(IV.and!==null) post=pre&IV.and; else if(IV.or!==null) post=pre|IV.or; else post=IV.mov;
  post&=0xff; m[addr]=post; ivFired++;
  logs.push({s:seq++,t:"IV",f:frame,lap,ic,slot:X,addr,pre,post,chan:"entry"});
  return {pre,post}; }
let sEv=0;
hook(SCAN_JS,(c,orig)=>{ const Y=c.y, es=seq++, sn=inWin(frame)?field(Y):null;
  const iv=sn?applyIv(Y):null; orig(c); if(!sn) return; sEv++;
  logs.push({s:es,t:"S",f:frame,lap,ic,slot:Y,X:c.x,...sn,
    b7:((m[A3+Y]&0x80)?1:0),l7:m[A3+Y]&0x7f,b7post:((m[A3+Y]&0x80)?1:0),
    ...(iv?{iv:1}:{})}); });
/* ── [H] handler 入口现场（向量表去重；索引由 X 给）───────────────────────────── */
const seenH=new Set(); let hEv=0;
for(let h=0;h<128;h++){ const log=SS.handlerEntry(h);
  if(log<0x8000||log>=0xa000||seenH.has(log)) continue; seenH.add(log);
  const ok=hook(log,(c,orig)=>{ const X=c.x, es=seq++, sn=inWin(frame)?field(X):null;
    const ci0=inWin(frame)?callInfo(0):null; orig(c); if(!sn) return; hEv++;
    logs.push({s:es,t:"H",f:frame,lap,ic,h,hph:"ph$"+log.toString(16),slot:X,...sn,
      b7:((m[A3+X]&0x80)?1:0),l7:m[A3+X]&0x7f,c0:ci0}); });
  if(!ok) miss.push({neg:"H_hook_fail",h,ph:"ph$"+log.toString(16)}); }
/* ── [K]/[K0]/[A] 内核与四臂 ───────────────────────────────────────────────── */
let kEv=0,k0Ev=0,aEv=0;
hook(KER,(c,orig)=>{ const es=seq++, sl=m[0x19], d=m[D316+sl], th=m[D30F+sl], ci0=callInfo(0);
  orig(c); if(!inWin(frame)) return; kEv++;
  logs.push({s:es,t:"K",f:frame,lap,ic,slot:sl,d,th,zero:d===0?1:0,
    v43:m[A3+sl],l7:m[A3+sl]&0x7f,v6c:m[0x6c+sl],sp:c.sp,c0:ci0}); });
hook(K0,(c,orig)=>{ const es=seq++, sl=m[0x19]; orig(c); if(!inWin(frame)) return; k0Ev++;
  logs.push({s:es,t:"K0",f:frame,lap,ic,slot:sl,d:m[D316+sl],th:m[D30F+sl]}); });
for(const a of ARMS){ hook(a,(c,orig)=>{ const es=seq++, sl=m[0x19], dd=m[D316+sl], th=m[D30F+sl];
    orig(c); if(!inWin(frame)) return; aEv++;
    logs.push({s:es,t:"A",f:frame,lap,ic,slot:sl,arm:"ph$"+a.toString(16),d:dd,th,
      xlo:m[0xa4+sl],xhi:m[0x77+sl],xh:m[0x80+sl]}); }); }
/* ── [W]/[V] 两条数组的总线写入 ＋ 写手冻结/改写干预 ─────────────────────────── */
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
const WFLT=[]; { const idxs=[]; for(let i=0;i<argv.length;i++) if(argv[i]==="--wfilter") idxs.push(i);
  for(let j=0;j<idxs.length;j++){ const i=idxs[j]; const nxt=idxs[j+1]!==undefined?idxs[j+1]:argv.length;
    const seg=argv.slice(i,nxt); const g=(o,d)=>{const k=seg.indexOf(o);return k>=0?NUM(seg[k+1]):NUM(d);};
    WFLT.push({ph:g("--wfilter","0"),clear:g("--wclear","0"),set:g("--wset","0"),keep:false,
      frame:g("--wframe",null)}); } }
for(let i=0;i<argv.length;i++) if(argv[i]==="--wkeep"){ const nxt=argv.indexOf("--wkeep",i+1);
    const seg=argv.slice(i,nxt<0?argv.length:nxt); const k=seg.indexOf("--wframe");
    WFLT.push({ph:NUM(seg[1]),clear:0,set:0,keep:true,frame:k>=0?NUM(seg[k+1]):null}); }
/* 预测值：按静态值来源当场算（与 P5b13 同族判据）。算不出＝pred=null，计入「不可判定」而非「不符」。*/
function predOf(site,pre,x,y){ const k=site.kind, p=site.pred;
  if(k==="SELF_OP"){ if(p==="pre>>1") return pre>>1; if(p==="pre-1") return (pre-1)&0xff;
    if(p==="pre+1") return (pre+1)&0xff; if(p==="pre<<1") return (pre<<1)&0xff; return null; }
  if(k==="CONST") return site.val;
  if(k==="FROM_Y") return y; if(k==="FROM_X") return x;
  if(k==="TABLE_X"||k==="TABLE_Y"){ const b=site.base;
    if(!Number.isInteger(b)||b<0x8000||b>=0xa000) return null;
    /* SS.P 按 phys 索引：写手在 bank4/bank6 窗时，操作数里的逻辑址要先换成**同窗** phys */
    if(!Number.isInteger(site.ph)) return null;
    const w=((site.ph>>13)&1)?0xA000:0x8000, siteLog=w+(site.ph&0x1FFF);
    const phB=(site.ph-siteLog)+b;
    return SS.P[(phB+(k==="TABLE_X"?x:y))&0xffffff]; }
  if(k==="VAR"){ const b=site.vbase, md=site.vmd;      /* 按**取数指令自己的操作数与寻址模式**算；
    if(!Number.isInteger(b)) return null;              /* 拿写指令的基址当变量址会把 $030f,Y 算成 m[$30f+X] */
    if(md==="z") return m[b&0xff]; if(md==="X"||md==="Z") return m[(b+x)&0xff]; if(md==="Y") return m[(b+y)&0xff];
    if(md==="a") return m[b]; if(md==="A") return m[(b+x)&0xffff]; if(md==="B") return m[(b+y)&0xffff];
    return null; }
  return null; }
let wEv=0,vEv=0,unresW=0,unresV=0,siteMissW=0,siteMissV=0,predBadW=0,predBadV=0,wfltHit=0,foreignW=0,foreignV=0,ownW=0,ownV=0;
const unresBy={},missBy={};
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  const inF=inWin(frame);
  const isW=inF&&addr>=D316&&addr<D316+NSLOT, isV=inF&&addr>=D30F&&addr<D30F+NSLOT;
  if(!isW&&!isV) return ow(addr,value);
  const pc=cpu.pc, ph=cpu.physOf(pc), r=resolveAt(ph,addr,cpu.x,cpu.y), ip=r?r.ip:null;
  const own=ip!==null?(SS.routineAt(ip)||{}).name:null;
  let v=value;
  const wf=(WFLT.length&&ip!==null)?WFLT.find((x)=>x.ph===ip&&(x.frame===null||x.frame===frame)):null;
  if(wf){ let nv=wf.keep?m[addr]:(((value&~wf.clear)&0xff)|wf.set)&0xff;
    if(nv!==value){ wfltHit++;
      logs.push({s:seq++,t:"IV",f:frame,lap,ic,ip:"ph$"+ip.toString(16),addr,
        slot:isW?addr-D316:addr-D30F,arr:isW?"316":"30f",pre:m[addr],from:value,to:nv,
        keep:!!wf.keep,clear:wf.clear,set:wf.set,chan:"wfilter"}); }
    v=nv; }
  const baseR=r?r.base:null, ownArr=(isW&&baseR===D316)||(isV&&baseR===D30F);
  const slot=Number.isInteger(baseR)?(addr-baseR):(isW?addr-D316:addr-D30F);
  const st=isW?site316At(ip):site30fAt(ip);
  if(st&&ip!==null) st.ph=ip;
  const L={s:seq++,t:isW?"W":"V",f:frame,lap,ic,slot,addr,vpre:m[addr],v,
    pc:"ph$"+ph.toString(16),a:cpu.a,x:cpu.x,y:cpu.y,ownR:own||null,
    ip:ip!==null?("ph$"+ip.toString(16)):"?",txt:st?st.txt:(r?r.txt:"(未反解)"),
    site:st?(st.ip||"?"):"?",kind:st?st.kind:"?",leg:st?(st.leg||""):"",mode:st?(st.mode||""):"",
    base:Number.isInteger(baseR)?("0x"+baseR.toString(16)):"?",own:ownArr?1:0,
    idx:r?(r.idx||""):""};
  if(st&&st.kind!=="?"){ if(r) st.mn=r.mn;
    const pr=predOf(st,L.vpre,cpu.x,cpu.y);
    if(pr!==null){ L.pred=pr; L.ok=(pr===v)?1:0; if(L.ok===0){ if(isW)predBadW++; else predBadV++; } } }
  /* 只有**基址就是本数组**的写入才算参数写入；基址别处＝同址异变量，单独计数不入生命周期表 */
  if(!ownArr){ if(isW) foreignW++; else foreignV++; L.pred=undefined; L.ok=undefined; }
  else if(!st){ if(isW){ siteMissW++; const k="ip "+L.ip+" routine "+(own||"?"); missBy["316:"+k]=(missBy["316:"+k]||0)+1; }
    else { siteMissV++; const k="ip "+L.ip+" routine "+(own||"?"); missBy["30f:"+k]=(missBy["30f:"+k]||0)+1; } }
  if(r===null){ if(isW){unresW++;} else {unresV++;}
    const k="pc ph$"+ph.toString(16)+" addr$"+addr.toString(16); unresBy[k]=(unresBy[k]||0)+1; }
  L.c0=callInfo(0); L.c1=callInfo(1);
  L.v43=m[A3+slot]; L.v4a=m[0x4a+slot]; L.v3c=m[C3C+slot]; L.v6c=m[0x6c+slot]; L.v19=m[0x19];
  if(isW){ wEv++; if(ownArr) ownW++; } else { vEv++; if(ownArr) ownV++; }
  logs.push(L); return ow(addr,v); };
/* ── [F] 帧末快照 ＋ 主循环 ─────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f);
  if(pk) for(const [a,v] of pk){ if(inWin(f)&&((a>=D316&&a<D316+NSLOT)||(a>=D30F&&a<D30F+NSLOT)))
      logs.push({s:seq++,t:"PK",f,lap,ic,addr:a,vpre:m[a],v,slot:(a>=D316?a-D316:a-D30F),
        arr:(a>=D316?"316":"30f")});
    m[a]=v; }
  ours.frame();
  if(inWin(f)){ const q1=[],q0=[],q3=[],qc=[]; for(let i=0;i<NSLOT;i++){ q1.push(m[D316+i]);
      q0.push(m[D30F+i]); q3.push(m[A3+i]); qc.push(m[C3C+i]); }
    logs.push({s:seq++,t:"F",f,lap,ic,q316:q1,q30f:q0,q43:q3,q3c:qc}); } }
logs.sort((a,b)=>a.s-b.s);
const out=arg("--json","/tmp/callerparam.jsonl");
fs.writeFileSync(out,logs.map((l)=>JSON.stringify(l)).join("\n")+"\n");
const cs={}; for(const l of logs) cs[l.t]=(cs[l.t]||0)+1;
const callerCnt={}; for(const l of logs) if(l.t==="K"){ const k=(l.c0&&l.c0.r)?("ret$"+l.c0.r+"@"+(l.c0.ph||"?")):"(null)";
  callerCnt[k]=(callerCnt[k]||0)+1; }
console.log("tape="+TAPE+" frames="+N+" win="+S0+"-"+S1+"（上界开区间）"+
  (IV?"  干预[entry]=$"+IV.base.toString(16)+" f"+IV.at+" s"+IV.slot+" "+(IV.and!==null?"and=":IV.or!==null?"or=":"mov=")+
    "0x"+((IV.and!==null?IV.and:(IV.or!==null?IV.or:IV.mov)).toString(16))+(IV.band?" 整带":(IV.each?" 每圈":" 单次")):"")+
  (WFLT.length?"  干预[writer]="+WFLT.map((x)=>"ph$"+x.ph.toString(16)+(x.keep?"(冻结)":"(clear=0x"+x.clear.toString(16)+",set=0x"+x.set.toString(16)+")")+(x.frame!==null?"@f"+x.frame:" 整带")).join(" "):""));
console.log("  事件计数="+JSON.stringify(Object.entries(cs).sort()));
console.log("  挂钩缺失="+miss.length+(miss.length?" "+JSON.stringify(miss.slice(0,8)):""));
console.log("  [S]路由="+sEv+"  [H]handler入口="+hEv+"（去重 "+seenH.size+" 址）  [K]内核="+kEv+"  [K0]早返="+k0Ev+"  [A]四臂="+aEv);
console.log("  [W]$0316 总线写="+wEv+"（基址＝\$0316 的参数写入 "+ownW+"／同址异变量 "+foreignW+
  "）  未反解="+unresW+"  站点未归属="+siteMissW+"  预测不符="+predBadW);
console.log("  [V]$030F 总线写="+vEv+"（基址＝\$030F 的参数写入 "+ownV+"／同址异变量 "+foreignV+
  "）  未反解="+unresV+"  站点未归属="+siteMissV+"  预测不符="+predBadV);
console.log("  注：地址区间 [030F,0316) 与 [0316,031D) 会被别的基址写进来（实测 ph$129b9 sta $0311,X 一类），"+
  "数组归属一律按写指令自身的基址，区间只当监视面（影子重放仍需全部写入）。");
console.log("  干预写入次数="+wfltHit+"  入口干预触发="+ivFired);
if(Object.keys(unresBy).length) console.log("  未反解明细="+JSON.stringify(Object.entries(unresBy).sort((a,b)=>b[1]-a[1]).slice(0,10)));
if(Object.keys(missBy).length) console.log("  站点未归属明细="+JSON.stringify(Object.entries(missBy).sort((a,b)=>b[1]-a[1]).slice(0,12)));
console.log("  caller 分布(K 的栈顶返回址)="+JSON.stringify(Object.entries(callerCnt).sort((a,b)=>b[1]-a[1])));
