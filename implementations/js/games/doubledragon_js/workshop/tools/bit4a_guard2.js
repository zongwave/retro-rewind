"use strict";
/* P5b23 分析器：把 bit4a_guard.js 的四层事件压成「每条到达规则的一次可证伪裁决」。
 * 主问题：六个 bit7 置位站里那句 sta $4a,X 由什么条件到达。
 * 三层预测互相独立，逐层比对（**不要把任一层的结果当成另一层的证据**）：
 *   字段层 P_field  ＝ 入口现场 $43,X 的 bit7（state72 另加表项 ph$09ae1,Y）
 *   分支层 P_branch ＝ 站头那条 bmi 的 taken（＋state72 的 beq@ph$09aab taken）
 *   事件层 actual   ＝ 该次入口内写手站是否真的执行（写手指令壳）
 * 裁决口径：TP＝预测到达且到达；FP＝预测到达但没到达；FN＝预测不到但到达了；TN＝两者皆无。
 *   任何 FN 都直接否证静态层的「唯一通道＝闸门落空支」；任何 FP 都说明闸门之后还有第二条分支。
 * 另附：与 P5b22 已发表数对拍（bus.write 通道 vs 指令壳通道，两条独立观测路径）＋
 *       [G5] 帧末快照重放 bit7 0→1 多重集 ↔ 本站写手多重集 ＋ [L3] 干预对照。
 * 用法: node tools/bit4a_guard2.js /tmp/p5b23/g_play1.jsonl
 *      node tools/bit4a_guard2.js --base /tmp/p5b23/g_play1.jsonl --iv /tmp/p5b23/g_p1_ivA.jsonl */
const fs=require("fs"),path=require("path");
const SS=require("./selector_static.js");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const TBL72=0x09ae1;
const STATIONS=[
  {tag:"pose7a",nm:"pose7scale_a_87bf",entry:0x087bf,gate:0x087c1,leg:0x087ce,writer:0x087de,legFld:"$0316"},
  {tag:"pose7b",nm:"pose7scale_b_8803",entry:0x08803,gate:0x08805,leg:0x08812,writer:0x08822,legFld:"$0316"},
  {tag:"knock", nm:"knockback_state19_8e4c",entry:0x08e4c,gate:0x08e4e,leg:0x08e5a,writer:0x08e61,legFld:"$0316"},
  {tag:"initb", nm:"slot_init_tail_b_83ad",entry:0x083ad,gate:0x083af,leg:0x083b9,writer:0x083c9,legFld:"$0316"},
  {tag:"s58",   nm:"state58_arm_97cb",entry:0x097cb,gate:0x097cd,leg:0x097d7,writer:0x097e3,legFld:"$0325"},
  {tag:"s72",   nm:"state72_table_9a9e",entry:0x09a9e,gate:0x09aa0,leg:0x09ac6,writer:0x09ad0,legFld:"$0316",beq:0x09aab}];
const TAGS=new Map(STATIONS.map((s)=>[s.tag,s]));
const HEX=(n)=>"$"+n.toString(16);
const load=(p)=>fs.readFileSync(p,"utf8").trim().split("\n").filter((x)=>x.length).map((x)=>JSON.parse(x));
const phOf=(s)=>s?parseInt(String(s).replace("ph$",""),16):-1;
/* ── 单次运行的分析 ───────────────────────────────────────────────────────────── */
function analyze(file,label){ const ev=load(file);
  const per=(t,st)=>ev.filter((l)=>l.t===t&&(!st||l.st===st));
  console.log("\n################ "+label+"  ("+file+")  事件行="+ev.length+
    "  帧末快照="+per("F").length+" ################");
  /* [G0] 量具自检 */
  const wAttBad=ev.filter((l)=>l.t==="W"&&(!l.att||!l.att.ok)).length;
  const lAttBad=ev.filter((l)=>l.t==="L"&&(!l.att||!l.att.ok)).length;
  const c0set={}; for(const l of ev.filter((l)=>l.t==="W")) { const k=(l.c0&&l.c0.ph)||"?"; c0set[k]=(c0set[k]||0)+1; }
  const c0off=Object.keys(c0set).filter((k)=>k!=="ph$8065");
  console.log("[G0] 量具自检  采集器归属失败 W="+wAttBad+" L="+lAttBad+"（必须 0）  "+
    "写手第 0 层 caller 分布="+JSON.stringify(c0set)+
    (c0off.length?"   <<< 存在非扫描环通道 "+JSON.stringify(c0off):"（全部＝扫描环 ph$8065=jsr $80ad）"));
  /* 归属：分析层**独立重算**一遍（同站最近一次入口＋同 X＋同 sp），与采集器结论对拍 */
  const lastE=new Map(); const cases=new Map(); let reAttBad=0, attDiff=0, tailB=0; const gateUnatt=[];
  for(const l of ev){ if(l.t==="PK") continue;
    if(l.t==="E"){ const cs=cases.get(l.st)||[]; const c={st:l.st,id:l.id,X:l.X,sp:l.sp,ic:l.ic,f:l.f,lap:l.lap,
        e:l,legs:[],writers:[],gates:[],others:[]}; cs.push(c); cases.set(l.st,cs);
      lastE.set(l.st,{id:l.id,X:l.X,sp:l.sp}); continue; }
    if(!TAGS.has(l.st)) continue;
    const XX=(l.X!==undefined)?l.X:l.x;   // [B] 层记的是寄存器 x，[L]/[W] 记的是 X
    const e=lastE.get(l.st); const ok=!!e&&e.X===XX&&e.sp===l.sp;
    if(!ok){ /* 不属于本入口的分支事件：pose7scale_a 的 ph$87f1 段是**共架尾段**，被 pose7scale_b/c/d/
     * bfstate/refresh2 用 JMP 跳进来执行——事件本体在本站 spans 内、上下文却属兄弟例程，本来就不该
     * 归属到本站入口。只有**闸门地址**上的分支事件必须全部归属，否则＝闸门还有别的到达路径。*/
      if(l.t==="B"&&phOf(l.ph)!==TAGS.get(l.st).gate) tailB++;
      else if(l.t==="B") gateUnatt.push(l.st+"@f"+l.f);
      else reAttBad++;
      continue; }
    const cs=cases.get(l.st), c=cs[cs.length-1];
    if(l.t==="W"){ c.writers.push(l); } else if(l.t==="L"){ c.legs.push(l); }
    else if(l.t==="B"){ if(phOf(l.ph)===TAGS.get(l.st).gate) c.gates.push(l); else c.others.push(l); }
    const hadAtt=l.att?(l.att.ok?1:0):(l.t==="B"?null:(l.t==="W"?0:0));
    if(hadAtt!==null&&hadAtt!==(ok?1:0)) attDiff++; }
  console.log("[G0] 分析层独立重算归属：L/W 归属失败="+reAttBad+"  闸门分支事件无法归属="+gateUnatt.length+
    (gateUnatt.length?" "+gateUnatt.slice(0,6).join(","):"")+"  与采集器结论不一致="+attDiff+"（三项必须 0）"+
    "  [B] 层共架尾段事件（兄弟例程上下文，不归属本站入口）="+tailB);
  const seg={}; for(const l of ev.filter((l)=>l.t==="E")) seg[l.pcPost]=(seg[l.pcPost]||0)+1;
  console.log("[G0] 入口壳覆盖段的停点分布（量具性质：壳一路跑到下一个有壳的地址才停，不是规则）="+JSON.stringify(seg));
  /* 停点与决策前 bit7 的交叉表：如果每个站都是「bit7=0 的那批一律停在同一个址、bit7=1 的那批停在另一个址」，
   * 那么壳停点本身就成了一条**独立于分支钩**的机器见证（本批 ph$a026＝slot_reset_deactivate_8026 恒等于正腿）。*/
  const segB={}; for(const l of ev.filter((l)=>l.t==="E")){ const k=l.st+"|pcPost="+l.pcPost+"|入口前b7="+((l.v43>>7)&1);
    segB[k]=(segB[k]||0)+1; }
  console.log("[G0] 入口壳停点 × 决策前 bit7 交叉表="+JSON.stringify(segB));
  /* [G1] 分站到达表 ＋ 三层预测 */
  console.log("[G1] 分站到达表（E＝入口次数；正腿＝闸门落空的那次；TP/FP/FN/TN 以「该次入口内写手是否执行」为实际值）");
  console.log("  站      例程                       入口  闸跳/不跳  正腿L  写手W  | 字段层 P/F  | 分支层 P/F  | 两层一致  0→1写  腿装载值");
  const sum={TP:0,FP:0,FN:0,TN:0}; let gateBad=0, twice=0, legWdiff=0, gateMiss=0, agreeBad=0, snapBad=0;
  const cells=new Map(), cellsNoB7=new Map(); const setCount=new Map();
  for(const s of STATIONS){ const cs=cases.get(s.tag)||[];
    let nGate1=0,nGate0=0,nL=0,nW=0,TP=0,FP=0,FN=0,TN=0,agree=0,legv={},zeroOne=0;
    for(const c of cs){ const g=c.gates[0]; if(c.gates.length!==1) gateMiss++;
      const e=c.e;
      /* 字段层必须用**决策前现场**：E 行的 b7/l7 是采集器跑完入口壳之后读的，v43 才是 orig 之前读的。
       * 两者在本批两带 504 次入口上逐一相同（下面 gateBad 之外另设 snapBad 硬自检），但判据应当钉在
       * 「进入例程那一刻」而不是「壳停在哪之后」——正腿第一件事就是把 bit7 闩回去。*/
      if(((e.v43>>7)&1)!==e.b7||(e.v43&0x7f)!==e.l7) snapBad++;
      const b7=(e.v43>>7)&1, l7=e.v43&0x7f;
      if(g){ if((g.tk===1)!==(b7===1)) gateBad++; if(g.x!==e.X) gateBad++; }
      /* 字段层：bit7==0 ⇒ 到达；s72 再要求表项为 0 */
      let pf=(b7===0); if(s.tag==="s72"){ const Y=(e.vbf-0x12)&0xff; pf=pf&&(SS.P[TBL72+Y]===0); }
      /* 分支层：闸门未跳 ⇒ 到达；s72 再要求 beq 跳 */
      let pb=!!g&&g.tk===0;
      if(s.tag==="s72"){ const bq=c.others.find((x)=>phOf(x.ph)===s.beq); pb=pb&&!!bq&&bq.tk===1; }
      const act=c.writers.length>0; nW+=c.writers.length; nL+=c.legs.length;
      if(g) nGate1+=g.tk===1?1:0, nGate0+=g.tk===0?1:0;
      if(pf&&act) TP++; else if(pf&&!act) FP++; else if(!pf&&act) FN++; else TN++;
      if(pb&&act) TP===0&&0; /* 分支层单独记 */
      if(pf===pb) agree++; else agreeBad++;
      if(c.writers.length>1||c.legs.length>1) twice++;
      if((c.writers.length>0)!==(c.legs.length>0)) legWdiff++;
      for(const l of c.legs) legv[l.fld+":"+HEX(l.post)]=(legv[l.fld+":"+HEX(l.post)]||0)+1;
      for(const w of c.writers) if(((w.vpre>>7)&1)===0&&((w.vpost>>7)&1)===1) zeroOne++;
      /* 格子：同 (站,槽,选择子低7位,bit7) 内的结果必须一致 */
      const k1=s.tag+"|s"+e.X+"|l7="+l7+"|b7="+b7, k2=s.tag+"|s"+e.X+"|l7="+l7;
      for(const [mp,k] of [[cells,k1],[cellsNoB7,k2]]){ const v=mp.get(k)||{hit:0,miss:0};
        if(act) v.hit++; else v.miss++; mp.set(k,v); }
      const sk=s.tag+"|b7="+b7; const sv=setCount.get(sk)||{hit:0,miss:0};
      if(act) sv.hit++; else sv.miss++; setCount.set(sk,sv); }
    /* 分支层单独统计一遍（同一批 case 重跑，避免与字段层混在同一个计数器里）*/
    let bTP=0,bFP=0,bFN=0,bTN=0;
    for(const c of cs){ const g=c.gates[0]; let pb=!!g&&g.tk===0;
      if(s.tag==="s72"){ const bq=c.others.find((x)=>phOf(x.ph)===s.beq); pb=pb&&!!bq&&bq.tk===1; }
      const act=c.writers.length>0;
      if(pb&&act) bTP++; else if(pb&&!act) bFP++; else if(!pb&&act) bFN++; else bTN++; }
    sum.TP+=TP; sum.FP+=FP; sum.FN+=FN; sum.TN+=TN;
    console.log("  "+s.tag.padEnd(7)+" "+s.nm.padEnd(24)+String(cs.length).padStart(5)+
      String(nGate1).padStart(6)+"/"+String(nGate0).padEnd(6)+String(nL).padStart(6)+String(nW).padStart(6)+
      "  | TP"+TP+" FP"+FP+" FN"+FN+"  | TP"+bTP+" FP"+bFP+" FN"+bFN+"  | "+(cs.length-agree)+
      "/"+cs.length+"  "+String(zeroOne).padStart(4)+"  "+JSON.stringify(legv)); }
  console.log("  [G1] 决策前现场自检：入口前 v43 与壳后 b7/l7 不符="+snapBad+"（必须 0；不符＝字段层判据被入口壳污染）");
  console.log("  合计 字段层＋分支层混计 TP="+sum.TP+" FP="+sum.FP+"（必须 0＝预测到达但没到达）"+
    " FN="+sum.FN+"（必须 0＝存在预测之外的到达）  两层判据不一致="+agreeBad+"（必须 0）");
  console.log("  [G1] 结构自检：闸门分支未被观察的入口="+gateMiss+"  taken 与入口 bit7 不符="+gateBad+
    "  一次入口内腿/写手超过一次="+twice+"  腿与写手不同现="+legWdiff+"（全部必须 0）");
  /* [G2] 正反样本格子 */
  const mixOf=(mp)=>{ let mix=0,tot=0,ex=[]; for(const [k,v] of mp){ tot++; if(v.hit&&v.miss){ mix++; if(ex.length<4) ex.push(k+" "+JSON.stringify(v)); } }
    return {mix,tot,ex}; };
  const c1=mixOf(cells), c2=mixOf(cellsNoB7);
  console.log("[G2] 正反样本格子：格数="+c1.tot+"  同格既到达又不到达（混格）="+c1.mix+
    (c1.mix?" 例: "+c1.ex.join(" | "):""));
  console.log("       去掉 bit7 只看 (站,槽,选择子低7位) 后：格数="+c2.tot+"  混格="+c2.mix+
    (c2.mix?"  ⇒ 该粒度下「到达/不到达」无法由选择子低 7 位＋槽号区分，bit7 是唯一可见判别量":"  ⇒ 该粒度已能区分"));
  const arr=[]; for(const [k,v] of setCount) arr.push(k+" 到达"+v.hit+"/不到达"+v.miss);
  console.log("       分站×bit7 分布: "+arr.join("  "));
  /* [G7] 到达/不到达两组在**其它字段**上的分布：某个字段的取值集合若在两组里重叠，
   * 它就不能单独解释「这次入口到不到写手」。本批要正面量化「d（$0316/$0325）不参与到达资格」。*/
  const FLDS=["v316","v325","vbf","v0371","v044a","v361","v6c","v55","vc7","v3c","v369","v63"];
  console.log("[G7] 除 $43 bit7 之外各字段的区分力（同一字段的取值集合在到达/不到达两组里重叠＝该字段单独不能区分）");
  for(const st2 of STATIONS){ const cs=cases.get(st2.tag)||[]; if(!cs.length) continue;
    const hit=cs.filter((c)=>c.writers.length>0), miss=cs.filter((c)=>c.writers.length===0);
    const parts=[];
    for(const f of FLDS){ const A=new Set(hit.map((c)=>c.e[f])), B=new Set(miss.map((c)=>c.e[f]));
      if(A.size===0&&B.size===0) continue;
      const inter=[...A].filter((x)=>B.has(x)).length;
      parts.push(f+"{到达组"+(A.size?"["+[...A].map((x)=>HEX(x)).join("/")+"]":"[]")+
        " 不到达组"+(B.size?"["+ [...B].map((x)=>HEX(x)).join("/")+"]":"[]")+" 重叠="+inter+"}"); }
    console.log("   "+st2.tag+" 到达"+hit.length+"/不到达"+miss.length+"  "+parts.join(" ")); }
  /* [G3] state72 的第二道门 */
  const s72=cases.get("s72")||[];
  if(s72.length){ console.log("[G3] state72 表门专项（TBL9AE1[Y]，Y=$bf,X-$12）");
    for(const c of s72){ const e=c.e,Y=(e.vbf-0x12)&0xff,tv=SS.P[TBL72+Y];
      const bq=c.others.find((x)=>phOf(x.ph)===STATIONS[5].beq);
      console.log("   f"+e.f+" s"+e.X+" $43="+HEX(e.v43)+" $bf,X="+HEX(e.vbf)+" Y="+Y+
        " 表值="+HEX(tv)+" beq.tk="+(bq?bq.tk:"未执行")+" 写手="+
        (c.writers.length?("执行($4a "+HEX(c.writers[0].vpre)+"→"+HEX(c.writers[0].vpost)+")"):"未执行")); } }
  else console.log("[G3] state72 本带零入口（表门无样本，登记为未检验，不当作已验证）");
  /* [G4] 与 P5b22 已发表数对拍（bus.write 通道 vs 指令壳通道）*/
  const p5b22={play1:{"ph$87de":4,"ph$8e61":4,"ph$8822":3,"ph$83c9":1},
    advl3:{"ph$97e3":9,"ph$8822":4,"ph$9ad0":4,"ph$8e61":1}};
  const key=label.includes("advl3")?"advl3":(label.includes("play1")?"play1":null);
  let wByPh={}; for(const l of ev.filter((l)=>l.t==="W")){ const st=TAGS.get(l.st);
    const k="ph$"+st.writer.toString(16); const z1=(((l.vpre>>7)&1)===0&&((l.vpost>>7)&1)===1)?1:0;
    wByPh[k]=wByPh[k]||{exec:0,z1:0}; wByPh[k].exec++; wByPh[k].z1+=z1; }
  console.log("[G4] 与 P5b22 已发表数对拍（P5b22＝bus.write 观测的 0→1 置位次数；本批＝指令壳观测）");
  console.log("       本站写手统计="+JSON.stringify(wByPh));
  if(key){ const ref=p5b22[key]; let bad=0;
    for(const [k,v] of Object.entries(ref)){ const got=(wByPh[k]||{z1:0}).z1;
      if(got!==v) bad++; console.log("       "+k+" P5b22 置位="+v+"  本批 0→1="+got+(got===v?" 一致":"   <<< 不一致")); }
    for(const k of Object.keys(wByPh)) if(!(k in ref)) console.log("       "+k+" 本批 0→1="+wByPh[k].z1+"（P5b22 清单里没有＝需解释）");
    console.log("       对拍不一致数="+bad+"（必须 0）"); }
  /* [G5] 帧末快照重放 bit7 0→1 ↔ 本站写手 */
  const Fs=ev.filter((l)=>l.t==="F").sort((a,b)=>a.f-b.f);
  const wByFrame=new Map(); for(const l of ev.filter((l)=>l.t==="W")){
    if(((l.vpre>>7)&1)===0&&((l.vpost>>7)&1)===1){ const k=l.f+"|"+l.slot; wByFrame.set(k,(wByFrame.get(k)||0)+1); } }
  let miss=[],extra=new Map(wByFrame);
  for(let i=1;i<Fs.length;i++){ const a=Fs[i-1],b=Fs[i]; if(b.f!==a.f+1) continue;
    for(let s2=0;s2<7;s2++){ const p=(a.q4a[s2]>>7)&1,n=(b.q4a[s2]>>7)&1;
      if(p===0&&n===1){ const k=b.f+"|"+s2; if(extra.has(k)) extra.set(k,extra.get(k)-1); else miss.push(k); } } }
  const extraLeft=[...extra.entries()].filter(([,v])=>v>0).map(([k])=>k);
  console.log("[G5] 帧末快照重放：bit7 0→1 帧槽事件="+
    (Fs.length?Fs.length-1:0)+" 帧差 × 7 槽  找不到对应写手="+miss.length+(miss.length?" "+miss.slice(0,8).join(","):"")+
    "  写手有 0→1 但快照没体现="+extraLeft.length+(extraLeft.length?" "+extraLeft.slice(0,8).join(","):""));
  return {ev,cases}; }
/* ── L3 干预对照 ─────────────────────────────────────────────────────────────── */
function compare(baseF,ivF){ const B=load(baseF), I=load(ivF);
  const ivs=I.filter((l)=>l.t==="IV");
  console.log("\n################ [L3] 干预对照  base="+baseF+"  iv="+ivF+" ################");
  /* 持续干预会有几百次命中：只打印前 3 条与最后 1 条，别把整带 IV 事件灌进证据文件 */
  const oneIv=(l)=>"{"+l.st+" f"+l.f+" s"+l.X+" $"+l.fld+" "+l.op+" 0x"+l.val.toString(16)+
    " "+HEX(l.pre)+"→"+HEX(l.post)+"}";
  const briefIv=(a2)=>a2.length<=4?a2.map(oneIv).join(" ")
    :[oneIv(a2[0]),oneIv(a2[1]),oneIv(a2[2]),"…"," "+a2[a2.length-1].st+" f"+a2[a2.length-1].f+
      " s"+a2[a2.length-1].X+"（共 "+a2.length+" 次）"].join(" ");
  console.log("[L3] 干预事件 ="+ivs.length+(ivs.length?"  样例 "+briefIv(ivs):"   <<< 一次没命中＝假阴性（结论作废）"));
  if(!ivs.length) return;
  const sham=ivs.every((v)=>v.pre===v.post);
  console.log("[L3] "+(sham?"**假手术**（写入值等于原值）：整带应逐行不变":"**真干预**：按字段层预测该次入口的到达结果应翻转"));
  /* 整带逐行比较（剥掉 IV 行）
   * 量具勘误（本批踩到，与 P5b21 §2「IV 事件占 seq」同族、第二次踩）：IV 事件也占一个 seq ⇒
   * IV 之后每一行的 s 整体 +N。连 s 一起比会把「计数器位移」当成语义差异——首版对**假手术**
   * 报出 2406 行差异，而 2406 恰等于 IV 之前的行数，一眼可辨是位移不是分叉。
   * 正确口径：语义比较剥掉 s；s 序列单列自检（必须单调、偏移只允许落在 0..IV 行数）。*/
  const strip=(a)=>a.filter((l)=>l.t!=="IV");
  /* s＝seq（IV 占号，见上）；iv＝采集器给「本次入口动过手」打的标记位。
   * 这两项是**记录元数据**不是机器状态，剥出语义比较；但 iv 标记单独计数并与 IV 事件核对，
   * 免得把「真改出了别的东西」也一起剥掉。*/
  const norm=(l)=>{ if(!l) return "<缺行>"; const o={}; for(const k of Object.keys(l))
    if(k!=="s"&&k!=="iv") o[k]=l[k]; return JSON.stringify(o); };   // 真干预会让两边行数不等
  const diffKeys=(x,y)=>{ const a=JSON.parse(x),b=JSON.parse(y); const k=new Set([...Object.keys(a),...Object.keys(b)]);
    const out=[]; for(const kk of k) if(JSON.stringify(a[kk])!==JSON.stringify(b[kk])) out.push(kk+":"+JSON.stringify(a[kk])+"→"+JSON.stringify(b[kk])); return out; };
  const bs=strip(B), is=strip(I);
  let firstDiff=-1, diffRows=0;
  for(let i=0;i<Math.max(bs.length,is.length);i++){ const x=norm(bs[i]),y=norm(is[i]);
    if(x!==y){ diffRows++; if(firstDiff<0) firstDiff=i; } }
  const offSet=new Set(); let seqBack=0;
  for(let i=0;i<Math.min(bs.length,is.length);i++){ const d=is[i].s-bs[i].s; offSet.add(d); if(d<0) seqBack++; }
  const offBad=[...offSet].filter((d)=>d<0||d>ivs.length).length;
  const ivMarked=is.filter((l)=>l.iv).length;
  const ivMarkOk=ivMarked===ivs.length && I.filter((l)=>l.t==="IV").every((l)=>
    is.some((e)=>e.iv&&e.t==="E"&&e.st===l.st&&e.f===l.f&&e.X===l.X));
  console.log("[L3] 剥 IV 行后逐行比较（seq 字段剥出比较、单列自检）：base="+bs.length+" 行 iv="+is.length+
    " 行  首个差异行号="+(firstDiff<0?"无差异":firstDiff)+"  差异行数="+diffRows+
    "  s 偏移集合="+JSON.stringify([...offSet].sort((x,y)=>x-y).slice(0,5))+
    (offSet.size>5?"…（持续干预下偏移集合本就很大，只看越界与逆界）":"")+" 越界偏移="+offBad+" 逆序="+seqBack+
    "  iv 标记行="+ivMarked+"（应＝IV 事件数 "+ivs.length+"，且每次干预都能对上一条被标记入口="+
    (ivMarkOk?"是":"否")+"）（以上四项必须 0／是）");
  if(firstDiff>=0){ console.log("       首个差异行 "+firstDiff+" 不同的字段="+
    diffKeys(norm(bs[firstDiff]),norm(is[firstDiff])).slice(0,12).join(" ")); }
  /* [L3b] 逐次干预裁决（持续干预用得上）：每一次**动过手的入口**都必须按预测给出到达/不到达。
   * 归属口径＝该 E 行（带 iv 标记）到同站下一条 E 行之间的 seq 区间内是否出现 W。*/
  if(ivMarked){ const I2=I.filter((l)=>l.t!=="IV").sort((x,y)=>x.s-y.s);
    /* 干预后的**决策前现场**：字段＝43 时闸门读的就是 IV.post；字段＝bf 时闸门读 $43（未动，取
     * 入口快照 v43），二道门读表 TBL72[post-$12]。预测一律用干预后的值，不用基线值。*/
    /* 匹配口径＝(站,帧,槽)。IV 行的 seq 恰在被标记 E 行之后一条（入口钩里先 es=seq++ 再动手），
     * 所以不能用 seq 大小找它——首版拿 v.s<e2.s 匹配，531 次全部「无法给预测」＝假阴性。*/
    const ivAt=new Map(); for(const l of I.filter((x)=>x.t==="IV")){ const k=l.st+"|"+l.f+"|"+l.X;
      (ivAt.get(k)||ivAt.set(k,[]).get(k)).push(l); }
    const predOf=(iv,e)=>{ if(iv.fld==="43") return ((iv.post>>7)&1)===0;
      if(iv.fld==="bf") return ((e.v43>>7)&1)===0 && SS.P[TBL72+((iv.post-0x12)&0xff)]===0;
      return null; };
    let okArr=0,badArr=0,nextBad=0,noPred=0; const badEx=[];
    const esOf={}; for(const l of I2) if(l.t==="E"){ (esOf[l.st]=esOf[l.st]||[]).push(l); }
    for(const st2 of Object.keys(esOf)){ const arr=esOf[st2];
      for(let i=0;i<arr.length;i++){ const e2=arr[i]; if(!e2.iv) continue;
        const hi=i+1<arr.length?arr[i+1].s:Infinity;
        const w=I2.filter((l)=>l.t==="W"&&l.st===st2&&l.s>e2.s&&l.s<hi).length;
        const lg=I2.filter((l)=>l.t==="L"&&l.st===st2&&l.s>e2.s&&l.s<hi).length;
        const q=ivAt.get(st2+"|"+e2.f+"|"+e2.X)||[]; const iv=q.shift();
        const pred=iv?predOf(iv,e2):null;
        if(pred===null){ noPred++; continue; }
        const act=w>0;
        if(pred===act) okArr++; else { badArr++; if(badEx.length<6) badEx.push(st2+"@f"+e2.f+"s"+e2.X+"(预测到达="+pred+" 实际="+act+")"); }
        if(act!==(lg>0)) nextBad++; } }
    console.log("[L3b] 逐次干预裁决：被标记入口="+ivMarked+"  按预测命中="+okArr+
      "  预测落空="+badArr+(badEx.length?" "+badEx.join(","):"")+
      "  无法给预测="+noPred+"  腿/写手不同现="+nextBad+"（后三项必须 0）"+
      "  注：预测取**干预后的决策前现场**（不是基线值）"); }
  /* 分站事件计数对照 */
  const cnt=(a,t)=>{ const o={}; for(const l of a) if(l.t===t) o[l.st]=(o[l.st]||0)+1; return o; };
  for(const t of ["E","B","L","W"]) console.log("       "+t+" 计数 base="+JSON.stringify(cnt(B,t))+"  iv="+JSON.stringify(cnt(I,t)));
  /* 被干预的那次入口：现场＋预测＋实际 */
  const v=ivs[0];
  const pick=(a)=>a.filter((l)=>(l.t==="E"||l.t==="L"||l.t==="W")&&l.st===v.st&&l.f>=v.f&&l.X===v.slot).slice(0,3);
  console.log("[L3] 被干预站 "+v.st+" f"+v.f+" s"+v.slot+" 字段$"+v.fld+" "+v.op+" 0x"+v.val.toString(16)+
    "（"+HEX(v.pre)+"→"+HEX(v.post)+"）");
  console.log("       base 该站该槽 f≥"+v.f+" 的前 3 条入口/腿/写手="+JSON.stringify(pick(B).map((l)=>({t:l.t,f:l.f,v43:l.v43,v4a:l.v4a!==undefined?l.v4a:l.vpost,post:l.post}))));
  console.log("       iv   同上="+JSON.stringify(pick(I).map((l)=>({t:l.t,f:l.f,v43:l.v43,v4a:l.v4a!==undefined?l.v4a:l.vpost,post:l.post}))));
  /* 首个分叉帧 ＋ 同帧其它六槽 */
  const fb=(a)=>a.filter((l)=>l.t==="F"), bf=fb(B), ff=fb(I);
  const mapB=new Map(bf.map((l)=>[l.f,l])), mapI=new Map(ff.map((l)=>[l.f,l]));
  let fd=null,otherSame=null;
  for(const f of [...mapB.keys()].sort((x,y)=>x-y)){ const x=mapB.get(f),y=mapI.get(f); if(!y) continue;
    const da=x.q4a.map((a2,i)=>a2!==y.q4a[i]?i:-1).filter((i)=>i>=0);
    const d3=x.q43.map((a2,i)=>a2!==y.q43[i]?i:-1).filter((i)=>i>=0);
    if(da.length||d3.length){ fd={f,da,d3};
      otherSame={a:da.filter((i)=>i!==v.slot),b:d3.filter((i)=>i!==v.slot)}; break; } }
  console.log("[L3] 首个分叉帧="+(fd?("f"+fd.f+"  不同的 $4a 槽="+JSON.stringify(fd.da)+
    "  不同的 $43 槽="+JSON.stringify(fd.d3)+"  同帧其它六槽差异="+JSON.stringify(otherSame)):"整带无分叉"));
  console.log("[L3] 说明：分叉之后的计数含合法级联，不作单变量结论；单变量的只有「该次入口现场只有被干预的那一位不同」"+
    "＋「写手在该次入口内到达/不到达与预测一致」。"); }
const pos=argv.filter((a,i)=>!a.startsWith("--")&&!["--base","--iv"].includes(argv[i-1]));
if(pos.length&&!argv.includes("--base")){ for(const f of pos) analyze(f,path.basename(f).replace(/\.jsonl$/,"")); }
if(argv.includes("--base")) compare(arg("--base",""),arg("--iv",""));
