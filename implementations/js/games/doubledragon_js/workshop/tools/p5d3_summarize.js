"use strict";
/* P5d3 汇总（schema dd2-p5d3/v1）：RES 引脚级硬复位的生命周期与逐门 hook depth。
 * 输入＝6 带 × 4 件（control／teardown／inert／quiet）的 p5d3_res_pin 运行流
 *      ＋ control/teardown 两档 r2 复跑（E 复算腿）。
 *  J4 来路：producer/installer/static/tape sha⇄盘上件；带标签＋帧数＋mode＋门名册；
 *     resinj/segend 行数⇄事件数；quiet 件 resEvents=[]；inert 件 api=bus.requestReset。
 *  B 复位事实腿：sig 数＝1+事件数（inert＝1）；逐枚签名 sp==fd∧i==1∧pc==vec（开机复位同律）；
 *     注入帧⇄消费帧同帧；inert 只有开机一枚 sig＝"bus.requestReset 在本 board 是死 API"的证人。
 *  D depth 腿（P1-b 主证）：teardown 逐段逐门 rawDepth 只有 1 ∧ nested=0 ∧ origKind⊆pristine
 *     ∧ verifyInstalled 全链长 1 ∧ entryIsMine；control/quiet/inert 到站全 0 ∧ 全表钩数 0。
 *  A2 不换实例腿：逐 segend sameTable∧sameMem∧samePpu（RES 路＝同一台机器，这是与 boot() 路的分野）。
 *  K 审计腿：control/quiet/inert 每次审计全表钩数 0；teardown 每次审计钩数＝20 且 idiom 污染 0。
 *  R 拆钩腿：teardown 收尾 uninstall 20 行全写回 ∧ 拆完全表钩数 0 ∧ idiom 零污染。
 *  T 守恒腿：teardown Σ段到站＝tail 合计（逐门）；其余三件合计全 0。
 *  P 指纹腿：逐段 fp control⇄teardown 逐字段等（挂 20 钩不改行为）∧ quiet⇄inert 逐字段等
 *     （死 API 注入零影响＝B 腿 inert 无消费的行为面镜像）。
 *  E 复算腿：control／teardown × 六带 r1⇄r2 逐行等。
 *  X 交叉腿：quiet 件末段 fp＝p5d2 control 同带末 boot fp（跨仪器同条件同态：不挂钩带子从开机跑到 N）。
 *  S 登记腿（不判据）：逐事件 prg/prgSel 的"复位前⇄复位后首段末"迁移（游戏 init 重刷 mapper 的成像）。
 *  PIN：逐带实测钉（--dump-pin 回填），挡"判据全摘也绿"。
 * 用法：node p5d3_summarize.js --in /tmp/p5d3/r1 [--r2 DIR] [--p5d2 DIR] [--out base] [--bands ..] [--dump-pin] [--mutate f] */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); if(i>=0&&i+1>=argv.length) throw new Error("参数缺值 "+n); return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const IN=arg("--in","/tmp/p5d3/r1"), R2=arg("--r2","/tmp/p5d3/r2"), P5D2=arg("--p5d2","/tmp/p5d2/r1");
const OUT=arg("--out","evidence/p5d3_res_pin");
const MUT=arg("--mutate",""), DUMPPIN=argv.includes("--dump-pin");
const SKIP=new Set((process.env.P5D3_SKIP||"").split(",").filter(Boolean));
const sha=p=>crypto.createHash("sha256").update(fs.readFileSync(p)).digest("hex");
const TOOL=path.join(W,"tools","p5d3_res_pin.js"), INSTALLER=path.join(W,"tools","gate_installer.js");
const STATIC=path.join(W,"tools","paramlife_static.js");
const NAMES=["g245","g263","g26d","g317","g503","g110","g116","gnmi",
  "i1ff2d","i1ea7b","i1eb19","i1077b","i145a6","ib394",
  "n1ee25","n1fb41","n1eddb","n1fe72","n148e8","n1d842"];
/* 带表：名字／带路径／帧数／RES 事件帧（缺省注入表＝runner 同款） */
const ALLB=[["pause","tapes/tape_pause.json",3600,[2000]],
  ["over","tapes/tape_gameover.json",20300,[12000]],
  ["bossinj","evidence/p5b113_tape_bossinj_s3.json",60000,[34214]],
  ["play_l4","tapes/tape_play_l4.json",66000,[36434,60458]],
  ["play_l6","tapes/tape_play_l6.json",92000,[29986,55715,87693]],
  ["play_l8","tapes/tape_play_l8.json",96000,[38149,60843,86393]]];
const ONLY=arg("--bands","").split(",").filter(Boolean);
const BANDS=ONLY.length?ALLB.filter(b=>ONLY.includes(b[0])):ALLB;
if(!BANDS.length) throw new Error("--bands 取值都不认识");
const read=fp=>fs.readFileSync(fp,"utf8").trim().split("\n").map(l=>JSON.parse(l));
const bad=(leg,msg)=>{ if(SKIP.has(leg)) return; throw new Error(leg+" "+msg); };
const FILES={}; // FILES[band][label] = {rows,tail,sigs,segends,resinjs,end,quiet}
for(const [band,tp,fr,res] of BANDS){
  FILES[band]={};
  for(const label of ["control","teardown","inert","quiet"]){
    const fp=path.join(IN,label+"_"+band+".jsonl");
    if(!fs.existsSync(fp)) throw new Error("缺运行流 "+fp);
    const rows=read(fp);
    FILES[band][label]={rows,tail:rows.find(r=>r.t==="tail"),
      sigs:rows.filter(r=>r.t==="sig"),segends:rows.filter(r=>r.t==="segend"),
      resinjs:rows.filter(r=>r.t==="resinj"),end:rows.find(r=>r.t==="end"),
      runstart:rows.find(r=>r.t==="runstart")};
  }
}
const R2FILES={};
if(fs.existsSync(R2)) for(const [band] of BANDS) for(const label of ["control","teardown"]){
  const fp=path.join(R2,label+"_"+band+".jsonl");
  if(fs.existsSync(fp)) R2FILES[band+"|"+label]=fs.readFileSync(fp,"utf8");
}
/* —— J4 来路 —— */
if(!SKIP.has("J4")) for(const [band,tp,fr,res] of BANDS) for(const label of ["control","teardown","inert","quiet"]){
  const F=FILES[band][label],T=F.tail;
  if(T.producerSha!==sha(TOOL)) bad("J4",label+"/"+band+" producerSha≠盘上仪器");
  if(T.installerSha!==sha(INSTALLER)) bad("J4",label+"/"+band+" installerSha≠盘上 installer");
  if(T.staticSha!==sha(STATIC)) bad("J4",label+"/"+band+" staticSha≠盘上 static");
  if(T.tapeSha!==sha(path.join(W,tp))) bad("J4",label+"/"+band+" tapeSha≠带子");
  if(T.band!==band||T.frames!==fr) bad("J4",label+"/"+band+" 带标签/帧数不符");
  if(T.mode!=="control"&&T.mode!==label) bad("J4",label+"/"+band+" mode 不符");
  const want=label==="quiet"?[]:res;
  if(JSON.stringify(T.resEvents)!==JSON.stringify(want)) bad("J4",label+"/"+band+" resEvents≠"+JSON.stringify(want));
  if(T.gates!=="wide") bad("J4",label+"/"+band+" 门族不是 wide");
  if(JSON.stringify(T.gateNames.map(g=>g.n))!==JSON.stringify(NAMES)) bad("J4",label+"/"+band+" 门名册≠冻结名册");
  if(F.segends.length!==want.length+1) bad("J4",label+"/"+band+" segend 行数≠事件数+1");
  if(F.resinjs.length!==want.length) bad("J4",label+"/"+band+" resinj 行数≠事件数");
  const expSigs=label==="inert"?1:want.length+1;
  if(T.sigCount!==expSigs) bad("J4",label+"/"+band+" sigCount≠"+expSigs);
  if(F.sigs[0].kind!=="power-on") bad("J4",label+"/"+band+" 首枚 sig 不是开机复位");
}
/* —— SRC 同源腿（P5e10 新增）——
   J4 核"运行流里的 sha ⇄ **盘上**件"（改盘上仪器/带子会红）；本腿核"**六份运行流之间的 sha 互等**"
   （只改某一份流里的 sha 会红）。两条关系不同 ⇒ 摘掉 J4 之后"单份流的来路被改"仍有证人
   （＝blind_j4_sha_only 的第二腿）；反过来只重录盘上件而六份流没重跑 ⇒ 只有 J4 红、SRC 不红。
   口径＝互等而非"等于某个字面值"，故仪器换版不必改本腿（换版后六份流一起重跑即可）。 */
{ const seenSRC={};
  const noteSRC=(k,v,where)=>{ if(typeof v!=="string"||!v) return;
    if(seenSRC[k]===undefined) seenSRC[k]=[v,where];
    else if(seenSRC[k][0]!==v) bad("SRC",k+" 各件互等不符："+seenSRC[k][1]+"="+seenSRC[k][0].slice(0,12)+"… vs "+where+"="+v.slice(0,12)+"…"); };
  for(const [band] of BANDS){
    for(const label of ["control","teardown","inert","quiet"]){ const T=FILES[band][label].tail;
      noteSRC("producerSha",T.producerSha,label+"/"+band); noteSRC("installerSha",T.installerSha,label+"/"+band);
      noteSRC("staticSha",T.staticSha,label+"/"+band);
      /* tapeSha 按**带**互等（每带各有自己的带子），仪器 sha 三枚跨带互等（同一份仪器跑全部 24 份流） */
      noteSRC("tapeSha@"+band,T.tapeSha,label); }
    for(const label of ["control","teardown"]){ const raw=R2FILES[band+"|"+label]; if(!raw) continue;
      const t2=raw.trim().split("\n").map(l=>JSON.parse(l)).find(r=>r.t==="tail"); if(!t2) continue;
      for(const k of ["producerSha","installerSha","staticSha"]) noteSRC(k,t2[k],"r2:"+label+"/"+band);
      noteSRC("tapeSha@"+band,t2.tapeSha,"r2:"+label); } } }
/* —— B 复位事实 —— */
if(!SKIP.has("B")) for(const [band,tp,fr,res] of BANDS) for(const label of ["control","teardown","inert","quiet"]){
  const F=FILES[band][label],want=label==="quiet"?[]:res;
  if(F.sigs.length!==F.tail.sigCount) bad("B",label+"/"+band+" sig 行数≠tail.sigCount");
  for(const s of F.sigs){
    if(s.sp!=="fd") bad("B",label+"/"+band+" sig"+s.s+" sp="+s.sp+"≠fd（复位序三压栈）");
    if(s.i!==1) bad("B",label+"/"+band+" sig"+s.s+" i≠1（复位置 I）");
    if(s.pc!==s.vec) bad("B",label+"/"+band+" sig"+s.s+" pc≠复位向量");
  }
  for(let k=1;k<F.sigs.length;k++){
    const s=F.sigs[k];
    if(s.kind!=="res") bad("B",label+"/"+band+" sig"+s.s+" kind≠res");
    if(s.f!==want[k-1]) bad("B",label+"/"+band+" sig"+s.s+" 消费帧≠注入帧"+want[k-1]);
  }
  for(let k=0;k<F.resinjs.length;k++){
    const j=F.resinjs[k];
    if(j.f!==want[k]) bad("B",label+"/"+band+" resinj"+j.e+" 帧序不符");
    const wantApi=label==="inert"?"bus.requestReset":"cpu.resetPending";
    if(j.api!==wantApi) bad("B",label+"/"+band+" resinj"+j.e+" api≠"+wantApi);
  }
  if(label==="inert"&&F.sigs.length!==1) bad("B","inert/"+band+" 死 API 注入竟产生了复位消费");
}
/* —— D depth —— */
if(!SKIP.has("D")) for(const [band] of BANDS){
  for(const e of FILES[band].teardown.segends) for(const g of NAMES){
    const c=e.counters[g];
    if(Object.keys(c.rawDepth).some(k=>k!=="1")) bad("D","teardown/"+band+" seg"+e.s+" "+g+" 到站层数出现非 1");
    if(c.nested!==0) bad("D","teardown/"+band+" seg"+e.s+" "+g+" nested≠0");
    if(Object.keys(c.origKind).some(k=>k!=="pristine")) bad("D","teardown/"+band+" seg"+e.s+" "+g+" origKind 出现非 pristine");
  }
  const ve=FILES[band].teardown.segends[0].verifyInstalled;
  for(const e of FILES[band].teardown.segends) for(const row of e.verifyInstalled){
    if(row.layers!==1) bad("D","teardown/"+band+" seg"+e.s+" "+row.gate+" 链长≠1");
    if(!row.entryIsMine) bad("D","teardown/"+band+" seg"+e.s+" "+row.gate+" 表项不是自家钩");
  }
  for(const label of ["control","quiet","inert"]) for(const e of FILES[band][label].segends) for(const g of NAMES)
    if(e.counters[g].arrivals!==0) bad("D",label+"/"+band+" seg"+e.s+" "+g+" 不挂钩却有到站");
}
/* —— A2 不换实例 —— */
if(!SKIP.has("A2")) for(const [band] of BANDS) for(const label of ["control","teardown","inert","quiet"])
  for(const e of FILES[band][label].segends)
    if(!e.sameTable||!e.sameMem||!e.samePpu) bad("A2",label+"/"+band+" seg"+e.s+" 复位后实例件换了（table/mem/ppu）");
/* —— K 审计 —— */
if(!SKIP.has("K")) for(const [band] of BANDS){
  /* P5e10 第二证人（摘 A2 仍红）：A2 腿核的是"复位后是否换实例"这三枚旗标本身；
     本支核旗标与**另一枚独立读数**的关系——换了新实例（sameTable=false）那次审计的全表钩数必须 0，
     旗标说换了表、扫描却仍数到钩 ⇒ 两读数矛盾。（正对照下 sameTable 恒 true ⇒ 本支恒不触发。） */
  for(const label of ["control","teardown","inert","quiet"]) for(const e of FILES[band][label].segends)
    if(e.sameTable===false&&e.table.hooked!==0)
      bad("K",label+"/"+band+" seg"+e.s+" sameTable=false 却扫出钩（换了实例还带钩＝旗标与扫描矛盾） hooked="+e.table.hooked);
  for(const label of ["control","quiet","inert"]){
    const F=FILES[band][label];
    for(const e of [F.runstart,...F.segends]) if(e.table.hooked!==0) bad("K",label+"/"+band+" 不挂钩档全表钩数≠0");
    if(F.end.tableAfterRun&&F.end.tableAfterRun.hooked!==0) bad("K",label+"/"+band+" 不挂钩档收尾全表钩数≠0");
    for(const e of [F.runstart,...F.segends]) if(e.idiom.taintGen.length||e.idiom.taintOrig.length)
      bad("K",label+"/"+band+" 不挂钩档 idiom 侧出现污染");
    if(F.end.idiomAfterRun&&(F.end.idiomAfterRun.taintGen.length||F.end.idiomAfterRun.taintOrig.length))
      bad("K",label+"/"+band+" 不挂钩档收尾 idiom 侧出现污染");
  }
  /* 装钩发生在 runstart 行落盘之前那次审计之后 ⇒ runstart.table 是"装钩前"的读数（0），
     install.table 才是装完的读数（20）；此后每个审计点都该看见 20。 */
  const F=FILES[band].teardown;
  if(F.runstart.table.hooked!==0) bad("K","teardown/"+band+" 装钩前全表钩数≠0（runstart 审计点在 install 之前）");
  if(!F.runstart.install||F.runstart.install.table.hooked!==20) bad("K","teardown/"+band+" 装钩后全表钩数≠20");
  for(const e of F.segends) if(e.table.hooked!==20) bad("K","teardown/"+band+" seg"+e.s+" 运行中全表钩数≠20");
  if(F.end.tableAfterRun.hooked!==20) bad("K","teardown/"+band+" 收尾复扫全表钩数≠20");
  for(const e of [F.runstart,...F.segends]) if(e.idiom.taintGen.length||e.idiom.taintOrig.length)
    bad("K","teardown/"+band+" 硬复位路上 idiom 侧出现污染");
  if(F.end.idiomAfterRun&&(F.end.idiomAfterRun.taintGen.length||F.end.idiomAfterRun.taintOrig.length))
    bad("K","teardown/"+band+" 硬复位路收尾 idiom 侧出现污染");
}
/* —— R 拆钩 —— */
if(!SKIP.has("R")) for(const [band] of BANDS){
  const E=FILES[band].teardown.end;
  if(E.uninstall.length!==20) bad("R","teardown/"+band+" uninstall 行数≠20");
  for(const row of E.uninstall) if(row.layersAfter!==0||row.mineLeft) bad("R","teardown/"+band+" "+row.gate+" 拆后仍有钩");
  if(E.tableAfterUninstall.hooked!==0) bad("R","teardown/"+band+" 拆完全表钩数≠0");
  if(E.idiomAfterUninstall.taintGen.length||E.idiomAfterUninstall.taintOrig.length) bad("R","teardown/"+band+" 拆完 idiom 侧仍污染");
}
/* —— T 守恒 —— */
if(!SKIP.has("T")) for(const [band] of BANDS){
  for(const g of NAMES){
    let sum=0; for(const e of FILES[band].teardown.segends) sum+=e.counters[g].arrivals;
    if(sum!==FILES[band].teardown.tail.totalArrivals[g]) bad("T","teardown/"+band+" "+g+" Σ段≠tail 合计");
    for(const label of ["control","quiet","inert"])
      if(FILES[band][label].tail.totalArrivals[g]!==0) bad("T",label+"/"+band+" "+g+" 合计≠0");
  }
}
/* —— P 指纹 —— */
const fpeq=(a,b)=>{ for(const k of Object.keys(a)) if(a[k]!==b[k]) return k; return null; };
if(!SKIP.has("P")) for(const [band] of BANDS){
  const C=FILES[band].control.segends, T=FILES[band].teardown.segends;
  if(C.length!==T.length) bad("P",band+" control/teardown 段数不等");
  for(let k=0;k<C.length;k++){ const d=fpeq(C[k].fp,T[k].fp);
    if(d) bad("P",band+" seg"+k+" control⇄teardown 指纹差在 "+d); }
  /* inert（事件帧写死 API＝不复位）与 quiet（压根没有事件）都该是"从开机一路跑到带尾"的同一条轨迹；
     inert 多出来的只是事件帧上的一枚中间快照（不是复位边界）⇒ 本腿只比末态，不比段数。 */
  const Q=FILES[band].quiet.segends.at(-1), I=FILES[band].inert.segends.at(-1);
  const d2=fpeq(Q.fp,I.fp); if(d2) bad("P",band+" quiet⇄inert 末态指纹差在 "+d2);
}
/* —— E 复算 —— */
if(!SKIP.has("E")) for(const [band] of BANDS) for(const label of ["control","teardown"]){
  const key=band+"|"+label;
  if(!(key in R2FILES)) bad("E","缺 r2 复跑件 "+key);
  else{
    const a=fs.readFileSync(path.join(IN,label+"_"+band+".jsonl"),"utf8").trim().split("\n");
    const b=R2FILES[key].trim().split("\n");
    if(a.length!==b.length) bad("E",key+" 行数不等");
    for(let k=0;k<Math.min(a.length,b.length);k++) if(a[k]!==b[k]) bad("E",key+" 第"+k+"行不等");
  }
}
/* —— X 交叉（跨仪器同条件对读）——
   两件仪器的可比点＝**同一条未挂钩轨迹上的同帧快照**：
   判据 1（boots>1 的带）：p5d2 control 的 bootend b=1（第一次 boot() 之前＝未挂钩、还没换实例）
     ⇄ 本批 inert 的 segend s=0（事件帧只写死 API＝轨迹照旧）⇄ 本批 control 的 segend s=0。
   判据 2（boots===1 的带：整条轨迹同源）：p5d2 末 bootend ⇄ 本批 quiet 末段 ⇄ inert 末段。
   登记不判据（XDIV）：boots>1 的带上 p5d2 末 bootend 与本批末段的差字段清单——
     boot() 换实例（POWER 语义）重开一条轨迹，RES 线复位不换实例（实例/RAM 延续）⇒
     两边末态**本就该不同**，差字段清单正是这两条复位路分叉的成像（p5d3 的关键分野）。 */
const XDIV=[];
if(!SKIP.has("X")) for(const [band,tp,fr,res] of BANDS){
  const p=path.join(P5D2,"control_"+band+".jsonl");
  if(!fs.existsSync(p)){ bad("X","缺 p5d2 对照件 "+p); continue; }
  const rows=read(p), pt=rows.find(r=>r.t==="tail");
  const be=rows.filter(r=>r.t==="bootend");
  const I=FILES[band].inert.segends, Q=FILES[band].quiet.segends, C=FILES[band].control.segends;
  if(!be.length){ bad("X","p5d2/"+band+" 没有 bootend 行"); continue; }
  if(pt.boots!==be.length) bad("X","p5d2/"+band+" boots≠bootend 行数");
  if(pt.boots>1){
    if(pt.resetFrames[0]!==res[0]) bad("X",band+" 两件的首个复位帧不同："+pt.resetFrames[0]+"≠"+res[0]);
    let d=fpeq(be[0].fp,I[0].fp); if(d) bad("X",band+" p5d2boot1⇄inertseg0 同帧快照差在 "+d);
    d=fpeq(be[0].fp,C[0].fp); if(d) bad("X",band+" p5d2boot1⇄controlseg0 同帧快照差在 "+d);
    XDIV.push({band,p5d2Boots:pt.boots,p5d2ResetFrames:pt.resetFrames,resEvents:res,
      p5d2LastBootFrame:be.at(-1).f,lastSegFrame:Q.at(-1).f,
      diffFields:Object.keys(be.at(-1).fp).filter(k=>be.at(-1).fp[k]!==Q.at(-1).fp[k])});
  }else{
    if(be.length!==1) bad("X",band+" p5d2 boots=1 但 bootend 不止一枚");
    let d=fpeq(be.at(-1).fp,Q.at(-1).fp); if(d) bad("X",band+" p5d2末boot⇄quiet末 末态差在 "+d);
    d=fpeq(be.at(-1).fp,I.at(-1).fp); if(d) bad("X",band+" p5d2末boot⇄inert末 末态差在 "+d);
    XDIV.push({band,p5d2Boots:pt.boots,p5d2ResetFrames:pt.resetFrames,resEvents:res,
      p5d2LastBootFrame:be.at(-1).f,lastSegFrame:Q.at(-1).f,diffFields:[]});
  }
}
/* —— S 登记（不判据）—— */
const SREG=[];
for(const [band] of BANDS){ const T=FILES[band].teardown;
  for(let k=1;k<T.segends.length;k++) SREG.push({band,event:k-1,
    prgBefore:T.segends[k-1].prg,prgAfter:T.segends[k].prg,selAfter:T.segends[k].prgSel}); }
/* —— PIN ——（逐带 7 键 × 6 带＝42 枚**实测**钉；全部由 --dump-pin 从 42 份运行流回填，
   禁止按机理推算填数——p5d2 那批就因为在 PIN 里塞了推算值（pause/over 的末态 sha、no-teardown 起表枚数）
   而被实测打脸，见 HANDOFF 第二百一十五段的勘正）。仪器＝6 带 × {control,teardown,inert,quiet}
   ＋ control/teardown 的 r2 复跑；重放见 evidence/p5d3_res_pin_checksums.txt。
   fpLastCtrl_* ＝不挂钩档末段 fp.ramFbSha（RAM 低 2K＋帧缓冲的摘要）；
   prgBeforeEv0/prgAfterEv0 ＝首次 RES 复位前⇄后首段末的 MMC3 prg 槽位（游戏 init 自己重刷 mapper）。*/
const PIN={
  /* pause */
  sigs_pause:2,
  segs_pause:2,
  arr_teardown_g245_pause:2684,
  arr_teardown_gnmi_pause:4762,
  prgBeforeEv0_pause:"8,9,14,15",
  prgAfterEv0_pause:"12,13,14,15",
  fpLastCtrl_pause:"75ec0b578b8f0bc7fe803bf39ac6dad883f3d760cc01cac2970fdb07c3fe2554",
  fpLastCtrlCyc_pause:107209822,
  /* over */
  sigs_over:2,
  segs_over:2,
  arr_teardown_g245_over:19620,
  arr_teardown_gnmi_over:28947,
  prgBeforeEv0_over:"8,9,14,15",
  prgAfterEv0_over:"12,13,14,15",
  fpLastCtrl_over:"a0b1cbbeb8ffa65f4c9ab297a8fffdd618c826fc50109051ba8e4d05235b4a98",
  fpLastCtrlCyc_over:604544172,
  /* bossinj */
  sigs_bossinj:2,
  segs_bossinj:2,
  arr_teardown_g245_bossinj:49822,
  arr_teardown_gnmi_bossinj:111264,
  prgBeforeEv0_bossinj:"4,5,14,15",
  prgAfterEv0_bossinj:"12,13,14,15",
  fpLastCtrl_bossinj:"74b6fbb62c4fc0a982983217669fccab0e09c806667223d4f5d973d78f40e4eb",
  fpLastCtrlCyc_bossinj:1786830037,
  /* play_l4 */
  sigs_play_l4:3,
  segs_play_l4:3,
  arr_teardown_g245_play_l4:68451,
  arr_teardown_gnmi_play_l4:117928,
  prgBeforeEv0_play_l4:"12,13,14,15",
  prgAfterEv0_play_l4:"12,13,14,15",
  fpLastCtrl_play_l4:"35291a3c46443ef3446ff79cd0c2e3c313830eca5306bc04ae64ac0da8a1b69a",
  fpLastCtrlCyc_play_l4:1965513046,
  /* play_l6 */
  sigs_play_l6:4,
  segs_play_l6:4,
  arr_teardown_g245_play_l6:82596,
  arr_teardown_gnmi_play_l6:170024,
  prgBeforeEv0_play_l6:"4,5,14,15",
  prgAfterEv0_play_l6:"12,13,14,15",
  fpLastCtrl_play_l6:"89b442aca9f50f599e57519a9560e7c138b5398d6f2241f84847a4b0ce8a7f4a",  /* play_l8（P5e1 新增带；全部 --dump-pin 实测回填，2026-12-31）*/
  fpLastCtrlCyc_play_l6:2739806056,
  sigs_play_l8:4,
  segs_play_l8:4,
  arr_teardown_g245_play_l8:96092,
  arr_teardown_gnmi_play_l8:176108,
  prgBeforeEv0_play_l8:"12,13,14,15",
  prgAfterEv0_play_l8:"12,13,14,15",
  fpLastCtrl_play_l8:"0fce088edf2e5aec635e9b387b837eee6de847364e74a94cf5ace066124aa43f",
  fpLastCtrlCyc_play_l8:2858928067,
};
const measured={};
for(const [band] of BANDS){ const T=FILES[band].teardown, C=FILES[band].control;
  measured["sigs_"+band]=T.tail.sigCount;                    /* 复位枚数＝1＋注入数 */
  measured["segs_"+band]=T.segends.length;                   /* 段数＝事件数+1 */
  measured["arr_teardown_g245_"+band]=T.tail.totalArrivals.g245;
  measured["arr_teardown_gnmi_"+band]=T.tail.totalArrivals.gnmi;
  measured["prgBeforeEv0_"+band]=T.segends[0].prg;           /* 首次复位前的 mapper（S 登记面被钉住）*/
  measured["prgAfterEv0_"+band]=T.segends[1]?T.segends[1].prg:""; /* 游戏 init 重刷 mapper 的落点 */
  measured["fpLastCtrl_"+band]=C.segends.at(-1).fp.ramFbSha; /* 不挂钩档末态（RAM+帧缓冲）摘要 */
  measured["fpLastCtrlCyc_"+band]=C.segends.at(-1).fp.cyc;   /* P5e10：不挂钩档末态时钟——X 腿比的是
   跨仪器**整幅 fp**，此前没有任何一枚 PIN 键钉过末态时钟 ⇒ 四件同步改时钟的漂移（X 摘掉即无人问）
   现由本键兜住（＝blind_x_only 的第二腿）。 */
}
const PINKEYS=["sigs","segs","arr_teardown_g245","arr_teardown_gnmi","prgBeforeEv0","prgAfterEv0","fpLastCtrl","fpLastCtrlCyc"];
if(DUMPPIN){ console.log(JSON.stringify(measured,null,1)); process.exit(0); }
if(!SKIP.has("PIN")) for(const k of Object.keys(PIN))
  if(String(PIN[k])!==String(measured[k])) bad("PIN",k+" 钉="+PIN[k]+" 实测="+measured[k]);
for(const [band] of BANDS) for(const pfx of PINKEYS)
  if(!Object.prototype.hasOwnProperty.call(PIN,pfx+"_"+band)) bad("PIN","PIN 缺键 "+pfx+"_"+band);
if(MUT){ console.log("MUTATE ok legs ran"); process.exit(0); }
/* —— 产物 —— */
const doc={schema:"dd2-p5d3/v1",bands:BANDS.map(b=>b[0]),
  toolSha:{p5d3_res_pin:sha(TOOL),gate_installer:sha(INSTALLER),paramlife_static:sha(STATIC)},
  perBand:Object.fromEntries(BANDS.map(([band,tp,fr,res])=>{ const F=FILES[band];
    const std=(t,g)=>t.tail.totalArrivals[g];
    return [band,{frames:fr,res,
      sigs:F.teardown.tail.sigCount,segments:F.teardown.segends.length,
      arrivalsTeardown:Object.fromEntries(NAMES.map(g=>[g,F.teardown.tail.totalArrivals[g]])),
      lastFpEqual:{ctrl_vs_td:fpeq(F.control.segends.at(-1).fp,F.teardown.segends.at(-1).fp)===null,
        quiet_vs_inert:fpeq(F.quiet.segends.at(-1).fp,F.inert.segends.at(-1).fp)===null}}]; })),
  sreg:SREG,xdiv:XDIV,pin:PIN,legs:["J4","B","D","A2","K","R","T","P","E","X","PIN"]};
console.log("SUMMARIZE ok bands="+BANDS.map(b=>b[0]).join(","));
if(OUT){ fs.writeFileSync(path.isAbsolute(OUT)?OUT+".json":path.join(W,OUT+".json"),JSON.stringify(doc,null,1)+"\n");
  const md=["# P5d3 RES 引脚硬复位生命周期（schema dd2-p5d3/v1）","",
    "四档同一份仪器字节：control（不挂钩）／teardown（一次装钩贯穿跨 RES，收尾 uninstall）／inert（负对照：写 bus.requestReset 死 API）＋quiet（不带事件的对照跑）。","",
    "| 带 | RES 事件 | sigs | 段数 | teardown Σ到站(g245/gnmi/n1eddb) | ctrl⇄td fp | quiet⇄inert fp |","|---|---|---|---|---|---|---|"]
    .concat(BANDS.map(([band,tp,fr,res])=>{ const F=FILES[band];
      return "| "+band+" | "+res.join(",")+" | "+F.teardown.tail.sigCount+" | "+F.teardown.segends.length+
        " | "+F.teardown.tail.totalArrivals.g245+"/"+F.teardown.tail.totalArrivals.gnmi+"/"+F.teardown.tail.totalArrivals.n1eddb+
        " | ok | ok |"; }))
    .concat(["","## 判据","J4 来路 sha 族＋带/帧/mode/事件表/门名册；SRC 同源腿（P5e10 新增：六份运行流**之间**的 producer/installer/static sha 跨带互等＋tapeSha 按带互等——与 J4 的「运行流⇄盘上件」是两条不同关系）；B 复位事实（sig 数＝1+事件、sp=fd∧pc=vec∧i=1、同帧消费、inert 只有开机一枚）；D 逐段逐门 depth 恒 1∧nested 0∧origKind pristine∧control 类全 0；A2 复位后 table/mem/ppu 同一枚（不换实例）；K 审计点钩数（teardown=20／其余=0）＋idiom 零污染＋旗标⇄扫描互咬＝sameTable=false 则全表钩数必须 0（P5e10 给 A2 补的第二证人）；R 拆钩 20 行全写回＋拆完全表 0；T Σ段＝tail 合计；P 逐段指纹 ctrl⇄td 逐字段等 ∧ quiet⇄inert 末态等；E r1⇄r2 逐行；X 跨仪器同帧快照（boots>1 带比 p5d2boot1⇄seg0；boots=1 带比末态 quiet/inert）；PIN 实测钉（P5e10 加第 8 键 fpLastCtrlCyc_<band>＝不挂钩档末态时钟，给 X 补的第二证人）。","","## 只登记不作判据（声明盲区）","S 登记：逐事件 mapper prg 复位前⇄后迁移（游戏 init 重刷 mapper 的成像，本批只登记）；RAM 内容跨 RES 的逐字节 diff（本批只证同一块内存对象，不裁内容哪些被游戏 init 改写）；APU 通道跨 RES 状态；oracle（jsnes）对 RES 路未对拍——jsnes 无同粒度「只拉 RES 线」的原语，本批复核=instrumentation 层事实，不裁真机复位行为；inert 只证 bus.requestReset 在本 board 无消费者，不裁真机 RESET 按钮语义。",""].join("\n"),"\n");
  const SBLOCK=["## mapper 迁移登记（S 腿，只登记不判据）","",
    "| 带 | 事件 | 复位前 prg | 复位后首段末 prg | prgSel |","|---|---|---|---|---|"]
    .concat(SREG.map(r=>"| "+r.band+" | "+r.event+" | "+r.prgBefore+" | "+r.prgAfter
      +" | "+r.selAfter+" |")).concat(["",""]).join("\n");
  const XBLOCK=["## 跨仪器分叉登记（XDIV，只登记不判据）","",
    "| 带 | p5d2 boots | p5d2 复位帧 | 本批 RES 帧 | 末态差字段 |","|---|---|---|---|---|"]
    .concat(XDIV.map(x=>"| "+x.band+" | "+x.p5d2Boots+" | "+x.p5d2ResetFrames.join(",")+" | "
      +x.resEvents.join(",")+" | "+(x.diffFields.join(",")||"（整条轨迹同源，无差）")+" |"))
    .concat(["",""]).join("\n");
  fs.writeFileSync(path.isAbsolute(OUT)?OUT+".md":path.join(W,OUT+".md"),
    md.join("\n").replace("## 只登记不作判据（声明盲区）",SBLOCK+XBLOCK+"## 只登记不作判据（声明盲区）")); }
