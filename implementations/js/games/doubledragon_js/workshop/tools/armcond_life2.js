"use strict";
/* P5b51 分析层：装载位 $4A,x bit7 置位/清除站的**进入条件**判定（吃 armcond_life.js 的 jsonl）。
 * 一次调用（invocation）的定义＝同槽相邻两次派发之间的控制流段（工具事实：jsr $80ad 压 ph$08067，
 * handler 由 jmpi ($29) 跳进去，跑到 rts 回到 ph$08068 ⇒ 同槽下一次派发一定在本次调用结束之后）。
 * 判据（逐站给 verdict，不做全局合取）：
 *  C0 采集自检回显：W 未反解必须 0；B 的 side 只允许 taken/fall。
 *  C1 站点存活：该站本带至少执行过一次（否则 C3/C4 的格是空的 ⇒ OBS）。
 *  C2 归属：每条 STA 的栈顶返回址＝jsr $80ad 的返回址 ph$08067 且 X==$19。
 *  C3 头守护⇄站点 逐调用恒等：逐次调用配对「头守护那一次走向」vs「该站是否执行」，
 *     fall⇔执行、taken⇔不执行，四格非对角必须全 0。
 *  C3b 分隔子挖掘：同一窗口内该例程自己的分支，哪些与「是否执行」完全同序（完美分隔子）。
 *     完美分隔子集合若比登记的头守护大 ⇒ 这些分支只是**伴随**，不得当进入条件（交给 C8 干预裁决）。
 *  C4 D 时刻 $43,x bit7 预测器（极性自由）：分别按「bit7=0 触发」与「bit7=1 触发」列真值表，
 *     报告哪张表 FP=FN=0；两张都行或都不行都要显式说出来。
 *  C5 计数伴随：$80b4 的 `inc $03c1,x` 坐在 bmi ph$80b7 之前 ⇒ 同槽相邻两次派发的
 *     Δ$03c1,x 必须等于「**后**一次派发 bit7==0 ? 1 : 0」（首版按前一次算，397 笔假不符）。
 *  C6 总线互校：名册内站 ⇒ W(ip 命中站址) 与 S 逐条 1:1；名册外 ip 的写手单列成 OBS（P5b22 §7）。
 *  C7 极性覆盖：头守护两条腿都得有样本，否则该站判据降 OBS。
 *  C8 干预摘要：jsonl 里有 IV 事件时，输出命中站点/槽/帧与前后 S、route 的对照。
 * 纪律：不改任何已发表件；不命名 R-MOVE-2；不接 Game::tick()。
 * 用法: node tools/armcond_life2.js /tmp/p5b51_b0.jsonl [--label play1] */
const fs=require("fs"),path=require("path");
const SS=require(path.join(__dirname,"selector_static.js"));
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const L=fs.readFileSync(argv[0],"utf8").split("\n").filter(Boolean).map(JSON.parse);
/* [STA 址, 方向, 所属例程, 头守护分支, 绕过腿入口] */
const TARGET=[
  ["ph$097e3","set","state58_arm_97cb","ph$097cd","ph$097ed"],
  ["ph$087de","set","pose7scale_a_87bf","ph$097cd","ph$087f1"],
  ["ph$08822","set","pose7scale_b_8803","ph$08805","ph$08835"],
  ["ph$08e61","set","knockback_state19_8e4c","ph$08e4e","ph$08e63"],
  ["ph$083c9","set","slot_init_tail_b_83ad","ph$083af","ph$083de"],
  ["ph$09ad0","set","state72_table_9a9e","ph$09aa0","ph$09ad2"],
  ["ph$09a55","hold","state70_snd_9a31","ph$09a33","ph$09a57"],
  ["ph$09a8d","hold","state71_snd_9a7d","ph$09a7f","ph$09a57"],
  ["ph$08782","clear","state26_gate_876b","ph$0876d","ph$08795"],
  ["ph$087b9","clear","state26_gate_876b","ph$087af","ph$087bb"],
  ["ph$08681","clear","anim6_timer_866b","ph$0866d","ph$08683"]];
TARGET[1][3]="ph$087c1";
const JSR_RET="ph$08067";
const by=(t)=>L.filter(l=>l.t===t);
const byD=by("D"),byE=by("E"),byS=by("S"),byP=by("P"),byW=by("W"),byB=by("B"),byIV=by("IV");
const OUT=[],FAIL=[],OBS=[]; const say=(x)=>OUT.push(x);
const cnt=(a,f)=>a.filter(f).length;
say("# P5b51 分析层 "+(arg("--label",""))+"  事件：D="+byD.length+" E="+byE.length+" S="+byS.length+
    " P="+byP.length+" B="+byB.length+" W="+byW.length+" IV="+byIV.length);
/* ── C0 采集自检 ─────────────────────────────────────────────────────── */
{ const badSide=byB.filter(b=>b.side!=="taken"&&b.side!=="fall");
  const unres=byW.filter(w=>!w.ip);
  say("C0 采集自检：B 落点非 taken/fall "+badSide.length+"／W 未反解 "+unres.length+
      "  ⇒ "+(badSide.length+unres.length?"FAIL":"PASS"));
  if(badSide.length) FAIL.push("C0-Bside");
  if(unres.length) FAIL.push("C0-Wunres"); }
/* ── 一次调用的窗口：同槽相邻派发之间 ─────────────────────────────────── */
const dBySlot=[]; for(let s=0;s<7;s++) dBySlot.push(byD.filter(d=>d.slot===s).sort((a,b)=>a.s-b.s));
/* 返回 [lo,hi)：lo＝该 E 之前最近一次同槽派发，hi＝之后第一次同槽派发（没有则 +∞） */
const bounds=(slot,seqq)=>{ let lo=-1,hi=Infinity;
  for(const d of dBySlot[slot]){ if(d.s<seqq) lo=d.s; else if(d.s>seqq){hi=d.s;break;} } return [lo,hi]; };
const winOf=(slot,seqq)=>{ const [lo,hi]=bounds(slot,seqq);
  return {lo,hi,hasHi:hi!==Infinity,
    inWin:(x)=>x.s>lo&&x.s<hi&&x.slot===slot}; };
say("  调用窗口：E 事件 "+byE.length+" 条，其中有闭合同槽下次派发边界的 "+
    cnt(byE,e=>winOf(e.slot,e.s).hasHi)+" 条（开区间 "+cnt(byE,e=>!winOf(e.slot,e.s).hasHi)+" 条，只作正向证人）");
/* ── C2 归属 ─────────────────────────────────────────────────────────── */
{ const un=byS.filter(s=>!s.paired);
  say("C2 归属：STA "+byS.length+" 条，栈顶返回址非 "+JSR_RET+" 或 X≠$19 的 "+un.length+" 条"+
      (un.length?"  明细="+JSON.stringify(un.slice(0,4).map(u=>({site:u.site,f:u.f,ret0:u.ret0})))+"  ⇒ FAIL":"  ⇒ PASS"));
  if(un.length) FAIL.push("C2");
  const eUn=byE.filter(e=>e.ret0!=="ph$08067"&&e.ret0!==(0x8067));
  if(eUn.length) OBS.push("C2-E帧外"+eUn.length); }
/* ── 逐站判定 ───────────────────────────────────────────────────────── */
/* 落点类型（静态小 CFG，只在所属例程的 spans 内走）：
 * 从「守卫直落址 guard+len」出发，能不能走到「守卫跳转落点 bp」。
 * 能走到 ⇒ bp 是**两腿汇合点**，走到 bp 不能证明 STA 被跳过（P5b51 采证时把这列写成
 * 「绕过腿入口」是错的：六个目标站的落点全部是汇合点，绕过专属证据在这一层根本不存在，
 * 跳过与否的直接证人是守卫自己那一次走向＝B 层）。*/
const BRS=new Set(["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"]);
const inSpans=(r,ph)=>r.spans.some(([lo,hi])=>ph>=lo&&ph<hi);
const PH=(x)=>typeof x==="number"?x:parseInt(String(x).replace(/^ph\$?/,""),16);
function reachGuardTo(rn,gpS,bpS){ const r=SS.routineByName.get(rn); if(!r) return null;
  const gp=PH(gpS), bp=PH(bpS);
  if(!inSpans(r,gp)) return null;
  const start=gp+SS.dec(gp).len; const seen=new Set(); const st=[start];
  while(st.length){ const ph=st.pop(); if(ph===bp) return true; if(seen.has(ph)) continue; seen.add(ph);
    if(!inSpans(r,ph)) continue; let d; try{ d=SS.dec(ph); }catch(e){ continue; } if(!(d.len>0)) continue;
    const nxt=ph+d.len;
    if(d.mn==="rts"||d.mn==="brk") continue;
    if(d.mn==="jmp"){ const t=d.abs; if(inSpans(r,t)) st.push(t&0xffff|0x8000); continue; }
    if(BRS.has(d.mn)){ const t=d.target; if(t!==undefined&&inSpans(r,t)) st.push(t|0x8000); st.push(nxt); continue; }
    st.push(nxt); }
  return false; }
const perSite={};
for(const [site,tag,rn,gp,bp] of TARGET){
  const Ss=byS.filter(s=>s.site===site);
  const Es=byE.filter(e=>e.rn===rn);
  const GUARD=gp.replace("ph$0","ph$").toLowerCase()===gp?gp:gp; /* 归一：B 层的 br 是 ph$xxxx（4 位）*/
  const gk=gp.replace(/^ph\$0*([0-9a-f]+)$/,(mm,h)=>"ph$"+h);
  /* 逐调用：E＝该例程被执行一次 */
  const inv=[];
  for(const e of Es){ const w=winOf(e.slot,e.s);
    const guards=byB.filter(b=>b.br===gk&&b.rn===rn&&w.inWin(b));
    const fired=Ss.filter(s=>w.inWin(s));
    if(fired.length>1||guards.length>1){ OBS.push("窗口多事件@"+site); }
    inv.push({e,w,g:guards[0]||null,nG:guards.length,fired:fired.length>0,nF:fired.length}); }
  const tt={"fall|1":0,"fall|0":0,"taken|1":0,"taken|0":0,"noguard|1":0,"noguard|0":0};
  for(const v of inv){ const k=(v.g?v.g.side:"noguard")+"|"+(v.fired?1:0); tt[k]++; }
  /* 违例定义：跳腿却执行＝FP；直落却没执行＝FN；
   * 「窗口里没看到头守护事件却执行了」(noguard|1) 同样算 FP——那次 STA 出现在一次
   * 没有 ph$080ad 帧内守卫判定的调用里，与「守卫直落才执行」矛盾，不能算无害。*/
  const FN=tt["fall|0"], FP=tt["taken|1"]+tt["noguard|1"];
  /* C3b 分隔子 */
  const sep={};
  for(const v of inv){ for(const b of byB.filter(b=>b.rn===rn&&v.w.inWin(b))){
      const k=b.br+" "+b.txt; if(!sep[k]) sep[k]={"taken|1":0,"taken|0":0,"fall|1":0,"fall|0":0};
      sep[k][b.side+"|"+(v.fired?1:0)]++; } }
  const perfect=Object.entries(sep).filter(([k,v])=>v["taken|1"]+v["fall|0"]===0
      &&v["fall|1"]+v["taken|0"]>0&&v["fall|1"]>0&&v["taken|0"]>0);
  /* C4 D 时刻 bit7（极性自由） */
  const nearD=(slot,seqq)=>{ let best=null; for(const d of dBySlot[slot]) if(d.s<seqq&&(!best||d.s>best.s)) best=d; return best; };
  const tt4={"0|0":0,"0|1":0,"1|0":0,"1|1":0};
  for(const v of inv){ const d=nearD(v.e.slot,v.e.s); if(!d) continue; tt4[d.bit7+"|"+(v.fired?1:0)]++; }
  const pol0=tt4["0|0"]+tt4["1|1"], pol1=tt4["0|1"]+tt4["1|0"];  /* 违例数：bit7=0 触发／bit7=1 触发 */
  const covered=(tt4["0|0"]+tt4["0|1"])>0&&(tt4["1|0"]+tt4["1|1"])>0;
  /* C3d：S ⇄ E 归属（不依赖采集侧的 eSeq 缓存） */
  const orphan=Ss.filter(s=>{ const [lo,hi]=bounds(s.slot,s.s);
    return !Es.some(e=>e.slot===s.slot&&e.s>lo&&e.s<=s.s); });
  /* C1/C7 */
  const gAll=byB.filter(b=>b.br===gk&&b.rn===rn);
  const gTaken=cnt(gAll,b=>b.side==="taken"), gFall=cnt(gAll,b=>b.side==="fall");
  perSite[site]={tag,rn,gp,inv:inv.length,exec:cnt(inv,v=>v.fired),noG:cnt(inv,v=>!v.g),
    tt,tt4,perfect:perfect.map(([k,v])=>({k,v})),covered,S:Ss.length,
    gTaken,gFall,orphan:orphan.length};
  say("");
  const merge=reachGuardTo(rn,gp,bp);
  say("## "+site+"  "+tag+"  "+rn+"  头守护 "+gp+" 落点 "+bp+
      "（静态：直落腿"+(merge===null?"不可判":(merge?"**可达**该落点＝汇合点":"不可达＝专属绕过腿"))+"）");
  say("  C1 站点执行 "+Ss.length+" 次；头守护 "+gk+" 两腿 taken="+gTaken+" fall="+gFall+
      (Ss.length===0?"  ⇒ 本带该站零执行（OBS）":"")+
      ((gTaken===0||gFall===0)&&Ss.length?"  ⇒ 头守护缺一条腿（正反极性不齐全）⇒ OBS":""));
  say("  C3 逐调用恒等：调用 "+inv.length+" 次（无头守护事件 "+cnt(inv,v=>!v.g)+"／其中从入口跳进中段 "+
      cnt(inv,v=>!v.g&&!v.e.entered)+"）");
  say("     fall|执行 "+tt["fall|1"]+"  fall|未执行 "+tt["fall|0"]+"  taken|执行 "+tt["taken|1"]+
      "  taken|未执行 "+tt["taken|0"]+"  noguard|执行 "+tt["noguard|1"]+"  noguard|未执行 "+tt["noguard|0"]+
      "  ⇒ 违例 FP(跳腿或无守卫却执行)="+FP+" FN(直落未执行)="+FN+(FP+FN?"  ⇒ FAIL":"  ⇒ PASS"));
  say("  C3b 完美分隔子（与是否执行完全同序且两极都有样本）："+
      (perfect.length?perfect.map(([k,v])=>k+"[t1,t0,f1,f0="+["taken|1","taken|0","fall|1","fall|0"].map(q=>v[q]).join(",")+"]").join("  "):"（无）"));
  say("  C4 D 时刻 bit7 预测："+JSON.stringify(tt4)+
      "  ⇒ 极性 bit7=0 触发 违例 "+pol0+"／bit7=1 触发 违例 "+pol1+
      (pol0===0&&pol1===0?"  （两极性都不违例＝该带样本没有区分力）":
       pol0===0?"  ⇒ 与「bit7=0 触发」一致":pol1===0?"  ⇒ 与「bit7=1 触发」一致":"  ⇒ 两个极性都不成立")+
      (covered?"":"  **单极性 ⇒ 降 OBS**"));
  say("  C3d S 无同调用窗口的 E = "+orphan.length+(orphan.length?"  ⇒ FAIL":"  ⇒ PASS"));
  if(FP+FN>0) FAIL.push("C3@"+site);
  if(orphan.length) FAIL.push("C3d@"+site);
  if(Ss.length>0&&gTaken+gFall===0) FAIL.push("C1b@"+site);
  if(Ss.length===0) OBS.push("C1@"+site);
  if(Ss.length>0&&(gTaken===0||gFall===0)) OBS.push("C7guard@"+site);
  if(!covered) OBS.push("C7@"+site);
  if(perfect.length&&!(perfect.length===1&&perfect[0][0].startsWith(gk))) OBS.push("C3b-extra@"+site);
  if(cnt(inv,v=>!v.g)) OBS.push("C3-noguard@"+site); }
/* ── C3e 路由表反查：D 的 $43,x 低 7 位 ×2 查 ph$080ca 向量表 ⇒ 入口必须与 E 的例程吻合
 *      （E 钩与头守护同址是结构事实——这些 handler 都以 `lda $43,x / bmi <绕过>` 开头，
 *        所以 E 计数等于头守护计数不算两条独立证人；本条才是把派发与例程绑起来的独立证人）── */
{ const entOf=(rn)=>{ const r=SS.routineByName.get(rn); return r?((r.entry&0x1fff)|0x8000):null; };
  const nearD=(slot,seqq)=>{ let best=null; for(const d of dBySlot[slot]) if(d.s<seqq&&(!best||d.s>best.s)) best=d; return best; };
  let ok=0,bad=0,none=0; const samples=[];
  for(const e of byE){ const d=nearD(e.slot,e.s); if(!d){ none++; continue; }
    const want=SS.handlerEntry(d.i7), got=entOf(e.rn);
    if(want===got) ok++; else { bad++; if(samples.length<5) samples.push({f:e.f,slot:e.slot,rn:e.rn,i7:d.i7,
      表入口:"ph$"+(want===null?"?":want.toString(16)),实际:"ph$"+(got===null?"?":got.toString(16))}); } }
  say("");
  say("C3e 路由表反查（向量 ph$080ca 的项偏移＝$43,x 低 7 位 ×2，P5b9/P5b12 已证的 ASL A 单倍缩放）：E 调用 "+byE.length+" 条 ⇒ 表入口与执行例程吻合 "+ok+"／不吻合 "+bad+"／无派发 "+none+
      (bad?"  明细="+JSON.stringify(samples)+"  ⇒ FAIL":"  ⇒ PASS"));
  if(bad) FAIL.push("C3e");
  if(none) OBS.push("C3e-nod"+none); }
/* ── C5 $03c1,x 计数伴随（全局）─────────────────────────────────────── */
{ let ok=0,bad=0; const first=[];
  for(let s=0;s<7;s++){ const a=dBySlot[s];
    for(let i=0;i+1<a.length;i++){ const d=(a[i+1].vc1-a[i].vc1)&0xff, want=(a[i+1].bit7===0)?1:0;
      if(d===want) ok++; else { bad++; if(first.length<4) first.push({f:a[i+1].f,slot:s,d,want,b7:a[i+1].bit7}); } } }
  say("");
  say("C5 计数伴随：同槽相邻派发 Δ$03c1,x == (后一次 bit7==0?1:0) 相符 "+ok+"／不符 "+bad+
      (bad?"  明细(top4)="+JSON.stringify(first)+"  ⇒ FAIL":"  ⇒ PASS"));
  /* 带 0 实测 2358/2358 全等 ⇒ 先按硬恒等对待；若别的带出现名册外写手，再带着证据降 OBS。*/
  if(bad) FAIL.push("C5"); }
/* ── C6 总线互校 ───────────────────────────────────────────────────── */
{ const norm=(x)=>String(x||"").replace(/^ph\$0+/,"ph$").toLowerCase();
  const siteL=new Map(TARGET.map(t=>[norm(t[0]),t[0]]));
  const inRoster=byW.filter(w=>siteL.has(norm(w.ip)));
  const outR=byW.filter(w=>!siteL.has(norm(w.ip)));
  const outBy={}; for(const w of outR){ const k=w.ip+" "+w.txt+" ["+(w.own||"未归属")+"]";
    outBy[k]=(outBy[k]||0)+1; }
  /* 名册内：逐站比 W 计数与 S 计数，并逐条找同槽、序号 2 以内的 S */
  let un=0; const samples=[];
  for(const [low,site] of siteL){ const wl=inRoster.filter(w=>norm(w.ip)===low);
    const sl=byS.filter(s=>s.site===site);
    if(wl.length!==sl.length){ un+=Math.abs(wl.length-sl.length); samples.push({site,w:wl.length,s:sl.length,口径:"计数不等"}); continue; }
    for(const w of wl){ if(!sl.some(s=>s.slot===w.slot&&Math.abs(s.s-w.s)<=2&&s.post===w.v))
      { un++; if(samples.length<5) samples.push({site,f:w.f,slot:w.slot,v:w.v}); } } }
  say("");
  say("C6 总线互校：名册内 W "+inRoster.length+" 条 vs 名册内 S "+cnt(byS,s=>siteL.has(norm(s.site)))+
      " 条；逐站计数＋同槽同值配对失配 "+un+(un?"  明细="+JSON.stringify(samples)+"  ⇒ FAIL":"  ⇒ PASS"));
  say("  名册外 $4a..$50 写手（不是本批对象，登记为 P5b22 §7 的宽名册）："+
      JSON.stringify(Object.entries(outBy).sort((a,b)=>b[1]-a[1])));
  if(un) FAIL.push("C6");
  if(outR.length) OBS.push("C6-roster-out"+outR.length); }
/* ── C8 干预摘要 ───────────────────────────────────────────────────── */
if(byIV.length){ const g={}; for(const v of byIV){ const k="slot"+v.slot+"→"+v.to+" force="+v.force+" orig="+v.orig;
    g[k]=(g[k]||0)+1; }
  say(""); say("C8 干预命中 "+byIV.length+" 次："+JSON.stringify(g)); }
say("");
say("结论行：FAIL="+JSON.stringify(FAIL)+"  OBS="+JSON.stringify(OBS));
console.log(OUT.join("\n"));
process.exit(FAIL.length?1:0);
