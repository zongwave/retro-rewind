"use strict";
/* P5b26 第二套派发家族**静态层**（纯取证，零规则落地；不命名 R-MOVE-2、不连 Game::tick()）。
 * 问：P5b18-20 的扫描环路由（slot_scan_8058→$80ad→handler）解释不了的那些写站，
 *     在静态上属于哪一条派发家族？三条独立问题分开答：
 *   [T1] far_dispatch_8825 的跳表 $884D 到底有几项、每项落到哪个已证例程（表项必须从**原始字节
 *        两两解析**——disph 按指令对齐会把表项读成指令）；
 *   [T2] 谁能进入 far_dispatch（全 ROM JSR/JMP 字节扫＋**同窗/跨窗判据**：JSR 的操作数是 log 址，
 *        MMC3 的两个窗口各自换 bank ⇒ 只有「调用点自身所在窗口类＝目标窗口类」时物理落点才唯一）；
 *   [T3] 家族成员（表目标＋序言 $98E4/$8ED3＋尾声 $948F）及其**同窗可达**的一层被调例程，
 *        对 $43/$45/$4a/$4c 与 $0316/$03e7 两页数组有哪些写站——这是「盲写族」的归属表；
 *   [T4] $03e7 全 ROM 读写普查（身份候选：与 $0316 同一个 lda #$00 写下去的第二个数组）；
 *   [T5] 另一族＝bank4 的 slot_scroll_tick_8020→slot_state_tick_806e→script 链：入口集合、
 *        是否自成槽扫描环（几槽？门字段？），以及 ph$102b1 那条写站的可达路径。
 * 与 loader_family_static 的分工：那份按例程名查副本与调用者；本层给的是**家族闭包**与写站归属。 */
const SS=require("./selector_static.js");
const P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+n.toString(16).padStart(4,"0");
const p2log=SS.p2log;
/* 窗口类勘正（本批）：phys>=0x1C000 是 $C000/$E000 两个窗口的家，不能按奇偶 8K 单位折成 $8000/$A000；
 * 否则会把 main_frame_loop（phys$1edba，$E000 窗）误标成 $A000 窗。 */
const winOf=(ph)=>{ if(ph>=0x1C000) return 0xC000+((((ph-0x1C000)>>13)&1)?0x2000:0); return ((ph>>13)&1)?0xA000:0x8000; };
const logOf=(ph)=>ph>=0x1C000?ph-0x10000:p2log(ph);
const ownName=(ph)=>{ const r=SS.routineAt(ph); return r?r.name:"(未归属)"; };
/* ── [T1] far 跳表 ───────────────────────────────────────────────────────── */
const FTAB=0x1884d, FENTRY=0x18825, FBOUND=0x18849;
function tableLen(){ /* 极大前缀：每项 ∈[$8000,$9FFF] 且落点已证且落点在**该例程 spans 的指令边界** */
  let L=0; for(;;L++){ const lo=P[FTAB+L*2],hi=P[FTAB+L*2+1],t=lo|(hi<<8);
    if(t<0x8000||t>0x9FFF) break;
    const ph=0x18000+(t-0x8000), r=SS.routineAt(ph); if(!r) break;
    const d=SS.dec(ph); if(!(d.len>0)) break;
    if(!r.spans.some(([a,b])=>ph>=a&&ph<b)) break; }
  return L; }
const TLEN=tableLen();
const tableRows=[]; for(let i=0;i<TLEN;i++){ const lo=P[FTAB+i*2],hi=P[FTAB+i*2+1],t=lo|(hi<<8);
  const ph=0x18000+(t-0x8000), r=SS.routineAt(ph), d=SS.dec(ph);
  tableRows.push({idx:i,raw:lo.toString(16)+" "+hi.toString(16),log:hex4(t),ph,entry:r&&r.entry===ph,
    routine:r?r.name:"(未归属)",first:d.text,
    span:r?r.spans.map((s)=>hex5(s[0])+"-"+hex5(s[1])).join("/"):"",
    bareRts:P[ph]===0x60}); }
/* ── [T2] 进入 far_dispatch 的静态站点（含同窗/跨窗判据）────────────────────── */
function absSites(logTgt){ const out=[];
  for(let ph=0;ph<P.length;){ const d=SS.dec(ph); if(!(d.len>0)){ph++;continue;}
    if((d.mn==="jsr"||d.mn==="jmp")&&d.abs===logTgt) out.push({ph,mn:d.mn,txt:d.text});
    ph+=d.len; } return out; }
const WINLO=(ph)=>(ph>>13)<<13, WINHI=(ph)=>WINLO(ph)+0x2000;
const homeOf=(log)=>{ /* $C000..$FFFF 在平面镜像里只有一份（phys＝log＋$10000），
   * 所以调用固定区的 JSR 虽然「跨窗」，落点其实唯一；$8000/$A000 两个窗口各有多份候选，必须交动态层。 */
  if(log>=0xC000) return log+0x10000; return null; };
function resolveSameWindow(sitePh,logTgt){ const w=winOf(sitePh);
  const tw=logTgt>=0xC000?(logTgt>=0xE000?0xE000:0xC000):(logTgt>=0xA000?0xA000:0x8000);
  if(w!==tw) return null;
  return WINLO(sitePh)+(logTgt-tw); }
const t2rows=[]; for(const t of [0x8825,0x8849]) for(const s of absSites(t)){
  const rp=resolveSameWindow(s.ph,t);
  t2rows.push({tgt:hex4(t),...s,cls:"$"+winOf(s.ph).toString(16)+" 窗",
    log:hex4(logOf(s.ph)),same:!!rp,res:rp!==null?hex5(rp)+"@"+ownName(rp):null,
    own:ownName(s.ph)}); }
/* ── [T3] 家族闭包＋写站普查 ─────────────────────────────────────────────── */
/* 别名寻址勘正（本批最大结构发现，见 [T8]）：第二套家族里大量写站用 **基址＝规范基址＋2、
 * 索引 X＝槽−2**（$45,x→$43 选择子、$4c,x→$4a 闩锁、$0311,x→$030f 角度、$036b,x→$0369、$035b,x→$0359）。
 * 所以监视范围必须放宽到规范基址−2..上界＋2，否则这些写站会整批漏网。 */
/* 规范基址＝本项目已按「槽号＝索引」用过的数组基址；其余基址一律标成偏移，
 * **不**在静态层断言它是不是同一张表（P5b14 曾把 $45,x 记作「另一张表」，P5b22 的动态观测又显示
 * ph$1930d 的 sta $4c,X 落在 $4a 闩锁段上 ⇒ 两说法不能都保留，留给动态层按实际落点裁决）。 */
const CANONS=[0x43,0x4a,0x030f,0x0316,0x0359,0x0361,0x0369,0x03e7];
const CANON={0x43:"$43,x 选择子",0x4a:"$4a,x 闩锁",0x030f:"$030F,x 角度",0x0316:"$0316,x 距离",
  0x0359:"$0359,x",0x0361:"$0361,x",0x0369:"$0369,x",0x03e7:"$03e7,x"};
const WATCH=[{base:0x41,hi:0x52,name:"zp $41..$52（选择子/闩锁页，规范基址 $43/$4a）"},
             {base:0x030d,hi:0x031e,name:"$030D..$031E（角度/距离参数页，规范基址 $030F/$0316）"},
             {base:0x0359,hi:0x036d,name:"$0359..$036D（脚本记录/状态页）"},
             {base:0x03e5,hi:0x03ef,name:"$03E5..$03EF（本批新页）"}];
const STORMN=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
function watchHit(d){ if(!d.mn||!STORMN.has(d.mn)) return null;
  let base=null,idx=""; if(d.md==="a"||d.md==="A"||d.md==="B"){ base=d.abs; idx=d.md==="A"?"X":(d.md==="B"?"Y":""); }
  else if(d.md==="z"||d.md==="Z"||d.md==="X"||d.md==="Y"){ base=d.zp; idx=d.md==="X"||d.md==="Z"?"X":(d.md==="Y"?"Y":""); }
  if(base===null||!Number.isInteger(base)) return null;
  for(const w of WATCH) if(base>=w.base&&base<=w.hi){
    let cb=null,bd=99; for(const c of CANONS){ const d0=Math.abs(base-c); if(d0<bd){bd=d0;cb=c;} }
    const shift=(bd<=3)?base-cb:null; const canon=CANON[cb]||null;
    const indexed=idx!=="";
    return {...w,base,idx,canon,shift,indexed,kind:(indexed?"array":"scalar"),
      aliasNote:(!indexed?"标量写入（不是槽数组元素）":
        (shift===0?"规范基址：索引＝槽号":("非规范基址 偏移"+(shift>0?"+":"")+shift+" ⇒ 落点＝基址＋索引，槽号只能由动态层的实际地址给")))}; }
  return null; }
function sitesIn(phLo,phHi){ const out=[]; let p=phLo;
  while(p<phHi){ const d=SS.dec(p); if(!(d.len>0)){p++;continue;}
    const w=watchHit(d); if(w) out.push({ph:p,txt:d.text,mn:d.mn.toUpperCase(),md:d.md,base:w.base,idx:w.idx,arr:w.name,
        canon:w.canon,shift:w.shift,kind:w.kind,aliasNote:w.aliasNote});
    p+=d.len; } return out; }
function calleesIn(phLo,phHi){ const out=[]; let p=phLo;
  while(p<phHi){ const d=SS.dec(p); if(!(d.len>0)){p++;continue;}
    if((d.mn==="jsr"||d.mn==="jmp")&&d.abs!==undefined){ const rp=resolveSameWindow(p,d.abs);
      out.push({ph:p,mn:d.mn,log:hex4(d.abs),same:!!rp,to:rp!==null?hex5(rp):null,
        toName:(rp!==null&&rp>=0)?ownName(rp):"(跨窗，运行时定)",
        ok:(rp!==null&&rp>=0)?!!SS.routineAt(rp):false}); }
    p+=d.len; } return out; }
const FAR_PRO=["far_dispatch_8825","pad_select_service_98e4","stage_gate_service_8ed3","stage_flag_guard_948f"];
function famRoots(){ const set=new Map();
  const add=(nm)=>{ const r=SS.routineByName.get(nm); if(r) set.set(nm,r); };
  for(const nm of FAR_PRO) add(nm);
  add("far_dispatch_8825");
  for(const row of tableRows) if(row.routine!=="(未归属)") add(row.routine);
  return set; }
const T3=[]; { const roots=famRoots();
  for(const [nm,r] of roots){ const sp=[]; for(const [lo,hi] of r.spans) sp.push(...sitesIn(lo,hi));
    const cl=[]; for(const [lo,hi] of r.spans) cl.push(...calleesIn(lo,hi));
    const sub=[]; for(const c of cl){ if(!c.same||!c.ok) continue; const cr=SS.routineAt(SS.routines?0:0); void cr;
      const tgt=SS.routineAt(parseInt(c.to.slice(3),16)); if(!tgt||tgt.name===nm) continue;
      if(roots.has(tgt.name)) continue;
      const ts=[]; for(const [a,b] of tgt.spans) ts.push(...sitesIn(a,b));
      if(ts.length) sub.push({via:hex5(c.ph)+" "+c.mn+" "+c.log,tgt:tgt.name,sites:ts}); }
    T3.push({name:nm,entry:hex5(r.entry),sites:sp,callees:cl,sub}); } }
/* ── [T4] $03e7 全 ROM 读写普查 ─────────────────────────────────────────── */
const RD=new Set(["lda","ldx","ldy","cmp","cpx","cpy","beq","bne","bmi","bpl","bcc","bcs","bit","and","ora","eor","adc","sbc"]);
function census(base,span){ const out=[]; const lo=base,hi=base+span-1;
  for(let ph=0;ph<P.length;){ const d=SS.dec(ph); if(!(d.len>0)){ph++;continue;}
    let tgt=null,idx="";
    if(d.md==="a"||d.md==="A"||d.md==="B"){ tgt=d.abs; idx=d.md==="A"?"X":(d.md==="B"?"Y":""); }
    else if(d.md==="z"||d.md==="Z"||d.md==="X"||d.md==="Y"){ tgt=d.zp; idx=d.md==="X"||d.md==="Z"?"X":(d.md==="Y"?"Y":""); }
    if(tgt!==null&&Number.isInteger(tgt)&&tgt>=lo&&tgt<=hi){
      const w=STORMN.has(d.mn), r=RD.has(d.mn);
      out.push({ph,txt:d.text,kind:w?"W":(r?"r":"?"),idx,own:ownName(ph),
        inRoot:[...famRoots().keys()].includes(ownName(ph))}); }
    ph+=d.len; } return out; }
/* ── [T5] bank4 tick 链闭包 ─────────────────────────────────────────────── */
const CHAIN=["scene_gate_a1c8","main_slot_scan_a1d3","slot_stream_spawn_92f7","enemy_spawn_sweep_d140","bank4_tramp_scrolltick_8000","slot_scroll_tick_8020",
  "slot_state_tick_806e","script_cmd_8236","script_state_gate_8279","script_swap_delta_82c2",
  "script_neg_delta_82ed","slot_script_tick_80c7"];
const T5=[]; for(const nm of CHAIN){ const r=SS.routineByName.get(nm); if(!r){T5.push({nm,miss:true});continue;}
  const L=logOf(r.entry); const callers=[];
  /* 调用目标可以比登记入口早几条指令（先做公共前置再进 span）：ph$1d140 的 enemy_spawn_sweep_d140
   * 登记入口是 ph$1d142，静态 JSR 打的是 $d140 ⇒ 只按登记入口找调用者会得出「静态进入者＝无」的假结论。 */
  for(const back of [0,1,2,3]){ const LL=L-back;
    for(const st of absSites(LL)){ let rp=resolveSameWindow(st.ph,LL);
      if(rp===null||rp<0) rp=homeOf(LL);
      const sameHit=rp!==null&&rp>=0&&(rp===r.entry||r.spans.some(([a,b])=>rp>=a&&rp<b));
      if(back>0&&!sameHit) continue;
      callers.push({ph:st.ph,mn:st.mn,kind:(sameHit?(rp===homeOf(LL)&&homeOf(LL)!==null?"固定区唯一落点→本副本":"同窗→本副本"):"跨窗→运行时定")+(back?"（目标比登记入口早 "+back+" 字节）":""),own:ownName(st.ph)}); }
    if(callers.length) break; }
  const sp=[]; for(const [lo,hi] of r.spans) sp.push(...sitesIn(lo,hi));
  let pp=Math.max(0,r.entry-24),last=null; while(pp<r.entry){ const d0=SS.dec(pp); if(!(d0.len>0)){pp++;continue;} last={ph:pp,d:d0}; pp+=d0.len; }
  const fall=last?((/rts|jmp|brk|rti/.test(last.d.mn||"")?"否("+last.d.mn+")":"可能直落")+"（前一条 "+hex5(last.ph)+" "+last.d.text+"）"):"?";
  T5.push({nm,entry:hex5(r.entry),log:hex4(L),spans:r.spans.map((xx)=>hex5(xx[0])+"-"+hex5(xx[1])).join("/"),
    callers:dedupeCallers(callers),sites:sp,fall}); }
function dedupeCallers(list){ const seen=new Set(), out=[];
  for(const c of list){ const k=c.ph+"|"+c.kind; if(seen.has(k)) continue; seen.add(k); out.push(c); } return out; }
/* ── [T9] 跳表数据（提到模块层：动态层 farreach.js 要拿它逐项核对派发落点）── */
let T9LEN=0; while(T9LEN<0x80){ const a=0x180a4+2*T9LEN, lo=P[a], hi=P[a+1], t=lo|(hi<<8);
  if(t<0x8000||t>0x9fff) break; const ph=0x18000+(t-0x8000); if(!SS.routineAt(ph)||!P[ph]) break; T9LEN++; }
const T9ITEMS=[], T9ROWS=[], T9TG={}, T9TGT=new Map();
for(let k=0;k<T9LEN;k++){ const a=0x180a4+2*k, t=P[a]|(P[a+1]<<8), ph=0x18000+(t-0x8000);
  const r=SS.routineAt(ph), ent=r.entry===ph, d=SS.dec(ph); T9TG[r.name]=(T9TG[r.name]||0)+1;
  T9ITEMS.push({k,log:hex4(t),ph,entry:ent,routine:r.name,off:ent?0:ph-r.entry,first:d.text,
    span:r.spans.map((xx)=>hex5(xx[0])+"-"+hex5(xx[1])).join("/")});
  if(!T9TGT.has(ph)) T9TGT.set(ph,[]); T9TGT.get(ph).push(k);
  T9ROWS.push("k"+String(k).padStart(2)+"（idx="+k+"）→ log$"+t.toString(16)+" "+hex5(ph)+(ent?"":"（体内落点，距入口 +"+(ph-r.entry)+"）")+" @"+r.name); }
/* ── [T10] 族 C 到达条件的静态面（P5b27）── */
const RING9={entry:0x18020,lap1:0x18026,gate1:0x18028,fc83a:0x1802a,dec36:0x1802d,gate36:0x1802f,
  leg61:0x18031,tramp:0x18037,js8739:0x1803a,js82f5:0x1803d,lap2:0x18051,gate2:0x18053,fc83b:0x18055,
  r61:0x18061,sta43:0x1807e,rts61:0x18080,trampIn:0x18081,lda43:0x18084,bpl43:0x18086,and7f:0x18088,
  cmp7f:0x1808a,beq7f:0x1808c,asl:0x1808e,tbl:0x18090,tbl2:0x18095,jmpi:0x180a0,rtsTramp:0x180a3,fc83:0x1FC83};
const BRANCH=new Set(["bpl","bmi","beq","bne","bcc","bcs","bvs","bvc","jsr","jmp"]);
const T10BR=[]; { let pp=0x18020; while(pp<0x180a4){ const d=SS.dec(pp); if(!(d.len>0)) break;
  if(BRANCH.has(d.mn)){ let tgtPh=null;
    const mt=/ph\$([0-9a-f]{1,5})/.exec(d.text||"");   /* 反汇编文本里的分支目标已是 phys */
    if(mt) tgtPh=parseInt(mt[1],16);
    else if(typeof d.rel==="number"){ tgtPh=pp+d.len+d.rel; }
    else if(typeof d.abs==="number"&&d.abs>=0x8000&&d.abs<=0x9fff){ tgtPh=0x18000+(d.abs-0x8000); }
    T10BR.push({ph:hex5(pp),mn:d.mn,txt:d.text,tgtPh:tgtPh===null?null:hex5(tgtPh),
      tgtLog:tgtPh===null?null:hex4(0x8000+(tgtPh&0x1fff)),tgtOwn:tgtPh===null?null:ownName(tgtPh)}); }
  pp+=d.len; } }
const T10CALL=[]; for(const lt of [0x8020,0x8061,0x8081,0x86DF,0x8739,0x82F5,0xFC83]){
  const sites=absSites(lt).map((st)=>{ const rp=resolveSameWindow(st.ph,lt); const hh=homeOf(lt);
    const cls=rp!==null?("同窗→"+hex5(rp)+"@"+ownName(rp)):(hh!==null?("固定区唯一落点→"+hex5(hh)+"@"+ownName(hh)):"跨窗→运行时映射定");
    return {ph:hex5(st.ph),log:hex4(logOf(st.ph)),mn:st.mn,win:"$"+winOf(st.ph).toString(16),cls,own:ownName(st.ph)}; });
  T10CALL.push({tgt:hex4(lt),tgtPh:hex5(0x18000+(lt-0x8000)),tgtOwn:ownName(0x18000+(lt-0x8000)),n:sites.length,sites}); }
const T10W36=census(0x0036,8).filter((x)=>x.kind==="W");
const T10W3C=census(0x003c,8).filter((x)=>x.kind==="W");
/* 打印与取证事实分离：本模块既是报告生成器，也是动态层（fardisp.js）的静态事实来源。
 * 不包一层就会在 require() 时把整份报告喷到 stdout（污染采集器日志），且拿不到任何导出。 */
function report(){
/* ── 打印 ─────────────────────────────────────────────────────────────────── */
console.log("# P5b26 第二套派发家族 静态层（与磁带无关；零规则落地）");
console.log("\n## [T1] far 跳表 phys$1884D 原始字节两两解析：表长="+TLEN+" 项（idx＝$0424，字节偏移＝2×$0424）");
console.log("  表长判据＝从 idx0 起的极大前缀，每项目标 ∈[$8000,$9FFF] 且落点在已证 spans 的指令边界；"
  +"表尾 phys$"+(FTAB+TLEN*2).toString(16)+" = "+hex5(FTAB+TLEN*2)+" 归属 "+ownName(FTAB+TLEN*2)
  +"（其入口 "+hex5(SS.routineAt(FTAB+TLEN*2).entry)+"）＝恰是 idx0 的目标，不是第 28 项");
for(const r of tableRows) console.log("  idx"+String(r.idx).padStart(2)+" raw["+r.raw+"] → log"+r.log+" "+hex5(r.ph)+(r.entry?"":(r.bareRts?"（**体内裸 RTS 入口**＝空动作项）":"（非例程入口，落点在体内 op="+P[r.ph].toString(16)+"）"))+"  @"+r.routine+"   首指令:"+r.first
  +"  span="+r.span);
{ const nxt=[]; for(let i=TLEN;i<TLEN+8;i++){ const lo=P[FTAB+i*2],hi=P[FTAB+i*2+1],t=lo|(hi<<8);
    nxt.push("idx"+i+"="+hex4(t)+(t<0x8000||t>0x9FFF?"(出界)":"(在界但前缀已断)")); }
  console.log("  表尾之后 8 项原始解析（证明「再长就不成立」）："+nxt.join(" ")); }
console.log("  索引侧上限核对：asl a ⇒ X＝(2×$0424)&$FF ⇒ $0424≥28 会读到表外、$0424≥$80 会回绕 ⇒ 动态层必须给出 $0424 实际值域");
console.log("\n## [T2] 谁进入 far_dispatch（log $8825 / 边界 $8849）");
for(const r of t2rows) console.log("  目标"+r.tgt+"  "+r.mn+" @"+hex5(r.ph)+" log"+r.log+" ["+r.own+"] 站点所在窗="+r.cls
  +(r.same?"  ⇒ 同窗，物理落点唯一 = "+r.res:"  ⇒ 跨窗，落点取决于运行时映射，交动态层"));
if(!t2rows.some((r)=>r.tgt==="$8849")) console.log("  目标$8849：**全 PRG 无 JSR/JMP 静态调用点** ⇒ 该边界只能由两条路到达："
  +"①$882F 的 bne（$34&7≠0 时跳过派发）②far 目标例程末尾 RTS 弹回假返回址（压 #$88/#$48 ⇒ $8848，RTS 自带 +1 ⇒ $8849）");
console.log("\n## [T3] 家族成员及其同窗一层被调例程的写站普查（$43..$52／$030F..$031C／$03E5..$03EF）");
let n3=0,n3w=0,n3sc=0; const aliasSites=[]; for(const f of T3){ n3+=f.sites.filter((x)=>x.kind==="array").length; n3sc+=f.sites.filter((x)=>x.kind==="scalar").length;
  for(const s of f.sites) if(s.kind==="array"&&s.shift!==0) aliasSites.push({root:f.name,via:null,...s});
  for(const s of f.sub){ n3w+=s.sites.length; for(const x of s.sites) if(x.kind==="array"&&x.shift!==0) aliasSites.push({root:f.name,via:s.via,tgt:s.tgt,...x}); } }
console.log("  家族根="+T3.length+" 个（表目标＋序言/尾声）；根内**数组**写站="+n3+" 条＋标量写站 "+n3sc+" 条，同窗一层再贡献 "+n3w+" 条（明细见下，别名寻址的集中在 [T8]）");
for(const f of T3){ console.log("  · "+f.name+" 入口 "+f.entry+"  本例程写站="+f.sites.length
    +"  同窗被调="+f.callees.filter((c)=>c.same&&c.ok).length+"  跨窗被调(不跟进)="+f.callees.filter((c)=>!c.same).length);
  for(const s of f.sites) console.log("      "+hex5(s.ph)+" "+s.txt+"  基址$"+s.base.toString(16)+(s.idx?","+s.idx:"")
    +"  ["+s.kind+(s.canon?" 规范="+s.canon:"")+" "+s.aliasNote+"]");
  for(const s of f.sub) { console.log("      ↳经 "+s.via+" 到 "+s.tgt+"："+s.sites.map((x)=>hex5(x.ph)+" "+x.txt).join(" ; ")); } }
console.log("\n## [T4] $03e7 全 ROM 普查（W=写 r=读，含 $03e5..$03ef 邻字节）");
const c7=census(0x03e5,8); for(const c of c7) console.log("  "+c.kind+" "+hex5(c.ph)+" "+c.txt+(c.idx?"  索引,"+c.idx:"")+"  @"+c.own);
console.log("  合计 "+c7.length+" 条（W="+c7.filter((c)=>c.kind==="W").length+" r="+c7.filter((c)=>c.kind==="r").length+" ?="+c7.filter((c)=>c.kind==="?").length+"）");
console.log("  对照：$0316 同法普查 = "+census(0x0316,8).length+" 条");
console.log("\n## [T5] bank4 tick 链（P5b25 遗留写站 ph$102b1 所在的这条）");
for(const c of T5){ if(c.miss){console.log("  · "+c.nm+" 未登记");continue;}
  console.log("  · "+c.nm+" 入口 "+c.entry+" log"+c.log+" spans="+c.spans+"  直落="+c.fall);
  console.log("      静态进入者："+(c.callers.length?c.callers.map((x)=>hex5(x.ph)+" "+x.mn+"["+x.kind+"]@"+x.own).join(" ; "):"(无)"));
  for(const s of c.sites) console.log("      写站 "+hex5(s.ph)+" "+s.txt+"  ["+s.arr+"]"); }
console.log("\n## [T8] 非规范基址写站（预测，不预设结论）：若「索引＝槽号＋(规范基址−实际基址)」成立，落点就是扫描环正在用的同一批槽数组；动态层每条写事件都要检验");
for(const a of aliasSites) console.log("  "+hex5(a.ph)+" "+a.txt+"  最近规范="+(a.canon||"?")+" 偏移"+a.shift+"  属主="+(a.via?a.tgt+"（经 "+a.via+"）":a.root));
console.log("  合计 "+aliasSites.length+" 条。与 P5b14『$45,x 是另一张表』的说法正面冲突 ⇒ 本批动态层给判据，静态层不裁决");
console.log("\n## [T6] 主循环里的兄弟调用（far_dispatch 与 bank4 tick 链是否同一层）");
{ const r=SS.routineByName.get("main_frame_loop_ed88"); const cl=calleesIn(r.spans[0][0],r.spans[0][1]);
  console.log("  main_frame_loop_ed88 "+hex5(r.entry)+" spans="+r.spans.map((s)=>hex5(s[0])+"-"+hex5(s[1])).join("/")+" 内 JSR/JMP 共 "+cl.length+" 条：");
  cl.forEach((c,i)=>console.log("    "+String(i).padStart(2)+" "+hex5(c.ph)+" "+c.mn+" "+c.log+"  "+(c.same?("同窗→"+c.to+"@"+c.toName):"跨窗→"+c.toName))); }
console.log("\n## [T9] bank6 的 log$8020 槽环＋log$8081 远向量跳板（动态层里扫描环解释不了的写站，其 c 链都停在 ph$180a0@far_vector_trampoline_8081）");
{ const LO=0x18020,HI=0x180a4; let p=LO; const rows=[]; while(p<HI){ const d=SS.dec(p); if(!(d.len>0)) break; rows.push(hex5(p)+" log$"+(0x8000+(p&0x1fff)).toString(16)+" "+d.text); p+=d.len; }
  console.log("  log$8020-log$80a3 全文 "+rows.length+" 条（与 bank2 的 log$8020 段**内容完全不同**⇒ 同 log 址不同例程，只能按 phys 归属）：");
  for(const x of rows) console.log("    "+x);
  console.log("  环 1＝log$8024..log$8046：$3b=0,1 两圈，门＝$3C,X bit7 置位；体内 $36,X bit7 置位→jsr $8061（改写 $43,X 的状态映射），否则 jsr $8081（远向量跳板）；随后固定 jsr $8739/jsr $82F5");
  console.log("  环 2＝log$804f..log$805e：$3b=4,5,6 三圈，门＝$3C,X bit7 置位，只做 jsr $FC83 不做派发；槽 2、3 两个环都不碰（那是 bank4 的 main_slot_scan_a1d3）");
  console.log("  跳板 log$8081：先 jsr $86DF，再 lda $43,X；bit7=0 直接 rts ⇒ **只有 $43,X 为负才派发**；and #$7f 后为 0 或 #$7f 也 rts；asl a（×2）→ 表 log$80A4；压 #$80/#$A2 造假返回址 $A280 后 jmpi ($29)");
  console.log("  与 bank2 的 log$80AD 同形（同为 lda $43,X→asl a→双字节表→jmpi），但表在 log$80A4 且只收负值；⇒ 同一个选择子 $43,X 有两张互不相干的向量表，取决于当时映射的是哪个 bank"); }
{ console.log("  跳表 log$80A4 表长="+T9LEN+" 项（极大前缀：每项 2 字节、目标 ∈[$8000,$9FFF] 且落点已归属；超出即落进数据/代码）⇒ 选择子 $43,X&$7f ≥ "+T9LEN+" 会读到表外，动态层须给出值域");
  for(const x of T9ROWS) console.log("    "+x);
  console.log("  目标去重="+JSON.stringify(T9TG)); }const NL10=String.fromCharCode(10);
console.log(NL10+"## [T10] 族 C 到达条件的静态面（分支落点表＋跨窗调用点普查＋门字段写站普查）");
{ console.log("  环 1／环 2／$8061 改写腿／log$8081 跳板 的全部转移指令（目标一律解析到 phys）：");
  for(const b of T10BR) console.log("    "+b.ph+" "+b.txt+"  → "+(b.tgtPh||"(间接/寄存器目标)")+(b.tgtLog?("  log"+b.tgtLog.slice(1)):"")+"  @"+(b.tgtOwn||""));
  console.log("  判读：环 1 圈首 lda $3C,X / bpl log$8040＝槽扫描门；lda $36,X / bpl log$8037＝改写腿 vs 跳板分流（**bpl 落跳板**，bit7=1 才落改写腿）；跳板 lda $43,X / bpl log$80a3＝bit7=0 直接 rts（**只有负值才派发**）、cmp #$7f / beq log$80a3＝第二个 rts 出口。"); }
{ console.log("  谁能到达这些逻辑目标（全 ROM 扫 jsr/jmp 立即数；**同窗才静态可判**，跨窗落点取决于运行时映射）：");
  for(const g of T10CALL){ console.log("    目标 "+g.tgt+"（bank6 副本＝"+g.tgtPh+"@"+g.tgtOwn+"）静态站点数="+g.n);
    for(const st of g.sites) console.log("      "+st.ph+" "+st.mn+"  log"+st.log.slice(1)+"  "+st.win+" 窗  "+st.cls+"  @"+st.own); }
  console.log("  判读：站点在 $8000/$A000 数据窗之外（尤其固定窗 $C000+，如主循环 ph$1edc3 jsr $8020）时静态**不能**判窗；⇒ 「主循环那句 jsr 落进 bank6」必须由动态层的环入口第 0 层 caller 直接给出，不能靠排除法（P5b26 §4.4 当时只能反证）。"); }
{ const line=(c)=>"      "+hex5(c.ph)+" "+c.txt+(c.idx?("  索引,"+c.idx):"")+"  @"+c.own;
  console.log("  门字段写站普查（全 ROM）：bit7 决定改写腿/跳板分流与槽扫描，所以「谁置/清 bit7」与「谁写值使 bit7 翻转（含 inc/dec 进位翻位）」都是候选；静态只给站点清单，判定留给动态层。");
  console.log("    $0036..$003D 写站="+T10W36.length+" 条"); for(const c of T10W36) console.log(line(c));
  console.log("    $003C..$0043 写站="+T10W3C.length+" 条（$40..$43 与选择子数组相邻，槽域必须按实际落点判）");
  for(const c of T10W3C) console.log(line(c)); }
console.log("\n## [T7] main_slot_scan_a1d3 的循环体（第二套槽环？）");
{ const r=SS.routineByName.get("main_slot_scan_a1d3"); const lo=r.spans[0][0],hi=r.spans[0][1];
  let p=lo; const rows=[]; while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) break; rows.push(hex5(p)+" "+d.text); p+=d.len; }
  console.log("  span "+hex5(lo)+"-"+hex5(hi)+" 共 "+rows.length+" 条指令（全文，供人工核对循环边界与门字段）：");
  for(const x of rows) console.log("    "+x); }
}
module.exports={tableRows,TLEN,FTAB,FENTRY,FBOUND,t2rows,T3,T5,hex5,hex4,winOf,logOf,homeOf,resolveSameWindow,watchHit,sitesIn,calleesIn,CANONS,CANON,T9LEN,T9ITEMS,T9ROWS,T9TG,T9TGT,RING9,T10BR,T10CALL,T10W36,T10W3C};
if(require.main===module) report();
