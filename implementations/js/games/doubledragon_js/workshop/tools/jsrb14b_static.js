"use strict";
/* P5b80 静态勘正取证：`jsr $b14b` 的调用点名册与「逐 bank 副本」这件事到底成不成立
 * （纯静态，零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，
 *  implementations/rust/** 零改动，golden／idiom／契约不动，sabotage 区零改动零 stage，不跑机器）。
 *
 * 本批只答一条问题：**指向 log $b14b（`hit_target_gate_b14b` 本体）的静态调用点究竟有几条，
 * 以及 P5b79 §2 登记的"bank7 另有 5 条 jsr $b14b／全 PRG phys 副本 16 份"这两句话站不站得住。**
 *
 * 起因＝P5b79 §2 那条 ★新静态发现。该批的 `logTargetsTo()` 把「目标逻辑址==本体逻辑址」的
 * **一切分支目标**（含 beq/bne 这类非调用指令）都计入调用点名册；而静态对齐下逻辑址 $b14b
 * 由 16 个物理候选址共享（奇 unit→$A000 窗口），逻辑名相同≠物理归属 ⇒ bank7
 * `demo_record_match_f110` 内 5 条目标为 `ph$1f14b` 的相对分支（beq×4＋bne×1）被登记成
 * 「bank7 另有 5 条 jsr $b14b」，16 个同名候选又被叫成「全 PRG phys 副本 16 份」。
 * ★相对分支的目标本来就在物理址空间里：`p + 2 + rel` 就是目标物理址，判归属要用它。
 *
 * 机理两条修正（都是本批工具实测推翻本批开工前的初判，不是抄谁）：
 *  ① 初判说「`&0xffff` 截断臆造出逻辑址」——被否证：p2log 只依赖 bit0..14（低 13 位偏移
 *     ＋unit 奇偶＋pair%4 窗口），`&0xffff` 全保留 ⇒ 截断对 p2log 是恒等变换
 *     （已证 spans 内物理目标 ≥$10000 的 1960 条相对分支，截断前后 p2log 逐条核对 0 条不同）。
 *     臆造的根因是两个独立错误叠加：非调用相对分支混进调用点名册；逻辑址跨 bank 不唯一。
 *  ② 初判说「P5b79 比 16 字节才报出 16 份副本」——也被否证：按 16 字节口径重跑仍只剩
 *     1 份一致（其余 15 份首字节即不同）。P5b79 原句「16 份副本、1 份一致」本身自相矛盾；
 *     根因是**先按逻辑名碰撞命名「副本」、再去比字节**，不是比对长度问题。
 *
 * 五条链（全部现算，不抄归档）：
 *  S1 字节型：全 PRG 扫 `20 <lo> <hi>`（jsr abs 的机器码），按"已证 spans 内＋指令边界对齐"分类
 *  S2 解码遍历：逐条例程 span 从段首走指令流，jsr/jmp abs 取**解码后的 16 位操作数**、
 *     相对分支取**物理址目标 p+2+rel**，两张名册都只收真正指向本体的条目
 *  S3 旧口径复现：把上面那行错误算式原样跑一遍，逐址现算反汇编＋宿主＋与本体全文比对
 *  S4 副本口径：p2log(ph)==$b14b 的 16 个候选位置逐份与本体 **193 字节全文**比对（P5b79 只比了 16 字节）
 *  S5 影响面：已证 spans 内相对分支总数／物理目标 ≥$10000（旧算式会截断）的条数／逐条核对
 *  S6 连带核对：本体与消费侧两段现算反汇编与 P5b79 归档 p5b79_disasm.txt 逐字节相同
 * 口径：站点键一律物理址 `ph$xxxxx`；判据打印与判定同源；样本 0 是归属结论（降 OBS 不占退出码）。 */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2), arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const MV=(n)=>argv.includes(n);
const SS=require("./selector_static.js"); const P=SS.P;
const H5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
const H4=(n)=>"$"+Number(n).toString(16).padStart(4,"0");
const BODY=0x0b14b, BODYEND=0x0b20c, BODYLEN=BODYEND-BODY;   /* spans [[45387,45580]] */
const LOGT=0x0b14b, JSROPC=0x20, CALLSITE=0x0ad6b, FAKETGT=0x1f14b;   /* 臆造条目共同的物理目标（demo_record_match_f110 体内） */
const BR=new Set(["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"]);
const rel=(v)=>v<128?v:v-256;
const decAt=(ph)=>{ try{ return SS.dec(ph); }catch(e){ return null; } };
const FAIL=[], OBS=[];
const DROP=(id)=>{ const tag=id.split(" ")[0].toLowerCase(); return argv.some((a)=>a==="--drop-"+tag); };
const ck=(id,ok,msg,empty)=>{ if(DROP(id)) return;
  if(empty){ OBS.push(id+"（样本 0＝归属结论：全 ROM 没有这种样本）"); return; }
  if(!ok) FAIL.push(id); console.log((ok?"PASS ":"FAIL ")+id+"  "+msg); };
const L=(s)=>console.log(s);
const want=(v)=>SS.routineAt(v);

/* ── 指令边界表（已证 spans 内从段首走流）─────────────────────────────── */
const insn=new Set(); const walkFail=[];
for(const r of SS.routines) for(const [lo,hi] of (r.spans||[])){
  let p=lo, guard=0;
  while(p<hi&&p<P.length&&guard++<400000){ const d=decAt(p);
    if(!d||!(d.len>0)){ walkFail.push(H5(p)); p++; continue; }
    insn.add(p); p+=d.len; } }

/* ── S1 字节型名册 ───────────────────────────────────────────────────── */
const byteHits=[]; const bytePairs=[];
for(let i=0;i+3<=P.length;i++){
  if(P[i]===JSROPC&&P[i+1]===(LOGT&0xff)&&P[i+2]===(LOGT>>8)) byteHits.push(i);
  if(P[i]===(LOGT&0xff)&&P[i+1]===(LOGT>>8)) bytePairs.push(i); }
const byteAligned=byteHits.filter((i)=>insn.has(i));
const byteOwned=byteHits.filter((i)=>!!SS.routineAt(i));
const byteCoincide=byteHits.filter((i)=>!insn.has(i));

/* ── S2 解码遍历名册（正确算式）────────────────────────────────────────── */
const absRoster=[], relRoster=[], absNear=[];
for(const r of SS.routines) for(const [lo,hi] of (r.spans||[])){
  let p=lo, guard=0;
  while(p<hi&&p<P.length&&guard++<400000){ const d=decAt(p);
    if(!d||!(d.len>0)){ p++; continue; }
    if((d.mn==="jsr"||d.mn==="jmp")&&d.md==="a"){ const t=d.abs;
      if(t===LOGT) absRoster.push({from:p,mn:d.mn,own:r.name,samePair:((p>>14)===(BODY>>14))});
      else if(t>=LOGT-2&&t<=LOGT+2) absNear.push({from:p,mn:d.mn,tgt:H4(t),own:r.name}); }
    if(d.md==="r"&&BR.has(d.mn)){ const t=p+2+rel(P[p+1]);
      if(t===BODY) relRoster.push({from:p,mn:d.mn,own:r.name}); }
    p+=d.len; } }

/* ── S3 旧口径复现（原样照抄 P5b79 那行算式）───────────────────────────── */
const p2log=SS.p2log;
const oldRoster=[];
for(const r of SS.routines) for(const [lo,hi] of (r.spans||[])){
  let p=lo, guard=0;
  while(p<hi&&p<P.length&&guard++<400000){ const d=decAt(p);
    if(!d||!(d.len>0)){ p++; continue; }
    let t=null;
    if(d.md==="r"&&BR.has(d.mn)) t=p2log((p+2+rel(P[p+1]))&0xffff);
    else if((d.mn==="jmp"||d.mn==="jsr")&&d.md==="a") t=d.abs;
    if(t===LOGT) oldRoster.push({from:p,mn:d.mn,own:r.name,
      physTgt:p+2+rel(P[p+1]),trunc:(p+2+rel(P[p+1]))&0xffff});
    p+=d.len; } }
const bogus=oldRoster.filter((c)=>!(absRoster.some((a)=>a.from===c.from)||relRoster.some((a)=>a.from===c.from)));
if(MV("--mv-oldbranch")) absRoster.push(...bogus.map((c)=>({from:c.from,mn:c.mn,own:c.own,samePair:false})));
   /* 变异：让旧口径的分支条目混进调用点名册（＝P5b79 缺陷复发）⇒ C3 两套推导必红 */

/* ── S4 副本口径：候选位置 193 字节全文比对 ───────────────────────────── */
const cands=[];
for(let ph=0;ph+BODYLEN<=P.length;ph++) if(p2log(ph)===LOGT){
  let pre=0; while(pre<BODYLEN&&P[ph+pre]===P[BODY+pre]) pre++;
  const d=decAt(ph);
  cands.push({ph,same:pre===BODYLEN,pre,own:want(ph)?want(ph).name:null,
    head:d?d.mn+" "+(d.md||""):"(dec 失败)",pair:ph>>14,unit:ph>>13}); }
const sameFull=cands.filter((c)=>c.same);
const pre16=cands.filter((c)=>c.pre>=16);
const same16=cands.filter((c)=>c.pre>=16);
if(MV("--mv-partial16")) sameFull.length=0;                 /* 变异：把全文比对退化成 P5b79 的 16 字节口径 */
const shortList=MV("--mv-partial16")?same16:sameFull;

/* ── S5 影响面：相对分支的物理目标越过 $10000 的条数 ──────────────────── */
let relTot=0, relTrunc=0, truncMismatch=0; const truncHist=new Map();
for(const r of SS.routines) for(const [lo,hi] of (r.spans||[])){
  let p=lo, guard=0;
  while(p<hi&&p<P.length&&guard++<400000){ const d=decAt(p);
    if(!d||!(d.len>0)){ p++; continue; }
    if(d.md==="r"&&BR.has(d.mn)){ relTot++; const t=p+2+rel(P[p+1]);
      if(t>=0x10000){ relTrunc++; const a=p2log(t), b=p2log(t&0xffff);
        if(a!==b) truncMismatch++;
        const k=H4(b)+"←"+H4(a); truncHist.set(k,(truncHist.get(k)||0)+1); } }
    p+=d.len; } }

/* ── S6 现算反汇编 vs P5b79 归档 ─────────────────────────────────────── */
const disOf=(lo,hi)=>{ let out=[],a=lo,g=0;
  while(a<hi&&g++<20000){ const d=decAt(a); if(!d){ out.push(H5(a)+"  (dec 失败)"); a++; continue; }
    out.push(H5(a)+"  "+d.text+"   len="+(d.len||1)); a+=Math.max(1,d.len||1); } return out.join("\n")+"\n"; };
const DISARC=path.join(W,"evidence/p5b79_disasm.txt");
let disSame="（归档缺失）", disBody=null;
if(fs.existsSync(DISARC)){ const arc=fs.readFileSync(DISARC,"utf8");
  const body=disOf(BODY,BODYEND+4);
  disBody=body.trim().split("\n").length;
  disSame=arc.includes(body.trimEnd())?"包含":"不包含"; }

/* ── 判据 ─────────────────────────────────────────────────────────────── */
L("[S1] 字节型 jsr abs $b14b（全 PRG 扫机器码 20 4b b1）");
L("     命中 "+byteHits.length+" 处："+byteHits.map(H5).join("／")+"；`4b b1` 字节对全 PRG 命中 "+bytePairs.length+" 处");
L("     已证 spans 内 "+byteAligned.length+"／宿主归属 "+byteOwned.length+"／非指令起点巧合 "+byteCoincide.length);
ck("C1 全 PRG jsr $b14b 字节命中唯一＝ph$0ad6b（P5b79 的调用点常量）",
  byteHits.length===1&&byteHits[0]===CALLSITE&&byteCoincide.length===0,
  `实得 ${byteHits.map(H5).join("／")||"（无）"}；非指令起点巧合 ${byteCoincide.length}`);
ck("C2 该唯一命中落在已证 spans 且指令边界对齐",
  byteAligned.length===1&&!!SS.routineAt(CALLSITE),
  `已证对齐 ${byteAligned.length}；宿主＝${want(CALLSITE)?want(CALLSITE).name:"（图外）"}`);
L("[S2] 解码遍历名册（jsr/jmp abs 取解码操作数；相对分支取物理址目标 p+2+rel）");
L("     指向 $b14b：绝对形 "+absRoster.length+" 条"+(absRoster.length?"＝"+absRoster.map((c)=>H5(c.from)+" "+c.mn+"@"+c.own).join("／"):"")
  +"；相对形 "+relRoster.length+" 条"+(relRoster.length?"＝"+relRoster.map((c)=>H5(c.from)+" "+c.mn+"@"+c.own).join("／"):""));
L("     操作数落在 $b14b±2 的邻近绝对站（排除「差一个字节读串」这类误读）："+(absNear.length?absNear.map((c)=>H5(c.from)+" "+c.mn+" "+c.tgt).join("／"):"（无）"));
ck("C3 两套独立推导相等（字节型已证对齐名册 ≡ 解码遍历绝对形名册）",
  byteAligned.length===absRoster.length&&byteAligned.every((i)=>absRoster.some((a)=>a.from===i)),
  `字节型 ${byteAligned.length}／解码遍历 ${absRoster.length}；来源不同＝机器码扫描 vs 逐条解码`);
ck("C4 相对分支里没有指向本体的调用点（正确算式＝物理址 p+2+rel）",relRoster.length===0,
  `已证 spans 内相对分支共 ${relTot} 条，其中物理目标==${H5(BODY)} 的 ${relRoster.length} 条`,relTot===0);
L("[S3] 旧口径复现：t=p2log((p+2+rel)&0xffff)（P5b79 logTargetsTo 原式）");
L("     旧算式名册 "+oldRoster.length+" 条；其中正确算式不认的（＝臆造条目）"+bogus.length+" 条");
for(const c of bogus){ const d=decAt(c.from); const cd=cands.find((x)=>x.ph===(c.physTgt&0x1fff)+(((c.physTgt>>13)&31)<<13));
  L("     ★"+H5(c.from)+" 现算反汇编＝"+(d?d.mn:"?")+"（目标物理址 "+H5(c.physTgt)+"，截断成 "+H4(c.trunc)
    +" 后 p2log 读数不变（新旧换算都＝"+H4(LOGT)+"）⇒ 臆造根因不是截断，是逻辑名 16 候选共享＋分支混进名册）；宿主＝"+(c.own||"（图外）")
    +"；该目标位置与本体前缀一致 "+(cd?cd.pre:"?")+" B／"+BODYLEN+" B"); }
ck("C5 臆造条目逐址现算都是非调用相对分支（beq/bne）、宿主都是 demo_record_match_f110、目标都是 ph$1f14b、且目标处与本体前缀一致 0 B",
  bogus.length>0&&bogus.every((c)=>{ const d=decAt(c.from); const t=c.physTgt;
    const cd=cands.find((x)=>x.ph===t);
    return d&&(d.mn==="beq"||d.mn==="bne")&&c.own==="demo_record_match_f110"
      &&t===FAKETGT&&!(t>=BODY&&t<BODYEND)&&(cd?cd.pre===0:false); }),
  `实得 ${bogus.length} 条：${bogus.map((c)=>H5(c.from)+"/"+(decAt(c.from)?decAt(c.from).mn:"?")).join("／")}`);
ck("C6 P5b79 记的五处地址与本轮复现逐址相同",
  bogus.map((c)=>c.from.toString(16)).join(",")==="1f112,1f118,1f11e,1f124,1f142"||bogus.length===0,
  `实得 ${bogus.map((c)=>H5(c.from)).join("／")||"（无）"}`,bogus.length===0);
L("[S4] 副本口径：p2log(ph)==$b14b 的候选位置逐份与本体全文比对（"+BODYLEN+" 字节）");
for(const c of cands) L("     "+H5(c.ph)+" unit"+c.unit+"/pair"+c.pair+" 前缀一致 "+(c.pre===BODYLEN?BODYLEN+" B＝全文一致":c.pre+" B")
  +" 首指令 "+c.head+" 宿主 "+(c.own||"（图外）"));
ck("C7 候选 "+cands.length+" 份里全文与本体一致的只有本体自己 ⇒ 不存在「逐 bank 副本」",
  cands.length===16&&shortList.length===1&&shortList[0].ph===BODY,
  `候选 ${cands.length} 份／全文一致 ${shortList.length} 份（${shortList.map((c)=>H5(c.ph)).join("／")||"（无）"}）；16 字节口径会报 ${pre16.length} 份`);
ck("C8 其余候选首字节即不同 ⇒「副本」命名不成立；16 字节口径重跑同样只剩 1 份 ⇒ P5b79 的错误不是比对长度，是先按逻辑名碰撞命名再去比字节",
  cands.filter((c)=>c.ph!==BODY).every((c)=>c.pre===0)&&pre16.length===1,
  `非本体候选 ${cands.length-1} 份的前缀一致长度：`+[...new Set(cands.filter((c)=>c.ph!==BODY).map((c)=>c.pre))].join("/")+" B；16 字节口径命中 "+pre16.length+" 份");
L("[S5] 影响面（旧算式还会波及哪些名册）");
L("     已证 spans 内相对分支 "+relTot+" 条；物理目标 ≥$10000（旧算式会截断）"+relTrunc+" 条；其中截断前后 p2log 不同 "+truncMismatch+" 条 ⇒ 0＝截断对 p2log 是恒等变换（推翻本批开工前的初判①）");
L("     p2log(截断后)←p2log(正确) 直方（前 8 项，左右全等＝恒等的逐值实证）："+JSON.stringify([...truncHist.entries()].sort((a,b)=>b[1]-a[1]).slice(0,8)));
ck("C9 截断对 p2log 恒等（截断前后不同＝0 条）⇒ 臆造机制不是截断，而是逻辑址歧义（16 候选共享 $b14b）＋相对分支混进调用点名册这两个独立错误",
  relTrunc>0&&truncMismatch===0,`物理目标 ≥$10000 共 ${relTrunc} 条，p2log 截断前后不同 ${truncMismatch} 条`,relTrunc===0);
L("[S6] 连带核对：本体反汇编现算 vs P5b79 归档 p5b79_disasm.txt");
L("     现算 "+(disBody||0)+" 行，归档 "+disSame+"；反汇编现算才准（P5b69 §6 第 19 条）");
ck("C10 本体反汇编未受本批影响（现算段在归档里逐字节存在）",disSame==="包含",
  `现算 ${disBody} 行，归档"${disSame}"`,disSame==="（归档缺失）");
if(walkFail.length) L("     注：指令流走不通的地址 "+walkFail.length+" 处（不计入名册）："+walkFail.slice(0,6).join(" "));
const pin={body:H5(BODY),bodyLen:BODYLEN,byteHits:byteHits.length,byteAligned:byteAligned.length,
  byteCoincide:byteCoincide.length,absRoster:absRoster.length,relRoster:relRoster.length,
  absNear:absNear.length,oldRoster:oldRoster.length,bogus:bogus.length,
  bogusSites:bogus.map((c)=>H5(c.from)),cands:cands.length,sameFull:shortList.length,pre16:pre16.length,
  relTot,relTrunc,truncMismatch,bogusTgtFake:bogus.filter((c)=>c.physTgt===FAKETGT).length,
  disBody:disBody||0,disSame};
if(MV("--mv-pinnumkey")) pin["7"]="注入";   /* 变异：往钉档塞全数字键 ⇒ 启动守卫必须抛 */
const assertPinShape=(o,pth)=>{ if(o&&typeof o==="object"&&!Array.isArray(o)) for(const k of Object.keys(o)){
  if(/^\d+$/.test(k)) throw new Error("钉档键是全数字（JSON 往返会变类型）："+pth+"."+k); assertPinShape(o[k],pth+"."+k); } };
assertPinShape(pin,"pin");
const PF=arg("--dump-pin",null); if(PF) fs.writeFileSync(PF,JSON.stringify(pin,null,1)+"\n");
L("OBS= "+JSON.stringify(OBS));
L("FAILtags= "+JSON.stringify(FAIL));
process.exit(FAIL.length?1:0);
