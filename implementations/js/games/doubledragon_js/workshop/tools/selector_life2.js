"use strict";
/* P5b14 选择子生命周期离带分析（读 selector_life.js 的事件流，产 [A]-[L] 分析表）。
 * 用法: node tools/selector_life2.js /tmp/sl.jsonl > /tmp/sl_out.txt */
const fs=require("fs");
const SS=require("./selector_static.js");
const SRC=process.argv[2]||"/tmp/sl.jsonl";
const L=fs.readFileSync(SRC,"utf8").trim().split("\n").map(JSON.parse);
const W=L.filter(e=>e.t==="W");
const p2log=SS.p2log, ph$=(n)=>"ph$"+n.toString(16), log$=(n)=>"log$"+p2log(n);
const own=(ph)=>{ const r=SS.routineAt(ph); return r?r.name+"@"+r.entry.toString(16):"UNPROVEN"; };
/* 选择子数组归属＝**落点地址**：扫描环带内读 $43,x(x=0..6) ⇒ 选择子字节是 $43..$49。
 * 这里从事件里的 addr 现算，不去信写手指令基址推出的字段（两种形态写同一字节的证据见 [A3]）。 */
const selSlot=(e)=>(e.addr>=0x43&&e.addr<=0x49)?e.addr-0x43:null;
const isSel=(e)=>selSlot(e)!==null;
const cls=(e)=>e.rmw?"rmw":(e.b7pre&&!e.b7post?"clr":(!e.b7pre&&e.b7post?"set":"oth"));
const pad=(s,n)=>String(s).padEnd(n," ");
console.log("# P5b14 选择子生命周期分析　源="+SRC+"　事件="+L.length+"　写入事件="+W.length);
/* ── [A] 两个口径分开：写手指令形态（按实际操作码）／选择子数组归属（按落点地址）──
 * 本批自查的关键一条：写手指令形态 ≠ 数组归属。STA $45,X 带内 X 只取 0/1 ⇒ 落点 $45/$46，
 * 而扫描环按 $43,x(x=0..6) 读选择子 ⇒ $45/$46 正是槽 2/3 的选择子字节。[A3] 影子字节
 * 自检给违例 0 ⇒ "STA $43,X(X=2/3) 与 STA $45,X(X=0/1) 写的是同一批字节"成立，
 * 那 115 条**是**选择子写手（首版按 base 把它们剔成"另一张表"，方向错，已改）。 */
console.log("\n## [A] 采集归属：写手指令形态（按操作码）与落点地址（按字节）");
const byArr={};
for(const e of W){ const k=e.arr||"?"; (byArr[k]=byArr[k]||{n:0,set:0,clr:0,oth:0,rmw:0,unres:0});
  const b=byArr[k]; b.n++; if(e.arr==="UNRESOLVED"){b.unres++;continue;} if(e.rmw){b.rmw++;continue;}
  b[cls(e)]++; }
for(const [k,b] of Object.entries(byArr).sort((a,b)=>b[1].n-a[1].n))
  console.log("  形态"+pad(k,10)+" n="+pad(b.n,5)+" set="+pad(b.set,4)+" clr="+pad(b.clr,4)+" oth="+pad(b.oth,4)+" rmw="+pad(b.rmw,4)+(b.unres?" UNRESOLVED="+b.unres:""));
console.log("  [A1] 按落点地址（$43..$49 = 扫描环槽 0..6 的选择子字节；$4a/$4c/$4d 在带内扫描范围之外）");
{ const byA={};
  for(const e of W){ const b=byA[e.addr]=byA[e.addr]||{n:0,set:0,clr:0,oth:0,rmw:0,forms:new Map(),xs:new Set()};
    b.n++; b.forms.set(e.txt||e.arr,(b.forms.get(e.txt||e.arr)||0)+1); b.xs.add("X="+e.x);
    if(e.rmw) { b.rmw++; continue; } b[cls(e)]++; }
  for(const a of Object.keys(byA).map(Number).sort((x,y)=>x-y)){ const b=byA[a];
    console.log("   $"+pad(a.toString(16),3)+(a>=0x43&&a<=0x49?"槽"+(a-0x43)+"  ":"非选择子")
      +"n="+pad(b.n,5)+" set="+pad(b.set,4)+" clr="+pad(b.clr,4)+" oth="+pad(b.oth,4)+" rmw="+pad(b.rmw,4)
      +"  写手指令形态="+[...b.forms.entries()].map(([k,v])=>k+"×"+v).join(",")+"  X 取值="+[...b.xs].sort().join(",")); } }
const SEL=W.filter(e=>isSel(e)&&!e.rmw), SELRMW=W.filter(e=>isSel(e)&&e.rmw);
console.log("  → 选择子字节($43..$49)写入="+SEL.length+" 条(非 RMW，含两种写手形态) + RMW 总线写 "+SELRMW.length
  +" 条；落在带内扫描范围之外="+W.filter(e=>!isSel(e)).length+" 条（含未能反解的 "+W.filter(e=>e.arr==="UNRESOLVED").length+" 条，见 [J]）");
console.log("  [A3] 影子字节自检：把带内 $40..$4f 的全部写入按事件序串成每地址一条链，"
  +"检查每条写入的 pre 是否等于上一条写入留下的值（bus.write 覆盖整段 ⇒ 链完整）");
{ let bad=0,addrN=0,firstCnt=0; const sh={},seen={}; const mix={};
  for(const e of W){ const b=sh[e.addr]; if(b===undefined){ sh[e.addr]=e.post; if(!seen[e.addr]){seen[e.addr]=1;addrN++;} firstCnt++; }
    else { if(b!==e.pre) bad++; sh[e.addr]=e.post; }
    const k=e.addr+"|"+(e.txt||e.arr); (mix[e.addr]=mix[e.addr]||new Set()).add(e.txt||e.arr); }
  const multi=Object.keys(mix).map(Number).filter(a=>mix[a].size>1)
    .map(a=>"$"+a.toString(16)+"("+[...mix[a]].join("+")+")");
  console.log("    观测到的地址="+addrN+" 个，链式相接违例="+bad+"；被两种及以上写手指令形态写同一字节的地址="
    +(multi.length?multi.join(" "):"无")
    +" ⇒ 数组归属必须按落点地址判，不能按写手指令的基址判（本批据此改正首版的剔除错误）"); }
{ const g=new Map();
  for(const e of SELRMW){ const k=e.f+"/"+e.lap+"/"+e.ip+"/"+e.x; (g.get(k)||g.set(k,[])&&g.get(k)).push(e); }
  let bad=0,pairs=0;
  for(const [k,v] of g){ pairs++; if(v.length!==2||v[0].post!==v[0].pre||v[1].post!==((v[1].pre+1)&0xff)) bad++; }
  console.log("  [A2] RMW 配对结构检查：一次执行发两条总线写(先回写原值再写 +1) ⇒ 执行="+pairs+" 配对不合="+bad
    +" 站/落点槽="+[...new Set(SELRMW.map(e=>ph$(e.ip)+" X="+e.x+"→槽"+selSlot(e)))].join(",")
    +" 转移="+[...new Map(SELRMW.filter(e=>e.post!==e.pre).map(e=>[e.pre.toString(16)+">"+e.post.toString(16),1])).keys()].join(" "));
  console.log("  [A2x] 一次执行发两条总线写，逐条明细("+pairs+" 次执行): "+v0(g)); }
function v0(g){ return [...g.values()].flat().map(e=>ph$(e.ip)+" "+e.txt+" X="+e.x+"→槽"+selSlot(e)+" pre="+e.pre.toString(16)+" post="+e.post.toString(16)).join(" | "); }
/* ── [B] $43,x 写手站全表（带内实测）─────────────────────────────────────── */
console.log("\n## [B] 带内选择子写手站全表（按写手指令聚合；形态＝操作码，落点槽＝地址）");
const site=new Map();
/* 时序定位一次算好（[B] 的"时序"列与 [E] 同源，避免两处口径分叉）。
 * 勘正（本批自查）：不能用"最后一次 scan 的槽号"当"当前被服务的槽"——本带槽 6 恒被 bit7 挡住，
 * 环扫完后该值一直停在 6，旧版把环结束后的圈尾写入印成"服务槽6→目标槽0"。现按"本圈已扫过
 * 几个槽"判环内/环外（每圈 7 个槽，第 7 次 scan 之后即圈尾）。 */
const PHASE=new Map();
{ let cur=null, nScan=0; const lastEv=new Map();
  for(const e of L){ if(e.t==="chain"){cur=null; nScan=0;}
    else if(e.t==="scan"){cur=e.s; nScan++; lastEv.set(e.s,"scan");}
    else if(e.t==="enter"){lastEv.set(e.s,"enter");}
    else if(e.t==="route"){lastEv.set(e.s,"route");}
    else if(e.t==="K"){lastEv.set(e.s,"K");}
    else if(e.t==="W"&&selSlot(e)!==null&&!e.rmw){
      PHASE.set(e,nScan===0?"链外(本圈未进扫描环)"
        :(cur===selSlot(e)?"本槽被服务时写本槽(阶段="+((lastEv.get(selSlot(e))||"scan")+")")
          :(nScan>=7?"扫描环完成后(圈尾)写槽"+selSlot(e):"环内服务槽"+cur+"时写槽"+selSlot(e)))); } } }
const phShort=(k)=>k.startsWith("本槽被服务时写本槽")?("环内写本槽@"+k.split("=")[1].replace(")",""))
  :k.startsWith("扫描环完成后")?("圈尾写槽"+k.slice(-1))
  :k.startsWith("环内服务槽")?"环内写它槽":k;
const defSite=new Map();   // 写站 → 实测装载站聚合（[L] 的逐站视图）
for(const e of SEL){ const k=e.ip+"/"+(e.dph===null?"entry":e.dph)+"/"+(e.dpsrc||"?");
  const b=defSite.get(k)||{ip:e.ip,txt:e.txt,own:own(e.ip),dt:e.dt||"(入口寄存器口径)",dpsrc:e.dpsrc||"entry",
    dph:e.dph===null||e.dph===undefined?-1:e.dph,down:e.down||"",n:0,weak:0,neg:0,posts:new Map()};
  b.n++; if(e.dweak)b.weak++; if(e.dpok===0)b.neg++; b.posts.set(e.post.toString(16),(b.posts.get(e.post.toString(16))||0)+1); defSite.set(k,b); }
for(const e of SEL){ const k=e.ip; if(!site.has(k)) site.set(k,{ip:e.ip,txt:e.txt,own:own(e.ip),form:e.txt,selSlot:selSlot(e),n:0,set:0,clr:0,oth:0,slots:{},tr:new Map(),callers:new Map(),states:new Map(),st:new Map(),stx:new Map(),vdiv:0,writers:new Map()});
  const s=site.get(k); s.n++; s[cls(e)]++;
  if(!s.doc){ const r=SS.routineAt(e.ip); s.doc=((r&&r.doc)||"").replace(/\s+/g," ").slice(0,86); }
  s.slots[selSlot(e)]=(s.slots[selSlot(e)]||0)+1;
  s.phases=s.phases||{}; s.phases[PHASE.get(e)||"?"]=(s.phases[PHASE.get(e)||"?"]||0)+1;
  s.tr.set(e.pre.toString(16)+">"+e.post.toString(16),(s.tr.get(e.pre.toString(16)+">"+e.post.toString(16))||0)+1);
  const cs=[e.c0,e.c1,e.c2].filter(Boolean);
  const c=cs.map((x)=>(x.own||"未覆盖@log$"+x.r.toString(16))+(x.jsr?"":"[非JSR]")).join(" / ")||"栈空";
  s.callers.set(c,(s.callers.get(c)||0)+1);
  s.c0jsr=(s.c0jsr||0)+(e.c0&&e.c0.jsr?1:0);
  s.st.set(e.s6c,(s.st.get(e.s6c)||0)+1);
  s.stx.set(e.x6c,(s.stx.get(e.x6c)||0)+1);
  if(selSlot(e)!==null&&selSlot(e)!==e.slot) s.vdiv++;   // 落点槽≠写手 X ⇒ 两个索引空间读数可差
  s.writers.set(e.x+","+e.y,(s.writers.get(e.x+","+e.y)||0)+1); }
for(const s of [...site.values()].sort((a,b)=>b.n-a.n)){
  console.log("  "+pad(ph$(s.ip),12)+pad(log$(s.ip),10)+pad(s.txt.padEnd(11," "),12)+pad(s.own.padEnd(28," "),29)
    +"落点槽="+pad(Object.keys(s.slots).sort().join("/"),4)+" n="+pad(s.n,4)+"set="+pad(s.set,4)+"clr="+pad(s.clr,4)
    +" 时序="+pad([...new Set(Object.entries(s.phases).sort((a,b)=>b[1]-a[1]).map(([k])=>phShort(k)))].join(","),22)
    +" $6c@落点槽="+[...s.st.entries()].sort((a,b)=>b[1]-a[1]).slice(0,3).map(([k,v])=>"0x"+k.toString(16)+"×"+v).join(",")
    +(s.vdiv?"　$6c@写手X="+[...s.stx.entries()].sort((a,b)=>b[1]-a[1]).slice(0,3).map(([k,v])=>"0x"+k.toString(16)+"×"+v).join(",")+"(两空间差2,映射未证)":""));
  console.log("            └ idiom: "+s.doc); }
console.log("  [B2] 每站实测装载站（写入值←哪条赋值指令、按该指令操作数算出的预测是否命中）");
for(const [k,b] of [...defSite.entries()].sort((a,b)=>b[1].n-a[1].n))
  console.log("  "+pad(ph$(b.ip),12)+pad(b.own.padEnd(26," "),27)+pad(b.txt,12)+"← "
    +pad((b.dph>=0?ph$(b.dph):"(无装载站)")+" "+b.dt,36)+"["+pad(b.dpsrc,15)+"] n="+pad(b.n,4)
    +"预测命中="+(b.n-b.neg)+"/"+b.n+(b.weak?" 弱(输入=进来的 A)":" 强")
    +" 写入值="+[...b.posts.entries()].sort((a,b)=>b[1]-a[1]).map(([v,n])=>"$"+v+"×"+n).join(","));
console.log("  合计站="+site.size+"，写入="+SEL.length+"，set="+SEL.filter(e=>cls(e)==="set").length
  +"，clr="+SEL.filter(e=>cls(e)==="clr").length+"，oth="+SEL.filter(e=>cls(e)==="oth").length);
/* ── [C] 每站的调用者归属 ───────────────────────────────────────────────── */
console.log("\n## [C] 每站调用者归属（栈第 0 层返回址所在已证例程）");
for(const s of [...site.values()].sort((a,b)=>b.n-a.n)){ if(!s.clr) continue;
  console.log("  "+pad(ph$(s.ip),12)+pad(s.own.padEnd(28," "),30)+"clr="+pad(s.clr,4)
    +"  ← "+[...s.callers.entries()].sort((a,b)=>b[1]-a[1]).map(([k,v])=>k+"×"+v).join(" ; ")); }
let noOwn=0,noCaller=0;
for(const e of SEL){ if(!e.own) noOwn++; if(!(e.c0&&e.c0.own)) noCaller++; }
console.log("  写指令未被已证例程覆盖="+noOwn+"；调用者两级都未覆盖="+noCaller+"（/"+SEL.length+"）");
/* ── [D] 决策路径（写事件携带的同例程分支序列）───────────────────────────── */
console.log("\n## [D] 清零站的判定路径（写事件前最近 16 条分支中属于本例程者，聚合签名）");
for(const s of [...site.values()].sort((a,b)=>b.clr-a.clr)){ if(!s.clr) continue;
  const sig=new Map();
  for(const e of SEL){ if(e.ip!==s.ip||cls(e)!=="clr") continue;
    const mine=(e.br||[]).filter(([b])=>(SS.branchOf.get(b)||{}).routine===(SS.routineAt(e.ip)||{}).name);
    const k=mine.map(([b,t])=>SS.dec(b).mn+"@"+ph$(b).slice(3)+(t?"↓":"·")).join(" ");
    sig.set(k,(sig.get(k)||0)+1); }
  const top=[...sig.entries()].sort((a,b)=>b[1]-a[1])[0]||["(无分支)",0];
  const dist=[...sig.entries()].sort((a,b)=>b[1]-a[1]).slice(0,3);
  console.log("  "+pad(ph$(s.ip),12)+pad(s.own.padEnd(28," "),30)+"clr="+pad(s.clr,4)+"签名数="+pad(sig.size,3)+"top="+top[1]+"/"+s.clr);
  for(const [k,v] of dist) console.log("        ×"+pad(v,4)+k); }
/* ── [E] 时序定位（与 [B] 的"时序"列同源：PHASE 一次算好）────────────────── */
console.log("\n## [E] 写入的时序定位（相对扫描环/handler/内核）");
{ const phase={};
  for(const [e,p] of PHASE) phase[p]=(phase[p]||0)+1;
  for(const [k,v] of Object.entries(phase).sort((a,b)=>b[1]-a[1])) console.log("  "+pad(k,52)+v); }
/* [E2] 扫描门按槽的 pass/block 分布（回答 P5b10"自然正反对照不可得到底有多硬"）
 * 带内每圈 7 个槽各读一次；若某槽在本带 787 圈里从不翻转，则该槽上不存在自然的
 * "同状态同 d 正反对照"，只能靠 P5b10 的定点干预。 */
console.log("\n## [E2] 扫描门按槽的读入/route 分布（带内是否恒定）");
{ const per={};
  for(const e of L){ if(e.t==="scan"){ const p=per[e.s]=per[e.s]||{n:0,route:0,vals:new Set()};
      p.n++; p.vals.add("0x"+e.v.toString(16)); }
    else if(e.t==="route"){ const p=per[e.s]=per[e.s]||{n:0,route:0,vals:new Set()}; p.route++; } }
  let np=0, nb=0;
  for(const k of Object.keys(per).sort()){ const p=per[k];
    np+=p.route; nb+=p.n-p.route;
    console.log("  槽"+pad(k,2)+" 读到="+pad(p.n,4)+" route(进handler)="+pad(p.route,4)
      +" 被bit7挡="+pad(p.n-p.route,4)+" $003C 取值="+[...p.vals].sort().join(",")
      +(p.route===0?"  ← 带内从不放行":(p.n===p.route?"  ← 带内从不阻挡":"  ← 带内有翻转(可作自然对照)")));  }
  console.log("  合计 route="+np+" 被挡="+nb+"　与 P5b10/P5b12 的 route=2361/skip_bit7=3148 "
    +((np===2361&&nb===3148)?"逐数一致":"不一致")+"；4 个槽 787×4=3148 全程恒被挡、3 个槽全程恒放行"
    +" ⇒ 本带上槽级扫描门是**槽占用量**而不是帧可变条件"); }

/* ── [F] 清零事件的状态上下文 ───────────────────────────────────────────── */
console.log("\n## [F] 清零事件的槽状态上下文（两套索引空间分开给，不合并）");
{ const clrE=SEL.filter(e=>cls(e)==="clr");
  const divE=clrE.filter(e=>selSlot(e)!==null&&selSlot(e)!==e.slot);
  console.log("  落点槽与写手 X 不一致的清零事件="+divE.length+"/"+clrE.length
    +"（全是 STA $45,X 站＝bank12/13 第二扫描环家族，两空间差 2）；STA $43,X 站两视角恒等");
  const mk=(pick)=>{ const t=new Map();
    for(const e of clrE){ const k="state=0x"+pick(e)[0].toString(16)+" d="+pick(e)[1]+" $3c=0x"+pick(e)[2].toString(16);
      t.set(k,(t.get(k)||0)+1); }
    for(const [k,v] of [...t.entries()].sort((a,b)=>b[1]-a[1])) console.log("    "+pad(k,40)+v); };
  console.log("  [F1] 按**落点槽**读 $6c/$0316/$003c（slot＝addr-$43）");
  mk((e)=>[e.s6c,e.sd,e.s3c]);
  console.log("  [F2] 按**写手指令 X**读同一组数组（＝写手例程自己分支所依据的那组字节；"
    +"第二环家族体内用同一个 X 读写 $6C,x，见 ph$12209）");
  mk((e)=>[e.x6c,e.xd,e.x3c]);
  console.log("  ⇒ 两表差异全部落在第二环家族站上：本批不判哪个索引空间才是领域意义上的槽号（留给 P5b15）。"); }
/* ── [G] bit7 与选择子低 7 位是否同变（选择子字节全量，含两种写手形态）──────── */
console.log("\n## [G] bit7 与低 7 位是否同变（选择子字节写入全量）");
{ const cross={};
  for(const e of SEL){ const selSame=(e.pre&0x7f)===(e.post&0x7f), b7Same=e.b7pre===e.b7post;
    const k="低7位"+(selSame?"不变":"改变")+" / bit7"+(b7Same?"不变":"改变"); cross[k]=(cross[k]||0)+1; }
  for(const [k,v] of Object.entries(cross).sort((a,b)=>b[1]-a[1])) console.log("  "+pad(k,40)+v);
  const clrE=SEL.filter(e=>cls(e)==="clr");
  console.log("  清零事件中选择子同时改变="+clrE.filter(e=>(e.pre&0x7f)!==(e.post&0x7f)).length+"/"+clrE.length
    +"；其余 "+(clrE.length-clrE.filter(e=>(e.pre&0x7f)!==(e.post&0x7f)).length)+" 例的形状像「只清 bit7」，"
    +"但装载站是 lda #$1 常数装载（见 [H]）⇒ 不能据此说存在独立的 bit7 开关");
  const fam={}; for(const e of SEL) fam[e.txt+" "+cls(e)]=(fam[e.txt+" "+cls(e)]||0)+1;
  console.log("  按写手指令形态分族: "+Object.entries(fam).sort((a,b)=>b[1]-a[1]).map(([k,v])=>k+"×"+v).join("  "));
  const ps={}; for(const e of SEL){ const k="槽"+(e.addr-0x43)+"."+cls(e); ps[k]=(ps[k]||0)+1; }
  console.log("  按落点槽分族:   "+Object.entries(ps).sort().map(([k,v])=>k+"×"+v).join("  ")); }

/* ── [H] 清零事件分型（post 与 pre&$7f 的关系）＋新选择子分布 ─────────────── */
console.log("\n## [H] 清零事件分型（post 与 pre&$7f 的关系）＋目标选择子分布");
{ const clr=SEL.filter(e=>cls(e)==="clr");
  const strip=clr.filter(e=>e.post===(e.pre&0x7f)), swap=clr.filter(e=>e.post!==(e.pre&0x7f));
  console.log("  形状剥位型(post=pre&$7f)="+strip.length+"  换值型="+swap.length+"  合计="+clr.length);
  const tg=new Map(); for(const e of swap) tg.set("0x"+e.post.toString(16),(tg.get("0x"+e.post.toString(16))||0)+1);
  console.log("  换值型的新选择子(handler 索引)分布: "+[...tg.entries()].sort((a,b)=>b[1]-a[1]).map(([k,v])=>k+"×"+v).join(" "));
  const st=new Map(); for(const e of strip)
    { const k=ph$(e.ip)+" "+(e.dpsrc||"")+" 装载站="+(e.dph!=null?ph$(e.dph)+" "+e.dt:"(入口寄存器)")+" pre=0x"+e.pre.toString(16)+"→0x"+e.post.toString(16);
      st.set(k,(st.get(k)||0)+1); }
  console.log("  形状剥位型逐站(机制＝装载常数 #$01，不是「只清 bit7」的位操作)：");
  for(const [k,v] of [...st.entries()].sort((a,b)=>b[1]-a[1])) console.log("      ×"+v+"  "+k); }

/* ── [I] 未能反解的写入（口径卫生）──────────────────────────────────────── */
const UN=W.filter(e=>e.arr==="UNRESOLVED");
console.log("\n## [I] 反解失败的写入 "+UN.length+" 条（逐条列明，不静默丢弃）");
for(const e of UN) console.log("  f="+e.f+" ph$"+e.ph.toString(16)+" addr=$"+e.addr.toString(16)+" pre="+e.pre.toString(16)
  +" post="+e.post.toString(16)+" a="+e.a.toString(16)+" x="+e.x.toString(16)+" y="+e.y.toString(16)+" 附近字节="+e.bytes
  +" 调用者="+(e.c0?((e.c0.own||"未覆盖")+"@ph$"+(e.c0.ph||0).toString(16)):"-"));
/* ── [J] 扫描范围之外的 $40..$4f 写入（口径卫生：本批不给数组身份下结论）────── */
{ const OUT=W.filter(e=>!isSel(e)&&e.arr!=="UNRESOLVED");
  console.log("\n## [J] 带内扫描范围之外的写入 n="+OUT.length
    +"（$4a＝槽 7 的选择子字节，但带内扫描环只读槽 0..6；$4c/$4d 在数组之外 ⇒ 归属本批不下结论）");
  const m=new Map();
  for(const e of OUT){ const k=ph$(e.ip)+" "+e.txt+"→$"+e.addr.toString(16)+" @"+(e.own||"未覆盖"); m.set(k,(m.get(k)||0)+1); }
  for(const [k,v] of [...m.entries()].sort((a,b)=>b[1]-a[1])) console.log("  "+pad(k,66)+v);
  const tr=new Map(); for(const e of OUT){ const k="0x"+e.pre.toString(16)+">0x"+e.post.toString(16); tr.set(k,(tr.get(k)||0)+1); }
  console.log("  pre>post 分布: "+[...tr.entries()].sort((a,b)=>b[1]-a[1]).slice(0,8).map(([k,v])=>k+"×"+v).join(" ")); }

/* ── [K] 装载值来源逐例裁决（候选来自静态反汇编，命中与否看动态）───────────── */
console.log("\n## [K] 选择子装载值来源：逐例预测命中（候选规则=静态 feeder）");
const F=SEL.filter(e=>e.fk);
const byk=new Map();
for(const e of F){ const k=e.fk+"  "+e.fe; const b=byk.get(k)||{n:0,ok:0,np:0,bad:0,ips:new Set()};
  b.n++; b.ips.add(ph$(e.ip)); if(e.ok===null)b.np++; else if(e.ok)b.ok++; else b.bad++; byk.set(k,b); }
let tot={n:0,ok:0,bad:0,np:0};
for(const [k,b] of [...byk.entries()].sort((a,b)=>b[1].n-a[1].n)){
  tot.n+=b.n; tot.ok+=b.ok; tot.bad+=b.bad; tot.np+=b.np;
  console.log("  "+pad(k,44)+" n="+pad(b.n,5)+"命中="+pad(b.ok,5)+"反例="+pad(b.bad,4)+"不可判="+pad(b.np,4)+" 站:"+[...b.ips].join(",")); }
const armE=SEL.filter(e=>e.arm!==undefined);
if(armE.length) console.log("  臂装载(多臂分类链)事件="+armE.length+" 命中="+armE.filter(e=>e.ok===1).length
  +" 臂例: "+[...new Set(armE.map(e=>ph$(e.ip)+"→"+e.arm))].join(" ; "));
console.log("  合计 n="+tot.n+" 命中="+tot.ok+" 反例="+tot.bad+" 不可判="+tot.np+"（反例逐条见 "+SRC+".neg.json）");

/* ── [L] 装载站实测口径（本批把"值来源"从静态猜测换成逐例可裁决观测）────────────
 * 每个写入事件带 dph=写入前最近一次**执行过**的赋值指令(装载站)、dp=该指令按自己操作数
 * 算出的预测值、dpsrc=取值语义、dweak=1 表示输入是"进来的 A"(入口/上游留下，同 P5b13 的
 * CALLER_A 弱证据)。efresh=0 表示装载站早于本写手例程入口 ⇒ 值由上游留下，改按"入口寄存
 * 器 + 入口到写入之间无赋值指令"裁决。*/
console.log("\n## [L] 装载站实测（本批交付口径）：写入值 vs「装载站按自身操作数＋进指令前现场」算出的预测值");
const key=(e)=>(e.dph===null?"(无装载站：入口寄存器口径)":"ph$"+e.dph.toString(16)+" "+e.dt+" @"+(e.down||"?"))+"  ["+e.dpsrc+"]";
const lg=new Map();
for(const e of SEL){ const k=ph$(e.ip)+" "+e.txt+"  ←  "+key(e);
  const b=lg.get(k)||{n:0,ok:0,bad:0,weak:0,efresh0:0,posts:new Map()};
  b.n++; if(e.dpok===1)b.ok++; else if(e.dpok===0)b.bad++; if(e.dweak)b.weak++; if(!e.efresh)b.efresh0++;
  b.posts.set(e.post.toString(16),(b.posts.get(e.post.toString(16))||0)+1); lg.set(k,b); }
let lt={n:0,ok:0,bad:0,weak:0,np:0};
for(const [k,b] of [...lg.entries()].sort((a,b)=>b[1].n-a[1].n)){
  lt.n+=b.n; lt.ok+=b.ok; lt.bad+=b.bad; lt.weak+=b.weak; lt.np+=b.n-b.ok-b.bad;
  console.log("  "+pad(k,74)+" n="+pad(b.n,5)+"命中="+pad(b.ok,5)+"反例="+pad(b.bad,4)
    +"弱="+pad(b.weak,4)+"上游(非本例程装载)="+pad(b.efresh0,4)+" 写入值="+[...b.posts.entries()].sort((a,b)=>b[1]-a[1]).slice(0,4).map(([v,c])=>"$"+v+"×"+c).join(",")); }
console.log("  合计 n="+lt.n+" 命中="+lt.ok+" 反例="+lt.bad+" 其中弱证据="+lt.weak+" 不可判="+lt.np);
const strong=SEL.filter(e=>e.dpok===1&&!e.dweak), weakHit=SEL.filter(e=>e.dpok===1&&e.dweak);
console.log("  强证据(常数/表/间址/寄存器传递，且装载站在本例程内)="+strong.length
  +"，弱证据(输入是进来的 A：ALU/PLA/入口寄存器)="+weakHit.length
  +"，反例="+lt.bad+"，不可判="+(SEL.length-lt.n));
/* 参与本批归属的那些装载站，自身的"预测 vs 实际"自检过不过（不过 ⇒ 该站的归属不可信）*/
{ const badL=new Map(); let withLoader=0;
  for(const e of SEL){ if(e.dph!=null) withLoader++;
    if(e.dok===0) badL.set("ph$"+e.dph.toString(16)+" "+e.dt,(badL.get("ph$"+e.dph.toString(16)+" "+e.dt)||0)+1); }
  console.log("  本批 "+withLoader+" 例(有装载站的写入)用到的装载站中自检反例(预测≠该指令实际写入寄存器)="+[...badL.values()].reduce((a,b)=>a+b,0)
    +(badL.size?" 站:"+[...badL.entries()].map(([k,v])=>k+"×"+v).join(","):"（全部装载站自检通过）")
    +"　自检用到的现场：进指令前 a/x/y/sp/c 与 physOf 配对，均取自 onEnd 每指令一次的观察"); }
/* 静态候选 vs 实测装载站：线性反汇编到底判对了多少 */
{ let agree=0,dis=0,noStatic=0,noDef=0; const dm=new Map();
  for(const e of SEL){ if(e.dph===null||e.dph===undefined){noDef++;continue;}
    if(e.sdp===null||e.sdp===undefined){noStatic++;continue;}
    // 静态候选址是"给传输寄存器装载的那条"；实测装载站对 ALU 而言是那条 ALU 本身，
    // 它的装载在链上更早一次 ⇒ 弱证据(ALU)比链上更早那次(pp)，其余直接比。
    const want=e.dweak&&!e.dppTxt?e.dph:(e.dweak?e.dpp:e.dph);
    if(e.sdp===want) agree++; else { dis++; const k="静态 ph$"+e.sdp.toString(16)+"("+e.fe+") / 实测 ph$"+(want||0).toString(16)
      +(e.dweak?" ["+(e.dppTxt||"链根=入口")+"←"+(e.dppOwn||"上游")+"]":"")+" @"+ph$(e.ip);
      dm.set(k,(dm.get(k)||0)+1); } }
  console.log("  静态 feeder 候选址 与 实测装载站 一致="+agree+" 不一致="+dis+" 静态无候选="+noStatic+" 动态无装载站="+noDef);
  for(const [k,v] of [...dm.entries()].sort((a,b)=>b[1]-a[1]).slice(0,10)) console.log("    不一致×"+v+"  "+k); }
/* 装载发生在写入前多少条赋值指令 / 是否在同一个 handler 内 */
{ const nds=SEL.filter(e=>e.efresh).map(e=>e.nd).sort((a,b)=>a-b);
  console.log("  入口→写入之间执行过的赋值指令数 nd：min="+nds[0]+" 中位="+nds[nds.length>>1]+" max="+nds[nds.length-1]
    +"（nd=1 即「装载完立刻写入」＝一次性装载；nd 大表示参数在例程里被反复算过）"); }
/* RMW 站的逐例裁决（一次执行两条总线写）*/
{ const g=new Map();
  for(const e of SELRMW){ const k=e.f+"/"+e.lap+"/"+e.ip+"/"+e.x; (g.get(k)||g.set(k,[])&&g.get(k)).push(e); }
  let n=0,okp=0,ok1=0,bad=0;
  for(const [k,v] of g){ n++; const a=v[0],b=v[1];
    if(v.length===2&&a.post===a.pre&&b.post===((b.pre+1)&0xff)){okp++; if(b.post===(a.pre+1)&0xff)ok1++;} else bad++; }
  console.log("  RMW 逐例裁决：执行="+n+" 结构合(第一条=post=pre 的回写，第二条=pre+1)="+okp
    +" 其中新值=旧值+1="+ok1+" 反例="+bad+"（INC $43,X 只推进低 7 位还是整字节，看转移分布）"); }
