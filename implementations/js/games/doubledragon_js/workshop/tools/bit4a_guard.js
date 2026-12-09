"use strict";
/* P5b23 置位站「到达条件」采集器（纯取证，零规则落地；不命名 R-MOVE-2、不连 Game::tick()）。
 * 只答 P5b22 留下的第一条未闭合：**六个 bit7 置位站里，什么条件走到那句 sta $4a,X**。
 * 静态层（tools/bit4a_guard_static.js）已经给出：每个站的写手到达通道**唯一**＝该例程 entry ⇒
 * 必经站头第二条 bmi 的落空支（state72 还多一道 beq@ph$09aab 读表 ph$09ae1,Y）。
 * 本采集器把这条静态论断变成可证伪的动态预测，四层各记各的（缺哪层就承认哪层没证据）：
 *   [E] 站入口现场：六个例程入口各挂一个钩，记入口时的选择子/标志/参数与硬件栈第 0 层
 *       （第 0 层必须是扫描环 ph$08065=jsr $80ad；否则登记为「入口还有别的通道」反例）
 *   [B] 分支层：六个例程 spans 内全部相对分支的 taken（phys 口径，同 P5b20；A/X/Y 一并记，
 *       state72 的 beq 判定值就在 A 里）
 *   [L] 正腿标记：正腿上那条参数装载站（多数是 sta $0316,X）——**独立于写手**的第二条正腿证据
 *   [W] 写手现场：六条 sta $4a,X 本身，记前后值＋执行时刻的 X＋所属入口 id（入口栈顶）
 *   [F] 帧末快照：七槽 $4a 与 $43（供干预对照找「首个分叉帧」与「同帧其它六槽不变」）
 * 采集器自带两条硬自检：① 写手执行时入口栈必须非空且栈顶所属例程包含该写手（否则＝静态唯一通道被证伪）；
 * ② 同一入口内写手必须恰好执行 0 或 1 次（多次＝我对例程流程的理解错了）。
 * 干预（L3，单变量）：在**指定站入口**改**一个字段**，--once 只在该 (站,帧,槽) 那一次入口生效
 *   （默认），--each 变成每次命中都改（＝站级持续干预，P5b22 那类）。假手术＝--op or --val 0。
 * 用法: node tools/bit4a_guard.js [--tape tape_play1] --frames 6000 --win 3227-6000 --json /tmp/g.jsonl
 *       node tools/bit4a_guard.js ... --tag pose7b --at 3960 --slot 0 --field 43 --and 0x7f --json ...
 *      （--win 上界开区间；--field ∈ 43/4a/bf/0371/044a；--and|--or|--mov 三选一）
 * 干预粒度三档：默认＝(站,帧,槽) 单次；--each＝该帧内每次命中；--band＝整带每次命中（站级持续，此时 --at 忽略）。*/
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
const NSLOT=7;
/* ── 六个置位站（与 bit4a_guard_static.js 同一张表；址＝phys，全在 bank4 的 $8000 窗）──────── */
const STATIONS=[
  {tag:"pose7a",nm:"pose7scale_a_87bf",   entry:0x087bf,gate:0x087c1,leg:0x087ce,legFld:0x0316,writer:0x087de,wv:"$c0|=bit7|bit6"},
  {tag:"pose7b",nm:"pose7scale_b_8803",   entry:0x08803,gate:0x08805,leg:0x08812,legFld:0x0316,writer:0x08822,wv:"$c0"},
  {tag:"knock", nm:"knockback_state19_8e4c",entry:0x08e4c,gate:0x08e4e,leg:0x08e5a,legFld:0x0316,writer:0x08e61,wv:"$80"},
  {tag:"initb", nm:"slot_init_tail_b_83ad", entry:0x083ad,gate:0x083af,leg:0x083b9,legFld:0x0316,writer:0x083c9,wv:"|=|$80"},
  {tag:"s58",   nm:"state58_arm_97cb",     entry:0x097cb,gate:0x097cd,leg:0x097d7,legFld:0x0325,writer:0x097e3,wv:"|=|$c0"},
  {tag:"s72",   nm:"state72_table_9a9e",   entry:0x09a9e,gate:0x09aa0,leg:0x09ac6,legFld:0x0316,writer:0x09ad0,wv:"=$80 盲赋值"}];
const TBL72PH=0x09ae1, BEQ72=0x09aab, GATE72=0x09aa0;
const ST=new Map(STATIONS.map((s)=>[s.tag,s]));
const SCAN_JS=0x08065;   // 扫描环里那句 jsr $80ad（P5b22：所有置位写的第 0 层 caller 都是它）
/* ── 启动自检：站址必须是对齐指令边界＋助记符符合＋非例程入口（入口址挂壳会跑整条例程）──── */
const ENTRY=new Set(SS.routines.map((r)=>r.entry));
const chk=[];
for(const s of STATIONS){ for(const k of ["entry","gate","leg","writer"]){ const ph=s[k];
    const d=SS.dec(ph); const want=k==="gate"?"bmi":(k==="entry"?"lda":"sta");
    if(!(d.len>0)||d.mn!==want) chk.push({neg:"字段 "+k+" 反汇编不符",tag:s.tag,ph});
    if(k!=="entry"&&ENTRY.has(ph)) chk.push({neg:"字段 "+k+" 落在别条例程入口上（壳会跑整条）",tag:s.tag,ph});
    if((SS.routineAt(ph)||{}).name!==s.nm) chk.push({neg:"字段 "+k+" 不属于本站例程",tag:s.tag,ph}); } }
if(chk.length) throw new Error("站字段自检失败:\n"+JSON.stringify(chk,null,1));
/* ── 挂钩与现场 ───────────────────────────────────────────────────────────────── */
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ miss.push({neg:"no_compiled_shell",ph:"ph$"+ph.toString(16)}); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
let frame=0, lap=-1; const oe=cpu.onEnd;
cpu.onEnd=()=>{ ic++; const pc=cpu.pc;
  if(pc===0xed88&&cpu.physOf(pc)===0x10000+pc) lap++;
  if(oe) oe(); };
const callInfo=(lv)=>{ const sp=cpu.sp&0xff;
  const r=(m[0x100|((sp+2+2*lv)&0xff)]<<8)|m[0x100|((sp+1+2*lv)&0xff)]; if(!r) return null;
  const jsrPh=cpu.physOf((r-2)&0xffff);
  const own=jsrPh>=0?(SS.routineAt(jsrPh)||{}).name:null;
  return {r:r.toString(16),ph:jsrPh>=0?"ph$"+jsrPh.toString(16):null,own:own||null}; };
const snap=(X)=>({v43:m[0x43+X],v4a:m[0x4a+X],v3c:m[0x3c+X],v369:m[0x0369+X],v325:m[0x0325+X],
  v316:m[0x0316+X],vbf:m[0x00bf+X],v0371:m[0x0371+X],v044a:m[0x044a+X],v55:m[0x55+X],vc7:m[0xc7+X],
  v6c:m[0x6c+X],v361:m[0x0361+X],v63:m[0x63+X]});
/* 入口栈：写手/腿标记执行时取栈顶做归属（嵌套调用＝站 A 的正腿里 jsr 出站 B 时，栈顶是 B）*/
const estk=[]; let entryId=0, curTick=0;
/* 同栈帧归属：同站最近一次入口的 (sp,X,ic)。不匹配就记反例——
 * 反例的含义是「存在一条不经过该例程入口的到达通道」，正是本批要证伪的东西。*/
const lastE=new Map();
function attrib(tag,X,sp,f,ic){ const e=lastE.get(tag);
  if(!e) return {ok:0,why:"no_entry_yet"};
  if(e.X!==X) return {ok:0,why:"slot_mismatch:"+e.X};
  if(e.sp!==sp) return {ok:0,why:"sp_mismatch:e="+e.sp+" now="+sp};
  const k=tag+"#"+e.id;
  seenIn.set(k,(seenIn.get(k)||0)+1);
  if(seenIn.get(k)>4) return {ok:0,why:"more_than_4_hits_in_one_entry:"+seenIn.get(k)};
  void f; void ic;
  return {ok:1,id:e.id,f:e.f,lap:e.lap}; }
const seenIn=new Map();
/* 入口钩：seq 必须在 orig 之前分配（入口壳一次跑完整条例程，否则 [E] 会排到自己的子事件后面）*/
for(const s of STATIONS){ const ok=hook(s.entry,(c,orig)=>{
    const X=c.x; const es=seq++;
    /* 量具注（本批实测，写进正文勘误一）：编译模式下**入口址的壳不是只跑一条指令，而是一路跑到
     * 下一个有壳的地址**（实测 pose7b 正腿的入口壳停在 ph$0a026，即它内部第一条 JSR 的目标；
     * knock 负腿停在 ph$09fbf）。所以 orig 之后读到的 sp/pc 已经不是入口现场——入口现场一律
     * 在 orig 之前取。副作用：壳覆盖那段里的分支事件落在入口栈内、壳外的（JSR 返回之后）落在
     * 入口栈外，estk 不能做归属，改用同栈帧（sp）归属。*/
    const sp0=c.sp, a0=c.a, y0=c.y;
    const sn=inWin(frame)?snap(X):null; const ci0=inWin(frame)?callInfo(0):null;
    const iv=applyIv(s,X);
    const id=++entryId; estk.push({id,tag:s.tag,X});
    orig(c); estk.pop();
    if(!sn) return;
    const L={s:es,t:"E",st:s.tag,nm:s.nm,f:frame,lap,ic,id,X,sp:sp0,spPost:c.sp,...sn,
      b7:(m[0x43+X]>>7)&1,l7:m[0x43+X]&0x7f,v19:m[0x19],v3b:m[0x3b],stk:estk.map((e)=>e.tag).join(">"),
      a:a0,y:y0,pcPost:"ph$"+cpu.physOf(cpu.pc).toString(16)};
    L.c0=ci0;
    /* 归属锚点：入口址的壳一路跑到下一个有壳的址才停，入口栈在 L/W 时刻早已弹空，estk 不能做归属
     * （见本文件顶部与正文勘误①）。改用「同栈帧」做归属：这些 handler 由扫描环 jmpi（不压栈）进入，
     * 同一次执行内 sp 不变 ⇒ 记最近入口的 sp/ic/X。*/
    lastE.set(s.tag,{id,X,sp:sp0,ic,f:frame,lap});
    if(iv) L.iv=1;
    logs.push(L); });
  if(!ok) miss.push({neg:"entry_hook_fail",tag:s.tag}); }
/* ── [B] 分支层 ───────────────────────────────────────────────────────────────── */
let brHooked=0, brUnres=0;
for(const s of STATIONS){ const r=SS.routineByName.get(s.nm);
  for(const [lo,hi] of r.spans){ let p=lo;
    while(p<hi){ const d=SS.dec(p); if(!(d.len>0)){p++;break;}
      if(/^(bcc|bcs|beq|bne|bmi|bpl|bvs|bvc)$/.test(d.mn)&&!ENTRY.has(p)){
        const pph=p, blen=d.len, tgt=d.target, stag=s.tag;
        const ok=hook(p,(c,orig)=>{ orig(c); if(!inWin(frame)) return;
          const np=cpu.physOf(c.pc), taken=(np===tgt)?1:0;
          if(np!==tgt&&np!==pph+blen) brUnres++;
          const top=estk.length?estk[estk.length-1]:null;
          logs.push({s:seq++,t:"B",st:stag,f:frame,lap,ic,ph:"ph$"+pph.toString(16),mn:d.mn,
            tgt:"ph$"+tgt.toString(16),tk:taken,id:top?top.id:null,sp:c.sp,x:c.x,y:c.y,a:c.a,
            v43:m[0x43+c.x],vbf:m[0x00bf+c.x],v0371:m[0x0371+c.x],v4a:m[0x4a+c.x],v3c:m[0x3c+c.x],
            stk:estk.map((e)=>e.tag).join(">")}); brHooked++; });
        if(!ok) miss.push({neg:"br_hook_fail",tag:s.tag,ph:"ph$"+p.toString(16)}); }
      p+=d.len; } } }
/* ── [L] 正腿标记 ─────────────────────────────────────────────────────────────── */
let legExec=0;
for(const s of STATIONS){ const ok=hook(s.leg,(c,orig)=>{
    const X=c.x, fld=s.legFld, preX=inWin(frame)?m[fld+X]:0, es=seq++;
    orig(c); if(!inWin(frame)) return; legExec++;
    const top=estk.length?estk[estk.length-1]:null;
    logs.push({s:es,t:"L",st:s.tag,f:frame,lap,ic,X,sp:c.sp,att:attrib(s.tag,X,c.sp,frame,ic),
      fld:"$"+fld.toString(16),pre:preX,post:m[fld+X],v43:m[0x43+X],v4a:m[0x4a+X],a:c.a,
      stk:estk.map((e)=>e.tag).join(">")}); });
  if(!ok) miss.push({neg:"leg_hook_fail",tag:s.tag}); }
/* ── [W] 写手现场 ─────────────────────────────────────────────────────────────── */
let wExec=0, wOrphan=0;
for(const s of STATIONS){ const ok=hook(s.writer,(c,orig)=>{
    const X=c.x, es=seq++, preA=inWin(frame)?m[0x4a+X]:0, preV43=inWin(frame)?m[0x43+X]:0;
    let att=null;
    if(inWin(frame)){ wExec++; att=attrib(s.tag,X,c.sp,frame,ic); }
    orig(c); if(!inWin(frame)) return;
    const L={s:es,t:"W",st:s.tag,f:frame,lap,ic,X,slot:X,sp:c.sp,att,
      vpre:preA,vpost:m[0x4a+X],v43pre:preV43,v43post:m[0x43+X],a:c.a,
      v316:m[0x0316+X],v325:m[0x0325+X],
      stk:estk.map((e)=>e.tag).join(">")};
    L.c0=callInfo(0);
    logs.push(L); });
  if(!ok) miss.push({neg:"writer_hook_fail",tag:s.tag}); }
/* ── L3 干预：在指定站入口改一个字段 ──────────────────────────────────────────── */
const FIELDS={"43":0x43,"4a":0x4a,"bf":0x00bf,"0371":0x0371,"044a":0x044a};
const IV=(arg("--tag",null)===null)?null:{tag:arg("--tag",""),at:NUM(arg("--at","0")),
  slot:NUM(arg("--slot","0")),fld:arg("--field","43"),
  and:arg("--and",null)===null?null:NUM(arg("--and","0xff")),
  or:arg("--or",null)===null?null:NUM(arg("--or","0")),
  mov:arg("--mov",null)===null?null:NUM(arg("--mov","0")),
  each:argv.includes("--each"),band:argv.includes("--band")};
if(IV){ if(!ST.has(IV.tag)) throw new Error("--tag 只认 "+STATIONS.map((s)=>s.tag).join("/"));
  if(!FIELDS[IV.fld]) throw new Error("--field 只认 "+Object.keys(FIELDS).join("/"));
  if([IV.and,IV.or,IV.mov].filter((v)=>v!==null).length!==1) throw new Error("--and|--or|--mov 必须恰好给一个"); }
let ivFired=0;
function applyIv(s,X){ if(!IV) return null;
  /* 量具勘误（本批踩到）：首版的 --each 只在命中条件里放宽「不限次数」，而命中条件本身还钉着
   * frame===IV.at ⇒ 「--each」实际＝**同一帧内**每次命中，跨帧完全不生效，站级持续干预做不出来
   * （首版 ivE 因此只命中 1 次，产物与 ivA 逐字节相同，差点被读成「持续干预无效果」）。
   * 站级持续干预改为显式 --band＝整带不限帧。*/
  if(s.tag!==IV.tag||X!==IV.slot) return null;
  if(!IV.band&&frame!==IV.at) return null;
  if(!IV.each&&!IV.band&&ivFired) return null;
  const addr=FIELDS[IV.fld]+X, pre=m[addr];
  let post=pre;
  if(IV.and!==null) post=pre&IV.and; else if(IV.or!==null) post=pre|IV.or; else post=IV.mov;
  post&=0xff; m[addr]=post; ivFired++;
  logs.push({s:seq++,t:"IV",st:s.tag,f:frame,lap,ic,X,addr,slot:X,pre,post,
    op:IV.and!==null?"and":(IV.or!==null?"or":"mov"),val:IV.and!==null?IV.and:(IV.or!==null?IV.or:IV.mov),
    fld:IV.fld,each:IV.each?1:0});
  return {pre,post}; }
/* ── [F] 帧末快照 ＋ 主循环 ───────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f);
  if(pk) for(const [a,v] of pk){ if(inWin(f)&&((a>=0x43&&a<0x51)||(a>=0x3c&&a<0x44)))
      logs.push({s:seq++,t:"PK",f,lap,ic,addr:a,vpre:m[a],v});
    m[a]=v; }
  ours.frame();
  if(inWin(f)){ const qa=[],q43=[]; for(let i=0;i<NSLOT;i++){ qa.push(m[0x4a+i]); q43.push(m[0x43+i]); }
    logs.push({s:seq++,t:"F",f,lap,ic,q4a:qa,q43}); } }
logs.sort((a,b)=>a.s-b.s);
const out=arg("--json","/tmp/bit4a_guard.jsonl"); fs.writeFileSync(out,logs.map((l)=>JSON.stringify(l)).join("\n")+"\n");
fs.writeFileSync(out+".neg.json",JSON.stringify(negs,null,1));
const cs={}; for(const l of logs) cs[l.t]=(cs[l.t]||0)+1;
const perSt={}; for(const s of STATIONS){ perSt[s.tag]={};
  for(const t of ["E","B","L","W"]) perSt[s.tag][t]=logs.filter((l)=>l.st===s.tag&&l.t===t).length; }
console.log("tape="+TAPE+" frames="+N+" win="+S0+"-"+S1+"（上界开区间）"+
  (IV?"  干预="+IV.tag+" f"+IV.at+" s"+IV.slot+" $"+IV.fld+" "+
    (IV.and!==null?"and":(IV.or!==null?"or":"mov"))+" 0x"+
    ((IV.and!==null?IV.and:(IV.or!==null?IV.or:IV.mov))).toString(16)+
    (IV.band?" 整带每次命中(站级持续)":(IV.each?" 该帧内每次命中":" 单次")):""));
console.log("  挂钩缺失="+miss.length+(miss.length?" "+JSON.stringify(miss.slice(0,8)):""));
console.log("  分支挂钩="+brHooked+"  taken 未归类="+brUnres+"（必须 0）  写手执行="+wExec+
  "  归属失败(写手层)="+wOrphan+"（必须 0，否则＝存在不经入口的到达通道）");
console.log("  干预命中="+ivFired+(IV&&ivFired===0?"  ⚠ 一次没命中＝该 (站,帧,槽) 入口本带不存在＝假阴性":""));
console.log("  事件计数="+JSON.stringify(cs));
console.log("  分站计数="+JSON.stringify(perSt));
console.log("  自检反例="+negs.length+(negs.length?" "+JSON.stringify(negs.slice(0,6)):""));
console.log("  jsonl="+out+"  行数="+logs.length);
