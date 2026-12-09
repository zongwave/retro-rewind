"use strict";
/* P5b24 清除侧静态层（纯取证，零规则落地；不命名 R-MOVE-2、不连 Game::tick()）。
 * 问：P5b22 表列的 bit7 **清除站**里，那句写 $4A,X 在**静态上**由什么条件到达、写进去的值是否
 * 一定能清掉一个活的 bit7；以及「允许再开」这一侧：哪些站把 `$43,X` 换回低 7 位（bit7=0）。
 * 与 P5b23 的置位侧同构，但多一件事：清除站的**值**必须逐站判定——
 *   掩码形（lda $4a,X / and #imm / sta）与盲赋值形（lda #imm / sta）都能清 bit7；
 *   ora #imm(bit7=1) 形只能置位。把「执行过一次掩码写」当成「关掉一个窗口」正是 P5b22 勘误
 *   ph$081dd／ph$09dbf 时踩的坑，本层把它变成可核对的逐站分类。
 * 四条检查：
 *   [A] 站字段自检：entry/gate/writer 在对齐指令边界、助记符符合、归属正确
 *   [B] 值判定：从例程入口直走到写手，逐条推 A 的 bit7 抽象值（zero/one/keep/unknown）
 *       ⇒ can-clear / cannot-clear / undetermined
 *   [C] init 路径可达：从例程 entry 沿「条件分支一律不落」的那条腿直走，能否走到写手
 *       ⇒ 该例程对应的 handler 索引 ∈ MASK_INIT（＝路由进来就会关掉窗口）
 *   [D] 入边归属（按**调用者自身窗口**解析，沿用 P5b23 勘误②）＋绕闸旁路判据
 *   [E] 重开侧：清除站所在例程里写 `$43,X` 的站（把选择子换回低 7 位＝解闩/换发）*/
const SS=require("./selector_static.js");
const MASK=~0x1FFF&0xffffff;
const winOf=(ph)=>(((ph>>13)&1)?0xA000:0x8000);
const baseOf=(ph)=>(ph&MASK);
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const LOGENTRY=(ph)=>winOf(ph)+(ph&0x1FFF);
const selfResolve=(fromPh,log)=>{ const w=winOf(fromPh); const off=log-w;
  if(off<0||off>0x1FFF) return {kind:"cross",ph:-1}; return {kind:"self",ph:baseOf(fromPh)|off}; };
const ARRAY_LO=0x4a, ARRAY_N=7;
/* ── 清除站表（址＝phys；前三条在 bank4 $8000 窗，后两条在 bank12/bank14）────────────────
 * 前三条＝P5b22 §7 表列「扫描环 handler 的掩码清除站」；后两条＝P5b22 §7 表列
 * 「另一条派发家族（far_dispatch_8825）里的盲赋值初始化」。*/
const CLEAR_STATIONS=[
  {tag:"c26",nm:"state26_gate_876b",entry:0x0876b,gate:0x0876d,writer:0x08782,base:0x4a,
   shape:"mask",note:"and #$7f；同例程 ph$87b9 还有第二条 and #$3f（在 $55,x 倒计数腿上，非 init 路径）"},
  {tag:"canim6",nm:"anim6_timer_866b",entry:0x0866b,gate:0x0866d,writer:0x08681,base:0x4a,
   shape:"mask",note:"and #$3f（连 bit6 一起清）"},
  {tag:"cs6065",nm:"state60_65_countdown_9933",entry:0x09933,gate:0x09935,writer:0x0993e,base:0x4a,
   shape:"mask",note:"and #$3f；本例程是六槽表对 idx96-101 共用的 handler"},
  {tag:"cspawn",nm:"slot_stream_spawn_92f7",entry:0x192f7,gate:null,writer:0x1930d,base:0x4c,
   shape:"blind",note:"sta $4c,X（＝数组下标 X+2 的 $4A 字节）盲写 0；入口无位门"},
  {tag:"cesweep",nm:"enemy_spawn_sweep_d140",entry:0x1d140,gate:0x1d147,gateMn:"bpl",writer:0x1d19d,base:0x4a,
   shape:"blind",note:"lda #$8 / sta $4a,X 盲写（顺手把 $3c,x=#$80、$43,x=#$25 一起换发）；"
    +"ph$1d147 的 bpl 读的是 $003c,X 占用位，不是 $43 闩锁——与前三站的位门不是一回事"}];
/* P5b22 勘误里那两条「高频但从未关掉活位」的预防性掩码站，本批一并纳入逐站分类 */
const PREVENTIVE=[
  {tag:"pdecay",nm:"slot_decay_tail_81ca",entry:0x081ca,gate:0x081d3,writer:0x081dd,base:0x4a,shape:"mask"},
  {tag:"prestart",nm:"slot_restart_tail_81f2",entry:0x081f2,gate:null,writer:0x081fd,base:0x4a,shape:"mask"},
  {tag:"pvis",nm:"clear_visible_bits",entry:null,gate:null,writer:0x09dbf,base:0x4a,shape:"mask"}];
/* ── 存储指令普查：base 落在 $48..$50 的零页/绝对存储（$4c,X 这族别名必须抓到，P5b22 勘误②）── */
const ST_OPS={0x95:{mn:"sta",md:"X"},0x94:{mn:"sty",md:"X"},0x96:{mn:"sta",md:"Y"},
  0x99:{mn:"sta",md:"Y"},0x8d:{mn:"sta",md:"a"},0x8e:{mn:"stx",md:"a"},0x8c:{mn:"sty",md:"a"}};
function storeAt(ph){ const d=SS.dec(ph); const s=ST_OPS[d.op]; if(!s) return null;
  const base=(s.md==="a")?d.abs:d.zp;
  if(!Number.isInteger(base)) return null;      // 量具勘误：d.zp/d.abs 取不到时是 undefined，
  if(base<0x48||base>0x50) return null;        // undefined<0x48 与 undefined>0x50 都是 false，
                                               // 首版因此把「拿不到操作数的存储指令」全放进来（220 条假站点）*/
  return {ph,mn:d.mn,md:s.md,base,off:base-ARRAY_LO,idx:(s.md==="X"?"X":(s.md==="Y"?"Y":"")),
    txt:d.text,len:d.len}; }
const alignedOf=(r)=>{ const set=new Set(); for(const [lo,hi] of r.spans){ let p=lo;
  while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) break; set.add(p); p+=d.len; } } return set; };
const ALL_ALIGNED=new Set();
for(const r of SS.routines) for(const p of alignedOf(r)) ALL_ALIGNED.add(p);
const idxOfEntry=(logAddr)=>{ const a=[]; for(let i=0;i<128;i++) if(SS.handlerEntry(i)===logAddr) a.push(i); return a; };
/* ── [B] 值判定：A 的 bit7 抽象格 {zero,one,keep,unknown}，从入口直走到写手 ─────────────
 * 只认能改变 bit7 的指令；保守——认不出来就 unknown（unknown 站不进入预测集，只登记为盲区）。*/
const LOADS=new Set(["lda","ldx","ldy"]);
function bit7OfA(entryPh,writerPh,r){ const trace=[]; let st="unknown";
  for(const [lo,hi] of r.spans){ if(!(entryPh>=lo&&entryPh<hi)) continue; let p=lo;
    while(p<hi&&p<=writerPh){ const d=SS.dec(p); if(!(d.len>0)) return {st:"broken",trace};
      if(p<entryPh){ p+=d.len; continue; }
      const imm=(d.md==="i")?d.imm:undefined;
      if(d.mn==="lda"&&imm!==undefined){ st=((imm>>7)&1)?"one":"zero"; trace.push(d.text+"⇒"+st); }
      else if(d.mn==="and"&&imm!==undefined){ if(!((imm>>7)&1)) st="zero"; trace.push(d.text+"⇒"+st); }
      else if(d.mn==="ora"&&imm!==undefined){ if((imm>>7)&1) st="one"; trace.push(d.text+"⇒"+st); }
      else if(d.mn==="lsr"){ st="zero"; trace.push(d.text+"⇒zero"); }
      else if(d.mn==="asl"||d.mn==="rol"||d.mn==="ror"){ st="unknown"; trace.push(d.text+"⇒?"); }
      else if(d.mn==="ora"&&d.md!=="i"){ if(st==="one") trace.push(d.text+"⇒one(粘住)");
        else { st="unknown"; trace.push(d.text+"⇒?"); } }
      else if(d.mn==="and"&&d.md!=="i"){ st="unknown"; trace.push(d.text+"⇒?"); }
      else if((d.mn==="adc"||d.mn==="sbc"||d.mn==="eor")&&imm!==undefined){ st="unknown"; trace.push(d.text+"⇒?"); }
      else if(LOADS.has(d.mn)){ st="unknown"; trace.push(d.text+"⇒?"); }
      else if(d.mn==="pla"||d.mn==="tay"||d.mn==="tax"||d.mn==="iny"||d.mn==="dey"){ st="unknown";
        trace.push(d.text+"⇒?"); }
      if(p===writerPh) break;
      p+=d.len; } }
  return {st,trace}; }
/* ── [C] init 路径可达：entry 起，条件分支一律走**落空腿**（＝闸门说「还没初始化」那条），
 *      JSR 不当内联（记一跳，继续往后），遇 JMP/RTS 停。────────────────────────────── */
function initPathReaches(entryPh,writerPh,r){ const hops=[]; 
  for(const [lo,hi] of r.spans){ if(!(entryPh>=lo&&entryPh<hi)) continue; let p=lo;
    while(p<hi){ if(p===entryPh) break; p+=SS.dec(p).len||1; }
    while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) return {ok:false,why:"反汇编断裂"};
      if(p===writerPh) return {ok:true,hops};
      if(d.md==="r"){ hops.push(d.text+"@"+hex5(p)+"（走落空腿）"); p+=d.len; continue; }
      if(d.op===0x20){ hops.push(d.text+"@"+hex5(p)+"（不当内联）"); p+=d.len; continue; }
      if(d.op===0x4c) return {ok:false,why:"先遇到 "+d.text+"（无直落腿）"};
      if(d.op===0x60) return {ok:false,why:"先遇到 rts"};
      p+=d.len; } }
  return {ok:false,why:"入口不在本例程 spans 内"}; }
/* ── 全站普查：已证 spans 内所有能写 $4A 数组的存储站 ＋ 值判定 ＋ init 路径 ──────────── */
function censusSites(){ const map=new Map();
  /* 量具勘误（本批踩到）：已证 spans 在例程之间**互相重叠**（共架尾段、兄弟例程），
   * 按「每条例程的每个 span」逐条扫会把同一个物理站重复计入——首版 220 条里有 133 条是重复。
   * 改成按物理址去重，归属一律取 SS.routineAt（窄段胜出的那条例程），与交付层口径一致。*/
  for(const r of SS.routines){ const al=alignedOf(r);
    for(const [lo,hi] of r.spans){ let p=lo;
      while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) break;
        if(al.has(p)&&!map.has(p)){ const s=storeAt(p);
          if(s){ const rr=SS.routineAt(p)||r; const lo2=rr.spans.map((x)=>x[0]).reduce((a,b)=>Math.min(a,b),0x7fffffff);
            const v=bit7OfA(lo2,p,rr);
            map.set(p,{...s,routine:rr.name,spans:rr.spans,val:v.st,
              hidx:idxOfEntry(LOGENTRY(rr.entry)),entry:rr.entry}); } }
        p+=d.len; } } }
  return [...map.values()]; }
const SITES=censusSites();
/* MASK_INIT＝init 落空腿能直走到 can-clear 写手的 handler 索引集合 */
function maskInitIdx(sites){ const map=new Map();
  for(const s of sites){ if(s.val!=="can") continue; if(s.idx!=="X") continue; if(s.off!==0) continue;
    const r=SS.routineByName.get(s.routine); if(!r) continue;
    const rp=initPathReaches(r.entry,s.ph,r); if(!rp.ok) continue;
    for(const i of idxOfEntry(LOGENTRY(r.entry))){ if(!map.has(i)) map.set(i,[]); map.get(i).push(s); } }
  return map; }
function classifyVal(st){ return st==="zero"?"can":(st==="one"?"set":(st==="broken"?"broken":"und")); }
for(const s of SITES) s.val=classifyVal(s.val);
const MASK_INIT=maskInitIdx(SITES);
/* 重开侧：清除站所在例程里写 $43,X 的站（选择子换发＝bit7 一并被换掉）*/
const REARM={};
function rearmSites(nm){ const r=SS.routineByName.get(nm); if(!r) return []; const out=[];
  for(const [lo,hi] of r.spans){ let p=lo; while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) break;
    if(d.op===0x95&&d.zp===0x43){ let cv="und";
      for(let q=lo;q<p;q+=SS.dec(q).len){ const dd=SS.dec(q); if(!(dd.len>0)) break;
        if(dd.mn==="lda"&&dd.md==="i") cv=((dd.imm>>7)&1)?"one":"zero $"+dd.imm.toString(16);
        else if(dd.mn==="lda"&&dd.md!=="i") cv="var "+dd.text;
        else if(dd.mn==="ora"||dd.mn==="and"||dd.mn==="asl"||dd.mn==="lsr") cv="op "+dd.text; }
      out.push({ph:p,txt:d.text,cv}); }
    p+=d.len; } }
  return out; }
function edgesOf(){ const edges=[];
  for(const r of SS.routines) for(const [lo,hi] of r.spans){ let p=lo;
    while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) break;
      let t=null,kind=null;
      if(d.md==="r"){ t=d.target; kind="branch"; }
      else if(d.op===0x20){ t=SS.P[p+1]|(SS.P[p+2]<<8); kind="jsr"; }
      else if(d.op===0x4c){ t=SS.P[p+1]|(SS.P[p+2]<<8); kind="jmp"; }
      if(t!==null) edges.push({from:p,to:t,kind,txt:d.text,r:r});
      p+=d.len; } }
  return edges; }
const EDGES=edgesOf();
function inEdges(r){ const real=[],phan=[],cross=[];
  for(const e of EDGES) for(const [a,b] of r.spans){ const res=selfResolve(e.from,e.to);
    if(res.kind==="self"&&res.ph>=a&&res.ph<b) real.push({e,ph:res.ph});
    else if(res.kind==="self"&&e.to>=a&&e.to<b) phan.push(e.txt+" @"+hex5(e.from)+" ["+e.r.name+"] bank"+(e.from>>13));
    else if(res.kind==="cross"&&e.to>=LOGENTRY(a)&&e.to<LOGENTRY(b)+1) cross.push(e.txt+" @"+hex5(e.from)+" ["+e.r.name+"] 跨窗");
    else if(res.kind==="cross"&&e.to>=a&&e.to<b) phan.push(e.txt+" @"+hex5(e.from)+" ["+e.r.name+"] bank"+(e.from>>13)+" 跨窗"); }
  return {real,phan,cross}; }
function straightReaches(fromPh,to,r){ for(const [lo,hi] of r.spans){ if(!(fromPh>=lo&&fromPh<hi)) continue;
    let q=lo; while(q<hi){ const d=SS.dec(q); if(!(d.len>0)) return {ok:false}; if(q===fromPh) break; q+=d.len; }
    while(q<hi){ const d=SS.dec(q); if(!(d.len>0)) return {ok:false};
      if(q===to) return {ok:true,via:q-fromPh};
      if(d.md==="r"||d.op===0x4c||d.op===0x60) return {ok:false}; q+=d.len; } }
  return {ok:false}; }
function report(){
  console.log("# P5b24 静态层：bit7 清除站的到达条件＋值判定＋init 可达（tools/bit4a_clear_static.js 生成）");
  console.log("# 目标解析＝调用者自身窗口（同 8K bank）；跨窗目标静态不可判，单独计数");
  let bad=0,sumBypass=0;
  for(const group of [["主清除站",CLEAR_STATIONS],["预防性掩码站（P5b22 勘误的两族＋重启站）",PREVENTIVE]]){
    console.log("\n########## "+group[0]+" ##########");
    for(const s of group[1]){ const r=SS.routineByName.get(s.nm);
      if(!r){ console.log("\n== "+s.tag+" "+s.nm+"  未归属例程 <<< 自检失败"); bad++; continue; }
      console.log("\n== "+s.tag+"  "+s.nm+"  writer "+hex5(s.writer)+"  base$"+s.base.toString(16)+
        "（数组下标偏移 "+(s.base-ARRAY_LO)+"）  bank="+(s.writer>>13)+" 窗口$"+winOf(s.writer).toString(16)+
        "  handler索引="+JSON.stringify(idxOfEntry(LOGENTRY(r.entry)))+(s.note?"  注："+s.note:""));
      console.log("   spans="+JSON.stringify(r.spans.map(([a,b])=>[hex5(a).slice(3),hex5(b).slice(3)])));
      /* [A] */
      for(const [key,want] of [["entry",null],["gate",s.gateMn||"bmi"],["writer","sta"]]){
        if(s[key]===null||s[key]===undefined){ console.log("   [A] "+key.padEnd(6)+"（本站无此字段：入口没有位门／闸门另在上游）"); continue; }
        const d=SS.dec(s[key]), al=ALL_ALIGNED.has(s[key]);
        const ok=al&&d.len>0&&(!want||d.mn===want)&&((SS.routineAt(s[key])||{}).name===s.nm);
        if(!ok) bad++;
        console.log("   [A] "+key.padEnd(6)+hex5(s[key])+"  "+(d.text||"?").padEnd(16)+"len="+d.len+" 对齐="+al+
          " 归属="+((SS.routineAt(s[key])||{}).name||"(未归属)")+(want?" 期望="+want:"")+(ok?"":"   <<< 自检失败")); }
      /* [B] */
      const v=bit7OfA(r.entry,s.writer,r); const cv=classifyVal(v.st);
      console.log("   [B] 值判定="+cv+"（can＝写进去一定清掉 bit7／set＝只能置位／und＝A 由调用方留下，静态无权判）"+
        "  赋值链="+v.trace.slice(-6).join(" ; "));
      /* [C] */
      const ip=initPathReaches(r.entry,s.writer,r);
      const hops=ip.hops||[];
      console.log("   [C] init 落空腿走到写手="+(ip.ok?"是":"否（"+(ip.why||"?")+"）")+"  途经 "+hops.length+
        " 跳："+(hops.length?hops.join(" | "):"（直线）"));
      /* [D] */
      const ie=inEdges(r); const mid=ie.real.filter((x)=>x.ph!==r.entry);
      const bypass=[]; for(const x of mid){ const st=straightReaches(x.ph,s.writer,r); if(!st.ok) continue;
        const dominated=(x.e.from>=(s.gate||0))&&(x.e.r===r); if(!dominated)
          bypass.push(hex5(x.ph)+" 可直走到写手（源 "+hex5(x.e.from)+" ["+x.e.r.name+"]）"); }
      console.log("   [D] 真实入边="+ie.real.length+"（entry "+(ie.real.length-mid.length)+"／中部 "+mid.length+
        "）  幻影入边(旧口径)="+ie.phan.length+"  跨窗不可判="+ie.cross.length+"  绕闸旁路="+bypass.length);
      for(const x of mid) console.log("        中部入边 "+x.e.txt+" @"+hex5(x.e.from)+" ["+x.e.r.name+"] → "+hex5(x.ph));
      if(bypass.length){ console.log("        旁路明细 "+bypass.join(" | ")); sumBypass+=bypass.length; }
      /* [E] */
      REARM[s.tag]=rearmSites(s.nm);
      console.log("   [E] 本例程内写 $43,X 的站（＝重开侧：把选择子换回低 7 位）："+
        (REARM[s.tag].length?REARM[s.tag].map((x)=>hex5(x.ph)+" "+x.txt+" 值="+x.cv).join(" | "):"（无）")); } }
  /* 全站普查 */
  const byVal={can:0,set:0,und:0,broken:0}; for(const s of SITES) byVal[s.val]++;
  console.log("\n########## 全站普查（已证 spans 内所有 base$48-$50 的存储站）##########");
  console.log("站点总数="+SITES.length+"  值判定 can="+byVal.can+"  set="+byVal.set+
    "  und="+byVal.und+"  broken="+byVal.broken);
  const byAlias={}; for(const s of SITES) byAlias["$"+s.base.toString(16)+(s.idx||"")]=(byAlias["$"+s.base.toString(16)+(s.idx||"")]||0)+1;
  console.log("  寻址形态="+JSON.stringify(byAlias)+"（base$4c/$4d 等＝数组下标整体后移 2/3 的别名写，P5b22 勘误②同源）");
  console.log("  can-clear 站（能关掉活窗口的候选，值判定=can）：");
  for(const s of SITES.filter((x)=>x.val==="can").sort((a,b)=>a.ph-b.ph))
    console.log("    "+hex5(s.ph)+" "+s.txt.padEnd(12)+" ["+s.routine+"] 索引偏移="+s.off+
      " handler索引="+JSON.stringify(s.hidx));
  console.log("  und 站（静态无权判值，动态层必须自己记账）="+SITES.filter((x)=>x.val==="und").length+
    " 条，其中 handler 入口例程内 "+SITES.filter((x)=>x.val==="und"&&x.hidx.length).length+" 条");
  const mi=[...MASK_INIT.keys()].sort((a,b)=>a-b);
  console.log("\n########## MASK_INIT：路由进来（$43,x bit7=0）就会关掉窗口的 handler 索引 ##########");
  console.log("  |MASK_INIT|="+mi.length+"  idx="+JSON.stringify(mi));
  for(const i of mi){ const ss=MASK_INIT.get(i);
    console.log("   idx"+String(i).padStart(3)+"  写手 "+ss.map((x)=>hex5(x.ph)+"("+x.routine+")").join(",")+
      "  例程="+ss[0].routine+"  该例程入口 ph$"+SS.routineByName.get(ss[0].routine).entry.toString(16)); }
  console.log("  静态口径提醒：MASK_INIT 是「ROM 常量」，观测带内实际关掉过窗口的只是它被路由到的子集"+
    "（与 P5b19 含尾集合 49 vs 带内 19/21 同一关系）。");
  console.log("\n== 汇总：站字段自检失败="+bad+"（必须 0）  绕闸旁路="+sumBypass+"（主清除站必须 0）");
}
module.exports={CLEAR_STATIONS,PREVENTIVE,SITES,MASK_INIT,REARM,bit7OfA,initPathReaches,
  classifyVal,censusSites,maskInitIdx,storeAt,LOGENTRY,winOf,idxOfEntry};
if(require.main===module) report();
