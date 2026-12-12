"use strict";
/* P5b48 $000E 零页格的全写手账、宿主归属与「装载→使用」窗口（纯取证，零规则落地：
 * 不命名 R-MOVE-2、候选派发模型措辞不动、不连 Game::tick()、Rust 领域 crate 零改动、
 * golden／idiom／契约三件一字未动）。
 *
 * 本批答 P5b47 的开放项：「$000E 的变址别名写手族（ph$0b43a/0b4a0/0b4bf/1d203）宿主归属与语义
 * ——谁在用 $0008+$X 当滑动窗口写 $000E」。
 * 本批读数给出的答案与那句猜测**不同**：那不是"拿 $0008,X 当滑动窗口去踩 $000E"。
 *   三条 $8,X 站的 X 来自例程首条 `ldx $1c`，带内 $1c 只取 {0,6}；X=6 时
 *   `$8,X/$a,X/$b,X/$d,X` ＝ $0E/$10/$11/$13，即**第二块记录自己的基址**（六字节记录、两槽双缓冲）。
 *   ⇒ 它们写 $000E 是"另一条记录的同名字段"，不是别名踩脚。
 * 同时本批把 $000E 的**全部**总线写逐笔归属，得到「一格多主」：
 *   ①collect_sort_entities `inc $e`（热计数，RMW 因子 2）②collect_sort_entities `sta $e`
 *   ③attr_shadow_merge_c326 `sta $e` ④dual_slot_emit_stage 两臂 `sta $e`（＝P5b31 [S4c] 已发表写手）
 *   ⑤record8_load_recenter `$8,X` 臂（$1c=6）⑥spawn_origin_prep_d1ff `$4,X`×$10..$00 的 $FF 清块。
 *
 * 六条证人链，各自立账：
 *  链1 静态自检：名册＝decayreach.census($0E) 的已证对齐写站（P5b46 补表后含 `inc $e`）；
 *      名册外写手清单＝冻结快照 evidence/p5b48_w0e_snapshot.json；逐站 SS.dec 字节＝声明形态、
 *      宿主 routineAt 必须命中该例程 spans。不符＝启动即抛。
 *  链2 两通道恒等：每个写手 PC 装指令钩（cpu.compiled[ph] 包裹，口径＝P5b12）在**执行前**取 X/Y/零页
 *      复算 ea，预测命中数＝Σ(exec where ea≡$0E)；总线观察者独立计同一 PC 的事件数；
 *      判据＝预测×形态因子（RMW 2／存储 1）≡ 总线事件数。两条通道来源不同，任一 ea 口径写错必失配。
 *  链3 账目闭合：$000E 总线事件总数 ≡ Σ 逐 PC 分类账，未反解必须 0（反解＝post-PC 回看 1..4 字节 + ea 复算）。
 *  链4 家族语义：按宿主例程族汇总写事件与值分布（inc 的 pre/post 步进、清块族必须恒写 $FF）。
 *  链5 record8 的 $1c 证人：入口读 $1c 的带内值域 V（**读数导出、不写死**）、三站 X 集合 ⊆ V、
 *      例程 caller 多重集全落 object_scan_driver spans（未落 0）。⇒ 支撑把 idiom 注「X=槽」限定成
 *      「X=$1c∈V」（本批只登记，不改 idiom 文件）。
 *  链6 装载→使用窗口：dual_slot_emit 两臂写 $0E（ph$0adee／ph$0ae0b）到 sprite_attr_dispatch_patch
 *      读 $0E（ph$0ae23）之间：窗口内跨家族写 $0E 必须 0，且读到的值 ≡ 刚装载的值。
 *      窗口指令数与 NMI 频率同印——带内 0 反证 ≠ 结构性不可能，这条边界必须写读数旁。
 *  链7 跨批对拍：与 P5b47 **已发表**档（evidence/p5b47_<band>_*.txt 的 C5 分类账 + PIN.elseByAddr
 *      + PIN.exec/wIn[$0E 名册站]）逐项相等。这是本批唯一不吃自身读数的外部证人。
 *
 * ★口径六条
 *   ① 站点一律物理址 ph；post-PC（写事件发生时的 PC 读数）与指令起始 PC 分开记（P5b47 教训）。
 *   ② 执行计数只认 cpu.compiled[ph]；解释器计数器不作判据。
 *   ③ RMW 一次执行＝两笔总线写＝因子 2（P5b45 实锤），不是重复计数。
 *   ④ 某 PC 本带 0 次＝归属结论，不是失败；样本 0 的判据降 OBS 不占退出码。
 *   ⑤ 链5 的值域、链6 的窗口数都由读数导出；写死常数＝构造性空变异（P5b44 vec30 教训）。
 *   ⑥ 链7 读的是**已发表工件**，不读本工具自己的输出。
 *
 * ★刻意不宣称：不证 $000E 在别的带／盘／窗口还有没有别的写手；不证 `$1c` 的玩法语义
 *   （本批只给"带内取值集合"与"caller 归属"，$1c 由谁在何时写成 0/6 属另一条链）；
 *   不证六字节记录／双块布局是唯一解释（那是静态阅读的事，本批只钉 X 值域与目标地址集合）；
 *   不证「装载→使用」窗口不可能被抢占（带内 0 反证受 NMI 频率限制）；不给任何站做派发／时机结论。
 *
 * 用法: node tools/w0e_ledger_forensics.js [--band 0..4] [--phase discover|verify]
 *       [--dump-snapshot] [--dump-pin]
 *   变异开关（只给电池用；标〔摘〕的不计入证据）：
 *   --mv-dropexec    名册/名册外站点钩计数不推进（链2 失配）
 *   --mv-zerofactor  因子恒 1（RMW 站必失配）
 *   --mv-badeabase   变址基址一律按 $08 算（$4,X 族预测全错）
 *   --mv-postx       预测命中改在执行后计（本带 $0E 写手无一条在指令内改 X/Y ⇒ 预期构造性空变异）
 *   --mv-badroster   名册不过滤 aligned（把未证 spans 站当名册站＝启动即抛）
 *   --mv-nowrite     关掉总线观察者〔摘〕（链2/3/6 一起失明）
 *   --mv-noresid     反解不跑，未反解恒 0〔摘〕
 *   --mv-dropsnap    篡改名册：从快照声明里删掉 ph$0b4bf（链3 必须抓到那 604 笔）
 *   --mv-sabwindow   窗口比较拿 $0F 而非 $0E（造真违例）
 *   --mv-sabc1c      链5 读 $1b 而非 $1c（造 X⊄V 违例）
 *   --mv-nocross     跳过链7 跨批对拍〔摘〕*/
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2), arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const MV=(n)=>argv.includes(n);
const ANYMV=argv.some((a)=>a.startsWith("--mv-"));
const BANDS=[["tape_play1",400],["tape_long",6000],["tape_long",60000],["tape_advance_p1",12000],["tape_bot9",12000]];
const BANDNAMES=["smoke","main","full","adv","bot"];
const bi=parseInt(arg("--band","1"),10);
if(!(bi>=0&&bi<BANDS.length)) throw new Error("--band 需 0.."+(BANDS.length-1));
const [TAPE,N]=BANDS[bi], BAND=BANDNAMES[bi];
const PHASE=arg("--phase","verify");
if(PHASE!=="discover"&&PHASE!=="verify") throw new Error("--phase 需 discover|verify");
const KEY=TAPE+"|"+N;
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
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const hex2=(v)=>"0x"+(v&0xff).toString(16).padStart(2,"0");
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
const srt=(o)=>JSON.stringify(Object.keys(o).sort((a,b)=>Number(a)-Number(b)||(a<b?-1:1)).reduce((k,v)=>{k[v]=o[v];return k;},{}));
const hist=(o,max)=>{ const ks=Object.keys(o); if(ks.length<=(max||12)) return srt(o);
  const top=ks.sort((a,b)=>o[b]-o[a]).slice(0,3).map((k)=>k+":"+o[k]);
  return "distinct="+ks.length+" top["+top.join(" ")+"] 合计="+ks.reduce((a,k)=>a+o[k],0); };
let frame=0;
const W0E=0x000e;
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
const RMW=new Set(["inc","dec","asl","lsr","rol","ror"]);
/* ── 链1 静态：名册 + 冻结快照 + 宿主自检 ───────────────────────────────── */
const SELFERR=[];
const roster=DR.census(W0E).filter((s)=>(MV("--mv-badroster")?true:s.aligned)&&WR.has((s.mn||"").toLowerCase()));
const rosterByPh=new Map(roster.map((s)=>[s.ph,s]));
for(const s of roster){ const d=SS.dec(s.ph); const r=SS.routineAt(s.ph);
  if(!r||r.name!==s.routine) SELFERR.push(hex5(s.ph)+" 宿主不符 census="+s.routine+" routineAt="+(r&&r.name));
  if(d.mn.toLowerCase()!==s.mn.toLowerCase()) SELFERR.push(hex5(s.ph)+" 助记符不符 census="+s.mn+" dec="+d.mn);
  if(!WR.has(d.mn.toLowerCase())) SELFERR.push(hex5(s.ph)+" 非写形态 "+d.text); }
if(SELFERR.length) throw new Error("链1 静态自检失败：\n  "+SELFERR.join("\n  "));
/* 名册外写手（数据相关族）＝冻结快照；快照缺文件时只允许 discover phase 继续 */
const SNAPF=path.join(W,"evidence/p5b48_w0e_snapshot.json");
let SNAP=null;
if(fs.existsSync(SNAPF)) SNAP=JSON.parse(fs.readFileSync(SNAPF,"utf8"));
if(PHASE==="verify"){ if(!SNAP) throw new Error("缺冻结快照 "+SNAPF+"（先 --phase discover --dump-snapshot）");
  if(!SNAP.bands||!SNAP.bands[KEY]) throw new Error("快照无本档 "+KEY); }
let aliasDeclared=PHASE==="verify"?new Set(SNAP.bands[KEY].alias.map((x)=>x.ph)):null;
if(aliasDeclared&&MV("--mv-dropsnap")) aliasDeclared.delete(0x0b4bf); /* 篡改名册：假装快照没这条 ⇒ C3 必须抓到 604 笔 */
if(aliasDeclared) for(const ph of aliasDeclared){ if(rosterByPh.has(ph)) continue;
  const d=SS.dec(ph); if(!WR.has(d.mn.toLowerCase())) SELFERR.push(hex5(ph)+" 快照站非写形态 "+d.text); }
/* ea 复算（口径＝本核 dec 的模式字母；执行前寄存器） */
function eaOf(d,c,mv){ const reg=mv==="postx"?{x:c.xAfter===undefined?c.x:c.xAfter,y:c.y}:c;
  switch(d.md){
    case "z": return d.zp;
    case "X": return (d.zp+c.x)&0xff;
    case "Z": return (d.zp+c.x)&0xff;
    case "Y": return (d.zp+c.y)&0xff;
    case "a": return d.abs;
    case "A": return (d.abs+c.x)&0xffff;
    case "B": return (d.abs+c.y)&0xffff;
    case "J": { const p=(m[d.zp]|(m[(d.zp+1)&0xff]<<8))&0xffff; return (p+c.y)&0xffff; }
    case "K": { const p=(m[d.zp]|(m[(d.zp+1)&0xff]<<8))&0xffff; return (p+c.x)&0xffff; }
    default: return null; } }
function eaOfAt(ph,c,mv){ const d=SS.dec(ph); if(!d||d.len<=0||!WR.has((d.mn||"").toLowerCase())) return null;
  let ea=eaOf(d,c,mv); if(MV("--mv-badeabase")&&(d.md==="X"||d.md==="Y")) ea=(0x08+c.x)&0xff;
  return ea===null?null:{d,ea}; }
/* post-PC 反解写手（回看 1..4 字节） */
function resolveWriter(postPh,c){ for(let l=1;l<=4;l++){ const ip=postPh-l; if(ip<0) continue;
    const r=eaOfAt(ip,c); if(r&&r.ea===W0E) return {ph:ip,d:r.d,ea:r.ea}; } return null; }
/* ── 采集容器 ───────────────────────────────────────────────────────────── */
const hooksAt={},installed=new Set();
const hookAt=(ph,fn)=>{ (hooksAt[ph]=hooksAt[ph]||[]).push(fn); };
const install=(ph)=>{ if(installed.has(ph))return; installed.add(ph);
  const fns=hooksAt[ph]||[]; let cur=cpu.compiled[ph];
  for(const f of fns){ const orig=cur; cur=(c)=>f(c,orig); } cpu.compiled[ph]=cur; };
const WRITERS=new Map(); // ph -> {exec,hit,first,busEv,pre:{},post:{},xh:{},mn,rmw,txt,inRoster}
const noteWriter=(ph)=>{ if(!WRITERS.has(ph)){ const d=SS.dec(ph);
  WRITERS.set(ph,{ph,exec:0,hit:0,first:null,busEv:0,pre:{},post:{},xh:{},mn:d.mn.toLowerCase(),
    md:d.md,txt:d.text,rmw:RMW.has(d.mn.toLowerCase()),inRoster:rosterByPh.has(ph),
    host:(SS.routineAt(ph)||{}).name||"(未证 spans)"}); } return WRITERS.get(ph); };
/* 站点钩：名册站 ∪ 快照名册外站 */
const STPH=[...new Set([...roster.map((s)=>s.ph),...(aliasDeclared||[]),
  ...(PHASE==="discover"?[]:[0x0b43a,0x0b4a0,0x0b4bf,0x1d203])])];
for(const ph of STPH) hookAt(ph,(c,orig)=>{ const r=noteWriter(ph); const mv=MV("--mv-postx");
  const before=eaOfAt(ph,c,mv); if(!mv) r.hit+= (before&&before.ea===W0E)?1:0;
  if(!MV("--mv-dropexec")) r.exec++; if(r.first===null) r.first=frame;
  const pre=m[(before&&before.ea===W0E)?W0E:0];
  hookDepth++; const savedPh=hookPh; hookPh=ph;
  orig(c);
  hookPh=savedPh; hookDepth--;
  if(mv) r.hit+= (before&&before.ea===W0E)?1:0;
  const post=m[W0E]; if(before&&before.ea===W0E){ bump(r.pre,hex2(pre)); bump(r.post,hex2(post)); }
  bump(r.xh,c.x); });
/* ── 总线观察者（独立通道）＋链3 反解账 ─────────────────────────────────── */
let hookDepth=0, hookPh=-1;
let busEvTotal=0, residUnres=[], inWindowMark=0;
const cls={}, busEvByW={}, aliasNew={}, winInter={};
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(addr===W0E&&!MV("--mv-nowrite")){ busEvTotal++;
    const postPh=cpu.physOf(cpu.pc); const pcFor=postPh<0?cpu.pc:postPh;
    const res=MV("--mv-noresid")?null:resolveWriter(pcFor,cpu);
    let key;
    if(!res){ key="(未反解)@"+hex5(pcFor); if(residUnres.length<10) residUnres.push({f:frame,postPh:hex5(pcFor),
      dec:(()=>{const d=SS.dec(pcFor);return d?d.text:"?";})()}); }
    else{ const r=noteWriter(res.ph); r.busEv++; bump(busEvByW,hex5(res.ph));
      key=hex5(res.ph)+" "+res.d.text+" "+(rosterByPh.has(res.ph)?"[名册]":"[名册外]");
      if(inWindow>0) bump(winInter,hex5(res.ph));
      if(aliasDeclared&&!rosterByPh.has(res.ph)&&!aliasDeclared.has(res.ph)){
        bump(aliasNew,hex5(res.ph)+" "+res.d.text); } }
    bump(cls,key); }
  return ow(addr,value); };
/* ── 链5 record8 的 $1c 与 caller ───────────────────────────────────────── */
const REC8=0x0b40c, DRV=(SS.routineByName.get("object_scan_driver")||{spans:[]});
const rec8={n:0,v:{},callers:{},byCaller:{},callerOut:0};
hookAt(REC8,(c,orig)=>{ rec8.n++; const k=m[MV("--mv-sabc1c")?0x1b:0x1c]&0xff; bump(rec8.v,k);
  const ra=(m[0x100+((c.sp+1)&0xff)]|(m[0x101+((c.sp+1)&0xff)]<<8))&0xffff;
  const raPh=cpu.physOf?cpu.physOf(ra&0xffff):ra; // 返回址是逻辑址；用 p2log 反查
  const lg=SS.p2log(ra); const name=lg>=0?SS.hex4(lg):("abs"+hex4(ra));
  bump(rec8.callers,name); bump(rec8.byCaller[name]||(rec8.byCaller[name]={}),k);
  const inDrv=(DRV.spans||[]).some(([a,b])=>(raPh>=0?raPh:ra)>=a&&(raPh>=0?raPh:ra)<b);
  if(!inDrv) rec8.callerOut++;
  orig(c); });
/* ── 链6 装载→使用窗口 ─────────────────────────────────────────────────── */
const ARM=[0x0adee,0x0ae0b], READ=0x0ae23;
const win={arms:0,armsSeen:{},reads:0,valOk:0,valBad:0,interOk:0,interBad:0,interEx:[],nested:0};
let inWindow=0, loadedVal=null, loadedArm=null;
for(const ph of ARM) hookAt(ph,(c,orig)=>{ orig(c);
    if(inWindow>0) win.nested++; inWindow=1; loadedVal=m[W0E]; loadedArm=ph; win.arms++; bump(win.armsSeen,hex5(ph)); });
hookAt(READ,(c,orig)=>{ const wasWin=inWindow>0; const got=m[W0E];
  if(wasWin){ win.reads++;
    const cmpTo=MV("--mv-sabwindow")?m[0x000f]:loadedVal;
    if(got===cmpTo) win.valOk++; else { win.valBad++; if(win.interEx.length<3) win.interEx.push({f:frame,arm:hex5(loadedArm),want:hex2(cmpTo),got:hex2(got),inter:Object.keys(winInter).length}); }
    if(Object.keys(winInter).length===0) win.interOk++; else win.interBad++;
  }
  inWindow=0; loadedVal=null; orig(c); });
/* 静态核对：装载站到读取站之间必须只有一条 JSR（＝进 sprite_attr_dispatch_patch），
   其余一律直线；出现分支／返回／别的跳转＝窗口语义不成立 */
const JSR_TARGET=READ-2;
const FLOWBAD=[]; const FLOWLEN={}; const FLOWPATH={};
for(const arm of ARM){ let pc=arm, n=0, sawRead=false, hops=0, path=[];
  while(n<24&&!sawRead){ const d=SS.dec(pc); if(!d||d.len<=0){FLOWBAD.push(hex5(arm)+" 解码断在 "+hex5(pc));break;}
    if(pc===READ){ sawRead=true; break; }
    const mn=d.mn.toLowerCase(); path.push(hex5(pc)+" "+d.text);
    if(mn==="jsr"){ if((d.abs&0xffff)!==JSR_TARGET&&hops===0&&((d.abs&0xffff)+2)!==READ){ FLOWBAD.push(hex5(arm)+" JSR 目标不是读取例程 "+hex5(pc)+" "+d.text); break; }
      hops++; pc=d.abs&0xffff; n++; continue; }
    if(/^(b[a-z]{2}|jmp|rti|rts|brk)$/.test(mn)){ FLOWBAD.push(hex5(arm)+" 途中控制转移 "+hex5(pc)+" "+d.text); break; }
    pc+=d.len; n++; }
  if(!sawRead) FLOWBAD.push(hex5(arm)+" 没走到 "+hex5(READ));
  FLOWLEN[hex5(arm)]={指令:n,JSR:hops}; FLOWPATH[hex5(arm)]=path; }
/* NMI 计数（窗口 0 反证的边界证人）：用 RTI 站点做不到，改用帧边界近似＝每帧一次 NMI */
const nmiEst=N; /* 每帧 ≤1 次 NMI ⇒ 上界 */
for(const ph of STPH) install(ph);
for(const ph of [REC8,...ARM,READ,0x0adec,0x0adf2,0x0adf6,0x0adfa,0x0adfe,0x0ae00,0x0ae0f,0x0ae13,0x0ae17,0x0ae1b,0x0ae1d]) install(ph);
/* ── 主循环 ─────────────────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk){ for(const kv of pk) m[kv[0]]=kv[1]; }
  ours.frame(); }
/* ── 家族归属（按宿主例程） ─────────────────────────────────────────────── */
const fam={}, unhosted=[];
for(const r of WRITERS.values()){ if(!r.busEv) continue;
  const k=r.host+(r.inRoster?"":"(名册外)"); fam[k]=(fam[k]||0)+r.busEv;
  if(r.host==="(未证 spans)") unhosted.push(hex5(r.ph)+" "+r.txt+" ×"+r.busEv); }
/* ── discover：出快照 ──────────────────────────────────────────────────── */
if(PHASE==="discover"){
  const list=[...WRITERS.values()].filter((r)=>r.busEv>0&&!rosterByPh.has(r.ph))
    .sort((a,b)=>a.ph-b.ph).map((r)=>({ph:r.ph,txt:r.txt,mn:r.mn,md:r.md,host:r.host,ev:r.busEv,xh:srt(r.xh)}));
  const out={key:KEY,band:BAND,roster:roster.map((s)=>({ph:s.ph,txt:SS.dec(s.ph).text,host:s.routine})),
    alias:list,total:busEvTotal};
  console.log("SNAPSHOT "+JSON.stringify(out));
  if(argv.includes("--dump-snapshot")){ fs.writeFileSync("/tmp/p5b48_snap_"+BAND+".json",JSON.stringify(out,null,1)); }
  process.exit(0); }
/* ── 判据 ───────────────────────────────────────────────────────────────── */
const A=[];
const chk=(id,ok,msg,empty)=>{ A.push({id,ok:empty?null:!!ok,msg,empty:!!empty}); };
const factor=(r)=>MV("--mv-zerofactor")?1:(r.rmw?2:1);
chk("C1 名册与字节自检",SELFERR.length===0,
  "名册站="+roster.length+"（"+roster.map((s)=>hex5(s.ph)+" "+SS.dec(s.ph).text).join("／")+"）"+
  " 快照名册外站="+((aliasDeclared&&[...aliasDeclared].filter((p)=>!rosterByPh.has(p)).length)||0)
  +(SELFERR.length?" ★"+SELFERR.slice(0,3).join(" ; "):""));
/* C2 两通道恒等 */
const c2bad=[]; let c2n=0;
for(const r of WRITERS.values()){ if(r.exec===0&&r.busEv===0) continue;
  if(r.exec===0){ c2bad.push(hex5(r.ph)+" 有总线事件无执行钩("+r.busEv+")"); continue; }
  c2n++; const want=r.hit*factor(r);
  if(want!==r.busEv) c2bad.push(hex5(r.ph)+" "+r.txt+" 预测"+r.hit+"×因子"+factor(r)+"="+want+" vs 总线"+r.busEv); }
chk("C2 预测⇄总线两通道恒等",c2bad.length===0,
  "有样本站="+c2n+" 失配="+c2bad.length+(c2bad.length?" ★"+c2bad.slice(0,3).join(" ; "):"")
  +"（RMW 因子 2／存储 1；X≠命中值的不写 $0E 故不计）",busEvTotal===0); /* 空带＝本带根本没有 $0E 总线事件；有事件但无样本＝违例，不得降 OBS */
/* C3 账目闭合 */
const sumCls=Object.values(cls).reduce((a,v)=>a+v,0);
const newAlias=aliasNew;
const newAliasN=Object.values(newAlias).reduce((a,v)=>a+v,0);
chk("C3 $000E 全写手账闭合",(!MV("--mv-noresid")||false)&&residUnres.length===0&&sumCls===busEvTotal&&newAliasN===0,
  "总线事件="+busEvTotal+" 分类合计="+sumCls+" 未反解="+residUnres.length+" 快照外新写手事件="+newAliasN
  +(Object.keys(newAlias).length?" ★"+srt(newAlias):"")+(MV("--mv-dropsnap")?"〔名册被篡改〕":"")
  +(MV("--mv-nowrite")?"〔总线观察者摘〕":"")+(MV("--mv-noresid")?"〔反解摘〕":"")+(MV("--mv-dropsnap")?"〔快照校验摘〕":""),
  busEvTotal===0);
/* C4 家族读数 */
chk("C4 逐 PC 家族账（宿主有名）",unhosted.length===0,
  "写手族="+srt(fam)+(unhosted.length?" ★未证 spans 写手="+unhosted.slice(0,3).join(" ; "):""),
  Object.keys(fam).length===0);
/* C5 链5 */
const vks=Object.keys(rec8.v).map(Number).sort((a,b)=>a-b);
const rec8Stations=[0x0b43a,0x0b4a0,0x0b4bf].filter((p)=>WRITERS.has(p));
const outV=[];
for(const p of rec8Stations){ const r=WRITERS.get(p); for(const k of Object.keys(r.xh).map(Number))
  if(!rec8.v[k]) outV.push(hex5(p)+" X="+k+" ∉ $1c 值域"); }
const poly=Object.keys(rec8.byCaller).filter((k)=>Object.keys(rec8.byCaller[k]).length>1)
  .map((k)=>k+"→"+srt(rec8.byCaller[k]));
chk("C5 record8 的 $1c 值域、caller 交叉与归属",outV.length===0&&rec8.callerOut===0&&poly.length===0,
  "入口="+rec8.n+" $1c 带内值域="+JSON.stringify(vks)+"（读数导出，不写死）"+
  " 三站 X 越界="+outV.length+(outV.length?" ★"+outV.slice(0,3).join(" ; "):"")+
  " caller="+srt(rec8.callers)+" 落 object_scan_driver span 外="+rec8.callerOut+
  " caller×$1c="+JSON.stringify(Object.keys(rec8.byCaller).sort().reduce((o,k)=>{o[k]=srt(rec8.byCaller[k]);return o;},{}))+" 多值 caller="+(poly.length?"★"+poly.join(" ; "):"0")
  +(DRV.spans&&DRV.spans.length?"（span="+DRV.spans.map(([a,b])=>hex5(a)+".."+hex5(b)).join(",")+"）":"〔driver 例程缺失〕"),
  rec8.n===0);
/* C6 链6 窗口 */
chk("C6 装载→使用窗口完整",win.valBad===0&&win.interBad===0,
  "装载="+win.arms+"（"+srt(win.armsSeen)+"） 使用="+win.reads+" 值恒等="+win.valOk+" 违例="+win.valBad+
  " 窗口内跨家族写="+win.interBad+"（"+srt(winInter)+"） 装载嵌套="+win.nested+" 直线段指令数="+JSON.stringify(FLOWLEN)+(" 直线段违例="+(FLOWBAD.length?"★"+FLOWBAD.join(" ; "):"0"))+
  " NMI 上界≈"+nmiEst+" 帧 ⇒ 带内 0 反证≠结构性不可能"+
  (win.interEx.length?" ★样本="+JSON.stringify(win.interEx[0]):""),
  win.reads===0);
/* C7 链7 跨批对拍（读已发表工件，不吃本工具自身读数） */
const P47F=path.join(W,"evidence/p5b47_"+BAND+"_a.txt");
const SNAP46=JSON.parse(fs.readFileSync(path.join(W,"evidence/p5b46_census_snapshot.json"),"utf8"));
const aligned46=(arr)=>arr.filter((x)=>/\|inP=1\|al=1$/.test(x));
const phOf46=(x)=>parseInt(x.slice(3,x.indexOf("|")),16);
const oldSet=new Set(aligned46(SNAP46.snapshot.old["$000E"]||[]).map(phOf46));
const p47Stations=aligned46(SNAP46.snapshot.new["$000E"]||[]).map(phOf46).filter((p)=>!oldSet.has(p));
const p47Set=new Set(p47Stations);
let c7msg="",c7ok=false,c7empty=!fs.existsSync(P47F);
if(!MV("--mv-nocross")&&!c7empty){
  const txt=fs.readFileSync(P47F,"utf8");
  const line=(txt.match(/C5 钩外写残留全归属 — ([^\n]*)/)||[])[1]||"";
  const pinline=(txt.match(/PIN\[[^\]]+\]=(\{.*\})/)||[])[1]||"";
  const cls47=JSON.parse((line.match(/分类账=(\{.*?\}) 未反解/)||[])[1]||"{}");
  const pin=pinline?JSON.parse(pinline):{};
  const else0e=(pin.elseByAddr||{})["$000e"];
  const in47hook=[...WRITERS.values()].filter((r)=>p47Set.has(r.ph)).reduce((a,r)=>a+r.busEv,0);
  const mineElse=busEvTotal-in47hook;
  const gotCls={};
  for(const r of WRITERS.values()){ if(!r.busEv||p47Set.has(r.ph)) continue;
    const kk=oldSet.has(r.ph)?"$000e 旧已证对齐名册":"$000e 名册外写手@"+hex5(r.ph)+" "+r.txt;
    gotCls[kk]=(gotCls[kk]||0)+r.busEv; }
  const wantCls={}; for(const k of Object.keys(cls47)) if(k.startsWith("$000e")) wantCls[k]=cls47[k];
  const same=JSON.stringify(srt(wantCls))===JSON.stringify(srt(gotCls));
  const execPairs=p47Stations.filter((p)=>(pin.exec||{})[hex5(p)]!==undefined&&(pin.exec||{})[hex5(p)]!==0);
  const execSame=execPairs.every((p)=>WRITERS.has(p)&&pin.exec[hex5(p)]===WRITERS.get(p).exec);
  c7ok=(else0e===mineElse)&&same&&execSame&&execPairs.length>0;
  c7msg="钩外 P5b47="+else0e+" 本批="+mineElse+"｜逐族 P5b47="+srt(wantCls)+" 本批="+srt(gotCls)+
    "｜名册站执行数一致="+execSame+"（比对站="+execPairs.map(hex5).join(",")+"）";
}else c7msg=MV("--mv-nocross")?"〔跨批对拍摘〕":"无 P5b47 已发表档（"+P47F+"）";
chk("C7 与 P5b47 已发表档逐族对拍",c7ok,c7msg,c7empty||MV("--mv-nocross"));
/* C8 钉值 */
const PINF=path.join(W,"evidence/p5b48_pins.json");
const PINS=fs.existsSync(PINF)?JSON.parse(fs.readFileSync(PINF,"utf8")):{};
if(ANYMV) chk("C8 钉值对拍",true,"变异开关在场，跳过钉比对（钉的是基线世界）",true);
else{ const got={bus:busEvTotal,cls:{},exec:{},hit:{},fam:srt(fam),
      rec8:{n:rec8.n,occ:Object.keys(rec8.v).length,callerOut:rec8.callerOut},
      win:{arms:win.arms,reads:win.reads,valOk:win.valOk,valBad:win.valBad,inter:win.interBad}};
  for(const r of WRITERS.values()) if(r.busEv){ got.cls[hex5(r.ph)]=r.busEv; got.exec[hex5(r.ph)]=r.exec; got.hit[hex5(r.ph)]=r.hit; }
  if(!PINS[KEY]){ if(argv.includes("--dump-pin")) fs.writeFileSync("/tmp/p5b48_pin_"+BAND+".json",JSON.stringify(got,null,1));
    chk("C8 钉值对拍",true,"未钉带 "+KEY+"（先 --dump-pin 采集再填表）",true); }
  else{ const want=PINS[KEY]; const diffs=[];
    for(const k of Object.keys(got)) if(k==="cls"||k==="exec"||k==="hit"){
      const a=got[k],b=want[k]||{}; const kk=Object.keys(a).filter((x)=>a[x]).sort();
      for(const q of kk) if(b[q]!==a[q]) diffs.push(k+"."+q+" "+b[q]+"→"+a[q]);
      for(const q of Object.keys(b).sort()) if(!a[q]&&b[q]) diffs.push(k+"."+q+" "+b[q]+"→0");
    }else if(JSON.stringify(got[k])!==JSON.stringify(want[k])) diffs.push(k+" 不符 "+JSON.stringify(want[k])+"→"+JSON.stringify(got[k]));
    chk("C8 钉值对拍",diffs.length===0,"差异="+diffs.length+(diffs.length?" ★"+diffs.slice(0,6).join(" ; "):"")); }
}
/* ── 输出 ───────────────────────────────────────────────────────────────── */
console.log("== P5b48 $000E 写手账 ["+BAND+"] "+KEY+" phase="+PHASE);
console.log("  总线事件总账="+busEvTotal+"；逐 PC 事件="+srt(busEvByW));
console.log("  分类账="+srt(cls));
console.log("  名册（census 已证对齐）="+roster.map((s)=>hex5(s.ph)+" "+SS.dec(s.ph).text+"@"+(s.routine||"")).join("　"));
console.log("  名册外写手读数="+(roster.length,"")+(function(){ const o={};
  for(const r of WRITERS.values()) if(r.busEv&&!r.inRoster) o[hex5(r.ph)+" "+r.txt+"@"+r.host]=r.busEv; return srt(o); })());
console.log("  record8 $1c 值域="+JSON.stringify(Object.keys(rec8.v).map(Number).sort((a,b)=>a-b))+
  " caller="+srt(rec8.callers)+"｜窗口 装载="+win.arms+" 使用="+win.reads+" 值违例="+win.valBad);
for(const r of WRITERS.values()) if(r.busEv) console.log("   · "+hex5(r.ph)+" "+r.txt+" @" +r.host+
  (r.inRoster?"[名册]":"[名册外]")+" exec="+r.exec+" 预测命中="+r.hit+" 因子="+(r.rmw?2:1)+" 总线="+r.busEv+
  " 首帧="+r.first+" X 分布="+hist(r.xh)+(r.rmw?" 值迁移="+srt(r.pre)+"→"+srt(r.post):""));
let rc=0;
for(const a of A){ console.log("  ["+(a.ok===null?"OBS":a.ok?"PASS":"FAIL")+"] "+a.id+" — "+a.msg); if(a.ok===false) rc=1; }
console.log("  总计 PASS="+A.filter((a)=>a.ok===true).length+" FAIL="+A.filter((a)=>a.ok===false).length+
  " OBS="+A.filter((a)=>a.ok===null).length);
process.exit(rc);
