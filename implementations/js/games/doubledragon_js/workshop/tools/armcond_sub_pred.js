"use strict";
/* P5b61 分析层：把动态层的每次调用交给解释器**独立复算**，再逐字段对拍。
 * 对拍字段（一条都不许省，缺字段＝该次调用降为无证人）：
 *   C1 返回进位 C（＝臂走不走的那一位）
 *   C2 从哪条 rts 返回（根自己的收口）
 *   C3 返回时 A/Z/N/V/Y
 *   C4 内部 rts 地址序列（叶子调用与返回腿的全序＝整条内部路径，不止最终结果）
 *   C5 写入清单（机器 watch 变化 ⇄ 模型 dirty，双向：谁多写谁少写都算失配）
 *   C6 循环游标恒等（★只用机器侧读数＋静态规格，不经模型）：
 *        自然收口腿 => owner 闸访问次数 = 静态循环宽度 且 出口 $19 = 循环上界
 *        采纳腿（循环内就地返回）=> 访问次数 = 出口 $19 - 起点 + 1 且 出口 $19 < 上界
 *      首版把这条写成"次数恒等于宽度"，于是三条采纳腿调用被误判成失配（带 1 一条／带 3 两条）。
 *      采纳＝提前返回，扫的槽位数本来就少于宽度：不是机器不守规矩，是判据写错了。
 *   C7 叶子收口的进位语义（模型侧 ⇄ 静态 sec/clc 分类）：pass 收口必须 C=1、reject 必须 C=0
 * 无证人降级（★环境事实，不是本批的失败）：外来写／$8000+ 写／嵌套重入／X 越出 watch 宽
 *   => 该次调用的入口快照不再充分，从对拍里剔除并单独计数；只有"进入对拍的调用为零"才算失败。
 *   首版把降级计数当硬失败，带 1／带 3 因此假红（21／72 笔外来写各只属 1／3 次调用）。
 * 覆盖口径（与"一致率"分开报，不许互相冒充）：
 *   路径覆盖＝本带见过的 leaf 签名种数；rts 覆盖＝本带见过的收口 rts／名册 rts 总数；
 *   阶段推进计数（来自**机器自己的** leaf 序列，不用模型）＝多少调用过了守护、过了叶判、进了距离闸。
 * 纪律：不命名 R-MOVE-2／R-MOVE-3、不连 Game::tick()、不给任何玩法语义。
 * 用法: node tools/armcond_sub_pred.js --band 0 --jsonl /tmp/p61_probe0.jsonl [--pinout /tmp/p61_pred0.json] */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const bi=NUM(arg("--band","0"));
const SS=require("./selector_static.js");
const {SPEC}=require("./armcond_sub_spec.js");
const {interp,memFromSnapshot}=require("./armcond_sub_model.js");
const WATCH=SPEC.watch.list.map((s)=>parseInt(s.slice(1),16));
if(SPEC.bad.length) throw new Error("静态规格 bad 非空，分析层拒绝出结论："+JSON.stringify(SPEC.bad));
const recs=fs.readFileSync(arg("--jsonl","/tmp/p61_probe.jsonl"),"utf8").split("\n").filter(Boolean)
  .map((l)=>JSON.parse(l));
const calls=recs.filter((r)=>r.t==="C");
/* 臂归属：jsr 压的返回址＝jsr+2（rts 取回后 +1 ⇒ 下一条）；与动态层 ret0 同口径 */
const ARMBYRET=new Map();
for(const a of SPEC.arms){ const jsr=parseInt(a.jsrLog.slice(4),16);
  ARMBYRET.set("log$"+((jsr+2)&0xffff).toString(16),a); }
/* 消费判定的分支：jsr 之后紧跟的那条相对分支（静态形态推导；形态不符就登记，不硬套）*/
const RECH=new Map(); for(const r of SPEC.reachable) if(r.mn) RECH.set(parseInt(r.log.slice(4),16),r);
const CONSUME=new Map(); const consumePass=[]; const consumeBad=[];
for(const r of SPEC.reachable){ if(!r.mn||r.mn!=="jsr") continue;
  const jsr=parseInt(r.log.slice(4),16), nx=RECH.get((jsr+r.len)&0xffff);
  if(nx&&/^b(c[cs]|eq|ne|mi|pl|vc|vs)$/.test(nx.mn||""))
    CONSUME.set(nx.log,{jsr:"log$"+jsr.toString(16),target:r.log,br:nx.log});
  else if(nx&&nx.mn==="rts") consumePass.push({jsr:"log$"+jsr.toString(16),target:r.log,
    note:"jsr 之后直落 rts＝进位原样透传（quad_params_load 尾的 pair_dist_gate 是这一型）"});
  else consumeBad.push({jsr:"log$"+jsr.toString(16),next:nx?nx.mn:"不可达",
    why:"既不是相对分支也不是 rts＝消费形态未知，不许替它编一个"}); }
/* 阶段推进（只用机器自己的 leaf 序列，独立于模型）*/
const LEAFRTS={ /* 叶子例程的收口 rts（静态算出，不手抄）：每个叶子的归属段内的 rts */ };
for(const f of SPEC.fam){ const r=SS.routineByName.get(f.name); if(!r) continue;
  const set=[]; for(const q of SPEC.reachable){ if(q.mn!=="rts") continue;
    const ph=parseInt(q.ph.slice(3),16); if(r.spans.some(([lo,hi])=>ph>=lo&&ph<hi)) set.push(q.log); }
  LEAFRTS[f.log]=set; }
const STAGES=[["ownerGate","log$85f9"],["idGate1618","log$862a"],["idGate12","log$863b"],["quadLoad","log$8648"],["distGate","log$867b"]];
/* 静态 pass/reject 收口（sec→rts / clc→rts；由静态层推导，不手抄地址）*/
const PRS=SPEC.passRtsOf, RRS=SPEC.rejectRtsOf, RTSCLS=SPEC.rtsClass;
const setOf=(o)=>new Set(Object.values(o||{}));
const PASSR=new Map(STAGES.map(([n,lg])=>[n,setOf(PRS[lg])]));
const REJR =new Map(STAGES.map(([n,lg])=>[n,setOf(RRS[lg])]));
const OWNERT=new Map([["ownerGate",new Set([...setOf(PRS["log$85f9"]),...setOf(RRS["log$85f9"])])]]);
const LEX=SPEC.loopExit, LR=SPEC.loopRange;
for(const r of SPEC.roots){ if(!LEX[r.log]||!LR[r.log])
  throw new Error("静态规格缺根 "+r.log+" 的循环出口结构或循环宽度＝C6 没有证人，不许继续"); }
if((SPEC.loopExitBad||[]).length||(SPEC.rtsClassBad||[]).length)
  throw new Error("静态层循环出口/收口分类 bad 非空："+JSON.stringify(SPEC.loopExitBad)+JSON.stringify(SPEC.rtsClassBad));
const stageOfLeafSet=(leaf)=>{ const s=new Set(leaf.slice(0,leaf.length-1));
  const hit=(leafLog)=>LEAFRTS[leafLog]&&LEAFRTS[leafLog].some((q)=>s.has(q));
  const out={}; for(const [nm,lg] of STAGES) out[nm]=hit(lg)?1:0; return out; };
/* ── 主循环 ─────────────────────────────────────────────────────────────── */
const R={band:bi,tape:arg("--tape","未登记（没给 --tape）"),calls:calls.length,rows:0,
  drop:{foreign:0,mmc:0,nested:0,xOut:0,modelBad:0,noField:0},
  dropFrames:{foreign:[],mmc:[]},badReasons:{},cmp:{"C1":0,"C2":0,"C3":0,"C4":0,"C5":0,"C6":0,"C7":0},ok:0,
  byRoot:{},byArm:{},stage:{},funnel:{},leafSig:{},rtsSeen:{},stepsMax:0,armIdxSeen:{},mismatch:[],
  shortCircuit:0,c6cls:{},adopts:[],envFacts:{foreignIp:{},foreignAt:{},mmcAt:{}},c7cls:{},noFieldWhy:null};
const bump=(tab,k,n)=>{ tab[k]=(tab[k]||0)+n; };
for(const rc of calls){
  /* 环境旁证：不论这次调用是否被降级，先把分布登记下来（只登记地址/IP，不解释语义）*/
  for(const w of (rc.foreign||[])){ bump(R.envFacts.foreignIp,w.ip,1); bump(R.envFacts.foreignAt,"$"+w.a,1); }
  for(const k of Object.keys(rc.mmcAt||{})) bump(R.envFacts.mmcAt,k,rc.mmcAt[k]);
  const dropKey=rc.foreign?"foreign":(rc.mmc?"mmc":(rc.nested?"nested":(rc.xOut?"xOut":null)));
  if(dropKey){ R.drop[dropKey]++; if(R.dropFrames[dropKey]&&R.dropFrames[dropKey].length<12)
    R.dropFrames[dropKey].push(rc.f); continue; }
  if(!rc.done||!rc.rts||typeof rc.snap!=="string"){ R.drop.noField++; continue; }
  /* ★快照宽度自检：快照长度必须＝watch 名册的 2 倍（每字节两个 hex 字符）。
   * 首版不查长度：被截短的快照只要这次调用没读到尾部那几个单元格，就一路静默通过（电池抓到）。
   * 长度不合＝记录残缺或采集器与规格版本错位，一律降成"字段缺"，不许参与对拍。*/
  if(rc.snap.length!==WATCH.length*2){ R.drop.noField++;
    R.noFieldWhy="snap 宽度 "+(rc.snap.length/2)+"B ≠ watch "+WATCH.length+"B（f="+rc.f+"）"; continue; }
  const root=parseInt(rc.root.slice(4),16);
  const mem=memFromSnapshot(rc.snap,WATCH);
  mem.setReg({a:rc.a,x:rc.x,y:rc.y,c:rc.c,z:rc.z,n:rc.n,v:rc.v});
  const got=interp(root,mem,{});
  if(got.bad.length){ R.drop.modelBad++; for(const b of got.bad){
      const k=b.replace(/:[0-9a-f$]+$/,""); R.badReasons[k]=(R.badReasons[k]||0)+1; } continue; }
  R.rows++; R.stepsMax=Math.max(R.stepsMax,got.steps);
  const miss=[];
  if(got.end.c!==rc.postC) miss.push({k:"C1",m:"c",model:got.end.c,machine:rc.postC});
  if(got.rts!==rc.rts) miss.push({k:"C2",m:"rts",model:got.rts,machine:rc.rts});
  for(const [f,mk] of [["a","postA"],["z","postZ"],["n","postN"],["v","postV"],["y","postY"]])
    if(got.end[f]!==rc[mk]) miss.push({k:"C3",m:f,model:got.end[f],machine:rc[mk]});
  if(JSON.stringify(got.leaf)!==JSON.stringify(rc.leaf)) miss.push({k:"C4",m:"leaf",
    model:got.leaf.length+"/"+got.leaf.slice(0,12).join(","),
    machine:rc.leaf.length+"/"+rc.leaf.slice(0,12).join(",")});
  /* C5 写迹逐条对（地址,值,发写指令）——拿"净变化"比是类目错误：4→4 的写机器看不见，
   * 净变化也看不出"值对但不是模型说的那条指令写的"。只有写迹对得上才叫复算到位。*/
  const mt=got.writes.map((x)=>[x.a,x.v,x.pc].join("/"));
  /* 机器侧记的是物理址＋已推进的 PC；换算成逻辑址再比（本族只在物理槽 6 的 $8000 窗口）*/
  const p2l=(ph)=>"log$"+SS.p2log(parseInt(String(ph).replace(/^ph\$/,""),16)).toString(16);
  const wt=(rc.wtrace||[]).map((x)=>["$"+x[0],x[1],p2l(x[2])].join("/"));
  if(mt.join(" ")!==wt.join(" ")){
    let k=0; while(k<Math.min(mt.length,wt.length)&&mt[k]===wt[k]) k++;
    miss.push({k:"C5",m:"wtrace",at:k,model:mt.slice(k,k+4).join(" ")||"(无)",
      machine:wt.slice(k,k+4).join(" ")||"(无)",nModel:mt.length,nMachine:wt.length}); }
  /* C6 循环游标恒等：只用机器侧读数（owner 闸收口次数＋出口时刻的 $19）＋静态规格，不经模型。
   * 三条腿分开：guard＝入口守护短路（没进循环）／loop＝循环走完的自然收口／adopt＝采纳腿就地返回。*/
  const ex=LEX[rc.root], rg=LR[rc.root], ownSet=OWNERT.get("ownerGate");
  const own=rc.leaf.filter((q)=>ownSet.has(q)).length;
  const p19=rc.postSide?rc.postSide.$19:null, pre19=rc.preSide?rc.preSide.$19:null;
  const isLoop=(rc.rts===ex.loopRts), isAdopt=(ex.adoptRts||[]).includes(rc.rts);
  const leg=(!isLoop&&!isAdopt)?"unknown":(own===0&&rc.leaf.length===1?"guard":(isAdopt?"adopt":"loop"));
  R.c6cls[rc.root+"/"+leg]=(R.c6cls[rc.root+"/"+leg]||0)+1;
  if(leg==="unknown") miss.push({k:"C6",m:"exitLeg",model:"自然收口 "+ex.loopRts+" 或采纳腿 "
    +JSON.stringify(ex.adoptRts),machine:rc.rts});
  else if(p19===null&&pre19===null) miss.push({k:"C6",m:"postSide$19 缺读数"});
  else if(leg==="guard"){ if(p19!==pre19) miss.push({k:"C6",m:"guard 腿 $19 被改",pre:pre19,post:p19});
    R.shortCircuit++; }
  else if(leg==="loop"){ if(own!==rg.width||p19!==rg.bound) miss.push({k:"C6",m:"loopRtsIdentity",
      own:[rg.width,own],p19:[rg.bound,p19],note:rg.note}); }
  else { if(!(p19>=rg.start&&p19<rg.bound)||own!==p19-rg.start+1) miss.push({k:"C6",m:"adoptIdentity",
      p19Range:[rg.start,rg.bound-1],p19Machine:p19,ownMachine:own,ownExpect:(p19===null?null:p19-rg.start+1)});
    R.adopts.push({f:rc.f,slot:rc.slot,root:rc.root,arm:rc.ret0,rts:rc.rts,own,p19,
      idx:(ARMBYRET.get(rc.ret0)||{}).idx||null}); }
  /* C7 叶子收口的进位语义：模型在某条收口返回的进位＝静态 sec/clc 分类（透传收口只登记）*/
  for(let i=0;i<got.leaf.length;i++){ const cl=(RTSCLS[got.leaf[i]]||{}).cls||"未分类";
    R.c7cls[cl]=(R.c7cls[cl]||0)+1;
    if(cl==="pass"&&got.leafC[i]!==1) miss.push({k:"C7",m:"pass 收口返回进位 0",rts:got.leaf[i],at:rc.leaf[i]});
    else if(cl==="reject"&&got.leafC[i]!==0) miss.push({k:"C7",m:"reject 收口返回进位 1",rts:got.leaf[i],at:rc.leaf[i]});
    else if(cl==="未分类") miss.push({k:"C7",m:"收口不在静态分类里",rts:got.leaf[i]}); }
  if(miss.length){ if(R.mismatch.length<24) R.mismatch.push({f:rc.f,root:rc.root,slot:rc.slot,arm:rc.ret0,miss});
    for(const x of miss) R.cmp[x.k]=(R.cmp[x.k]||0)+1; } else R.ok++;
  /* 归属与覆盖 */
  R.byRoot[rc.root]=R.byRoot[rc.root]||{calls:0,c1:0,ok:0,rts:{},arms:{}};
  const b=R.byRoot[rc.root]; b.calls++; if(rc.postC) b.c1++; if(!miss.length) b.ok++;
  b.rts[rc.rts]=(b.rts[rc.rts]||0)+1; b.arms[rc.ret0]=(b.arms[rc.ret0]||0)+1;
  const arm=ARMBYRET.get(rc.ret0); const ak=arm?(arm.jsrLog+"→"+arm.routine):rc.ret0+"/名册外";
  R.byArm[ak]=R.byArm[ak]||{calls:0,c1:0,adoptIdx:arm?arm.idx:null};
  R.byArm[ak].calls++; if(rc.postC) R.byArm[ak].c1++;
  if(rc.postC) R.armIdxSeen[ak+"/"+arm.idx]=(R.armIdxSeen[ak+"/"+arm.idx]||0)+1;
  R.leafSig[rc.root+"/"+rc.leaf.join(">")]=(R.leafSig[rc.root+"/"+rc.leaf.join(">")]||0)+1;
  for(const lg of rc.leaf) R.rtsSeen[lg]=(R.rtsSeen[lg]||0)+1;
  const st=stageOfLeafSet(rc.leaf); for(const [nm,lg] of STAGES){
    const k=rc.root+"|"+nm; R.stage[k]=R.stage[k]||{reach:0,adopt:0};
    if(st[nm]) R.stage[k].reach++; }
  /* 每根"最深阶段"计数 */
  const order=["ownerGate","idGate1618","idGate12","distGate"];
  let deep=null; for(const nm of order) if(st[nm]) deep=nm;
  const dk=rc.root+"|"+(deep||"未进入任何叶子"); R.stage[dk+"_deep"]=(R.stage[dk+"_deep"]||0)+1;
  /* 判定漏斗：★全部只用机器自己的 leaf 序列——调用数＝pass 收口＋reject 收口出现次数，
   * 通过数＝pass 收口（sec→rts）出现次数。模型不参与漏斗，只被 C1..C7 对拍。*/
  const fk=rc.root; R.funnel[fk]=R.funnel[fk]||{};
  for(const [nm,lg] of STAGES){ const ps=PASSR.get(nm), rj=REJR.get(nm);
    /* 透传型族（quad_params_load 自己不放 sec/clc，进位原样交给调用方）：
     * 它没有 pass/reject 收口，calls 只能数它自己的 rts；pass 对它无意义，标 passthrough。*/
    const pth=(LEAFRTS[lg]||[]).filter((q)=>(RTSCLS[q]||{}).cls==="passthrough");
    let calls=0,pass=0; for(const q of rc.leaf){ if(ps.has(q)){ calls++; pass++; }
      else if(rj.has(q)) calls++; else if(pth.includes(q)) calls++; }
    R.funnel[fk][nm]=R.funnel[fk][nm]||{calls:0,pass:0,passRts:[...ps],rejectRts:[...rj],
      passthroughRts:pth.length?[...pth]:undefined};
    R.funnel[fk][nm].calls+=calls; R.funnel[fk][nm].pass+=pass; } }
/* 零样本收口 rts（名册里有、本带没见过）＝OBS，不写成"不会走到" */
const rtsRoster=SPEC.reachable.filter((r)=>r.mn==="rts").map((r)=>r.log);
const rtsZero=rtsRoster.filter((q)=>!R.rtsSeen[q]);
/* sortk：递归按键排序，**数组保持数组**（首版把数组当字典排序，归档里全是 {"0":…} 假字典）*/
const sortk=(o)=>{ if(Array.isArray(o)) return o.map((x)=>sortk(x));
  if(o&&typeof o==="object"){ const r={}; for(const k of Object.keys(o).sort())
    r[k]=(o[k]&&typeof o[k]==="object")?sortk(o[k]):o[k]; return r; } return o; };
R.rtsZero=rtsZero; R.consumeBad=consumeBad; R.consumePass=consumePass;
R.coverage={leafSigRoots:Object.keys(R.leafSig).length,rtsSeen:Object.keys(R.rtsSeen).length,
  rtsRoster:rtsRoster.length};
if(arg("--pinout",null)) fs.writeFileSync(arg("--pinout"),JSON.stringify(sortk(R),null,1)+"\n");
console.log("band="+bi+" tape="+R.tape+"  调用记录="+R.calls+"  进入对拍="+R.rows+
  "  证人比例="+(R.calls?((100*R.rows/R.calls).toFixed(1)):"0")+"%");
console.log("  降级＝环境事实（入口快照不充分，不算本批失败）="+JSON.stringify(R.drop)+
  "  降级帧样本="+JSON.stringify(R.dropFrames));
console.log("  C1..C7 失配="+JSON.stringify(R.cmp)+"  ⇒ 全字段一致调用="+R.ok+"/"+R.rows);
console.log("  按根="+JSON.stringify(Object.keys(R.byRoot).sort().map((k)=>k+":"+
  R.byRoot[k].calls+"(C1="+R.byRoot[k].c1+")").join(" ")));
console.log("  按臂站="+JSON.stringify(Object.keys(R.byArm).sort().map((k)=>k+"×"+R.byArm[k].calls+
  (R.byArm[k].c1?"(采纳"+R.byArm[k].c1+")":"")).join(" ")));
console.log("  臂被采纳（C=1）次数="+JSON.stringify(R.armIdxSeen)+
  "  ⇒ 未采纳的臂索引="+JSON.stringify([...new Set(SPEC.arms.map((a)=>a.idx))].filter((x)=>!Object.keys(R.armIdxSeen).some((k)=>k.endsWith("/"+x)))));
console.log("  判定漏斗（★纯机器侧：pass/calls＝sec→rts 收口次数／pass+reject 收口次数；模型不参与漏斗）="+
  JSON.stringify(Object.keys(R.funnel).sort().map((k)=>k+" "+Object.keys(R.funnel[k]).sort()
    .map((g)=>g+":"+R.funnel[k][g].pass+"/"+R.funnel[k][g].calls).join(","))));
console.log("  C6 三条腿分类="+JSON.stringify(Object.keys(R.c6cls).sort().map((k)=>k+"="+R.c6cls[k]).join(" "))+
  "  入口守护短路（guard 腿，本带样本）="+R.shortCircuit);
console.log("  采纳腿明细（f/槽/根/臂站/收口/扫过槽数/出口$19/装载索引）="+JSON.stringify(R.adopts));
console.log("  C7 收口进位语义分类计数（pass/reject/passthrough）="+JSON.stringify(R.c7cls));
console.log("  环境旁证分布（只登记不解释）外来写 IP="+JSON.stringify(sortk(R.envFacts.foreignIp)));
console.log("    外来写目标="+JSON.stringify(sortk(R.envFacts.foreignAt))+
  "  $8000+ 写地址="+JSON.stringify(sortk(R.envFacts.mmcAt)));
console.log("  最深进入（机器 leaf 序列独立算；进入≠通过）="+JSON.stringify(Object.keys(R.stage).filter((k)=>/_deep$/.test(k)).sort().map((k)=>k+"="+R.stage[k]).join(" ")));
console.log("  覆盖：内部路径签名种数="+R.coverage.leafSigRoots+
  "  rts 收口见到="+R.coverage.rtsSeen+"/"+R.coverage.rtsRoster+
  "  零样本收口="+JSON.stringify(rtsZero)+"（OBS：本带没证人，不等于不会走到）");
console.log("  步数上限触点：最大步数="+R.stepsMax+"  消费判定点登记="+CONSUME.size+" 进位透传型="+consumePass.length+" 形态不合="+consumeBad.length);
if(R.mismatch.length){ console.log("  ★失配样本（前 "+R.mismatch.length+" 条）：");
  for(const x of R.mismatch.slice(0,8)) console.log("    f="+x.f+" "+x.root+" slot="+x.slot+" "+JSON.stringify(x.miss)); }
/* FAIL 只登记"本批量具/规格的问题"：对拍失配、模型报 bad、记录字段缺、消费形态不合、零证人。
 * 外来写与 $8000+ 写是运行环境事实（NMI 一类抢占会动同一批零页复用位）：
 * 它们让**那几次调用**失去证人资格，已经从对拍里剔除并单独计数；
 * 只有把它们全部剔除后一条证人都剩不下（rows=0，下一行抓）才算失败。*/
const FAIL=[];
/* 逐条判据分开登记（"对拍失配 N" 这种合并串会让电池分不清是谁抓的）*/
for(const k of Object.keys(R.cmp).sort()){ if(!R.cmp[k]) continue;
  const kk=k.toUpperCase();
  const what=[]; for(const m of R.mismatch){ const w=m.miss.filter((x)=>x.k.toUpperCase()===kk)
      .map((x)=>x.m).join("+"); if(w&&what.indexOf(w)<0) what.push(w); }
  FAIL.push(kk+" 失配 "+R.cmp[k]+" 项="+(what[0]||"")+(what.length>1?"…":"")); }
if(R.drop.modelBad) FAIL.push("模型无证人 "+R.drop.modelBad);
if(R.drop.noField) FAIL.push("记录字段缺 "+R.drop.noField);
if(consumeBad.length) FAIL.push("消费判定点形态不合 "+consumeBad.length);
if(!R.rows) FAIL.push("进入对拍的调用为零（降级 "+JSON.stringify(R.drop)+" 之后没证人）");
if(R.drop.xOut) FAIL.push("X 越出 watch 宽 "+R.drop.xOut);
console.log("  FAIL="+JSON.stringify(FAIL));
