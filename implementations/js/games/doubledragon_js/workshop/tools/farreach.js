"use strict";
/* P5b27 族 C（bank6 的 log$8020 槽环 × log$8081 远向量跳板）**到达条件**采集器
 * （纯取证，零规则落地；不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden/idiom）。
 *
 * 本批要回答的三件事（P5b26 §8 未闭合项①②④⑤）：
 *   1) 环**到底被谁调用**、调用时 $8000 窗映射的是哪个 bank（P5b26 只能靠排除法说「主循环那句
 *      jsr $8020 落进 bank6」；静态 [T10] 已证 jsr/jmp $8020 全 ROM 只有三个站点，其中两个跨窗）；
 *   2) 环内两级门（槽扫描门 $3C,X bit7、改写腿/跳板分流门 $36,X bit7）与跳板自身的三级 rts
 *      （bit7=0 / l7=0 / l7=$7f）**各拦掉多少次**——P5b26 只从写事件的 c 链反推，没有环的直接计数；
 *   3) `$43,x` 的**负值由谁写**（选择子 bit7 的转移矩阵＋派发前最后一次写手归属）。
 *
 * 事件层（各记各的，谁也不给谁代证）：
 *   [A] 环入口 ph$18020（带第 0/1/2 层 caller＋当时 $8000/$A000 窗的 8K bank 号）
 *   [L] 圈首现场（环 1 ph$18026／环 2 ph$18051：X、$3b、$36,X、$3C,X、$43,x、$4a,x、$0369,x、$030f/$0316）
 *   [B] 六个分支的实际走向（taken/not taken 一律在 orig 之后按 pc 落在哪个 phys 判）
 *   [R] $8061 改写腿（入口、真正 sta $43,X 的 pre/post、rts）
 *   [T] 跳板入口 ph$18081      [S] 表读 ph$18090 与 jmpi ph$180a0（含静态表项核对）
 *   [H] 跳表目标例程入口（12 项真 handler＋空动作项＋rts 着陆点，全部去重挂上）
 *   [W] 固定窗跳板 far_wrap ph$1fc83/ph$1fc8c（未闭合项⑤：jsr $FC83 到底做了什么）
 *   [J] 两个跨窗调用站点 ph$1edc3（主循环）／ph$121eb（bank4 槽环）——调用**当时**的窗映射
 *   [K]/[N]/[E] 与已发表数对拍：运动内核入口／bank2 扫描环路由／族 A far 入口
 *   [P][Q][R4][S4][T4][U4] 总线写面：$36/$3c 门字段、$43 选择子、$4a、$030f、$0316
 *   [F] 帧末快照（影子重放）  [PK] 磁带 poke  [IV] 干预注入
 * 干预（L3）一条通道：在圈首现场改门字段或选择子（单变量、可按帧限定）
 *   --fld 0x36 --at 5000 --and 0x7f   ⇒ 该帧那圈把 $36,X 的 bit7 清掉（预测：改写腿→跳板）
 *   --fld 0x36 --all --or 0x80        ⇒ 整带每圈置位（预测：跳板→改写腿）
 *   --fld 0x3c --at 5000 --and 0x7f   ⇒ 预测该槽本圈被扫描门跳过
 *   --fld 0x43 --at 5000 --and 0x7f   ⇒ 预测跳板 bit7 检查看见 0 ⇒ 不派发
 * 用法: node tools/farreach.js [--tape tape_play1] --frames 6000 --win 3227-6000 --json /tmp/x.jsonl */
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
const FS=require("./fardisp_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus, mmc3=ours.mmc3;
const logs=[],miss=[]; let seq=0, ic=0;
const R=FS.RING9, NSLOT=7;
/* 当时 $8000/$A000 窗映射的 8K bank 号（phys＝bank*0x2000＋偏移；与 cpu.physOf 同一口径） */
const banks=()=>({bk0:mmc3.prg[0],bk1:mmc3.prg[1],bk2:mmc3.prg[2]});
const bankTxt=()=>mmc3.prg.map((v,i)=>"$"+(0x8000+i*0x2000).toString(16)+"="+v).join(" ");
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
const chain=()=>({c0:callInfo(0),c1:callInfo(1),c2:callInfo(2)});
const slot7=(b)=>Array.from({length:NSLOT},(_,i)=>m[b+i]);
const tknAt=(c,target)=>(cpu.physOf(c.pc)===target)?1:0;
/* ── 干预通道：圈首改门字段/选择子 ─────────────────────────────────────────── */
const FLD={addr:arg("--fld",null)===null?null:NUM(arg("--fld","0")),
  frame:arg("--at",null)===null?null:NUM(arg("--at","0")),all:argv.includes("--all"),
  and:arg("--and",null)===null?null:NUM(arg("--and","ff")),or:arg("--or",null)===null?null:NUM(arg("--or","0"))};
if((FLD.addr!==null)&&FLD.frame===null&&!FLD.all) throw new Error("--fld 必须配 --at F 或 --all");
FLD.slot=arg("--slot",null)===null?null:NUM(arg("--slot","0"));
FLD.ivip=arg("--ivip",null)===null?null:NUM(arg("--ivip","0"));
if(FLD.addr!==null&&FLD.addr<=0xf0&&!Number.isFinite(FLD.ivip)&&FLD.slot===null)
  console.log("⚠ 提醒：--fld 是零页变址量（$xx,X）、没配 --slot 也没配 --ivip ⇒ 施加时 X 随环变（环 2 的 X=4/5/6 会写到 $3a/$3b/$3c，"
    +"其中 $3b 是环自身的循环计数器、$3a 属 camera_scroll_metrics）＝一次改四格，单变量性质当场失效。");
let fldFired=0;
/* 施加一次字段干预：X 取施加换点现场的 X（圈首＝圈首的 X，跳板入口＝跳板现场的 X）；值没变就不改也不记 */
function fireFld(c,ring,ipTxt){ if(FLD.addr===null) return 0;
  if(!(FLD.all||frame===FLD.frame)) return 0;
  if(FLD.slot!==null&&c.x!==FLD.slot) return 0;
  const ad=(FLD.addr+c.x)&0xff, pre=m[ad]; let v=pre;
  if(FLD.and!==null) v&=FLD.and; if(FLD.or!==null) v|=FLD.or;
  if(v===pre) return 0;
  m[ad]=v; fldFired++;
  logs.push({s:seq++,t:"IV",f:frame,lap,ic,chan:"fld",ring,ip:ipTxt,addr:ad,slot:c.x,pre,post:v,
    fld:"$"+FLD.addr.toString(16),bpre:(pre>>7)&1,bpost:(v>>7)&1});
  return 1; }
/* ── [A] 环入口：谁调用＋当时窗映射。两份 log$8020 副本**都挂**（bank6 ph$18020／bank4 ph$10020）：
 * 「跨窗 jsr 落进哪一份」由两副本入口钩的直接计数与站点侧窗映射互相对账，不再用排除法。 ── */
function ringEntryHook(ph,copy){ hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame);
  const sn=on?{copy,x:c.x,y:c.y,a:c.a,sp:c.sp,v3b:m[0x3b],v3c:m[0x3c],v3c1:m[0x3d],v36:m[0x36],
    v43:slot7(0x43),v316:slot7(0x0316),...banks()}:null;
  const ci=on?chain():{}; orig(c); if(!on) return;
  logs.push({s:es,t:"A",f:frame,lap,ic,...sn,...ci}); }); }
ringEntryHook(R.entry,6);
ringEntryHook(0x10020,4);
/* ── [L] 圈首现场（决策前一律在 orig 之前取）──────────────────────────────── */
const lapSnap=(c,ring)=>{ const X=c.x, sl=m[0x3b], v36=m[0x36+X], v3c=m[0x3c+X], v43=m[0x43+X];
  return {ring,X,v3b:sl,v36X:v36,b7_36:(v36>>7)&1,v3cX:v3c,b7_3c:(v3c>>7)&1,v43X:v43,
    b7_43:(v43>>7)&1,l7:v43&0x7f,v4aX:m[0x4a+X],v369X:m[0x0369+X],v30fX:m[0x030f+X],
    v316X:m[0x0316+X],v3e7X:m[0x03e7+X],...banks()}; };
function lapHead(ph,ring,branchPh){
  const d=SS.dec(ph); if(!(d.len>0)) throw new Error("圈首反解失败 "+ph.toString(16));
  hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame);
    const sn=on?lapSnap(c,ring):null; const ci=on?chain():{};
    if(on&&FLD.addr!==null&&FLD.ivip===null) fireFld(c,ring,"ph$"+ph.toString(16));
    orig(c); if(!on) return;
    logs.push({s:es,t:"L",f:frame,lap,ic,ph:"ph$"+ph.toString(16),...sn,...ci}); }); }
lapHead(R.lap1,1,R.gate1); lapHead(R.lap2,2,R.gate2);
/* ── [B] 分支走向（orig 之后看 pc 落在哪个 phys）───────────────────────────── */
const BR=[["gate1",R.gate1,0x18040],["gate36",R.gate36,0x18037],["loop1",0x18046,0x18024],
  ["gate2",R.gate2,0x18058],["loop2",0x1805e,0x1804f],["r61_65",0x18065,R.rts61],
  ["r61_69",0x18069,R.rts61],["r61_6d",0x1806d,R.rts61],["r61_72",0x18072,R.rts61],
  ["r61_79",0x18079,0x1807d],["t43",R.bpl43,R.rtsTramp],["t7f",R.beq7f,R.rtsTramp]];
for(const [nm,ph,tgt] of BR){ if(!Number.isFinite(tgt)) throw new Error("分支落点未配置 "+nm);
  const d=SS.dec(ph); if(!(d.len>0)) throw new Error("分支反解失败 "+nm);
  hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame); const x=c.x, sl=m[0x3b];
    const sn=on?{X:x,v3b:sl,v43X:m[0x43+x],v36X:m[0x36+x],v3cX:m[0x3c+x]}:null;
    orig(c); if(!on) return;
    logs.push({s:es,t:"B",nm,f:frame,lap,ic,ph:"ph$"+ph.toString(16),mn:d.mn,
      tkn:tknAt(c,tgt),tgt:"ph$"+tgt.toString(16),...sn}); }); }
/* ── [R] $8061 改写腿 ─────────────────────────────────────────────────────── */
hook(R.r61,(c,orig)=>{ const es=seq++, on=inWin(frame); const X=c.x;
  const sn=on?{X,v3b:m[0x3b],v43X:m[0x43+X],v369X:m[0x0369+X],v4aX:m[0x4a+X]}:null;
  const ci=on?{c0:callInfo(0)}:{}; orig(c); if(!on) return;
  logs.push({s:es,t:"R",st:"in",f:frame,lap,ic,...sn,...ci}); });
hook(R.sta43,(c,orig)=>{ const es=seq++, on=inWin(frame); const X=c.x, ad=0x43+X, pre=m[ad];
  const ci=on?{c0:callInfo(0),c1:callInfo(1)}:{}; orig(c); if(!on) return;
  logs.push({s:es,t:"R",st:"sta",f:frame,lap,ic,X,pre,post:m[ad],v3b:m[0x3b],v369X:m[0x0369+X],
    v43Xpre:pre,...ci}); });
hook(R.rts61,(c,orig)=>{ const es=seq++, on=inWin(frame); const ci=on?{c0:callInfo(0)}:{};
  orig(c); if(!on) return; logs.push({s:es,t:"R",st:"rts",f:frame,lap,ic,X:c.x,...ci}); });
/* ── [T]/[S]/[H] 跳板：入口、表读、jmpi、目标例程入口 ─────────────────────── */
hook(R.trampIn,(c,orig)=>{ const es=seq++, on=inWin(frame); const X=c.x, v43=m[0x43+X];
  const sn=on?{X,v3b:m[0x3b],v43X:v43,b7_43:(v43>>7)&1,l7:v43&0x7f,v36X:m[0x36+X],
    v3cX:m[0x3c+X],v4aX:m[0x4a+X],v316X:m[0x0316+X],v30fX:m[0x030f+X],...banks()}:null;
  const ci=on?{c0:callInfo(0),c1:callInfo(1)}:{}; orig(c); if(!on) return;
  logs.push({s:es,t:"T",f:frame,lap,ic,...sn,...ci}); });
hook(R.tbl,(c,orig)=>{ const es=seq++, on=inWin(frame); const Y=c.y, lo=SS.P[0x180a4+Y], hi=SS.P[0x180a5+Y];
  const tgt=lo|(hi<<8), tph=0x18000+(tgt-0x8000), row=FS.T9ITEMS[(Y>>1)];
  const ci=on?{c0:callInfo(0)}:{}; orig(c); if(!on) return;
  logs.push({s:es,t:"S",st:"tbl",f:frame,lap,ic,Y,k:Y>>1,lo,hi,tgt:"$"+tgt.toString(16),
    tph:"ph$"+tph.toString(16),own:(SS.routineAt(tph)||{}).name||null,
    expTgt:row?row.log:null,expOwn:row?row.routine:"(表外)",tabPh:"ph$"+(0x180a4+Y).toString(16),...ci}); });
hook(R.jmpi,(c,orig)=>{ const es=seq++, on=inWin(frame);
  const lo=m[0x29], hi=m[0x2a], tgt=lo|(hi<<8), tph=(tgt>=0x8000&&tgt<=0x9fff)?(0x18000+(tgt-0x8000)):-1, X=c.x;
  const ci=on?{c0:callInfo(0)}:{}; orig(c); if(!on) return;
  logs.push({s:es,t:"S",st:"jmpi",f:frame,lap,ic,X,v3b:m[0x3b],v43X:m[0x43+X],
    tgt:"$"+tgt.toString(16),tph:tph>=0?"ph$"+tph.toString(16):"(非 $8000 窗)",own:(SS.routineAt(tph)||{}).name||null,
    ret:"$a280",...ci}); });
hook(R.rtsTramp,(c,orig)=>{ const es=seq++, on=inWin(frame); const X=c.x, v43=m[0x43+X];
  orig(c); if(!on) return;
  logs.push({s:es,t:"T",st:"rts",f:frame,lap,ic,X,v3b:m[0x3b],v43X:v43,b7_43:(v43>>7)&1,
    l7:v43&0x7f}); });
const hset=new Map(); for(const it of FS.T9ITEMS){ if(!hset.has(it.ph)) hset.set(it.ph,[]); hset.get(it.ph).push(it.k); }
for(const [ph,ks] of hset){ const it=FS.T9ITEMS.find((x)=>x.ph===ph);
  hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame); const X=c.x, sl=m[0x3b];
    const sn=on?{X,v3b:sl,v43X:m[0x43+X],v316X:m[0x0316+X],v30fX:m[0x030f+X]}:null;
    const ci=on?{c0:callInfo(0)}:{}; orig(c); if(!on) return;
    logs.push({s:es,t:"H",f:frame,lap,ic,ph:"ph$"+ph.toString(16),ks:ks.join("/"),
      entry:it.entry,off:it.off,own:it.routine,span:it.span,...sn,...ci}); }); }
if(FLD.addr!==null&&FLD.ivip!==null){ const dIV=SS.dec(FLD.ivip); if(!(dIV.len>0)) throw new Error("--ivip 反解失败");
  hook(FLD.ivip,(c,orig)=>{ if(inWin(frame)) fireFld(c,null,"ph$"+FLD.ivip.toString(16)); orig(c); }); }
/* ── [W] 固定窗跳板 far_wrap（未闭合项⑤：jsr $FC83 到底做了什么）───────────── */
for(const [nm,ph] of [["in",0x1fc83],["js8000",0x1fc8c],["lda",0x1fc86],["jsff2d",0x1fc89]]){
  hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame);
    const sn=on?{vBFFF:m[0xbfff],...banks()}:null; const ci=on?{c0:callInfo(0)}:{};
    orig(c); if(!on) return;
    logs.push({s:es,t:"W",st:nm,f:frame,lap,ic,...sn,...ci}); }); }
/* ── [J] 两个跨窗调用站点：调用当时的窗映射 ───────────────────────────────── */
for(const [nm,ph] of [["main_edc3",0x1edc3],["ring_a1eb",0x121eb]]){
  hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame); const sn=on?{v3b:m[0x3b],x:c.x,...banks()}:null;
    orig(c); if(!on) return;
    logs.push({s:es,t:"J",nm,f:frame,lap,ic,ph:"ph$"+ph.toString(16),...sn}); }); }
/* ── [K]/[N]/[E] 与已发表数对拍 ───────────────────────────────────────────── */
hook(SS.MOTION_KERNEL,(c,orig)=>{ const es=seq++, sl=m[0x19], d=m[0x0316+sl];
  const ci=inWin(frame)?{c0:callInfo(0)}:{}; orig(c); if(!inWin(frame)) return;
  logs.push({s:es,t:"K",f:frame,lap,ic,slot:sl,d,zero:d===0?1:0,v3b:m[0x3b],v43:m[0x43+sl],...ci}); });
hook(0x08065,(c,orig)=>{ const es=seq++, Y=c.y, on=inWin(frame);
  const sn=on?{slot:Y,v43:m[0x43+Y],v316:m[0x0316+Y]}:null; orig(c); if(!on) return;
  logs.push({s:es,t:"N",f:frame,lap,ic,...sn,b7:((sn.v43>>7)&1),l7:sn.v43&0x7f}); });
hook(FS.FENTRY,(c,orig)=>{ const es=seq++, on=inWin(frame); const ci=on?{c0:callInfo(0)}:{};
  orig(c); if(!on) return; logs.push({s:es,t:"E",f:frame,lap,ic,idx:m[0x0424],v34:m[0x34],...ci}); });
/* ── 写面（门字段＋选择子＋参数）──────────────────────────────────────────── */
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
/* 数组域**天然重叠**（$36,X 槽 6＝$3C,X 槽 0＝$3c；$3c,X 槽 7＝$43,X 槽 0＝$43）：
 * 用 ARR.find 的第一个命中当归属，就是拿「次序」冒充证据（P5b26 勘误⑥同一个坑）。
 * 本批一次写只出一条事件，但同时记：地址、覆盖该址的**全部**候选数组、反解出的指令基址与索引；
 * 归属优先由「指令基址 == 哪个数组的基址」给出，解不出且只有唯一候选才落该候选，否则明记 arr="?"。 */
const ARR=[{t:"Z",lo:0x0036,hi:0x003c,base:0x0036,name:"36",nslot:7},
  {t:"Z",lo:0x003c,hi:0x0043,base:0x003c,name:"3c",nslot:7},
  {t:"Z",lo:0x0043,hi:0x0049,base:0x0043,name:"43",nslot:7},
  {t:"Z",lo:0x004a,hi:0x0052,base:0x004a,name:"4a",nslot:9},
  {t:"Z",lo:0x030f,hi:0x0315,base:0x030f,name:"30f",nslot:7},
  {t:"Z",lo:0x0316,hi:0x031c,base:0x0316,name:"316",nslot:7}];
const SNAP=[["q36",0x0036,8],["q3c",0x003c,8],["q43",0x0043,NSLOT],["q4a",0x004a,9],
  ["q30f",0x030f,NSLOT],["q316",0x0316,NSLOT]];
function eaOf(d,x,y){ const md=d.md;
  if(md==="z") return d.zp;
  if(md==="X"||md==="Z") return (d.zp+x)&0xff;
  if(md==="Y") return (d.zp+y)&0xff;
  if(md==="a") return d.abs;
  if(md==="A") return (d.abs+x)&0xffff;
  if(md==="B") return (d.abs+y)&0xffff;
  if(md==="J"){ const lo=m[d.zp]|(m[(d.zp+1)&0xff]<<8); return (lo+y)&0xffff; }
  if(md==="I"){ const p=(d.zp+x)&0xff; const lo=m[p]|(m[(p+1)&0xff]<<8); return (lo+y)&0xffff; }
  return null; }
function resolveAt(ph,addr,x,y){ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue;
    const d=SS.dec(ip); if(!d||d.len!==l||!d.mn||!WR.has(d.mn)) continue;
    const ea=eaOf(d,x,y); if(ea===null||(ea&0xffff)!==addr) continue;
    const base=(d.md==="a"||d.md==="A"||d.md==="B")?d.abs:d.zp;
    const idx=(d.md==="X"||d.md==="Z")?"X":(d.md==="Y"?"Y":"");
    return {ip,txt:d.text,mn:d.mn,md:d.md,base:(d.md==="J"||d.md==="I")?null:base,idx,
      indirect:(d.md==="J"||d.md==="I")}; }
  return null; }
const wCnt={}; let unresW=0,unresBy={},indW=0;
const ow=bus.write.bind(bus);
bus.write=function(addr,value){ const cands=ARR.filter((a)=>addr>=a.lo&&addr<=a.hi);
  if(!cands.length) return ow(addr,value);
  const inF=inWin(frame), pc=cpu.pc, ph=cpu.physOf(pc), r=resolveAt(ph,addr,cpu.x,cpu.y);
  const pre=m[addr], bpre=(pre>>7)&1, bpost=(value>>7)&1;
  const L={s:seq++,t:"Z",f:frame,lap,ic,addr,vpre:pre,v:value,cands:cands.map((a)=>a.name).join("/"),
    bpre,bpost,tr:(bpre+"→"+bpost),pc:"ph$"+ph.toString(16),a:cpu.a,x:cpu.x,y:cpu.y,v3b:m[0x3b],
    v19:m[0x19],own:null};
  if(r){ const ip=r.ip; L.ip="ph$"+ip.toString(16); L.txt=r.txt; L.mn=r.mn; L.md=r.md;
    L.base=r.base; L.ind=r.idx||"";
    L.own=(SS.routineAt(ip)||{}).name||null;
    if(r.indirect){ L.indirect=1; indW++; } else { L.idxv=(r.idx==="X"?cpu.x:(r.idx==="Y"?cpu.y:null)); } }
  else { L.txt="(未反解)"; unresW++; const k="ph$"+ph.toString(16); unresBy[k]=(unresBy[k]||0)+1; }
  { const hit=r&&!r.indirect?cands.find((a)=>a.base===r.base):null;
    const arr=hit||((cands.length===1)?cands[0]:null);
    if(arr){ L.arr=arr.name; L.slot=addr-arr.base; L.shift=hit?(r.base-arr.base):null;
      if(!hit) L.ambOnly=1; } else { L.arr="?"; L.slot=null; }
    L.ncand=cands.length; }
  if(inF){ Object.assign(L,chain()); wCnt[L.arr]=(wCnt[L.arr]||0)+1; logs.push(L); }
  return ow(addr,value); };
/* ── 主循环 ＋ 帧末快照 ───────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f);
  if(pk) for(const [a,v] of pk){ const cs2=ARR.filter((x)=>a>=x.lo&&a<=x.hi);
    if(inWin(f)&&cs2.length) logs.push({s:seq++,t:"PK",f,lap,ic,addr:a,vpre:m[a],v,
      cands:cs2.map((x)=>x.name).join("/"),arr:cs2.length===1?cs2[0].name:"?",
      slot:cs2.length===1?(a-cs2[0].base):null});
    m[a]=v; }
  ours.frame();
  if(inWin(f)){ const q={}; for(const [k,b,len] of SNAP) q[k]=Array.from({length:len},(_,i)=>m[b+i]);
    logs.push({s:seq++,t:"F",f,lap,ic,...q,bk0:mmc3.prg[0],bk1:mmc3.prg[1],v3b:m[0x3b]}); } }
logs.sort((a,b)=>a.s-b.s);
const out=arg("--json","/tmp/farreach.jsonl");
fs.writeFileSync(out,logs.map((l)=>JSON.stringify(l)).join("\n")+"\n");
const cs={}; for(const l of logs) cs[l.t]=(cs[l.t]||0)+1;
console.log("tape="+TAPE+" frames="+N+" win="+S0+"-"+S1+"（上界开区间）"+
  (FLD.addr!==null?"  干预[圈首改字段]=$"+FLD.addr.toString(16)+(FLD.frame!==null?"@f"+FLD.frame:" 整带")+
   (FLD.and!==null?" and=$"+FLD.and.toString(16):"")+(FLD.or!==null?" or=$"+FLD.or.toString(16):"")+
   (FLD.slot!==null?" 只槽"+FLD.slot:" 全 X")+(FLD.ivip!==null?" 施加@ph$"+FLD.ivip.toString(16):" 施加@圈首")
   +" 命中="+fldFired:""));
console.log("  挂钩缺失="+miss.length+(miss.length?" "+JSON.stringify(miss.slice(0,12)):""));
console.log("  [A]环入口="+(cs.A||0)+"  [L]圈首="+JSON.stringify(Object.entries(logs.filter((l)=>l.t==="L").reduce((a,l)=>{a["环"+l.ring]=(a["环"+l.ring]||0)+1;return a;},{})))+
  "  [B]分支="+(cs.B||0)+"  [R]改写腿="+(cs.R||0));
console.log("  [T]跳板入口="+(cs.T||0)+"  [S]表读/jmpi="+(cs.S||0)+"  [H]目标例程入口="+(cs.H||0)+
  "  [W]far_wrap="+(cs.W||0)+"  [J]跨窗站点="+(cs.J||0));
console.log("  [K]内核="+(cs.K||0)+"  [N]bank2 路由="+(cs.N||0)+"  [E]族 A 入口="+(cs.E||0));
console.log("  写面 Z 事件归属="+JSON.stringify(wCnt)+"  归属不明 arr=?="+(wCnt["?"]||0)+
  "  重叠址多候选="+(logs.filter((l)=>l.t==="Z"&&l.ncand>1).length));
console.log("  （旧数组计数口径，仅对照）="+JSON.stringify(Object.fromEntries(Object.entries(cs).filter((x)=>"PQGDMV".includes(x[0]))))+
  "  （写面只在带内入册，与 fardisp 从 frame 0 起记的口径不同）计数="+JSON.stringify(wCnt)+"  未反解="+unresW+"  间接="+indW+
  (unresW?" "+JSON.stringify(unresBy):""));
console.log("  环入口按副本="+JSON.stringify(logs.filter((l)=>l.t==="A").reduce((a,l)=>{a["copy"+l.copy]=(a["copy"+l.copy]||0)+1;return a;},{}))+
  "  跨窗站点按名="+JSON.stringify(logs.filter((l)=>l.t==="J").reduce((a,l)=>{a[l.nm+"/bk0="+l.bk0]=(a[l.nm+"/bk0="+l.bk0]||0)+1;return a;},{})));
console.log("  环入口第 0 层 caller="+JSON.stringify(Object.entries(logs.filter((l)=>l.t==="A").reduce((a,l)=>{
  const k=(l.c0&&l.c0.ph?l.c0.ph:"(无)")+"@"+((l.c0&&l.c0.own)||"?"); a[k]=(a[k]||0)+1; return a;},{}))));
console.log("  环入口窗映射="+JSON.stringify(Object.entries(logs.filter((l)=>l.t==="A").reduce((a,l)=>{
  const k="bk0="+l.bk0; a[k]=(a[k]||0)+1; return a;},{}))));
console.log("  事件计数="+JSON.stringify(cs)+"  jsonl="+out+"  行数="+logs.length);
