"use strict";
/* P5b25 参数生命周期**静态层**（纯取证，零规则落地；不命名 R-MOVE-2、不连 Game::tick()）。
 * 问：P5b24 §3 顺带登记的「关闭窗口的那条腿同时清零运动距离参数 $0316,x」——它在静态上到底是什么结构？
 * 把三件事摊成可核对的表：
 *   ① 谁能写 $0316..$031C（按**写指令自身的寻址模式**定数组归属，不按地址区间猜）；
 *   ② 每一条写站落在所在例程的**哪条腿**上（入口直落腿＝init／位门落空后进的尾段＝tail／
 *      还需要第三条判定才走到的＝other，例：$55,x 倒计数到期腿）；
 *   ③ 写进去的值从哪里来（立即数／自操作 lsr／表／变量），即参数生命周期表里「装载/保持/衰减/清零」的**资格**。
 * 与 P5b13 的 paramlife_static 的分工：那份表回答「静态上有多少写站、值从哪来」，
 * 本层新增的是**腿归属**与**与 $4A 掩码写手的同腿关系**——P5b24 只登记了接点存在，没给出结构。
 * 完整性两问分开答：带内执行过的写手（动态层给）与静态上存在但带内没执行的写手（本层给），
 * 两个数不相等是常态，不要拿前者当后者。*/
const SS=require("./selector_static.js");
const CL=require("./bit4a_clear_static.js");
const MASK=~0x1FFF&0xffffff;
const winOf=(ph)=>(((ph>>13)&1)?0xA000:0x8000);
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const LOGENTRY=(ph)=>winOf(ph)+(ph&0x1FFF);
const D316=0x0316, NSLOT=7;
const P=SS.P;
const STORE_MN={sta:1,stx:1,sty:1,asl:1,lsr:1,rol:1,ror:1,inc:1,dec:1};
const alignedOf=(r)=>{ const set=new Set(); for(const [lo,hi] of r.spans){ let p=lo;
  while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) break; set.add(p); p+=d.len; } } return set; };
const ALIGNED=new Set();
for(const r of SS.routines) for(const p of alignedOf(r)) ALIGNED.add(p);
/* ── ① 写站普查：已证 spans 内、对齐指令边界、基址能落到 $0316..$031C ─────────────── */
function siteAt(ph){ const d=SS.dec(ph); if(!(d.len>0)||!STORE_MN[d.mn]) return null;
  if(!(d.md==="a"||d.md==="A"||d.md==="B")||!Number.isInteger(d.abs)) return null;
  if(d.md==="a"){ if(d.abs<D316||d.abs>D316+NSLOT-1) return null;
    return {ph,mn:d.mn.toUpperCase(),md:d.md,base:d.abs,idx:"",slot:d.abs-D316,txt:d.text}; }
  if(d.md==="A"){ if(d.abs!==D316) return null;      // $0316,X：X=槽号
    return {ph,mn:d.mn.toUpperCase(),md:d.md,base:d.abs,idx:"X",slot:null,txt:d.text}; }
  if(d.md==="B"){ if(d.abs!==D316) return null;   // $0316,Y：Y=槽号（与 X 形同一族，槽号由 Y 给）
    return {ph,mn:d.mn.toUpperCase(),md:d.md,base:d.abs,idx:"Y",slot:null,txt:d.text}; }
  return null; }
function rawScanSites(){ /* 形态级全 ROM 扫描（不分对齐、不看归属），用来抓「静态存在但归属不到例程」的写站 */
  const out=[]; for(let i=0;i+2<P.length;i++){ const op=P[i];
    if(op===0x9d&&P[i+1]===0x16&&P[i+2]===0x03) out.push({ph:i,form:"sta $0316,X"});
    else if(op===0x5e&&P[i+1]===0x16&&P[i+2]===0x03) out.push({ph:i,form:"lsr $0316,X"});
    else if(op===0xde&&P[i+1]===0x16&&P[i+2]===0x03) out.push({ph:i,form:"dec $0316,X"});
    else if(op===0xfe&&P[i+1]===0x16&&P[i+2]===0x03) out.push({ph:i,form:"inc $0316,X"});
    else if(op===0x9e&&P[i+1]===0x16&&P[i+2]===0x03) out.push({ph:i,form:"stx $0316,X"});
    else if(op===0x9c&&P[i+1]===0x16&&P[i+2]===0x03) out.push({ph:i,form:"sty $0316,X"});
    else if(op===0x99&&P[i+1]===0x16&&P[i+2]===0x03) out.push({ph:i,form:"sta $0316,Y"}); }
  /* 形态表勘误（本批踩到）：abs,Y 的存储是 **0x99**，0xB9 是 **LDA abs,Y**。
   * 首版写成 0xb9，把运动内核入口第二条 `lda $0316,Y`（读距离参数）当成写站抓了进来——
   * 读距离参数的指令恰恰是 R-MOVE-1 的输入侧，混淆读/写会让整张表失去意义。*/
  return out; }
/* 静态**不可判定**形态：sta (zp),Y 这类目标由指针决定的写指令。
 * 已证 spans 内的每一条都要在册（本批实测只有 bank7 的 RAM 填充页 page4_fill_shift 用到），
 * 它解释了「静态 59 条 $0316,X 形态」与「P5b8 动态 19 站」之间的一条差集，
 * 也说明静态普查本身不可能穷尽——完备性最终只能由动态层的 bus.write 全采集给。*/
function indirectSites(){ const out=[];
  for(const r of SS.routines){ let p0=null; for(const [lo,hi] of r.spans){ let p=lo;
    while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) break;
      if(d.op===0x91&&r.spans.some(([a,b])=>p>=a&&p<b)&&!(out.some((o)=>o.ph===p)))
        out.push({ph:p,routine:r.name,txt:d.text});
      p+=d.len; } } }
  return out; }
/* ── ② 腿归属：位门（lda $43,X / bmi 尾段）与三条腿的判定 ───────────────────────── */
function gateOf(r){ const al=alignedOf(r);
  for(const [lo,hi] of r.spans){ if(!(r.entry>=lo&&r.entry<hi)) continue; let p=r.entry;
    while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) return null;
      if(d.mn==="lda"&&d.md==="X"&&d.zp===0x43){ const n=SS.dec(p+d.len);
        if(n.mn==="bmi") return {read:p,gate:p+d.len,skip:n.target,mn:n.mn};
        if(n.mn==="bpl") return {read:p,gate:p+d.len,skip:null,bpl:n.target,mn:n.mn}; }
      if(d.op===0x60) return null; p+=d.len; } }
  return null; }
const straightReaches=(r,from,to)=>{ for(const [lo,hi] of r.spans){ if(!(from>=lo&&from<hi)) continue;
    let p=from; while(p<hi){ if(p===to) return true; const d=SS.dec(p); if(!(d.len>0)) return false;
      if(d.op===0x60||d.op===0x4c) return false; p+=d.len; } } return false; };
function legOf(r,g,ph){ if(!g) return {leg:"nogate",why:"本例程没有 lda $43,X／bmi 位门"};
  if(g.skip==null) return {leg:"other",why:"本例程位门是 bpl 形（落空腿语义相反），单列为 other 不混进 bmi 族"};
  if(straightReaches(r,r.entry,ph)&&ph<g.skip) return {leg:"init",why:"入口直落且在 bmi 目标之前"};
  if(straightReaches(r,g.skip,ph)) return {leg:"tail",why:"位门落空后进的尾段（bmi 命中腿）"};
  return {leg:"other",why:"入口直落走不到、尾段直走也走不到＝还要第三条判定（倒计数/表/外层循环）"}; }
/* ── ③ 值来源：从入口直走到写站，跟踪最后一次给 A 赋值的指令 ─────────────────────── */
const len1=(d)=>d.len===1;
const OPACC=new Set(["lsr","asl","ror","rol","dec","inc"]);
const A_DEFS=new Set(["lda","ldx","ldy","tax","txa","tay","tya","pla","adc","sbc","and","ora","eor","asl","lsr","rol","ror","dec","inc"]);
function valSrc(r,site){ if(site.mn!=="STA") return {kind:"SELF_OP",expr:site.txt,
    pred:site.mn==="LSR"?"pre>>1":(site.mn==="DEC"?"pre-1":(site.mn==="INC"?"pre+1":"rmw"))};
  const aSeq=[];
  for(const [lo,hi] of r.spans){ if(!(r.entry>=lo&&r.entry<hi)) continue; let p=r.entry;
    while(p<hi&&p<=site.ph){ const d=SS.dec(p); if(!(d.len>0)){p++;break;}
      if(A_DEFS.has(d.mn)) aSeq.push(d); if(p===site.ph) break; p+=d.len; } }
  const d=aSeq[aSeq.length-1]||null;
  if(!d) return {kind:"UNKNOWN",expr:"?",pred:"?"};
  if(d.mn==="lda"&&d.md==="i") return {kind:"CONST",val:d.imm,expr:"#$"+d.imm.toString(16),
    pred:"imm=0x"+d.imm.toString(16)+(d.imm===0?"（清零）":"")};
  if(d.mn==="lda"&&d.md==="A") return {kind:"TABLE_X",expr:d.text,base:d.abs,
    pred:(d.abs===0x0316?"self":"rom[abs+X]")};
  if(d.mn==="lda"&&d.md==="B") return {kind:"TABLE_Y",expr:d.text,base:d.abs,pred:"rom[abs+Y]"};
  if(d.mn==="lda") return {kind:"VAR",expr:d.text,pred:"mem"};
  if(d.mn==="txa") return {kind:"FROM_X",expr:"X",pred:"X"};
  if(d.mn==="tya") return {kind:"FROM_Y",expr:"Y",pred:"Y"};
  if(len1(d)&&OPACC.has(d.mn)){          /* 累加器自操作：本核 SPEC 把 1 字节形态记成 c/m 两种字母，
                                           只看 len===1 才稳（md==="a" 在本核是**绝对寻址**，见 selector_static 头注）*/
    const prev=aSeq.length>1?aSeq[aSeq.length-2]:null;
    if(prev&&prev.mn==="lda"&&prev.md==="A"&&prev.abs===D316)
      return {kind:"SELF_OP",expr:prev.text+" ; "+d.mn+" a",pred:d.mn==="lsr"?"pre>>1":(d.mn==="asl"?"pre<<1":"acc:"+d.mn)};
    return {kind:"ACC_OP",expr:d.text,pred:"acc"}; }
  return {kind:"OTHER",expr:d.text,pred:"?"}; }
/* ── 例程是否调用运动内核（体内 JSR $9E38，或跳到含该调用的尾巴）────────────────── */
function kCallOf(r){ const K=SS.MOTION_KERNEL; const out=[];
  for(const [lo,hi] of r.spans){ let p=lo;
    while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) break;
      if(d.op===0x20&&d.abs===K) out.push({ph:p,kind:"jsr"});
      else if(d.op===0x4c&&SS.motionTailOf) { const t=SS.motionTailOf(p); if(t) out.push({ph:p,kind:"tailjmp",via:t}); }
      p+=d.len; } }
  return out; }
const i2s=(i)=>String(i).padStart(3,"0");
const idxOfEntry=(logEntry)=>{ const a=[]; for(let i=0;i<128;i++) if(SS.handlerEntry(i)===logEntry) a.push(i); return a; };
/* 例程入口有没有**外部** JSR/JMP 入边。只被向量表跳入＝该 handler 自有；
 * 被别人 JSR/JMP 跳进来＝共用尾段——它的执行由 P5b9 的 handler 路由模型（M 集合）决定，
 * 不归「init 腿预测」通道管。目标一律按**调用者自身窗口**解析（P5b23 勘误②：
 * 按目标窗口解析会给静态图造出幻影入边）。
 * 这条判据原先只写在分析器里，且写成了一个绕圈表达式（SHARED 以例程名为键，
 * 取值时却拿 routine 对象去索引，恒为 undefined）——本批下沉到静态层并预置成站字段。*/
function externalCallers(r){ const ent=r.entry, wl=winOf(ent);
  const log=wl+(ent&0x1FFF); const own=r.spans; const out=[];
  for(let ph=0;ph+2<SS.P.length;ph++){ const op=SS.P[ph];
    if(op!==0x20&&op!==0x4c) continue;
    const tgt=SS.P[ph+1]|(SS.P[ph+2]<<8);
    const w=winOf(ph), off=tgt-w; if(off<0||off>0x1FFF) continue;
    const tph=(ph&~0x1FFF)|off; if(tph!==ent) continue;
    if(own.some(([a,b])=>ph>=a&&ph<b)) continue;
    out.push({ph,mn:op===0x20?"jsr":"jmp",via:((SS.routineAt(ph)||{}).name)||null}); }
  return out; }
const CALLERS=new Map();
function callersOf(nm){ if(!nm) return null; const r=SS.routineByName.get(nm); if(!r) return null;
  if(!CALLERS.has(nm)) CALLERS.set(nm,externalCallers(r)); return CALLERS.get(nm); }
/* 站字段 shared＝所在例程有外部入边（共用尾段）。动态层「站内实测」与静态层
 * 「自有 init 腿预测」两条通道能对账，靠的就是这个字段，不能留到分析器里现算。*/
function isShared(nm){ const c=callersOf(nm); return !!c&&c.length>0; }
/* ── 写站的**预测子类**（本批的关键结构，比「腿」再细一层）───────────────────────
 * 腿归属只回答「入口直落走得到吗、位门落空腿走得到吗」，没回答「这句写到底受不受位门管」。
 * 实测把这条差别逼了出来：slot_decay_tail_81ca 的 sta $0316,X(ph$081ce) 写在
 * 位门读点 lda $43,X(ph$081d1) **之前**，于是它在两条腿上都执行——带内路由现场 721 次
 * （b7=0 只有 75 次）对实测写 721 次，若按「init 腿＝只在 b7=0 时执行」预测会少算 646 次。
 * 因此按写点相对位门的位置分四类，每类一条独立的可证伪预测：
 *   entry＝写在位门读点之前 ⇒ **每次路由进该 handler 都执行**，与 b7 无关；
 *   init＝写在落空腿上（读点之后、bmi 目标之前）⇒ 只在决策前 b7=0 时执行；
 *   tail＝写在 bmi 命中腿上 ⇒ 只在决策前 b7=1 时执行；
 *   other／nogate＝还要第三条件（表门／倒计数）或根本不由扫描环路由 ⇒ 不进预测域，单独记账。*/
/* 两条腿各自的**可达性**（比「腿」更细一层，本批被实测逼出来的）：
 *   腿 A（落空腿／init）＝位门读点 → bmi 不命中 → 从 bmi 之后线性走到例程尾；
 *   腿 B（命中腿／tail）＝从 bmi 目标线性走到例程尾。
 * 写在读点之前＝两条腿都必经（两条腿都从入口起）；写点同时被两条腿走到＝「both」。
 * cs6065 就是被这条差别逼出来的：lsr $0316,X(ph$09959) 静态上被 bmi 目标 ph$09948
 * 之后的倒计时段和落空腿的直落段**共同**到达，只按「tail 腿」预测会少算 b7=0 那 4 次。
 * 线性可达是对控制流的保守近似（跨分支的绕行不追），近似对不对由动态计数恒等裁决：
 * 少算＝漏预测，多算＝还有第三条件（表门／倒计数），两种失配都是可陈述的证据。*/
function legFlags(r,g,ph){ if(!g) return {onInit:false,onTail:false};
  if(ph<g.read) return {onInit:true,onTail:true};
  const onInit=straightReaches(r,g.gate+2,ph);
  const onTail=straightReaches(r,g.skip,ph);
  return {onInit,onTail}; }
function predMode(s){ const r=SS.routineByName.get(s.routine); if(!r) return "unknown";
  const g=gateOf(r); if(!g) return "nogate"; const f=legFlags(r,g,s.ph);
  if(f.onInit&&f.onTail) return "both"; if(f.onInit) return "init";
  if(f.onTail) return "tail"; return "other"; }
const RMWMN=/^(LSR|ASL|ROL|ROR|INC|DEC)$/;
/* ── 组装站点表 ───────────────────────────────────────────────────────────── */
function buildSites(){ const map=new Map();
  for(const r of SS.routines){ const al=alignedOf(r);
    for(const [lo,hi] of r.spans){ let p=lo;
      while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) break;
        if(al.has(p)&&!map.has(p)){ const s=siteAt(p);
          if(s){ const rr=SS.routineAt(p)||r; const g=gateOf(rr); const lg=legOf(rr,g,p);
            map.set(p,{...s,routine:rr.name,entry:rr.entry,hidx:idxOfEntry(LOGENTRY(rr.entry)),
              gate:g?hex5(g.gate):null,skip:g?hex5(g.skip):null,...lg,shared:isShared(rr.name),
              rmw:RMWMN.test(s.mn),src:valSrc(rr,{...s,mn:s.mn})}); } }
        p+=d.len; } } }
  return [...map.values()].sort((a,b)=>a.ph-b.ph); }
const SITES=buildSites();
for(const s of SITES){ const r=SS.routineByName.get(s.routine); const f=legFlags(r,gateOf(r),s.ph);
  s.onInit=f.onInit; s.onTail=f.onTail; s.mode=predMode(s); }
/* ── 与 $4A 掩码写手的同腿关系（P5b24 接点表的结构化版本）──────────────────────── */
const A4SITES=CL.SITES.filter((s)=>s.off===0&&s.idx==="X");
function coLeg(nm){ const r=SS.routineByName.get(nm); if(!r) return null; const g=gateOf(r);
  const mine=SITES.filter((s)=>s.routine===nm).map((s)=>({ph:s.ph,mn:s.mn,txt:s.txt,leg:s.leg,
    src:s.src.kind+(s.src.kind==="CONST"?":0x"+s.src.val.toString(16):""),pred:s.src.pred}));
  const w4a=A4SITES.filter((s)=>s.routine===nm).map((s)=>{ const lg=legOf(r,g,s.ph);
    return {ph:s.ph,txt:s.txt,mn:s.mn,val:s.val,leg:lg.leg}; });
  return {gate:g?{read:hex5(g.read),gate:hex5(g.gate),skip:hex5(g.skip)}:null,d316:mine,w4a,
    K:kCallOf(r).map((k)=>hex5(k.ph)+":"+k.kind)}; }
/* ── P5b8 已发表写站表（用来核对静态层与本批口径是否同一条）───────────────────── */
const P5B8=[["ph$081ce","slot_decay_tail_81ca",724],["ph$08204","slot_restart_tail_81f2",69],
 ["ph$08c94","slot_stream_arm_8c86",13],["ph$08674","anim6_timer_866b",12],
 ["ph$0826e","slot_timer_preset_825c",10],["ph$1fd7b","page4_fill_shift",7],
 ["ph$08774","state26_gate_876b",7],["ph$08749","anim9_hold_8740",6],
 ["ph$08d9d","state15_init_8d91",5],["ph$087ce","pose7scale_a_87bf",4],
 ["ph$08e5a","knockback_state19_8e4c",4],["ph$086e0","anim8_timer_86d7",3],
 ["ph$08726","anim8_relay18_871d",3],["ph$08703","anim7_relay18_86fa",3],
 ["ph$086bb","anim7_timer_86b2",3],["ph$08812","pose7scale_b_8803",3],
 ["ph$083b9","slot_init_tail_b_83ad",1],["ph$083db","slot_init_tail_b_83ad",1],
 ["ph$09250","state06_watch_9247",1]];
function report(){ const L=(s="")=>console.log(s);
  L("== P5b25 参数生命周期静态层：$0316,x 写站 × 腿归属 ==");
  L("[A] 已证 spans 内 $0316..$031C 写站="+SITES.length+" 条（形态全 ROM 扫描="+rawScanSites().length+" 条）");
  const raw=rawScanSites(); const byPh=new Map(SITES.map((s)=>[s.ph,s]));
  const orphan=raw.filter((x)=>!ALIGNED.has(x.ph)||!SS.routineAt(x.ph));
  L("    归属不到已证例程的形态命中="+orphan.length+
    (orphan.length?" 明细(top12)="+orphan.slice(0,12).map((o)=>hex5(o.ph)+"/"+o.form).join(" "):""));
  const ind=indirectSites();
  L("    已证 spans 内静态不可判定的间接写站="+ind.length+" 条："
    +ind.map((o)=>hex5(o.ph)+"@"+o.routine+"（"+o.txt+"）").join(" "));
  const misform=raw.filter((x)=>ALIGNED.has(x.ph)&&SS.routineAt(x.ph)&&!byPh.has(x.ph));
  L("    已对齐有归属却没进表的形态="+misform.length+
    (misform.length?" 明细="+misform.map((o)=>hex5(o.ph)+"/"+o.form).join(" "):"（必须 0）"));
  const legs={}; for(const s of SITES) legs[s.leg]=(legs[s.leg]||0)+1;
  L("    腿分布="+JSON.stringify(legs));
  const modes={}; for(const s of SITES) modes[s.mode]=(modes[s.mode]||0)+1;
  L("    预测子类分布（both＝每次路由都写／init＝只在决策前 b7=0 时写／tail＝只在 b7=1 时写／"
    +"other·nogate＝预测域外）="+JSON.stringify(modes)+
    "  其中 RMW 形态（一次执行两条总线写）="
    +SITES.filter((s)=>s.rmw).map((s)=>hex5(s.ph)+"/"+s.mn).join(" "));
  L("    预测域外的站（不进计数恒等，单独记账）="
    +SITES.filter((s)=>s.mode!=="both"&&s.mode!=="init"&&s.mode!=="tail")
      .map((s)=>hex5(s.ph)+"/"+s.mode+"@"+s.routine+(s.hidx.length?"":"（无 handler 索引）")).join("  "));
  const kinds={}; for(const s of SITES) kinds[s.src.kind]=(kinds[s.src.kind]||0)+1;
  L("    值来源分布="+JSON.stringify(kinds));
  L("");
  L("[B] P5b24 三个掩码清除站：同一例程内的 $0316 写站与 $4A 掩码写手是否同腿");
  for(const st of CL.CLEAR_STATIONS.filter((s)=>s.shape==="mask")){
    const c=coLeg(st.nm); L("  · "+st.tag+" "+st.nm+" 位门="+JSON.stringify(c.gate));
    L("      $4A 写手="+JSON.stringify(c.w4a));
    L("      $0316 写站="+JSON.stringify(c.d316));
    L("      本例程内的运动内核调用="+JSON.stringify(c.K));
    const same=c.d316.filter((d)=>d.leg==="init").length>0&&c.w4a.some((w)=>w.leg==="init");
    L("      ⇒ init 腿上同时有 $0316 写与 $4A 掩码写="+(same?"是":"否")); }
  L("");
  L("[C] 预防性掩码站所在的衰减/重启尾（P5b24 §9 ivC 提到的 ph$81dd 家族）");
  for(const st of CL.PREVENTIVE){ const c=coLeg(st.nm); if(!c){L("  · "+st.nm+" 未注册例程，跳过");continue;}
    L("  · "+st.nm+" 位门="+JSON.stringify(c.gate)+" $4A="+JSON.stringify(c.w4a)+" $0316="+JSON.stringify(c.d316)+
      " K="+JSON.stringify(c.K)); }
  L("");
  L("[D] 与 P5b8 已发表写站表对拍（19 站／879 写）：");
  let bad=0,indn=0; for(const [ph,nm] of P5B8){ const p=parseInt(ph.slice(3),16); const s=byPh.get(p);
    if(!s){ const isInd=ind.some((o)=>o.ph===p); if(isInd){ indn++;
        L("    ○ "+ph+" 不在 $0316,X 形态表里，但＝间接写站（"+nm+"，sta (zp),Y），静态不可判定属预期"); continue; }
      L("    ✗ "+ph+" 既不在形态表也不在间接表里"); bad++; continue; }
    if(s.routine!==nm){ L("    ✗ "+ph+" 归属不符：静态="+s.routine+" 已发表="+nm); bad++; } }
  L("    19 站对拍：归属不符="+bad+"，间接形态豁免="+indn+"（应恰为 1 条 page4_fill_shift）");
  L("");
  L("[D2] 每个 handler 索引的参数动作（装载值／清零／自操作／所在腿／是否调内核）——参数生命周期表的静态面");
  const perIdx={};
  for(const s of SITES) for(const i of s.hidx){ (perIdx[i]=perIdx[i]||[]).push(s); }
  const rows=[]; for(const k of Object.keys(perIdx).map(Number).sort((a,b)=>a-b)){
    const r=SS.routineByName.get(perIdx[k][0].routine);
    rows.push(i2s(k)+":"+perIdx[k].map((s)=>hex5(s.ph).slice(3)+"/"+s.leg+"/"+
      (s.src.kind==="CONST"?"#"+s.src.val.toString(16):(s.src.kind==="SELF_OP"?s.src.pred:s.src.kind))+
      (kCallOf(r).length?"/K":"")).join(" ")); }
  L("    有参数动作的索引数="+rows.length+"（128 项里）");
  L("    "+rows.join("\n    "));
  L("");
  L("[E] 全部写站明细（腿／值来源／所在例程／handler 索引）");
  for(const s of SITES) L("  "+hex5(s.ph)+"  "+s.txt.padEnd(18)+" 腿="+s.leg.padEnd(7)+
    " 值="+String(s.src.kind+(s.src.kind==="CONST"?":0x"+s.src.val.toString(16):"")).padEnd(11)+
    " pred="+String(s.src.pred).padEnd(12)+" routine="+s.routine+
    " idx="+JSON.stringify(s.hidx)+" 内核="+JSON.stringify(kCallOf(SS.routineByName.get(s.routine)||{spans:[]}).map((k)=>k.kind)));
  return {SITES,coLeg}; }
module.exports={SITES,siteAt,gateOf,legOf,valSrc,coLeg,kCallOf,idxOfEntry,rawScanSites,P5B8,report,callersOf,isShared,predMode,legFlags,RMWMN};
if(require.main===module) report();
