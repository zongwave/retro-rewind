"use strict";
/* P5b25 参数生命周期**动态层**采集器（纯取证，零规则落地；不命名 R-MOVE-2、不连 Game::tick()）。
 * 只答 P5b24 §3 登记的那条接点的动态一半：**关闭装载窗口的那条 init 腿，是否真的把运动距离
 * 参数 $0316,x 一起清零**；以及参数从装载到消费的完整链路（装载站→段→内核消费→清零站）。
 * 事件层（各记各的，谁也不给谁代证）：
 *   [S]  路由现场：扫描环 ph$08065 = jsr $80ad **之前**的该槽现场（含 d=$0316,Y、θ=$030F,Y）
 *   [E]  三个掩码清除站（c26/canim6/cs6065）的例程入口现场（决策前一律在 orig 之前取）
 *   [B]  这三条例程 spans 内全部相对分支 taken（＝腿是否真执行的唯一机器见证）
 *   [L]  站内两个写手指令的直接挂钩：$0316 写手与 $4A 掩码写手（pre/post 现场）
 *   [W]  $0316..$031C 每一次总线写入（bus.write 全采集＝写手普查的完备性来源）
 *   [U]  $4a..$50 每一次总线写入（同 P5b24，用于同腿对拍）
 *   [R]  $43..$49 每一次总线写入（重开侧）
 *   [K]  运动内核 $9E38 入口（槽号取 $19，记 d/θ）；[A] 四臂派发目标（＝内核没早退的机器见证）
 *   [F]  帧末七槽 $0316/$43/$4a 快照（独立于总线写钩的观测通道）
 * 三条自检：① 每条 [W]/[U]/[R] 必须反解出写指令起点且落在已证 spans 内；
 * ② 影子重放（分析器做）：按 seq 施加写事件重放七槽值，与每个 [S]/[E] 现场和每个 [F] 快照逐槽比较；
 * ③ 入口址的壳一路跑到下一个有壳址才停 ⇒ 入口现场一律 orig 之前取（P5b23 勘误①／P5b24 勘误①）。
 * 干预（L3）三条通道：
 *   入口字段   --tag <c26|canim6|cs6065> --at F --slot S --field 43|4a --and|--or|--mov（--each/--band）
 *   写手值     --wfilter <写手phys> --wclear <掩码> --wset <掩码>（可叠加多条）
 *   写手冻结   --wkeep <写手phys>（把那次写入的值改回写前值＝「这条腿没有改参数」，用于裁决清零的因果必要性）
 * 用法: node tools/paramleg.js [--tape tape_play1] --frames 6000 --win 3227-6000 --json /tmp/p.jsonl */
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
const CL=require("./bit4a_clear_static.js");
const PL=require("./paramleg_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const logs=[],miss=[]; let seq=0, ic=0;
const NSLOT=7, A4=0x4a, A3=0x43, D316=0x0316, D30F=0x030f, SCAN_JS=0x08065, KER=SS.MOTION_KERNEL;
const ARMS=[0x09ecb,0x09ed2,0x09ed9,0x09ee0];
/* ── 站表：三个掩码清除站 + 它们各自站内的两条写手指令 ─────────────────────────── */
const MASKED=CL.CLEAR_STATIONS.filter((s)=>s.shape==="mask");
const STW=MASKED.map((s)=>{ const rows=PL.SITES.filter((x)=>x.routine===s.nm);
  const d316=rows.filter((x)=>x.leg==="init"||x.leg==="tail");
  const w4a=CL.SITES.filter((x)=>x.routine===s.nm&&x.off===0&&x.idx==="X"&&x.val==="can");
  return {...s,d316,w4a}; });
for(const s of STW){ if(!s.d316.length) throw new Error("静态表里 "+s.nm+" 没有 $0316 写站，动态层无从挂 [L]"); }
const ENTRY=new Set(SS.routines.map((r)=>r.entry));
for(const s of MASKED) for(const [k,want] of [["entry","lda"],["gate","bmi"],["writer","sta"]]){
  const d=SS.dec(s[k]); if(!(d.len>0)||d.mn!==want) throw new Error("站字段自检失败 "+s.tag+" "+k);
  if(k!=="entry"&&ENTRY.has(s[k])) throw new Error("站字段落在别例程入口 "+s.tag+" "+k);
  if((SS.routineAt(s[k])||{}).name!==s.nm) throw new Error("站字段归属不符 "+s.tag+" "+k); }
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ miss.push({neg:"no_compiled_shell",ph:"ph$"+ph.toString(16)}); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
let frame=0, lap=-1; const oe=cpu.onEnd;
cpu.onEnd=()=>{ ic++; const pc=cpu.pc;
  if(pc===0xed88&&cpu.physOf(pc)===0x10000+pc) lap++; if(oe) oe(); };
const callInfo=(lv)=>{ const sp=cpu.sp&0xff;
  const r=(m[0x100|((sp+2+2*lv)&0xff)]<<8)|m[0x100|((sp+1+2*lv)&0xff)]; if(!r) return null;
  const jsrPh=cpu.physOf((r-2)&0xffff);
  return {r:r.toString(16),ph:jsrPh>=0?"ph$"+jsrPh.toString(16):null,
    own:jsrPh>=0?((SS.routineAt(jsrPh)||{}).name||null):null}; };
const field=(X)=>({v43:m[0x43+X],v4a:m[A4+X],v3c:m[0x3c+X],v55:m[0x55+X],vc7:m[0xc7+X],
  v6c:m[0x6c+X],vbf:m[0x00bf+X],v316:m[D316+X],v30f:m[D30F+X],v041e:m[0x041e+X],v369:m[0x0369+X]});
/* ── [S] 路由现场 ─────────────────────────────────────────────────────────── */
let sEv=0;
hook(SCAN_JS,(c,orig)=>{ const Y=c.y, es=seq++, sn=inWin(frame)?field(Y):null;
  orig(c); if(!sn) return; sEv++;
  logs.push({s:es,t:"S",f:frame,lap,ic,slot:Y,X:c.x,...sn,b7:((sn.v43>>7)&1),l7:sn.v43&0x7f,b7a:((sn.v4a>>7)&1)}); });
/* ── [E] 掩码站入口 ＋ 入口字段干预 ────────────────────────────────────────── */
const FIELDS={"43":0x43,"4a":0x4a};
const IV=(arg("--tag",null)===null)?null:{tag:arg("--tag",""),at:NUM(arg("--at","0")),
  slot:NUM(arg("--slot","0")),fld:arg("--field","43"),
  and:arg("--and",null)===null?null:NUM(arg("--and","0xff")),
  or:arg("--or",null)===null?null:NUM(arg("--or","0")),
  mov:arg("--mov",null)===null?null:NUM(arg("--mov","0")),
  each:argv.includes("--each"),band:argv.includes("--band")};
const STM=new Map(STW.map((s)=>[s.tag,s]));
let ivFired=0;
function applyIv(s,X){ if(!IV) return null;
  if(s.tag!==IV.tag||X!==IV.slot) return null;
  if(!IV.band&&frame!==IV.at) return null;
  if(!IV.each&&!IV.band&&ivFired) return null;
  const addr=FIELDS[IV.fld]+X, pre=m[addr]; let post=pre;
  if(IV.and!==null) post=pre&IV.and; else if(IV.or!==null) post=pre|IV.or; else post=IV.mov;
  post&=0xff; m[addr]=post; ivFired++;
  logs.push({s:seq++,t:"IV",st:s.tag,f:frame,lap,ic,X,slot:X,addr,pre,post,chan:"entry"});
  return {pre,post}; }
let eEv=0;
for(const s of MASKED){ hook(s.entry,(c,orig)=>{ const X=c.x, es=seq++;
    const sn=inWin(frame)?field(X):null; const sp0=c.sp, ci0=inWin(frame)?callInfo(0):null;
    const iv=applyIv(s,X); orig(c); if(!sn) return; eEv++;
    const L={s:es,t:"E",st:s.tag,nm:s.nm,f:frame,lap,ic,X,slot:X,sp:sp0,...sn,
      b7:(sn.v43>>7)&1,l7:sn.v43&0x7f,v19:m[0x19],
      b7Post:(m[0x43+X]>>7)&1,pcPost:"ph$"+cpu.physOf(cpu.pc).toString(16)};
    L.c0=ci0; if(iv) L.iv=1; logs.push(L); }); }
/* ── [B] 分支层 ───────────────────────────────────────────────────────────── */
let brHooked=0,brUnres=0;
for(const s of MASKED){ const r=SS.routineByName.get(s.nm);
  for(const [lo,hi] of r.spans){ let p=lo;
    while(p<hi){ const d=SS.dec(p); if(!(d.len>0)){p++;break;}
      if(/^(bcc|bcs|beq|bne|bmi|bpl|bvs|bvc)$/.test(d.mn)&&!ENTRY.has(p)){
        const pph=p,blen=d.len,tgt=d.target,stag=s.tag;
        hook(p,(c,orig)=>{ orig(c); if(!inWin(frame)) return;
          const np=cpu.physOf(c.pc), taken=(np===tgt)?1:0;
          if(np!==tgt&&np!==pph+blen) brUnres++;
          logs.push({s:seq++,t:"B",st:stag,f:frame,lap,ic,ph:"ph$"+pph.toString(16),mn:d.mn,
            tgt:"ph$"+tgt.toString(16),tkn:taken,sp:c.sp,x:c.x,a:c.a,v43:m[0x43+c.x],v4a:m[A4+c.x],v316:m[D316+c.x]});
          brHooked++; }); }
      p+=d.len; } } }
/* ── [L] 站内写手直挂（$0316 腿写手 ＋ $4A 掩码写手）───────────────────────── */
let lEv=0;
for(const s of STW){
  for(const site of s.d316){ const p=site.ph;
    const ok=hook(p,(c,orig)=>{ const X=c.x, es=seq++, pre=m[D316+X]; orig(c);
      if(!inWin(frame)) return; lEv++;
      logs.push({s:es,t:"L",arr:"316",st:s.tag,f:frame,lap,ic,X,slot:X,pre,post:m[D316+X],
        leg:site.leg,ip:"ph$"+p.toString(16),txt:site.txt,src:site.src.kind,
        v43:m[0x43+X],v4a:m[A4+X],v19:m[0x19],sp:c.sp,x:c.x}); });
    if(!ok) miss.push({neg:"L_hook_fail_316",tag:s.tag,ph:"ph$"+p.toString(16)}); }
  for(const site of s.w4a){ const p=site.ph;
    const ok=hook(p,(c,orig)=>{ const X=c.x, es=seq++, pre=m[A4+X]; orig(c);
      if(!inWin(frame)) return; lEv++;
      logs.push({s:es,t:"L",arr:"4a",st:s.tag,f:frame,lap,ic,X,slot:X,pre,post:m[A4+X],
        leg:site.leg,ip:"ph$"+p.toString(16),txt:site.txt,v43:m[0x43+X],sp:c.sp,x:c.x}); });
    if(!ok) miss.push({neg:"L_hook_fail_4a",tag:s.tag,ph:"ph$"+p.toString(16)}); } }
/* ── [K] 内核入口 ＋ [A] 四臂派发 ─────────────────────────────────────────── */
let kEv=0,aEv=0;
hook(KER,(c,orig)=>{ const es=seq++, sl=m[0x19], d=m[D316+sl], th=m[D30F+sl]; orig(c);
  if(!inWin(frame)) return; kEv++;
  logs.push({s:es,t:"K",f:frame,lap,ic,slot:sl,d,th,zero:d===0?1:0,v43:m[0x43+sl],v4a:m[A4+sl],
    v6c:m[0x6c+sl],sp:c.sp}); });
for(const a of ARMS){ hook(a,(c,orig)=>{ const es=seq++, sl=m[0x19];
    const dd=m[D316+sl], th=m[D30F+sl]; orig(c);
    if(!inWin(frame)) return; aEv++;
    /* 量具补注：θ 也要在 orig 之前取——四臂里的坐标写回会顺着 $1A/$1B 一路改状态，
     * 事后读 θ 与 golden 的 T 事件记的「内核入口时刻」不是同一个现场（本批 [Q5] 靠这条对齐）。*/
    logs.push({s:es,t:"A",f:frame,lap,ic,slot:sl,arm:"ph$"+a.toString(16),
      d:dd,th, xlo:m[0xa4+sl],xhi:m[0x77+sl],xh:m[0x80+sl]}); }); }
/* ── [W]/[U]/R] 写入面 ＋ 写手值/冻结干预 ──────────────────────────────────── */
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
let wEv=0,uEv=0,rEv=0,unresW=0,outSpanW=0,wfltHit=0; const unresBy={};
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  const inF=inWin(frame);
  const isW=inF&&addr>=D316&&addr<D316+NSLOT, isU=inF&&addr>=A4&&addr<A4+NSLOT, isR=inF&&addr>=A3&&addr<A3+NSLOT;
  if(!isW&&!isU&&!isR) return ow(addr,value);
  const pc=cpu.pc, ph=cpu.physOf(pc), r=resolveAt(ph,addr,cpu.x,cpu.y), ip=r?r.ip:null;
  const own=ip!==null?(SS.routineAt(ip)||{}).name:null;
  let v=value;
  const wf=(WFLT.length&&ip!==null)?WFLT.find((x)=>x.ph===ip&&(x.frame===null||x.frame===frame)):null;
  if(wf){ let nv=wf.keep?m[addr]:(((value&~wf.clear)&0xff)|wf.set)&0xff;
    if(nv!==value){ wfltHit++;
      logs.push({s:seq++,t:"IV",f:frame,lap,ic,ip:"ph$"+ip.toString(16),addr,
        slot:isW?addr-D316:(isU?addr-A4:addr-A3),arr:isW?"316":(isU?"4a":"43"),
        pre:m[addr],from:value,to:nv,keep:!!wf.keep,clear:wf.clear,set:wf.set,chan:"wfilter"}); }
    v=nv; }
  const slot=isW?addr-D316:(isU?addr-A4:addr-A3);
  const L={s:seq++,t:isW?"W":(isU?"U":"R"),f:frame,lap,ic,slot,addr,vpre:m[addr],v,
    pc:"ph$"+ph.toString(16),a:cpu.a,x:cpu.x,y:cpu.y,own:own||null};
  if(r){ L.ip="ph$"+ip.toString(16); L.txt=r.txt; L.md=r.md; }
  else { L.txt="(未反解)"; if(isW){ unresW++;
      const k="pc ph$"+ph.toString(16)+" addr$"+addr.toString(16); unresBy[k]=(unresBy[k]||0)+1; } }
  if(ip!==null&&!SS.routineAt(ip)&&isW) outSpanW++;
  L.c0=callInfo(0); L.c1=callInfo(1);
  if(isW){ L.v43=m[0x43+slot]; L.v4a=m[A4+slot]; wEv++; } else if(isU){ L.v43=m[0x43+slot]; uEv++; } else rEv++;
  logs.push(L); return ow(addr,v); };
/* ── [F] 帧末快照 ＋ 主循环 ─────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f);
  if(pk) for(const [a,v] of pk){ if(inWin(f)&&((a>=D316&&a<D316+NSLOT)||(a>=A4&&a<A4+NSLOT)||(a>=A3&&a<A3+NSLOT)))
      logs.push({s:seq++,t:"PK",f,lap,ic,addr:a,vpre:m[a],v,slot:(a>=D316?a-D316:(a>=A4?a-A4:a-A3)),
        arr:(a>=D316?"316":(a>=A4?"4a":"43"))});
    m[a]=v; }
  ours.frame();
  if(inWin(f)){ const q1=[],q3=[],qa=[]; for(let i=0;i<NSLOT;i++){ q1.push(m[D316+i]); q3.push(m[A3+i]); qa.push(m[A4+i]); }
    logs.push({s:seq++,t:"F",f,lap,ic,q316:q1,q43:q3,q4a:qa}); } }
logs.sort((a,b)=>a.s-b.s);
const out=arg("--json","/tmp/paramleg.jsonl");
fs.writeFileSync(out,logs.map((l)=>JSON.stringify(l)).join("\n")+"\n");
const cs={}; for(const l of logs) cs[l.t]=(cs[l.t]||0)+1;
const perSt={}; for(const s of MASKED){ perSt[s.tag]={};
  for(const t of ["E","B","L"]) perSt[s.tag][t]=logs.filter((l)=>l.st===s.tag&&l.t===t).length; }
console.log("tape="+TAPE+" frames="+N+" win="+S0+"-"+S1+"（上界开区间）"+
  (IV?"  干预[entry]="+IV.tag+" f"+IV.at+" s"+IV.slot+" $"+IV.fld:"")+
  (WFLT.length?"  干预[writer]="+WFLT.map((x)=>"ph$"+x.ph.toString(16)+(x.keep?"(冻结":"(clear=0x"+x.clear.toString(16)+",set=0x"+x.set.toString(16))+")"+(x.frame!==null?"@f"+x.frame:" 整带")).join(" "):""));
console.log("  挂钩缺失="+miss.length+(miss.length?" "+JSON.stringify(miss.slice(0,8)):""));
console.log("  [S]路由="+sEv+"  [E]入口="+eEv+"  分支挂钩="+brHooked+"  taken 未归类="+brUnres+"（必须 0）  [L]站内写手="+lEv);
console.log("  [W]$0316 写入="+wEv+" 未反解="+unresW+" 已证 spans 外="+outSpanW+"   [U]$4a="+uEv+"   [R]$43="+rEv);
if(unresW) console.log("  未反解明细="+JSON.stringify(Object.entries(unresBy).sort((a,b)=>b[1]-a[1]).slice(0,10)));
console.log("  [K]内核入口="+kEv+"  [A]四臂="+aEv+"  （A≤K，差额＝内核早退 d=0）");
console.log("  干预命中：入口="+ivFired+"  写手="+wfltHit+
  ((IV&&ivFired===0)||(WFLT.length&&wfltHit===0)?"  ⚠ 一次没命中＝假阴性":""));
console.log("  事件计数="+JSON.stringify(cs));
console.log("  分站计数="+JSON.stringify(perSt));
console.log("  jsonl="+out+"  行数="+logs.length);
