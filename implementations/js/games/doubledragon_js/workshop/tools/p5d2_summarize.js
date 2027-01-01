"use strict";
/* P5d2 汇总（schema dd2-p5d2/v1）：多重置 boot 生命周期——单一安装路径的跨 boot 残留与逐门 hook depth。
 * 输入＝6 带 × 4 档（control／teardown／no-teardown／doublewrap）的 p5d2_boot_lifecycle 运行流
 *      ＋ control/teardown 两档的 r2 复跑（E 复算腿）。
 *  J4 来路：producer/installer/static/tape sha⇄盘上件；带标签＋帧数＋mode＋gates=wide；boots⇄resets；
 *     boot/bootend 行数⇄boots 且 b 序列连续；门名册⇄本件冻结名册逐门等；四档 producerSha 互等。
 *  S1 名册腿：逐门 idiom 在册性＝冻结字面⇄运行时 idiom 名册⇄仪器读数，三方核；
 *     另核审计面穷尽＝startAudit.idiom.checked⇄运行时名册条数（全名册扫，不只门）。
 *  A 同表腿：boot≥2 的 cpu.compiled ⇄ 上一 boot **同一对象**（Node require 缓存＝跨 boot 污染的载体）。
 *  B boot 数腿：逐带 boots⇄预期（1/1/2/3/4）⇒ issue #2 要的"3 次／4 次连续 boot"是实测事实。
 *  D depth 腿（P0-a 主证）：teardown／no-teardown 逐 boot 逐门 装后链长＝1 ∧ 跑完整 boot 复验＝1
 *     ∧ 到站层数直方只有 1 ∧ nested＝0 ∧ 下一层恒 pristine；control 档全 0（没装就是没装）；
 *     doublewrap 档逐门必须看见 2 层 ∧ nested>0 ∧ hooked 桶非空（审计有牙的证人）。
 *  K 遗留腿（P0-b 的结构面）：teardown 档装前层数恒 0；no-teardown 档 boot≥2 非 idiom 门 1／idiom 门 0
 *     ＝复现 p5b168 的"非 idiom 入口门 × boot≥2"那一格，且遗留钩的归属＝自家（preIsLeftoverMine）。
 *  R 全表残留腿（P0-b 第⑤步）：整张编译表扫钩——teardown 每 boot 拆钩后 0 枚 ∧ 下一 boot 起 0 枚；
 *     no-teardown boot≥2 起 N 枚自家钩；doublewrap＝N 枚表项 2N 层。
 *  G idiom 生命周期腿（P1-a）：teardown 档 mod.gen／shell.__idioOrig 污染 0 枚且 repair 动作 0 次；
 *     no-teardown 档 boot≥2 污染枚数>0 且站点⊆自家 idiom 门 ∧ 修完归零 ⇒ "旧口径靠修，新口径不产生"。
 *  T 守恒腿：逐门 Σboot 到站＝tail 合计 ∧ ΣrawDepth＝到站 ∧ no-teardown⇄teardown 逐门逐 boot 等
 *     ∧ doublewrap＝2×teardown（同一把尺子的运行时版本：双层包装⇒一次派发记两笔）。
 *  P 扰动腿：四档逐 boot 行为指纹（低 2K RAM＋整幅帧缓冲 sha＋cycles＋全部寄存器）⇄ control 逐字段等
 *     ⇒ 挂 20 枚钩（最大单门 378 万次到站）不改变被观测对象。
 *  E 复算腿：control／teardown 两档 × 六带 r1⇄r2 逐行规范化 JSON 等。
 *  X 交叉对读：std 八门到站 ⇄ p5b168 发布 fixed.gates 逐门等（pause/over/bossinj 三带，跨仪器）——
 *     转写≠第二仪器，只证本批仪器与已审通过的那台读数同形。
 *  PIN：逐带 10 键实测钉（--dump-pin 回填），挡住"判据全摘也绿"。
 *  只登记不作判据：doublewrap 档的 fp（该档本就多算，行为仍应等，已入 P 腿）、toStable 之外的 PPU 内部
 *     逐 dot 态、idiom shell 的 memo 内部状态（跨 boot 复用＝另一条线，见本段声明盲区）。
 * 用法：node p5d2_summarize.js --in DIR [--r2 DIR] [--out base] [--bands ..] [--dump-pin] [--mutate f] */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); if(i>=0&&i+1>=argv.length) throw new Error("参数缺值 "+n); return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const IN=arg("--in","/tmp/p5d2/r1"), R2=arg("--r2","/tmp/p5d2/r2");
const OUT=arg("--out","evidence/p5d2_boot_lifecycle");
const MUT=arg("--mutate",""), DUMPPIN=argv.includes("--dump-pin");
const SKIP=new Set((process.env.P5D2_SKIP||"").split(",").filter(Boolean));
const sha=p=>crypto.createHash("sha256").update(fs.readFileSync(p)).digest("hex");
const TOOL=path.join(W,"tools","p5d2_boot_lifecycle.js"), INSTALLER=path.join(W,"tools","gate_installer.js");
const STATIC=path.join(W,"tools","paramlife_static.js");
const P168=path.join(W,"evidence","p5b168_gate_family.json");
const hex5=b=>"ph$"+b.toString(16);
const MODES=["control","teardown","no-teardown","doublewrap"];
/* 带表：名字／带路径／帧数／预期 boots（P0-a 要 3 与 4；另留两枚 1-boot 带当对照，一枚 2-boot 带接 p5b168）
   P5e1 起加 play_l8＝玩法覆盖 +1 关（第 8 关实战带，96000 帧）；boots=4 由 --dump-pin 实测核，不按机理推算。 */
const ALLB=[["pause","tapes/tape_pause.json",3600,1],["over","tapes/tape_gameover.json",20300,1],
  ["bossinj","evidence/p5b113_tape_bossinj_s3.json",60000,2],["play_l4","tapes/tape_play_l4.json",66000,3],
  ["play_l6","tapes/tape_play_l6.json",92000,4],
  ["play_l8","tapes/tape_play_l8.json",96000,4]];
const ONLY=arg("--bands","").split(",").filter(Boolean);
const BANDS=ONLY.length?ALLB.filter(b=>ONLY.includes(b[0])):ALLB;
if(!BANDS.length) throw new Error("--bands 取值都不认识");
const read=fp=>fs.readFileSync(fp,"utf8").trim().split("\n").map(l=>JSON.parse(l));
/* 冻结门名册（p5d2 立档）：std＝p166 八门；i*／n*＝wide 扩门；idiomEntry 由运行时名册另证（S1） */
const ROSTER={g245:{ph:0x14245,idiom:true},g263:{ph:0x14263,idiom:true},g26d:{ph:0x1426d,idiom:false},
  g317:{ph:0x14317,idiom:true},g503:{ph:0x14503,idiom:true},g110:{ph:0x14110,idiom:false},
  g116:{ph:0x14116,idiom:true},gnmi:{ph:0x1ec26,idiom:false},
  i1ff2d:{ph:0x1ff2d,idiom:true},i1ea7b:{ph:0x1ea7b,idiom:true},i1eb19:{ph:0x1eb19,idiom:true},
  i1077b:{ph:0x1077b,idiom:true},i145a6:{ph:0x145a6,idiom:true},ib394:{ph:0xb394,idiom:true},
  n1ee25:{ph:0x1ee25,idiom:false},n1fb41:{ph:0x1fb41,idiom:false},n1eddb:{ph:0x1eddb,idiom:false},
  n1fe72:{ph:0x1fe72,idiom:false},n148e8:{ph:0x148e8,idiom:false},n1d842:{ph:0x1d842,idiom:false}};
const NAMES=Object.keys(ROSTER), STDNAMES=["g245","g263","g26d","g317","g503","g110","g116","gnmi"];
const NGATES=Object.keys(ROSTER).length;
const IDIOM_GATES=NAMES.filter(n=>ROSTER[n].idiom);
const NON_IDIOM_GATES=NAMES.length-IDIOM_GATES.length;
const IDIOM_NAMES={}; const IDIOM_MODS=require(path.join(W,"..","idiom","index.js"));
for(const mod of IDIOM_MODS) for(const rt of (mod.routines||[])) IDIOM_NAMES[rt.entryPhys]=rt.name||"?";
/* 名册条数⇄gate_installer.roster() 同口径＝(模块索引,入口) 去重（dup-entry 同入口两个模块算两条） */
let ROSTER_PAIRS=0; { const seen=new Set(); IDIOM_MODS.forEach((mod,mi)=>{ for(const rt of (mod.routines||[])){
  const k=mi+"|"+rt.entryPhys; if(!seen.has(k)){ seen.add(k); ROSTER_PAIRS++; } } }); }
const p168=JSON.parse(fs.readFileSync(P168,"utf8"));
const bad=(leg,msg)=>{ if(SKIP.has(leg)) return; throw new Error(leg+" "+msg); };
const sumv=o=>Object.values(o||{}).reduce((a,b)=>a+b,0);
const canon=o=>JSON.stringify(o);
function load(band,mode,dir,tapePath,frames,wantBoots){
  const fp=path.join(dir,mode+"_"+band+".jsonl");
  if(!fs.existsSync(fp)) throw new Error("J4 缺运行流 "+fp);
  const rows=read(fp), tail=rows.find(r=>r.t==="tail");
  if(!tail) bad("J4","无 tail："+fp);
  if(tail.mode!==mode||tail.band!==band) bad("J4","档／带标签不符 "+fp+" "+tail.mode+"/"+tail.band);
  if(tail.frames!==frames) bad("J4","帧数不符 "+band+" "+tail.frames+"≠"+frames);
  if(tail.tape!==tapePath) bad("J4","带路径不符 "+band+" "+tail.tape);
  if(tail.gates!=="wide") bad("J4","门族不是 wide："+band);
  const tapeAbs=path.isAbsolute(tapePath)?tapePath:path.join(W,tapePath);
  if(sha(tapeAbs)!==tail.tapeSha) bad("J4","tape sha ⇄ 盘上带不符 "+band);
  if(sha(TOOL)!==tail.producerSha) bad("J4","producer sha ⇄ 盘上仪器不符 "+band+"/"+mode);
  if(sha(INSTALLER)!==tail.installerSha) bad("J4","installer sha ⇄ 盘上 gate_installer 不符 "+band+"/"+mode);
  if(sha(STATIC)!==tail.staticSha) bad("J4","static sha ⇄ 盘上不符 "+band+"/"+mode);
  if(tail.boots!==1+tail.resetFrames.length) bad("J4","boots⇄resets 不符 "+band+" "+tail.boots+"/"+tail.resetFrames.length);
  if(tail.boots!==wantBoots) bad("B","boots 与预期不符 "+band+" "+tail.boots+"≠"+wantBoots);
  const boots=rows.filter(r=>r.t==="boot"), ends=rows.filter(r=>r.t==="bootend");
  if(boots.length!==tail.boots||ends.length!==tail.boots) bad("J4","boot/bootend 行数⇉boots "+band+"/"+mode);
  boots.forEach((r,i)=>{ if(r.b!==i+1) bad("J4","boot.b 序列断 "+band+"/"+mode+" 第"+i+"行 b="+r.b);
    if(r.resetsSeen!==r.b-1) bad("B","resetsSeen⇉boot 序号 "+band+"/"+mode+" b="+r.b); });
  ends.forEach((r,i)=>{ if(r.b!==i+1) bad("J4","bootend.b 序列断 "+band+"/"+mode); });
  const gset=tail.gateNames.map(g=>g.n).sort().join(",");
  if(gset!==NAMES.slice().sort().join(",")) bad("J4","门名册⇉本件冻结名册不符 "+band+" "+gset);
  for(const g of tail.gateNames){ const f=ROSTER[g.n];
    if(!f) bad("J4","名册外的门 "+g.n);
    if(hex5(f.ph)!==g.ph) bad("J4","门入口不符 "+g.n+" "+g.ph+"≠"+hex5(f.ph));
    if(g.idiomEntry!==f.idiom) bad("S1","门在册性⇉冻结字面不符 "+g.n);
    if((!!IDIOM_NAMES[f.ph])!==f.idiom) bad("S1","门在册性⇉运行时名册不符 "+g.n+" "+hex5(f.ph)); }
  const byB={}; for(const r of boots) byB[r.b]=r; const endByB={}; for(const r of ends) endByB[r.b]=r;
  return {rows,tail,boots,ends,byB,endByB};
}
const B={};
for(const [band,tape,frames,boots] of BANDS){ B[band]={};
  for(const mode of MODES) B[band][mode]=load(band,mode,IN,tape,frames,boots); }
/* J4：四档共用同一份仪器字节 */
{ const set=new Set(); for(const band of Object.keys(B)) for(const m of MODES) set.add(B[band][m].tail.producerSha);
  if(set.size!==1) bad("J4","四档 producerSha 不全等："+[...set].join(",")); }
/* P5e10 第二证人（摘 S1 仍红）：startAudit.idiom.checked（仪器自报"我扫了多少条名册"）
   ⇄ ROSTER_PAIRS（**本件从盘上 idiom 模块现算**的例程对数）。与 S1 的分野＝S1 只做运行时三方核
   （在册性⇄冻结字面⇄运行时名册＋checked 的下界与各档全等），本支比的是盘上派生件 ⇒ 两腿来源不同。 */
{ for(const band of Object.keys(B)) for(const m of MODES) for(const r of B[band][m].boots){
    const c=r.startAudit.idiom.checked;
    if(c!==ROSTER_PAIRS) bad("J4","审计穷尽数⇉盘上 idiom 模块派生例程对数不符 "+band+"/"+m+" b="+r.b+" checked="+c+"≠"+ROSTER_PAIRS); } }
/* S1：审计面穷尽（全名册条数，不只门） */
{ const seen=new Set(); for(const band of Object.keys(B)) for(const m of MODES) for(const r of B[band][m].boots){
    const c=r.startAudit.idiom.checked; seen.add(c);
    if(c<NGATES) bad("S1","名册审计条数少于门数 "+band+"/"+m+" b="+r.b+" checked="+c); }
  if(seen.size!==1) bad("S1","各档各 boot 的名册审计条数不全等："+[...seen].join(",")); }
/* A 同表腿 */
if(!SKIP.has("A")) for(const band of Object.keys(B)) for(const m of MODES) for(const r of B[band][m].boots){
  if(r.b===1){ if(r.sameTable!==null) bad("A","boot1 的 sameTable 应为 null "+band+"/"+m); }
  else if(r.sameTable!==true) bad("A","boot≥2 的 cpu.compiled 不是同一张对象 "+band+"/"+m+" b="+r.b); }
/* D depth 腿 ＋ K 遗留腿 */
for(const band of Object.keys(B)) for(const m of ["teardown","no-teardown"]){ const d=B[band][m];
  for(const r of d.boots) for(const row of r.install.rows){ const g=row.gate, idi=ROSTER[g].idiom;
    if(row.postLayers!==1) bad("D","装完链长≠1 "+band+"/"+m+" b="+r.b+" "+g+" layers="+row.postLayers);
    if(row.entryIsMine!==true) bad("D","装完表项不是自家钩 "+band+"/"+m+" b="+r.b+" "+g);
    if(row.preForeign!==0||row.preOpaque!==0) bad("K","装前表项上有别家仪器的钩 "+band+"/"+m+" b="+r.b+" "+g+" "+canon(row.preTags));
    if(m==="teardown"){ if(row.preLayers!==0) bad("K","teardown 档装前层数≠0 "+band+" b="+r.b+" "+g+" pre="+row.preLayers); }
    else { const want=r.b===1?0:(idi?0:1);
      if(row.preLayers!==want) bad("K","no-teardown 装前层数不符 "+band+" b="+r.b+" "+g+" pre="+row.preLayers+" 期望 "+want);
      if(row.preIsLeftoverMine!==(want===1)) bad("K","遗留钩归属判定不符 "+band+" b="+r.b+" "+g); } }
  for(const e of d.ends){ for(const v of e.verifyInstalled){ if(v.layers!==1) bad("D","跑完一整 boot 后链长≠1 "+band+"/"+m+" b="+e.b+" "+v.gate+" layers="+v.layers);
      if(v.entryIsMine!==true) bad("D","跑完后表项不是自家钩 "+band+"/"+m+" b="+e.b+" "+v.gate); }
    for(const g of NAMES){ const c=e.counters[g];
      const keys=Object.keys(c.rawDepth);
      if(keys.filter(k=>k!=="1").length) bad("D","到站层数出现非 1 "+band+"/"+m+" b="+e.b+" "+g+" "+canon(c.rawDepth));
      if(c.nested!==0) bad("D","出现自嵌套 "+band+"/"+m+" b="+e.b+" "+g+" nested="+c.nested);
      if(Object.keys(c.origKind).filter(k=>k!=="pristine").length) bad("D","下一层出现钩件 "+band+"/"+m+" b="+e.b+" "+g+" "+canon(c.origKind));
      if(sumv(c.rawDepth)!==c.arrivals) bad("T","ΣrawDepth≠到站 "+band+"/"+m+" b="+e.b+" "+g); } } }
if(!SKIP.has("D")) for(const band of Object.keys(B)) for(const r of B[band].control.boots) for(const e of [B[band].control.endByB[r.b]])
  for(const g of NAMES) if(e.counters[g].arrivals!==0) bad("D","control 档没装钩却有到站 "+band+" b="+r.b+" "+g);
/* doublewrap 档＝审计有牙的证人 */
if(!SKIP.has("DW")) for(const band of Object.keys(B)) for(const r of B[band].doublewrap.boots) for(const row of r.install.rows)
  if(row.preLayers!==(r.b===1?0:(ROSTER[row.gate].idiom?0:2)))
    bad("DW","doublewrap 装前层数不符 "+band+" b="+r.b+" "+row.gate+" pre="+row.preLayers);
if(!SKIP.has("DW")) for(const band of Object.keys(B)) for(const e of B[band].doublewrap.ends){
  for(const v of e.verifyInstalled) if(v.layers!==2) bad("DW","doublewrap 档没造出第二层 "+band+" b="+e.b+" "+v.gate+" layers="+v.layers);
  for(const g of NAMES){ const c=e.counters[g];
    if(!(c.rawDepth["2"]>0)) bad("DW","doublewrap 档看不见 2 层到站 "+band+" b="+e.b+" "+g);
    if(!(c.nested>0)) bad("DW","doublewrap 档看不见自嵌套 "+band+" b="+e.b+" "+g);
    if(!(c.origKind.hooked>0)) bad("DW","doublewrap 档看不见 hooked 下一层 "+band+" b="+e.b+" "+g); } }
/* R 全表残留腿 */
for(const band of Object.keys(B)) for(const m of MODES) for(const r of B[band][m].boots){
  const st=r.startAudit.table;
  /* P5e10 第二证人（摘 A 仍红）：仪器自报的"表实例身份"旗标必须与"整张编译表扫描"的读数互咬——
     换了新表（sameTable=false）就不可能带着上一 boot 装的钩 ⇒ 全表钩数必须 0。
     A 腿只核旗标本身（boot≥2 恒 true），本支核旗标与另一枚**独立读数**的关系。 */
  if(r.sameTable===false&&st.hooked!==0)
    bad("R","sameTable=false 却扫出钩（换了表还带钩＝旗标与扫描矛盾） "+band+"/"+m+" b="+r.b+" hooked="+st.hooked);
  if(m==="control"){ if(st.hooked!==0) bad("R","control 档全表扫出钩 "+band+" b="+r.b+" hooked="+st.hooked); }
  if(m==="teardown"){ if(st.hooked!==0) bad("R","teardown 档 boot 起手仍有钩 "+band+" b="+r.b+" hooked="+st.hooked);
    if(r.install.table.hooked!==NGATES) bad("R","teardown 装钩后全表钩数≠门数 "+band+" b="+r.b+" "+r.install.table.hooked); }
  if(m==="no-teardown"){ // 起表残留＝非 idiom 门：idiom 门的表项被 applyIdioms 换成 shell ⇒ 钩从**表**上消失，
    // 但没消失——它转嫁给 shell.__idioOrig 与 mod.gen（＝G 腿的污染面）。两腿合起来才说清"钩去哪了"。
    const want=r.b===1?0:NON_IDIOM_GATES;
    if(st.hooked!==want) bad("R","no-teardown 起表残留数不符 "+band+" b="+r.b+" hooked="+st.hooked+" 期望 "+want);
    if(want&&st.tags["ours:p5d2-no-teardown"]!==want) bad("R","no-teardown 遗留钩归属非自家 "+band+" b="+r.b+" "+canon(st.tags));
    const pre1=r.install.rows.filter(x=>x.preLayers>0).length;
    if(st.hooked!==pre1) bad("R","起表全表钩数⇉逐门装前层数不符 "+band+" b="+r.b+" 全表 "+st.hooked+"/逐门 "+pre1);
    /* P5e10 第二证人（摘 K 仍红）：逐门"这枚遗留钩是不是自家留的"的判定枚数，必须等于全表扫描里
       自家钩的枚数（K 腿逐门核判定值本身，本支核判定枚数与独立扫描枚数的关系）。 */
    const mine1=r.install.rows.filter(x=>x.preIsLeftoverMine===true).length;
    if(st.hooked!==mine1) bad("R","逐门遗留归属枚数⇉全表自家钩数不符 "+band+" b="+r.b+" 归属 "+mine1+"/全表 "+st.hooked); }
  if(m==="doublewrap"&&r.install.table.hooked!==NGATES) bad("R","doublewrap 装完全表钩数≠门数 "+band+" b="+r.b);
  if(r.b===1&&m!=="control"&&st.hooked!==0) bad("R","boot1 起手全表不该有钩 "+band+"/"+m);}
for(const band of Object.keys(B)) for(const m of ["teardown","no-teardown"]) for(const e of B[band][m].ends){
  const ta=e.tableAfterRun;
  if(ta.hooked!==NGATES) bad("R","跑完一整 boot 全表钩数≠门数 "+band+"/"+m+" b="+e.b+" "+ta.hooked);
  if(m==="teardown"){ if(e.tableAfterUninstall.hooked!==0) bad("R","拆钩后全表仍有钩 "+band+" b="+e.b+" hooked="+e.tableAfterUninstall.hooked);
    for(const u of e.uninstall){ if(u.layersAfter!==0) bad("R","拆钩后门表项层数≠0 "+band+" "+u.gate);
      if(u.mineLeft!==false) bad("R","拆钩后门表项仍是自家钩 "+band+" "+u.gate); } } }
/* G idiom 生命周期腿（P1-a） */
for(const band of Object.keys(B)) for(const m of MODES) for(const r of B[band][m].boots){
  const ia=r.startAudit.idiom;
  if(m==="control"||m==="teardown"){ if(ia.taintGen.length||ia.taintOrig.length)
      bad("G",m+" 档 idiom 侧出现污染 "+band+" b="+r.b+" gen="+ia.taintGen.length+" orig="+ia.taintOrig.length);
    if(r.startAudit.repaired.length) bad("G",m+" 档 repair 动作不为 0 "+band+" b="+r.b+" n="+r.startAudit.repaired.length); }
  // doublewrap 档与 no-teardown 一样"钩留着跨 boot"（只是再多套一层），且**不 repair** ⇒
  // idiom 侧污染同样发生、且原样留到 boot 末（污染件里是 2 层链）。这一格是"审计有牙"的另一半。
  if(m==="doublewrap"){ if(r.b===1){ if(ia.taintGen.length||ia.taintOrig.length) bad("G","doublewrap boot1 不该有污染 "+band); }
    else { if(ia.taintGen.length!==IDIOM_GATES.length||ia.taintOrig.length!==IDIOM_GATES.length)
        bad("G","doublewrap boot≥2 污染枚数≠idiom 门数 "+band+" b="+r.b+" gen="+ia.taintGen.length+" orig="+ia.taintOrig.length);
      for(const x of ia.taintGen){ if(!IDIOM_GATES.some(n=>ROSTER[n].ph===x.ph)) bad("G","doublewrap 污染站点不在自家 idiom 门内 "+band+" ph$"+x.ph.toString(16));
        if(x.layers!==2) bad("G","doublewrap 污染件层数≠2 "+band+" b="+r.b+" ph$"+x.ph.toString(16)+" layers="+x.layers); }
      if(r.startAudit.repaired.length) bad("G","doublewrap 档不该依赖 repair（它没这动作） "+band+" b="+r.b); } }
  if(m==="no-teardown"){ if(r.b===1){ if(ia.taintGen.length||ia.taintOrig.length) bad("G","no-teardown boot1 不该有污染 "+band); }
    else { if(!ia.taintGen.length) bad("G","no-teardown boot≥2 竟看不见 mod.gen 污染 "+band+" b="+r.b);
      const sites=new Set(ia.taintGen.map(x=>x.ph));
      for(const s of sites) if(!IDIOM_GATES.some(n=>ROSTER[n].ph===s)) bad("G","污染站点不在自家 idiom 门内 "+band+" b="+r.b+" ph$"+s.toString(16));
      if(!ia.taintOrig.length) bad("G","no-teardown boot≥2 竟看不见 __idioOrig 污染 "+band+" b="+r.b);
      if(r.startAudit.idiomAfterRepair.taintGen.length||r.startAudit.idiomAfterRepair.taintOrig.length)
        bad("G","no-teardown 修完仍有污染 "+band+" b="+r.b);
      if(r.startAudit.repaired.length!==ia.taintGen.length+ia.taintOrig.length)
        bad("G","repair 次数⇉污染枚数不符 "+band+" b="+r.b+" repaired="+r.startAudit.repaired.length); } } }
for(const band of Object.keys(B)) for(const e of B[band].doublewrap.ends) if(e.b>1){
  if(e.idiomAfterRun.taintGen.length!==IDIOM_GATES.length||e.idiomAfterRun.taintOrig.length!==IDIOM_GATES.length)
    bad("G","doublewrap 跑完 boot 污染没留在 idiom 侧 "+band+" b="+e.b+" gen="+e.idiomAfterRun.taintGen.length); }
for(const band of Object.keys(B)) for(const m of ["teardown","no-teardown"]) for(const e of B[band][m].ends){
  if(e.idiomAfterRun.taintGen.length||e.idiomAfterRun.taintOrig.length)
    bad("G","跑完一整 boot 后 idiom 侧有污染 "+band+"/"+m+" b="+e.b+" gen="+e.idiomAfterRun.taintGen.length);
  if(m==="teardown"&&(e.idiomAfterUninstall.taintGen.length||e.idiomAfterUninstall.taintOrig.length))
    bad("G","teardown 拆钩后 idiom 侧有污染 "+band+" b="+e.b); }
/* T 守恒腿 */
for(const band of Object.keys(B)) for(const m of MODES){ const d=B[band][m];
  for(const g of NAMES){ let s=0; for(const e of d.ends) s+=e.counters[g].arrivals;
    if(s!==d.tail.totalArrivals[g]) bad("T","Σboot 到站≠tail 合计 "+band+"/"+m+" "+g+" "+s+"≠"+d.tail.totalArrivals[g]); }
  /* P5e10 第二证人（摘 PIN 仍红）：ΣrawDepth⇄到站 这条守恒律原先只查 teardown／no-teardown 两档 ⇒
     doublewrap 档把层号直方的**值**改掉（键名不动 ⇒ depthKeys 那类"只看键名"的钉看不见）无人问，
     control 档的空直方同样没有读者。现对四档全查＝一条守恒律不该按档位挑着用。 */
  for(const e of d.ends) for(const g of NAMES){ const c=e.counters[g];
    if(sumv(c.rawDepth)!==c.arrivals) bad("T","ΣrawDepth≠到站 "+band+"/"+m+" b="+e.b+" "+g+" "+sumv(c.rawDepth)+"≠"+c.arrivals); }
  if(m==="no-teardown") for(const e of d.ends) for(const g of NAMES)
    if(e.counters[g].arrivals!==B[band].teardown.endByB[e.b].counters[g].arrivals)
      bad("T","no-teardown 与 teardown 到站不符 "+band+" b="+e.b+" "+g);
  if(m==="doublewrap") for(const e of d.ends) for(const g of NAMES){ const a=e.counters[g].arrivals,
        t=B[band].teardown.endByB[e.b].counters[g].arrivals;
    if(a!==2*t) bad("T","doublewrap 到站≠2×teardown "+band+" b="+e.b+" "+g+" "+a+"/"+t);
    /* P5e10 第二证人（摘 PIN 仍红）：doublewrap 层号直方的**逐层枚数** ⇄ 同带同 boot 同门在 teardown 档的到站枚数。
       物理依据＝包裹两层不改变"这枚门被调了多少次"，每一层看到的调用数都等于单层档的到站数（行为等价由 P 腿
       的 fp 逐字段等式兜住）。旧口径对"塞一枚永不到站的层号（值为 0）"全盲：ΣrawDepth＝到站 与 2× 两式都只加总，
       键名面只有 PIN 的 depthKeysDW 字面钉认得⇒现在多一枚与 teardown 那次跑的直方对读，不必只靠字面钉。 */
    const td1=B[band].teardown.endByB[e.b].counters[g];
    for(const k of Object.keys(e.counters[g].rawDepth)){
      if(td1.arrivals===0){ bad("T","teardown 档 0 到站而 doublewrap 出现层号 "+band+" b="+e.b+" "+g+" 层"+k); continue; }
      if(e.counters[g].rawDepth[k]!==td1.arrivals)
        bad("T","doublewrap 逐层枚数≠teardown 到站 "+band+" b="+e.b+" "+g+" 层"+k+" "+e.counters[g].rawDepth[k]+"≠"+td1.arrivals); } } }
/* P 扰动腿 */
if(!SKIP.has("P")) for(const band of Object.keys(B)) for(const m of ["teardown","no-teardown","doublewrap"])
  for(const e of B[band][m].ends){ const c=B[band].control.endByB[e.b]; if(!c) continue;
    for(const k of Object.keys(c.fp)) if(e.fp[k]!==c.fp[k])
      bad("P","行为指纹与 control 档不符 "+band+"/"+m+" b="+e.b+" 字段 "+k+" "+e.fp[k]+"≠"+c.fp[k]); }
/* E 复算腿 */
if(R2&&!SKIP.has("E")) for(const [band,tape,frames,boots] of BANDS) for(const m of ["control","teardown"]){
  const a=path.join(IN,m+"_"+band+".jsonl"), b=path.join(R2,m+"_"+band+".jsonl");
  if(!fs.existsSync(b)){ bad("E","缺 r2 复跑 "+b); continue; }
  const ra=read(a).map(canon).join("\n"), rb=read(b).map(canon).join("\n");
  if(ra!==rb) bad("E","r1⇄r2 运行流不逐字等 "+band+"/"+m); }
/* P5e10 第二证人（摘 E 仍红）：r2 复跑件此前**只有 E 一枚读者**（整份文本比等）⇒ r2 的结构自洽
   没有第二个观察者，落在结构面上的单点漂移只要 E 不比就直接绿过去。这里给 r2 补上 J4 的结构面：
   行数⇄tail、b 序连续、resetsSeen⇄b、每枚 boot 的起始帧⇄tail.resetFrames、末 boot 结束帧⇄带帧数。
   （缺件不在本支报——那是 E 的判据，别把两腿的红因搅在一处。） */
if(R2) for(const [band,tape,frames,boots] of BANDS) for(const m of ["control","teardown"]){
  const fp2=path.join(R2,m+"_"+band+".jsonl"); if(!fs.existsSync(fp2)) continue;
  const rows2=read(fp2), t2=rows2.find(r=>r.t==="tail"); if(!t2){ bad("J4","r2 无 tail "+fp2); continue; }
  if(t2.boots!==1+t2.resetFrames.length) bad("J4","r2 boots⇄resets 不符 "+band+"/"+m);
  if(t2.frames!==frames||t2.band!==band||t2.mode!==m) bad("J4","r2 带/帧/档标签不符 "+band+"/"+m);
  const bs2=rows2.filter(r=>r.t==="boot"), es2=rows2.filter(r=>r.t==="bootend");
  if(bs2.length!==t2.boots||es2.length!==t2.boots) bad("J4","r2 boot/bootend 行数⇉boots "+band+"/"+m);
  for(const r of bs2){ const want=r.b===1?0:t2.resetFrames[r.b-2];
    if(r.resetsSeen!==r.b-1) bad("J4","r2 resetsSeen⇉boot 序号 "+band+"/"+m+" b="+r.b);
    if(r.f!==want) bad("J4","r2 boot 起始帧⇉tail.resetFrames 不符 "+band+"/"+m+" b="+r.b+" f="+r.f+"≠"+want); }
  if(es2.length&&es2[es2.length-1].f!==frames) bad("J4","r2 末 boot 结束帧≠带帧数 "+band+"/"+m); }
/* X 交叉对读：std 八门 ⇄ p5b168 发布 fixed.gates */
if(!SKIP.has("X")) for(const band of ["pause","over","bossinj"]){ if(!B[band]) continue;
  const pub=p168.bands[band]; if(!pub) throw new Error("X p5b168 发布件里没有带 "+band);
  for(const g of STDNAMES){ const mine=B[band].teardown.tail.totalArrivals[g], his=pub.fixed.gates[g];
    if(mine!==his) bad("X","std 门到站⇉p5b168 fixed.gates 不符 "+band+" "+g+" "+mine+"≠"+his);
    const mine2=B[band]["no-teardown"].tail.totalArrivals[g];
    if(mine2!==his) bad("X","no-teardown 到站⇉p5b168 fixed.gates 不符 "+band+" "+g+" "+mine2+"≠"+his); } }
/* PIN 表（--dump-pin 实测回填）*/
const PINKEYS=["boots","stdArrivalsTeardown","stdArrivalsDW","depthKeysTeardown","depthKeysDW",
  "noTeardownLeftover","taintGenPerBoot","repairedPerBoot","tableHookedAfterUninstall","fpLastBoot"];
// PIN 由 --dump-pin 回填（仪器＝42 份运行流：6 带 × 4 档 ＋ control/teardown 复跑；见 evidence/p5d2_boot_lifecycle_checksums.txt
// ＋ P5e1 的 play_l8 十二份，其现值钉在 evidence/p5e1_play_l8.sha256）
// 勘正记录：上一稿 PIN 里 fpLastBoot 与 noTeardownLeftover 是"按机理推算"的数（pause/over 的 sha、no-teardown 起表 9 枚），跑完 30 份带子后与实测不符 ⇒ 本块全部改成 --dump-pin 实测值。
const PIN={
 "pause": {
  "boots": 1,
  "stdArrivalsTeardown": {
   "g245": 2663,
   "g263": 2663,
   "g26d": 1188,
   "g317": 1188,
   "g503": 80,
   "g110": 52,
   "g116": 54,
   "gnmi": 5695
  },
  "stdArrivalsDW": {
   "g245": 5326,
   "g263": 5326,
   "g26d": 2376,
   "g317": 2376,
   "g503": 160,
   "g110": 104,
   "g116": 108,
   "gnmi": 11390
  },
  "depthKeysTeardown": {
   "g245": [
    "1"
   ],
   "gnmi": [
    "1"
   ],
   "n1ee25": [
    "1"
   ],
   "i1ff2d": [
    "1"
   ]
  },
  "depthKeysDW": {
   "g245": [
    "1",
    "2"
   ],
   "gnmi": [
    "1",
    "2"
   ],
   "n1ee25": [
    "1",
    "2"
   ],
   "i1ff2d": [
    "1",
    "2"
   ]
  },
  "noTeardownLeftover": 0,
  "taintGenPerBoot": [
   0
  ],
  "repairedPerBoot": [
   0
  ],
  "tableHookedAfterUninstall": 0,
  "fpLastBoot": "378a80d3b5a4f6f4"
 },
 "over": {
  "boots": 1,
  "stdArrivalsTeardown": {
   "g245": 26495,
   "g263": 26495,
   "g26d": 14084,
   "g317": 14084,
   "g503": 785,
   "g110": 668,
   "g116": 681,
   "gnmi": 37395
  },
  "stdArrivalsDW": {
   "g245": 52990,
   "g263": 52990,
   "g26d": 28168,
   "g317": 28168,
   "g503": 1570,
   "g110": 1336,
   "g116": 1362,
   "gnmi": 74790
  },
  "depthKeysTeardown": {
   "g245": [
    "1"
   ],
   "gnmi": [
    "1"
   ],
   "n1ee25": [
    "1"
   ],
   "i1ff2d": [
    "1"
   ]
  },
  "depthKeysDW": {
   "g245": [
    "1",
    "2"
   ],
   "gnmi": [
    "1",
    "2"
   ],
   "n1ee25": [
    "1",
    "2"
   ],
   "i1ff2d": [
    "1",
    "2"
   ]
  },
  "noTeardownLeftover": 0,
  "taintGenPerBoot": [
   0
  ],
  "repairedPerBoot": [
   0
  ],
  "tableHookedAfterUninstall": 0,
  "fpLastBoot": "41e57ffe217fc4b8"
 },
 "bossinj": {
  "boots": 2,
  "stdArrivalsTeardown": {
   "g245": 49822,
   "g263": 49822,
   "g26d": 22146,
   "g317": 22146,
   "g503": 1434,
   "g110": 906,
   "g116": 928,
   "gnmi": 111263
  },
  "stdArrivalsDW": {
   "g245": 99644,
   "g263": 99644,
   "g26d": 44292,
   "g317": 44292,
   "g503": 2868,
   "g110": 1812,
   "g116": 1856,
   "gnmi": 222526
  },
  "depthKeysTeardown": {
   "g245": [
    "1"
   ],
   "gnmi": [
    "1"
   ],
   "n1ee25": [
    "1"
   ],
   "i1ff2d": [
    "1"
   ]
  },
  "depthKeysDW": {
   "g245": [
    "1",
    "2"
   ],
   "gnmi": [
    "1",
    "2"
   ],
   "n1ee25": [
    "1",
    "2"
   ],
   "i1ff2d": [
    "1",
    "2"
   ]
  },
  "noTeardownLeftover": 9,
  "taintGenPerBoot": [
   0,
   11
  ],
  "repairedPerBoot": [
   0,
   22
  ],
  "tableHookedAfterUninstall": 0,
  "fpLastBoot": "450aa465cc70c688"
 },
 "play_l4": {
  "boots": 3,
  "stdArrivalsTeardown": {
   "g245": 68451,
   "g263": 68451,
   "g26d": 31501,
   "g317": 31501,
   "g503": 2211,
   "g110": 1470,
   "g116": 1505,
   "gnmi": 117925
  },
  "stdArrivalsDW": {
   "g245": 136902,
   "g263": 136902,
   "g26d": 63002,
   "g317": 63002,
   "g503": 4422,
   "g110": 2940,
   "g116": 3010,
   "gnmi": 235850
  },
  "depthKeysTeardown": {
   "g245": [
    "1"
   ],
   "gnmi": [
    "1"
   ],
   "n1ee25": [
    "1"
   ],
   "i1ff2d": [
    "1"
   ]
  },
  "depthKeysDW": {
   "g245": [
    "1",
    "2"
   ],
   "gnmi": [
    "1",
    "2"
   ],
   "n1ee25": [
    "1",
    "2"
   ],
   "i1ff2d": [
    "1",
    "2"
   ]
  },
  "noTeardownLeftover": 9,
  "taintGenPerBoot": [
   0,
   11,
   11
  ],
  "repairedPerBoot": [
   0,
   22,
   22
  ],
  "tableHookedAfterUninstall": 0,
  "fpLastBoot": "4b627cd5b9cf2a47"
 },
 "play_l6": {
  "boots": 4,
  "stdArrivalsTeardown": {
   "g245": 82596,
   "g263": 82596,
   "g26d": 39432,
   "g317": 39432,
   "g503": 2565,
   "g110": 1770,
   "g116": 1807,
   "gnmi": 170019
  },
  "stdArrivalsDW": {
   "g245": 165192,
   "g263": 165192,
   "g26d": 78864,
   "g317": 78864,
   "g503": 5130,
   "g110": 3540,
   "g116": 3614,
   "gnmi": 340038
  },
  "depthKeysTeardown": {
   "g245": [
    "1"
   ],
   "gnmi": [
    "1"
   ],
   "n1ee25": [
    "1"
   ],
   "i1ff2d": [
    "1"
   ]
  },
  "depthKeysDW": {
   "g245": [
    "1",
    "2"
   ],
   "gnmi": [
    "1",
    "2"
   ],
   "n1ee25": [
    "1",
    "2"
   ],
   "i1ff2d": [
    "1",
    "2"
   ]
  },
  "noTeardownLeftover": 9,
  "taintGenPerBoot": [
   0,
   11,
   11,
   11
  ],
  "repairedPerBoot": [
   0,
   22,
   22,
   22
  ],
  "tableHookedAfterUninstall": 0,
  "fpLastBoot": "3ae76b6ca9675b95"
 },
 "play_l8": {
 "boots": 4,
 "stdArrivalsTeardown": {
  "g245": 96092,
  "g263": 96092,
  "g26d": 46864,
  "g317": 46864,
  "g503": 3236,
  "g110": 2034,
  "g116": 2061,
  "gnmi": 176104
 },
 "stdArrivalsDW": {
  "g245": 192184,
  "g263": 192184,
  "g26d": 93728,
  "g317": 93728,
  "g503": 6472,
  "g110": 4068,
  "g116": 4122,
  "gnmi": 352208
 },
 "depthKeysTeardown": {
  "g245": [
   "1"
  ],
  "gnmi": [
   "1"
  ],
  "n1ee25": [
   "1"
  ],
  "i1ff2d": [
   "1"
  ]
 },
 "depthKeysDW": {
  "g245": [
   "1",
   "2"
  ],
  "gnmi": [
   "1",
   "2"
  ],
  "n1ee25": [
   "1",
   "2"
  ],
  "i1ff2d": [
   "1",
   "2"
  ]
 },
 "noTeardownLeftover": 9,
 "taintGenPerBoot": [
  0,
  11,
  11,
  11
 ],
 "repairedPerBoot": [
  0,
  22,
  22,
  22
 ],
 "tableHookedAfterUninstall": 0,
 "fpLastBoot": "1614999635a59647"
}
};
function measurePin(){ const o={};
  for(const band of Object.keys(B)){ const d=B[band];
    const perBoot=m=>d[m].boots.map(r=>r.startAudit.idiom.taintGen.length);
    const repBoot=m=>d[m].boots.map(r=>r.startAudit.repaired.length);
    const lastEnd=d.teardown.ends[d.teardown.ends.length-1];
    const depthKeys=e=>Object.fromEntries(["g245","gnmi","n1ee25","i1ff2d"].map(g=>[g,Object.keys(e.counters[g].rawDepth).sort()]));
    o[band]={boots:d.teardown.tail.boots,
      stdArrivalsTeardown:Object.fromEntries(STDNAMES.map(g=>[g,d.teardown.tail.totalArrivals[g]])),
      stdArrivalsDW:Object.fromEntries(STDNAMES.map(g=>[g,d.doublewrap.tail.totalArrivals[g]])),
      depthKeysTeardown:depthKeys(lastEnd),
      depthKeysDW:depthKeys(d.doublewrap.ends[d.doublewrap.ends.length-1]),
      noTeardownLeftover:(d["no-teardown"].boots.length>1?d["no-teardown"].boots[1].startAudit.table.hooked:0),
      taintGenPerBoot:perBoot("no-teardown"),repairedPerBoot:repBoot("no-teardown"),
      tableHookedAfterUninstall:lastEnd.tableAfterUninstall.hooked,
      fpLastBoot:lastEnd.fp.frameBufSha.slice(0,16)}; }
  return o; }
const measured=measurePin();
if(DUMPPIN){ console.log(JSON.stringify(measured,null,1)); process.exit(0); }
for(const band of Object.keys(B)){ const p=PIN[band];
  if(!p){ bad("PIN","本件缺带 "+band+" 的 PIN"); continue; }
  for(const k of PINKEYS){ if(p[k]===undefined||p[k]===null) bad("PIN","PIN 键未填 "+band+" "+k);
    if(canon(p[k])!==canon(measured[band][k])) bad("PIN","PIN⇉实测不符 "+band+" "+k+" "+canon(p[k])+"≠"+canon(measured[band][k])); } }
/* 文档 */
function modeDoc(band,m){ const d=B[band][m];
  const last=d.boots[d.boots.length-1];
  return {arrivals:d.tail.totalArrivals,
    depthKeys:Object.fromEntries(d.ends.map(e=>[e.b,Object.fromEntries(Object.keys(e.counters)
      .map(g=>[g,Object.keys(e.counters[g].rawDepth).sort()]))])),
    startTableHooked:d.boots.map(r=>r.startAudit.table.hooked),
    startTaintGen:d.boots.map(r=>r.startAudit.idiom.taintGen.length),
    startTaintOrig:d.boots.map(r=>r.startAudit.idiom.taintOrig.length),
    repaired:d.boots.map(r=>r.startAudit.repaired.length),
    tableAfterRunHooked:d.ends.map(e=>e.tableAfterRun?e.tableAfterRun.hooked:null),
    afterUninstallHooked:d.ends.map(e=>e.tableAfterUninstall?e.tableAfterUninstall.hooked:null),
    preLayersLastBoot:(m==="control")?null:last.install.rows.map(r=>[r.gate,r.preLayers])}; }
const bandsDoc=Object.fromEntries(Object.keys(B).map(band=>{ const d=B[band];
  const lastB=d.control.tail.boots;
  return [band,{tape:d.teardown.tail.tape,tapeSha:d.teardown.tail.tapeSha,
    frames:d.teardown.tail.frames,boots:d.teardown.tail.boots,
    gateNames:d.teardown.tail.gateNames,gates:NGATES,idiomGates:IDIOM_GATES.length,
    modes:Object.fromEntries(MODES.map(m=>[m,modeDoc(band,m)])),
    lastFp:d.control.endByB[lastB].fp}]; }));
const doc={schema:"dd2-p5d2/v1",generatedBy:"tools/p5d2_summarize.js",
  toolSha:sha(path.join(__dirname,"p5d2_summarize.js")),instrumentSha:sha(TOOL),installerSha:sha(INSTALLER),
  staticSha:sha(STATIC),p5b168Sha:sha(P168),idiomRosterPairs:ROSTER_PAIRS,
  bands:bandsDoc,pin:PIN,measured};
if(MUT){ fs.writeFileSync(MUT,JSON.stringify(doc,null,1)); console.log("MUT_OUT ok"); process.exit(0); }
if(OUT){ const base=path.isAbsolute(OUT)?OUT:path.join(W,OUT);
  fs.writeFileSync(base+".json",JSON.stringify(doc,null,1)+"\n");
  const hd=["# P5d2 多重置 boot 生命周期与单一安装路径（schema dd2-p5d2/v1）","",
   "四档同一份仪器字节：`control`（不装钩）／`teardown`（新路径：装钩→跑→验→**拆钩**）／",
   "`no-teardown`（旧口径：钩留着跨 boot＋事后修）／`doublewrap`（负对照：装完再故意套一层）。","",
   "| 带 | boots | std 八门到站（teardown） | doublewrap | 起表残留 boot≥2 | mod.gen 污染 boot≥2 | repair 次数 | 拆钩后全表钩数 |",
   "|---|---|---|---|---|---|---|---|"];
  for(const band of Object.keys(B)){ const d=B[band], m=measured[band];
    hd.push(`| ${band} | ${m.boots} | ${STDNAMES.map(g=>m.stdArrivalsTeardown[g]).join("/")} | ${STDNAMES.map(g=>m.stdArrivalsDW[g]).join("/")} | ${m.noTeardownLeftover} | ${m.taintGenPerBoot.join("/")} | ${m.repairedPerBoot.join("/")} | ${m.tableHookedAfterUninstall} |`); }
  const md=[...hd,"","## 判据",
   "J4 来路 sha 族＋带/帧/mode/门族＋boots⇄resets＋boot·bootend 行数⇄boots＋门名册⇄冻结名册"
   +"＋审计穷尽数 checked⇄**盘上** idiom 模块现算的例程对数＋r2 复跑件结构面（P5e10 第二证人）；",
   "S1 名册腿（在册性三方核＋审计面穷尽 checked⇄全名册条数）；A 同表腿（boot≥2 同一张 cpu.compiled）；",
   "B boot 数腿（1/1/2/3/4 带各自 boots⇄预期）；D depth 腿（装后 1 层∧跑完复验 1 层∧到站层数恒 1∧nested 0∧origKind 全 pristine）；",
   "K 遗留腿（teardown 装前恒 0；no-teardown boot≥2 非 idiom 门 1／idiom 门 0，且遗留钩归属＝自家）；",
   "R 全表残留腿（整张编译表扫钩：teardown 每 boot 拆钩后 0 枚／下一 boot 起手 0 枚；no-teardown boot≥2 起手只剩**非 idiom 门那 9 枚**自家钩——idiom 门那 11 枚的钩没消失，是从表上转嫁给 shell.__idioOrig／mod.gen，由 G 腿接手；起表全表钩数还须⇄逐门装前层数逐枚对上；旗标⇄扫描互咬＝sameTable=false 则全表钩数必须 0；逐门遗留归属枚数⇄全表自家钩数（后两支＝P5e10 给 A／K 补的第二证人））；",
   "G idiom 生命周期腿（teardown 污染 0 枚且 repair 0 次；no-teardown boot≥2 污染＝11 枚 idiom 门×2 处且修完归零；doublewrap 同样污染但**不修**⇒ 2 层污染件原样留到 boot 末）；",
   "T 守恒腿（Σboot＝tail 合计∧ΣrawDepth＝到站（P5e10 起四档全查，不再只查 teardown／no-teardown）"
   +"∧no-teardown⇄teardown 等∧doublewrap＝2×∧doublewrap **逐层枚数**⇄同带同 boot 同门的 teardown 到站（P5e10 给 PIN 的层号直方补的第二证人））；",
   "P 扰动腿（四档逐 boot 行为指纹⇄control 逐字段等）；E 复算腿（r1⇄r2 逐行等）；",
   "X 交叉对读（std 八门⇄p5b168 发布 fixed.gates，三带逐门等）；PIN（"+PINKEYS.length+" 键×"+Object.keys(B).length+" 实测钉）；",
   "DW（doublewrap 负对照：装后 2 层∧到站见 2 层∧nested>0∧hooked 桶非空∧boot≥2 装前就看见上一 boot 留的 2 层＝审计有牙的证人）。","",
   "## 只登记不作判据（声明盲区）",
   "idiom shell 函数对象跨 boot **是同一枚**（module 缓存）⇒ 其内部 memo 状态是否跨 boot 泄漏不在本批判据内（P1-a 只审 mod.gen / __idioOrig 两处引用）；",
   "doublewrap 档的到站是**人造**双层，不作为任何游戏结论；toStable 之外的 PPU 逐 dot 态不入指纹（P 腿取帧末整幅缓冲 sha＋寄存器＋cycles）；",
   "扩门到站数为 0 的格（各带覆盖不同）只贡献结构证据；E 复算腿只跑 control／teardown 两档（另两档本就与它们同字节同代码路径）。",
   ""];
  fs.writeFileSync(base+".md",md.join("\n")+"\n"); }
console.log("SUMMARIZE ok bands="+Object.keys(B).join(","));
