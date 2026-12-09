"use strict";
/* P5b22 「家族选择位」$4A,X 的写手全归属＋bit 生命周期采集器（纯取证，零规则落地）。
 * 只答 P5b21 §10.1 那条未闭合：**自然运行里 $4A,X 的 bit7 由谁置位、由谁清除**。
 * P5b21 已有：bit7=1 ⇒ 走脚本装载家族（两带 FP0FN0）＋正反双向干预；但当时只归到
 * **清除站** ph$081dd（slot_decay_tail_81ca 的 and #$3c / sta $4a,X），**置位写手没有归属**
 * ⇒ 「bit7 有因果力」与「bit7 从哪来」是两件事，本批把后者补上。
 * 观测四层（各层独立记账）：
 *   [T] tick 入口现场：slot_state_tick_806e 每次调用时**七个槽**的 $4a 全量快照
 *       （分析层拿它做「按写事件重放 bit7」的独立校验，这是本批的主证）
 *   [E] 家族成员入口：cmd/neg/gate/swap/flag/switch/clrgate/clrctr/objgate/partner
 *       ——「这一 tick 有没有走家族」的实际事件（含调用栈 stk）
 *   [W] 写入面：$4a..$50 每一次 bus.write，反解写指令起点＋所属例程＋前后值
 *   [F] 帧末快照：七个槽的 $4a（用于「帧内谁先谁后」与帧边界归属核对）
 * 纪律沿用：taken 用 cpu.physOf（P5b19/P5b20）；入口址的壳会跑整条例程 ⇒ 入口现场一律
 * 走 [T]/[E]，不在入口址挂观察壳（P5b21 ENTRY 注）；RMW 一次执行产**两条** bus.write
 * （先回写原值再写结果），顺序重放天然正确，语义次数＝事件数/2。
 * L3 干预：--filter <写手ph> --clear <掩码>＝把该站写进 $4a..$50 的值清掉指定位
 * （单变量：只动那一位；假手术＝--clear 0 或掩码落在恒 0 的位上）。
 * 用法: node tools/bit4a_life.js [--tape tape_play1] --frames 6000 --win 3227-6000 --json /tmp/x.jsonl
 *      （--win 上界开区间）*/
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{ const t=String(v).trim(); return t.toLowerCase().startsWith("0x")
  ?parseInt(t,16):parseInt(t,10); };
const N=parseInt(arg("--frames","6000"),10);
const [S0,S1]=arg("--win","3227-6000").split("-").map(v=>parseInt(v,10));
const inWin=f=>f>=S0&&f<S1;
const TAPE=arg("--tape","tape_play1");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const logs=[],miss=[],negs=[]; let seq=0, ic=0;
const NSLOT=7, LO=0x4a;
/* 家族成员（同 P5b21 loader_family.js 的清单，去掉 scroll；入口址一律走 [E]）*/
const FAM=[["slot_state_tick_806e","tick"],["script_cmd_8236","cmd"],
  ["script_state_gate_8279","gate"],["script_swap_delta_82c2","swap"],
  ["script_neg_delta_82ed","neg"],["script_flagset_jsr_830a","flag"],
  ["script_state_switch_8318","switch"],["script_tail_jsr89b3_8395","tail9b3"],
  ["script_clear_ctr_8399","clrctr"],["script_clear_ctr_gated_839f","clrgate"],
  ["obj_gate_cond_a329","objgate"],["partner_load_a22b","partner"]];
const RTAG=new Map(); for(const [nm,tag] of FAM) RTAG.set(SS.routineByName.get(nm).entry,tag);
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ miss.push({neg:"no_compiled_shell",ph:"ph$"+ph.toString(16)}); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
/* ── 调度入口＋指令序号（口径同 P5b12/P5b14/P5b21）────────────────────────────── */
let frame=0, lap=-1; const oe=cpu.onEnd;
cpu.onEnd=()=>{ ic++; const pc=cpu.pc;
  if((pc===0xed88||pc===0xedc0)&&cpu.physOf(pc)===0x10000+pc&&pc===0xed88) lap++;
  if(oe) oe(); };
/* ── [T]/[E] 入口层 ─────────────────────────────────────────────────────────── */
let tickCall=0, curTick=0; const stk=[];
for(const [nm,tag] of FAM){ const r=SS.routineByName.get(nm);
  const ok=hook(r.entry,(c,orig)=>{
    const X=(tag==="tick")?m[0x3b]:c.x;
    const es=seq++;
    if(tag==="tick"){ tickCall++; curTick=tickCall;
      if(inWin(frame)){ const q=[]; for(let i=0;i<NSLOT;i++) q.push(m[LO+i]);
        logs.push({s:es,t:"T",f:frame,lap,tk:curTick,ic,X,q4a:q,
          v43:m[0x43+X],v3c:m[0x3c+X],v369:m[0x0369+X],v43r:m[0x43+X]&0x7f,
          h0:m[0x0043],h1:m[0x0044],v19:m[0x19],v3b:m[0x3b]}); } }
    else if(inWin(frame)){
      logs.push({s:es,t:"E",m:tag,nm,f:frame,lap,tk:curTick,ic,X,x43:m[0x43+X],
        v4a:m[LO+X],stk:stk.join(">"),v19:m[0x19]}); }
    stk.push(tag); orig(c); stk.pop(); });
  if(!ok) miss.push({neg:"entry_hook_fail",nm}); }
/* ── [W] 写入面：$4a..$50 ───────────────────────────────────────────────────── */
/* 写指令反解：本批自带一份（selector_static.resolveWrite 只认 sta/stx/sty/inc/dec 的
 * 零页形态，认不出内存形 RMW——P5b21 §2 那条 434 行漏采的勘误在这里从源头避开）。*/
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
function resolveAt(ph,addr,x,y){ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue;
    const d=SS.dec(ip); if(!d||d.len!==l||d.mn===undefined||!WR.has(d.mn)) continue;
    let ea=null; const md=d.md;
    if(md==="z") ea=d.zp; else if(md==="X"||md==="Z") ea=(d.zp+x)&0xff; else if(md==="Y") ea=(d.zp+y)&0xff;
    else if(md==="a") ea=d.abs; else if(md==="A") ea=(d.abs+x)&0xffff; else if(md==="B") ea=(d.abs+y)&0xffff;
    if(ea===null||((ea&0xffff)!==addr)) continue;
    const base=(md==="a"||md==="A"||md==="B")?d.abs:d.zp;
    const idx=(md==="X"||md==="Z")?"X":(md==="Y"?"Y":"");
    return {ip,txt:d.text,mn:d.mn,md,base,idx,slot:ea-base}; }
  return null; }
/* 硬件栈：JSR 先推高后推低 ⇒ 第 lv 层低字节在 sp+1+2lv。压栈值是 JSR 尾字节地址，
 * 指令起点 = r-2（P5b14 勘误沿用）。写手在 bus.write 里看不到调用者，只能这样取。*/
const callInfo=(lv)=>{ const sp=cpu.sp&0xff;
  const r=(m[0x100|((sp+2+2*lv)&0xff)]<<8)|m[0x100|((sp+1+2*lv)&0xff)]; if(!r) return null;
  const inPh=cpu.physOf((r-1)&0xffff), jsrPh=cpu.physOf((r-2)&0xffff);
  const own=jsrPh>=0?(SS.routineAt(jsrPh)||{}).name:null;
  return {r:r.toString(16),ph:jsrPh>=0?"ph$"+jsrPh.toString(16):null,own:own||null}; };
/* L3 写手过滤器：只改**指定站**写进 $4a..$50 的值（单变量），其余一律原样。*/
/* 两个方向都要能做：**反向**＝在某置位站把 bit7 抹掉（--clear），**正向**＝在某清除站把
 * bit7 强行留在写入值里（--set）。两者都只动那一位，其余位一律照抄原写入值。*/
const FLT=arg("--filter",null)===null?null:{ph:NUM(arg("--filter","0")),clear:NUM(arg("--clear","0")),
  set:NUM(arg("--set","0")),tag:arg("--ftag","f")};
let fltHit=0, fltMissNote=null;
let unresW=0; const unresBy={};
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(inWin(frame)&&addr>=LO&&addr<LO+NSLOT){
    const pc=cpu.pc, ph=cpu.physOf(pc);
    const r=resolveAt(ph,addr,cpu.x,cpu.y); const ip=r?r.ip:null;
    const own=ip!==null?(SS.routineAt(ip)||{}).name:null;
    let v=value;
    if(FLT&&ip!==null&&ip===FLT.ph){ let nv=(value&~FLT.clear)&0xff; nv=(nv|FLT.set)&0xff;
      if(nv!==value||FLT.clear===0){ fltHit++;
        logs.push({s:seq++,t:"IV",f:frame,lap,tk:curTick,ic,ip:"ph$"+ip.toString(16),
          addr,pre:m[addr],from:value,to:nv,clear:FLT.clear,set:FLT.set,slot:addr-LO,stk:stk.join(">")}); }
      v=nv; }
    const L={s:seq++,t:"W",f:frame,lap,tk:curTick,ic,slot:addr-LO,addr,
      vpre:m[addr],v,pc:"ph$"+ph.toString(16),a:cpu.a,x:cpu.x,y:cpu.y,
      own:own||null,stk:stk.join(">")};
    L.c0=callInfo(0); L.c1=callInfo(1);
    L.post={v43:m[0x43+addr-LO],v3c:m[0x3c+addr-LO],v369:m[0x0369+addr-LO],v316:m[0x0316+addr-LO]};
    if(r){ L.ip="ph$"+r.ip.toString(16); L.txt=r.txt; L.md=r.md; L.base=r.base; L.idx=r.idx; }
    else { L.txt="(未反解)"; unresW++; const k="pc ph$"+ph.toString(16)+" addr$"+addr.toString(16);
      unresBy[k]=(unresBy[k]||0)+1; }
    logs.push(L);
    /* 自检：非过滤写入必须与内存一致口径（写前值==上一写后值）由分析层做，这里不重复算 */
    return ow(addr,v); }
  return ow(addr,value); };
/* 磁带 pokes 直接改 m[]，**不经过 bus.write** ⇒ 必须单独记账，否则重放校验会莫名失配 */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f);
  if(pk) for(const [a,v] of pk){ if(inWin(f)&&a>=LO&&a<LO+NSLOT)
      logs.push({s:seq++,t:"PK",f,lap,tk:curTick,ic,slot:a-LO,addr:a,vpre:m[a],v,stk:""});
    m[a]=v; }
  ours.frame();
  if(inWin(f)){ const q=[]; for(let i=0;i<NSLOT;i++) q.push(m[LO+i]);
    logs.push({s:seq++,t:"F",f,lap,tk:curTick,ic,q4a:q}); } }
logs.sort((a,b)=>a.s-b.s);
const out=arg("--json","/tmp/bit4a.jsonl"); fs.writeFileSync(out,logs.map(l=>JSON.stringify(l)).join("\n")+"\n");
fs.writeFileSync(out+".neg.json",JSON.stringify(negs,null,1));
const cs={}; for(const l of logs) cs[l.t]=(cs[l.t]||0)+1;
console.log("tape="+TAPE+" frames="+N+" win="+S0+"-"+S1+"（上界开区间）"+
  (FLT?"  干预=filter ph$"+FLT.ph.toString(16)+" clear=0x"+FLT.clear.toString(16)+
    " set=0x"+FLT.set.toString(16):""));
console.log("  入口挂钩="+FAM.length+" 缺壳="+miss.length+(miss.length?" "+JSON.stringify(miss.slice(0,6)):""));
console.log("  tick 入口="+tickCall+"  写手过滤命中="+fltHit+
  (FLT&&fltHit===0?"  ⚠ 过滤器一次没命中＝该站本带没执行（假阳性风险）":""));
console.log("  W 未反解（写指令起点反解失败＝W 层盲区）="+unresW+
  (unresW?" 明细(top10)="+JSON.stringify(Object.entries(unresBy).sort((a,b)=>b[1]-a[1]).slice(0,10)):""));
console.log("  事件计数="+JSON.stringify(cs)+" 自检反例="+negs.length);
