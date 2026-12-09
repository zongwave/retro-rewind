"use strict";
/* P5b26 第二套派发家族**动态层**采集器（纯取证，零规则落地；不命名 R-MOVE-2、不连 Game::tick()）。
 * 只裁 P5b25 留下的那个洞：扫描环路由解释不了的写站，到底由哪条派发路径执行。两条家族分开挂：
 *   族 A＝far_dispatch_8825（bank6）：入口 $8825(=jsr $98e4 序言)→$882F 闸门($34&7)→$8846 JMPI $29:$2A
 *        （$0424 查 $884D 跳表，28 项）→目标例程→RTS 弹回假返回址 $8849(=jsr $948f 尾声)
 *   族 B＝bank4 的 scene_gate_a1c8→main_slot_scan_a1d3（两圈槽环 $3b=2,3）→slot_scroll_tick_8020
 *        →slot_state_tick_806e→$80BD 三连(jsr $8236/$846F/$82ED)→script 链（P5b25 那条 ph$102b1 在这条上）
 * 事件层（各记各的，谁也不给谁代证）：
 *   [E] far 入口现场（决策前一律在 orig 之前取）      [B] $882F 闸门分支 taken
 *   [D] $8846 JMPI 之前的派发决定（$0424、$29:$2A、静态表期望目标）
 *   [T] 28 个表项目标入口实际执行                     [M] 序言/尾声/成员入口
 *   [G] 边界 $8849（分析器按 [B] 分类＝闸门跳过 vs 目标 RTS 弹回）
 *   [N] 扫描环路由现场 ph$08065（与 P5b18-20 已发表数对拍）  [K] 运动内核入口（与已发表 K 数对拍）
 *   [C] 族 B 站点（scene/scan/loopJs/scroll/state/triple/cmd8236/svc846f/neg82ed/swap82c2/tick80c7/gate8279）
 *   [L] 关键写手直挂（含 X/Y 与 pre/post 与调用链）
 *   [P][R][U][V][W][S][X][Y][Z] 总线写面（$41/$43/$4a/$030F/$0316/$0359/$0361/$0369/$03E7）
 *   [Q] $03e7 静态读点实际执行（身份取证：谁读它、读到什么）
 *   [F] 帧末快照（影子重放用）                        [PK] 磁带 poke
 * 归因通道＝**硬件返回址链** c0/c1/c2（不是运行时上下文栈）：编译壳 cpu.compiled[ph] 一次只执行
 * **一条指令＋一次 edge()**，所以「orig 之前 push、orig 之后 pop」包不出任何作用域（首版 ctxA/ctxB
 * 恒空，见正文 §2 勘误①）。族 A 的指纹是 c 链里出现假返回址 $8848/$8849，族 B 的指纹是链上出现
 * tick 链例程名；两条通道＋[E]…[G] 事件括号（按 seq 区间）互相独立，可交叉核对。
 * 干预（L3）两条通道：
 *   派发改写  --redir F（该帧那一次把 $29:$2A 改指 skip_tramp $88c2；--each 不限一次；--redirself 假手术）
 *   写手冻结  --wkeep <写手phys> [+ --wframe F]
 * 用法: node tools/fardisp.js [--tape tape_play1] --frames 6000 --win 3227-6000 --json /tmp/p.jsonl */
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
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const logs=[],miss=[]; let seq=0, ic=0;
const NSLOT=7;
const FAR={entry:0x18825,gate:0x1882f,disp:0x18846,bound:0x18849,pro:0x198e4,svc:0x18ed3,guard:0x1948f,
  mode34:0x189f7};
/* 族 B 站点：三个已知入口＋$80BD 三连里的三个 jsr＋被分支抵达的两个 script 段（$8279/$82c2 静态上
 * 没有 JSR/JMP 调用点，它们由 $8236 体内的 beq 落进——[T5] 的「静态进入者＝无」是这个意思） */
const TICK={scene:0x121c8,scan:0x121d3,loopJs:0x121eb,scroll:0x10020,state:0x1006e,triple:0x100bd,
  cmd8236:0x10236,gate8279:0x10279,swap82c2:0x102c2,svc846f:0x1046f,neg82ed:0x102ed,tick80c7:0x100c7};
const CTXB=new Set(["scroll","state","gate8279"]);
/* [L] 关键写手：盲写族（spawn/sweep）＋族 B script 链＋far 表目标里的 $43/$4a 写站 */
const WRITERS=[0x192fd,0x19301,0x1930d,0x1935a,0x1935f,0x19371,0x19379,0x1938c,
  0x1d17c,0x1d19d,0x1d1a1,
  0x10090,0x10263,0x10270,0x10275,0x1029a,0x102a0,0x102b1,0x102bb,
  0x102c9,0x102d1,0x102e3,0x102e8,0x10132,0x10137,0x10194,0x1019a,0x1019e,0x101a3,0x1048d,
  0x19715,0x19727,0x18d86,0x18d8a];
const RDSITES=[0x093a4,0x093c0,0x0952a,0x0955a,0x0af1a,0x0af6b];   /* [T4] 的六条 $03e7 读点 */
const SCAN_JS=0x08065, KER=SS.MOTION_KERNEL;
/* 写面监视范围：规范基址与它的别名基址（规范＋2）都要覆盖，否则别名写站整批漏网（见静态层 [T8]）。
 * 段之间不得重叠；slot＝addr−base，超出 0..6 的一律由分析器单独记账。 */
const ARR=[{t:"P",lo:0x0041,hi:0x0042,base:0x0041,name:"41"},
  {t:"R",lo:0x0043,hi:0x0049,base:0x0043,name:"43"},
  {t:"U",lo:0x004a,hi:0x0052,base:0x004a,name:"4a"},
  {t:"V",lo:0x030f,hi:0x0315,base:0x030f,name:"30f"},
  {t:"W",lo:0x0316,hi:0x031c,base:0x0316,name:"316"},
  {t:"S",lo:0x0359,hi:0x0360,base:0x0359,name:"359"},
  {t:"X",lo:0x0361,hi:0x0368,base:0x0361,name:"361"},
  {t:"Y",lo:0x0369,hi:0x0370,base:0x0369,name:"369"},
  {t:"Z",lo:0x03e7,hi:0x03ed,base:0x03e7,name:"3e7"}];
const SNAP=[["q41",0x0041,2],["q43",0x0043,NSLOT],["q4a",0x004a,9],["q30f",0x030f,NSLOT],
  ["q316",0x0316,NSLOT],["q359",0x0359,8],["q361",0x0361,8],["q369",0x0369,8],["q3e7",0x03e7,NSLOT]];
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
/* ── 族 A ─────────────────────────────────────────────────────────────────── */
let lastGateTaken=null;
hook(FAR.entry,(c,orig)=>{ const es=seq++, on=inWin(frame);
  const sn=on?{v34:m[0x34],idx:m[0x0424],v0422:m[0x0422],v0423:m[0x0423],v3b:m[0x3b],x:c.x,y:c.y,a:c.a,sp:c.sp,
    q316:slot7(0x0316),q3e7:slot7(0x03e7),q43:slot7(0x43)}:null;
  const ci=on?chain():{}; lastGateTaken=null; orig(c); if(!on) return;
  logs.push({s:es,t:"E",f:frame,lap,ic,...sn,...ci}); });
hook(FAR.gate,(c,orig)=>{ orig(c); if(!inWin(frame)) return;
  const tkn=(cpu.physOf(c.pc)===FAR.bound)?1:0; lastGateTaken=tkn;
  logs.push({s:seq++,t:"B",f:frame,lap,ic,ph:"ph$1882f",mn:"bne",tkn,v34:m[0x34],idx:m[0x0424]}); });
const REDIR=(arg("--redir",null)===null)?null:{frame:NUM(arg("--redir","0")),
  each:argv.includes("--each"),self:argv.includes("--redirself")};
let redirFired=0;
hook(FAR.disp,(c,orig)=>{ const es=seq++, on=inWin(frame);
  const tl=m[0x29]|(m[0x2a]<<8), idx=m[0x0424], row=FS.tableRows[idx];
  let iv=null;
  if(on&&REDIR&&(REDIR.each||!redirFired)&&(REDIR.self||frame===REDIR.frame)){
    const to=REDIR.self?tl:0x88c2, lo0=to&0xff, hi0=to>>8;
    if(lo0!==m[0x29]||hi0!==m[0x2a]){ m[0x29]=lo0; m[0x2a]=hi0; }
    iv={from:"$"+tl.toString(16),to:"$"+to.toString(16),self:!!REDIR.self}; redirFired++; }
  orig(c); if(!on) return;
  const tph=tl>=0x8000&&tl<=0x9fff?0x18000+(tl-0x8000):-1;
  logs.push({s:es,t:"D",f:frame,lap,ic,idx,tl:"$"+tl.toString(16),
    tph:tph>=0?"ph$"+tph.toString(16):null,own:tph>=0?((SS.routineAt(tph)||{}).name||null):null,
    expTgt:row?row.log:null,expOwn:row?row.routine:"(表外)",
    v34:m[0x34],gate:lastGateTaken,iv:iv?{...iv}:1}); });
/* [T] 28 个表项目标（去重后逐个挂） */
const tset=new Map(); for(const r of FS.tableRows){ if(!tset.has(r.ph)) tset.set(r.ph,r); }
let tEv=0;
for(const [ph,row] of tset){ const idxs=FS.tableRows.filter((x)=>x.ph===ph).map((x)=>x.idx);
  hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame);
    const sn=on?{x:c.x,y:c.y,a:c.a,sp:c.sp,idx:m[0x0424],v3b:m[0x3b],
      v43x:m[0x43+m[0x3b]],v4ax:m[0x4a+m[0x3b]],v316x:m[0x0316+m[0x3b]],v3e7x:m[0x03e7+m[0x3b]]}:null;
    const ci=on?chain():{}; orig(c); if(!on) return; tEv++;
    logs.push({s:es,t:"T",f:frame,lap,ic,ph:"ph$"+ph.toString(16),row:idxs.join("/"),
      span:row.span,own:row.routine,...sn,...ci}); }); }
for(const [nm,ph] of [["pro",FAR.pro],["svc",FAR.svc],["mode34",FAR.mode34],["guard",FAR.guard]]){
  hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame);
    const sn=on?{x:c.x,y:c.y,a:c.a,sp:c.sp,idx:m[0x0424],v34:m[0x34],v0422:m[0x0422],v0423:m[0x0423]}:null;
    const ci=on?{c0:callInfo(0)}:{}; orig(c); if(!on) return;
    logs.push({s:es,t:"M",st:nm,f:frame,lap,ic,ph:"ph$"+ph.toString(16),...sn,...ci}); }); }
hook(FAR.bound,(c,orig)=>{ const es=seq++, on=inWin(frame); const ci=on?chain():{};
  const gt=lastGateTaken; orig(c); if(!on) return;
  logs.push({s:es,t:"G",f:frame,lap,ic,gate:gt,idx:m[0x0424],v34:m[0x34],...ci}); });
/* ── 族 B ─────────────────────────────────────────────────────────────────── */
let cEv=0;
for(const [nm,ph] of Object.entries(TICK)){
  hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame);
    const X=c.x, sl=m[0x3b];
    const sn=on?{X,x:c.x,y:c.y,a:c.a,sp:c.sp,v3b:sl,v34:m[0x34],v0422:m[0x0422],
      v3cX:m[0x3c+X],v3eX:m[0x3e+X],vc1X:m[0xc1+X],v45X:m[0x45+X],v4cX:m[0x4c+X],vbfX:m[0xbf+X],
      v43s:m[0x43+sl],v4as:m[0x4a+sl],v316s:m[0x0316+sl],v3e7s:m[0x03e7+sl],v30fs:m[0x030f+sl],
      f43:((m[0x43+sl]>>7)&1),v3c:m[0x3c+sl],v003c:m[0x003c+sl]}:null;
    const ci=on?chain():{}; orig(c); if(!on) return; cEv++;
    logs.push({s:es,t:"C",st:nm,f:frame,lap,ic,ph:"ph$"+ph.toString(16),...sn,...ci}); }); }
/* ── [N] 扫描环路由现场 ＋ [K] 内核入口（与已发表数对拍）────────────────────── */
let nEv=0,kEv=0;
hook(SCAN_JS,(c,orig)=>{ const Y=c.y, es=seq++, on=inWin(frame);
  const sn=on?{slot:Y,v43:m[0x43+Y],v4a:m[0x4a+Y],v316:m[0x0316+Y],v3e7:m[0x03e7+Y],v3b:m[0x3b]}:null;
  const ci=on?{c0:callInfo(0)}:{}; orig(c); if(!on) return; nEv++;
  logs.push({s:es,t:"N",f:frame,lap,ic,...sn,...ci,b7:((sn.v43>>7)&1),l7:sn.v43&0x7f}); });
hook(KER,(c,orig)=>{ const es=seq++, sl=m[0x19], d=m[0x0316+sl]; const ci=inWin(frame)?chain():{};
  orig(c); if(!inWin(frame)) return; kEv++;
  logs.push({s:es,t:"K",f:frame,lap,ic,slot:sl,d,zero:d===0?1:0,
    v3b:m[0x3b],v43:m[0x43+sl],...ci}); });
/* ── [Q] $03e7 静态读点实际执行 ────────────────────────────────────────────── */
for(const ph of RDSITES){ const d=SS.dec(ph); if(!(d.len>0)) throw new Error("读点反解失败 "+ph.toString(16));
  const base=(d.md==="a"||d.md==="A"||d.md==="B")?d.abs:d.zp;
  hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame); const idxv=d.idx==="X"?c.x:(d.idx==="Y"?c.y:0);
    const addr=(base+idxv)&0xffff; orig(c); if(!on) return;
    logs.push({s:es,t:"Q",f:frame,lap,ic,ip:"ph$"+ph.toString(16),txt:d.text,base,
      idxReg:d.idx,idxv,addr,slot:addr-0x03e7,val:cpu.a,own:(SS.routineAt(ph)||{}).name}); }); }
/* ── [L] 关键写手直挂 ＋ 冻结干预 ─────────────────────────────────────────── */
const WFLT=[]; for(let i=0;i<argv.length;i++) if(argv[i]==="--wkeep"){ const nxt=argv.indexOf("--wkeep",i+1);
  const seg=argv.slice(i,nxt<0?argv.length:nxt); const k=seg.indexOf("--wframe");
  WFLT.push({ph:NUM(seg[1]),keep:true,frame:k>=0?NUM(seg[k+1]):null}); }
let lEv=0,wfltHit=0;
for(const ph of WRITERS){ const d=SS.dec(ph); if(!(d.len>0)) throw new Error("写手反解失败 "+ph.toString(16));
  const base=(d.md==="a"||d.md==="A"||d.md==="B")?d.abs:d.zp;
  hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame);
    const idxv=d.idx==="X"?c.x:(d.idx==="Y"?c.y:0), addr=(base+idxv)&0xffff, pre=m[addr];
    const ci=on?{c0:callInfo(0),c1:callInfo(1)}:{}; orig(c); if(!on) return; lEv++;
    logs.push({s:es,t:"L",f:frame,lap,ic,ip:"ph$"+ph.toString(16),txt:d.text,base,
      idxReg:d.idx,idxv,addr,slot:addr-base,pre,post:m[addr],own:(SS.routineAt(ph)||{}).name,
      x:c.x,y:c.y,v3b:m[0x3b],v43:m[0x43+c.x],sp:c.sp,...ci}); }); }
/* ── 写面 ＋ 调用链 ＋ 别名换算 ────────────────────────────────────────────── */
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
function eaOf(d,x,y){ const md=d.md;
  if(md==="z") return d.zp;
  if(md==="X"||md==="Z") return (d.zp+x)&0xff;
  if(md==="Y") return (d.zp+y)&0xff;
  if(md==="a") return d.abs;
  if(md==="A") return (d.abs+x)&0xffff;
  if(md==="B") return (d.abs+y)&0xffff;
  /* 间接寻址静态上算不出来，运行时可算：($zp),Y 与 ($zp,X) ——P5b25 记的「静态不可判定」写站在这里落地 */
  if(md==="J"){ const lo=m[d.zp]|(m[(d.zp+1)&0xff]<<8); return (lo+y)&0xffff; }
  if(md==="I"){ const p=(d.zp+x)&0xff; const lo=m[p]|(m[(p+1)&0xff]<<8); return (lo+y)&0xffff; }
  return null; }
function resolveAt(ph,addr,x,y){ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue;
    const d=SS.dec(ip); if(!d||d.len!==l||!d.mn||!WR.has(d.mn)) continue;
    const ea=eaOf(d,x,y);
    if(ea===null||((ea&0xffff)!==addr)) continue;
    const base=(d.md==="a"||d.md==="A"||d.md==="B")?d.abs:d.zp;
    const idx=(d.md==="X"||d.md==="Z")?"X":(d.md==="Y"?"Y":"");
    const indirect=(d.md==="J"||d.md==="I");
    return {ip,txt:d.text,mn:d.mn,md:d.md,base:indirect?null:base,idx,indirect}; }
  return null; }
const wCnt={},unresBy={}; let unresW=0,outSpanW=0,indW=0;
const ow=bus.write.bind(bus);
bus.write=function(addr,value){ const arr=ARR.find((a)=>addr>=a.lo&&addr<=a.hi);
  if(!arr) return ow(addr,value);
  const inF=inWin(frame), pc=cpu.pc, ph=cpu.physOf(pc), r=resolveAt(ph,addr,cpu.x,cpu.y), ip=r?r.ip:null;
  const own=ip!==null?(SS.routineAt(ip)||{}).name:null;
  let v=value;
  const wf=(inF&&WFLT.length&&ip!==null)?WFLT.find((x)=>x.ph===ip&&(x.frame===null||x.frame===frame)):null;
  if(wf){ const nv=m[addr]; if(nv!==value){ wfltHit++;
      logs.push({s:seq++,t:"IV",f:frame,lap,ic,ip:"ph$"+ip.toString(16),addr,arr:arr.name,
        slot:addr-arr.base,pre:m[addr],from:value,to:nv,keep:true,chan:"wkeep"}); }
    v=nv; }
  const L={s:seq++,t:arr.t,f:frame,lap,ic,arr:arr.name,slot:addr-arr.base,addr,
    vpre:m[addr],v,pc:"ph$"+ph.toString(16),a:cpu.a,x:cpu.x,y:cpu.y,v3b:m[0x3b],v19:m[0x19],own:own||null};
  if(r){ L.ip="ph$"+ip.toString(16); L.txt=r.txt; L.md=r.md; L.rmn=r.mn;
    if(r.indirect){ L.indirect=1; indW++; L.note="间接寻址 EA（静态不可判定，运行时算出）"; }
    else { L.shift=r.base-arr.base; L.idxv=(r.idx==="X"?cpu.x:(r.idx==="Y"?cpu.y:null));
      /* 恒等式：slot＝addr−规范基址＝(base−规范基址)＋索引＝shift＋idxv。所以「索引−偏移==槽号」
       * 只要落进监视段就必然成立，**不构成证据**；真正的判据是槽号与「当前循环槽 $3b／内核槽 $19」
       * 是否一致，以及 X 的值域是否越出 0..6（越出＝写的是别的表）。见分析器 [A4]。 */
      L.slotFromIdx=(L.idxv===null?null:L.idxv+L.shift);
      L.slotEqLoop=(L.slotFromIdx!==null&&L.slotFromIdx===L.v3b)?1:0;
      L.slotEqKern=(L.slotFromIdx!==null&&L.slotFromIdx===L.v19)?1:0; } }
  else { L.txt="(未反解)"; unresW++;
    const k="pc ph$"+ph.toString(16)+" addr$"+addr.toString(16); unresBy[k]=(unresBy[k]||0)+1; }
  if(ip!==null&&!SS.routineAt(ip)) outSpanW++;
  Object.assign(L,chain());
  wCnt[arr.name]=(wCnt[arr.name]||0)+1;
  logs.push(L); return ow(addr,v); };
/* ── [F] 帧末快照 ＋ 主循环 ─────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f);
  if(pk) for(const [a,v] of pk){ const ar=ARR.find((x)=>a>=x.lo&&a<=x.hi);
    if(inWin(f)&&ar) logs.push({s:seq++,t:"PK",f,lap,ic,addr:a,vpre:m[a],v,slot:a-ar.base,arr:ar.name});
    m[a]=v; }
  ours.frame();
  if(inWin(f)){ const q={}; for(const [k,b,len] of SNAP) q[k]=Array.from({length:len},(_,i)=>m[b+i]);
    logs.push({s:seq++,t:"F",f,lap,ic,...q,v34:m[0x34],idx:m[0x0424],v0422:m[0x0422],v3b:m[0x3b]}); } }
logs.sort((a,b)=>a.s-b.s);
const out=arg("--json","/tmp/fardisp.jsonl");
fs.writeFileSync(out,logs.map((l)=>JSON.stringify(l)).join("\n")+"\n");
const cs={}; for(const l of logs) cs[l.t]=(cs[l.t]||0)+1;
console.log("tape="+TAPE+" frames="+N+" win="+S0+"-"+S1+"（上界开区间）"+
  (REDIR?"  干预[派发改写]="+(REDIR.self?"假手术(改回自身)":"@f"+REDIR.frame+(REDIR.each?" 每帧":" 仅一次")):"")+
  (WFLT.length?"  干预[写手冻结]="+WFLT.map((x)=>"ph$"+x.ph.toString(16)+(x.frame!==null?"@f"+x.frame:" 整带")).join(" "):""));
console.log("  挂钩缺失="+miss.length+(miss.length?" "+JSON.stringify(miss.slice(0,10)):""));
console.log("  [E]far入口="+(cs.E||0)+"  [B]闸门分支="+(cs.B||0)+"  [D]派发决定="+(cs.D||0)+
  "  [T]表项目标执行="+tEv+"  [G]边界 $8849="+(cs.G||0));
console.log("  [M]家族成员入口="+JSON.stringify(Object.entries(logs.filter((l)=>l.t==="M").reduce((a,l)=>{a[l.st]=(a[l.st]||0)+1;return a;},{}))));
console.log("  [C]族 B 站点="+JSON.stringify(Object.entries(logs.filter((l)=>l.t==="C").reduce((a,l)=>{a[l.st]=(a[l.st]||0)+1;return a;},{}))));
console.log("  [N]扫描环路由="+nEv+"  [K]运动内核="+kEv+"  [L]写手直挂="+lEv+"  [Q]$03e7 读点="+(cs.Q||0));
console.log("  总线写面="+JSON.stringify(wCnt)+"  未反解="+unresW+"  其中间接寻址="+indW+"  已证 spans 外="+outSpanW);
if(unresW) console.log("  未反解明细="+JSON.stringify(Object.entries(unresBy).sort((a,b)=>b[1]-a[1]).slice(0,10)));
console.log("  干预命中：派发改写="+redirFired+"  写手冻结="+wfltHit+
  ((REDIR&&redirFired===0)||(WFLT.length&&wfltHit===0)?"  ⚠ 一次没命中＝假阴性":""));
console.log("  事件计数="+JSON.stringify(cs));
console.log("  jsonl="+out+"  行数="+logs.length);
