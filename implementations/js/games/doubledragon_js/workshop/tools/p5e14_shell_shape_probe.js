"use strict";
/* P5e14 · 地道层外壳**形状**的可观察面探针（issue #2 第 4 条审核 §4 第④条余项"idiom 其余形状无牙"）
 *
 * 为什么需要它：tools/p5e2_game_xcheck_neg.js 能回答"这枚突变咬不咬得住"，但**答不出"咬不住是
 * 因为按设计等价，还是因为这条带子上压根没有读数"**——这两种"没红"在闸门账上长得一模一样。
 * 本探针在**不改正本一行语句**的前提下往两个外壳里插纯计数读数，跑同一条带子，把"每种形状
 * 在这条带子上有没有正例"逐条数出来，用来把 neg 腿的 expect 分成 EQUIVALENT 与 BLIND 两类：
 *   H|<壳>|<entry>            外壳到站数（未撞上重入卫兵的那次进入）
 *   REENTER|<壳>|<entry>      自身重入撞上重入卫兵 ⇒ busy 那枚突变有无读数
 *   GE8|<壳>|<entry>          单次到站里循环走满 8 次的次数 ⇒ 护栏 65536→8 的突变侧支路有无读数
 *   GUARDMAX|<壳>|<entry>     单次到站里循环走到第 65535 次（护栏真耗尽）
 *   N|<壳>|<entry>            指令边界上确有挂起 NMI/IRQ 的次数 ⇒ "为 NMI/IRQ 让位"那行有无读数
 *   M|multi|<entry>           多区间外壳逃逸（pc 落在所有区间之外）
 *   S|multi|<entry>|<si>      pc 落在**第 si(>=1) 个区间内** ⇒ "只扫第一区间"那枚突变有无读数
 *   FIRSTCELL|multi|<entry>|<si>  pc 正落在第 si 个区间**首格** ⇒ 左界突变有无读数
 *   RIGHTCELL|multi|<entry>   pc 正落在某区间**尾后一格** ⇒ 右界突变有无读数
 *   PCDUMP|multi|<entry>|<pc> 多区间外壳循环内每次迭代的 pc 直方（尾差分析用，别再改探针重跑）
 *
 * ★血泪教训（本批自己踩的，也是本工具两道自校验存在的全部理由）：第一版探针把多区间外壳的逃逸行
 *   `if(!(ph>=0 && spanHas(spans,ph))) return;` **整行换成**"计数 + return"，看着等价，实际把
 *   "区间外那一格"从"外壳交回外层派发"改成了"外壳自己派发那一格"——而这正是本批要研究的形状之一。
 *   症状＝两版探针的 H|multi 差 20 倍（1802 vs 87），而两遍差分仪都 PASS（机器状态没变，变的
 *   是**谁来派发**）⇒ 只看"探针自己也 PASS"根本抓不到。⇒ 于是立了两道闸：
 *     ① 只许**整行插入**：每枚计数单独成行并带行尾标记，把所有带标记的行整行删掉必须逐字节回到
 *        正本（现验，红则不出数）；
 *     ② 插行前后各跑一遍差分仪，两份日志必须逐字节相同（换了派发者就会改变周期数/缓冲读数）。
 *   口径：这是**仪器侧**读数，不是机器事实；某形状在这里读数为 0 ⇒ 只能说"这条带子分不开它与正本"。
 *
 * 用法：node tools/p5e14_shell_shape_probe.js --sb DIR [--frames 600] [--tape T] [--buf-every 1000]
 *          [--json F] [--keep]
 * 退出码：0＝两遍都 PASS 且日志逐字节相同（读数可引）；2＝沙箱/配方/自校验坏（不读数）。*/
const fs=require("fs"), path=require("path"), cp=require("child_process"), crypto=require("crypto");
const W=path.join(__dirname,"..");                 // workshop 根
const DD=path.join(W,"..");                        // doubledragon_js 根（idiom/ 在这里）
function arg(n,d){ const i=process.argv.indexOf(n); return i>=0?process.argv[i+1]:d; }
const SB=path.resolve(arg("--sb",""));
const FRAMES=parseInt(arg("--frames","600"),10);
const TAPE=path.resolve(arg("--tape",path.join(W,"tapes/tape_script.json")));
const BUF=arg("--buf-every","1000");
const JSONOUT=arg("--json","");
const KEEP=process.argv.includes("--keep");
const MARK="/*P5E14P*/";
function usage(m){ if(m) console.error("用法错："+m);
  console.error("p5e14_shell_shape_probe.js --sb DIR [--frames N] [--tape T] [--buf-every N] [--json F] [--keep]");
  process.exit(2); }
if(!SB) usage("--sb DIR 必填（本工具会写入并在结尾删除该目录）");
const WABS=path.resolve(W);
if(SB===WABS||SB.startsWith(WABS+path.sep)||SB==="/"||SB===path.parse(SB).root)
  usage("--sb 不能在仓库内/根目录："+SB);
const X=path.join(SB,"x");
const sha256=(p)=>crypto.createHash("sha256").update(fs.readFileSync(p)).digest("hex");
const cpFile=(s,d)=>{ fs.mkdirSync(path.dirname(d),{recursive:true}); fs.writeFileSync(d,fs.readFileSync(s)); };
const ln=(t,l,dir)=>{ fs.mkdirSync(path.dirname(l),{recursive:true}); if(!fs.existsSync(l)) fs.symlinkSync(t,l,dir?"dir":"file"); };
function cpTree(s,d){ fs.mkdirSync(d,{recursive:true});
  for(const e of fs.readdirSync(s,{withFileTypes:true})){ const a=path.join(s,e.name),b=path.join(d,e.name);
    if(e.isDirectory()) cpTree(a,b); else cpFile(a,b); } }
/* 沙箱形状与 p5e2_game_xcheck_neg.js 一致：差分仪/rom_image 真副本、boards 与 gen 链接、
 * translated/blocks.json 真副本、地道层整树真副本到 $SB/idiom（差分仪从 x/tools 往上两级取它）。*/
function buildSandbox(){
  cpFile(path.join(W,"tools/machine_xcheck.js"), path.join(X,"tools/machine_xcheck.js"));
  cpFile(path.join(W,"tools/rom_image.js"),      path.join(X,"tools/rom_image.js"));
  ln(path.join(W,"boards"), path.join(X,"boards"), true);
  cpFile(path.join(W,"translated/blocks.json"),  path.join(X,"translated/blocks.json"));
  if(fs.existsSync(path.join(W,"translated/js"))) ln(path.join(W,"translated/js"), path.join(X,"translated/js"), true);
  for(const f of ["dd2.romdata.gen.js","dd2.codeconst.gen.js","dd2.code.ranges.json","dd2.prg.gen.js"])
    ln(path.join(W,"game/gen/"+f), path.join(X,"game/gen/"+f), false);
  cpTree(path.join(DD,"idiom"), path.join(SB,"idiom"));
}
/* ---------- 插行表：anchor＝正本里的**整行**（含缩进，必须恰 need 次），line＝单独成行的计数 ----------
 * 两个 shell 的同名语句只差缩进（单区间 6/8/10 空格，多区间 4/6/8 空格）⇒ 整行精确匹配即可定界。 */
const INS=[
  { anchor:"      if(busy[0]) return;", at:"before",
    line:"      if(busy[0]) C(\"REENTER|single|\"+entry); else C(\"H|single|\"+entry);" },
  { anchor:"        for(let guard=0; guard<65536; guard++){", at:"after",
    line:"          if(guard===7) C(\"GE8|single|\"+entry); if(guard===65535) C(\"GUARDMAX|single|\"+entry);" },
  { anchor:"          if(c.crashed||c.resetPending||c.pendingNmi||c.pendingIrq) return;", at:"before",
    line:"          if(c.pendingNmi||c.pendingIrq) C(\"N|single|\"+entry);" },
  { anchor:"          if(ph===entry){ if(gen===null) gen=genGetter(); gen(c); continue; }", at:"before",
    line:"          if(ph===lo) C(\"FIRSTCELL|single|\"+entry+\"|0\");" },
  { anchor:"    if(busy[0]) return;", at:"before",
    line:"    if(busy[0]) C(\"REENTER|multi|\"+entry); else C(\"H|multi|\"+entry);" },
  { anchor:"      for(let guard=0; guard<65536; guard++){", at:"after",
    line:"        if(guard===7) C(\"GE8|multi|\"+entry); if(guard===65535) C(\"GUARDMAX|multi|\"+entry);" },
  { anchor:"        if(c.crashed||c.resetPending||c.pendingNmi||c.pendingIrq) return;", at:"before",
    line:"        if(c.pendingNmi||c.pendingIrq) C(\"N|multi|\"+entry);" },
  { anchor:"        if(!(ph>=0 && spanHas(spans,ph))) return;", at:"before",
    line:"        { const q=spanIdx(spans,ph); if(q<0) C(\"M|multi|\"+entry); else { if(ph===spans[q][0]) C(\"FIRSTCELL|multi|\"+entry+\"|\"+q); if(q>=1) C(\"S|multi|\"+entry+\"|\"+q); } if(spans.some((s)=>s[1]===ph)) C(\"RIGHTCELL|multi|\"+entry); C(\"PCDUMP|multi|\"+entry+\"|\"+ph); }" }
];
const HELPERS=[
  "function spanIdx(spans,p){ for(let i=0;i<spans.length;i++){ const s=spans[i]; if(p>=s[0]&&p<s[1]) return i; } return -1; } "+MARK,
  "function C(k){ (globalThis.__C=globalThis.__C||{}); globalThis.__C[k]=(globalThis.__C[k]||0)+1; } "+MARK ];
function patchShell(){
  const abs=path.join(SB,"idiom","shell.js");
  const pristine=fs.readFileSync(path.join(DD,"idiom","shell.js"),"utf8");
  const lines=pristine.split("\n");
  for(const it of INS){
    const idx=[]; for(let i=0;i<lines.length;i++) if(lines[i]===it.anchor) idx.push(i);
    if(idx.length!==1) throw new Error("配方漂移：锚行出现 "+idx.length+" 次，需恰 1 次：["+it.anchor+"]");
    lines.splice(it.at==="before"?idx[0]:idx[0]+1,0,it.line+MARK);
  }
  const head=lines.findIndex((l)=>l.startsWith("function makeShell("));
  if(head<0) throw new Error("配方漂移：找不到 `function makeShell(` 行");
  lines.splice(head,0,...HELPERS);
  const txt=lines.join("\n");
  // 自校验①：删掉所有带 MARK 的行 ⇒ 必须逐字节回到正本
  const stripped=txt.split("\n").filter((l)=>!l.endsWith(MARK)).join("\n");
  if(stripped!==pristine) throw new Error("自校验①红：插行后删行回不到正本 ⇒ 探针改到了语句本身，本读数不作数");
  fs.writeFileSync(abs,txt);
  return { pristineSha:sha256(path.join(DD,"idiom","shell.js")), patchedSha:sha256(abs),
           insertedLines:txt.split("\n").filter((l)=>l.endsWith(MARK)).length };
}
const PRELOADER=()=>path.join(SB,"shape_preload.js");
function runX(tag,preload){
  const args=(preload?["--require",PRELOADER()]:[]).concat(
    [path.join(X,"tools/machine_xcheck.js"),String(FRAMES),"--compiled","--idiom","--buf-every",String(BUF),"--tape",TAPE]);
  const r=cp.spawnSync(process.execPath,args,{cwd:SB,encoding:"utf8",maxBuffer:1<<28});
  const out=(r.stdout||"")+(r.stderr||"");
  fs.writeFileSync(path.join(SB,tag+".log"),out);
  const m=/SHAPECOUNTS (.*)/.exec(out);
  return { rc:r.status, pass:/MACHINE XCHECK PASS/.test(out),
           log:out.split("\n").filter((l)=>!/^SHAPECOUNTS/.test(l)).join("\n"),
           counts:m?JSON.parse(m[1]):null };
}
function cleanup(){ if(KEEP) console.log("  sandbox kept: "+SB); else fs.rmSync(SB,{recursive:true,force:true}); }
const ORACLE="/home/ft/wzong/workspace/src/_tools/headless/node_modules/jsnes/dist/jsnes.js";
if(!fs.existsSync(ORACLE)) usage("oracle（jsnes）不在盘上："+ORACLE);
if(!fs.existsSync(TAPE)) usage("带子不存在："+TAPE);
const res={ frames:FRAMES, tape:path.relative(W,TAPE), bufEvery:Number(BUF),
            instrument:"tools/machine_xcheck.js", instrumentSha:sha256(path.join(W,"tools/machine_xcheck.js")) };
try{
  buildSandbox();
  fs.writeFileSync(PRELOADER(),
    "process.on('exit',()=>{ console.log('SHAPECOUNTS '+JSON.stringify(globalThis.__C||{})); });\n");
  res.base=runX("base",false);                       // 插行前：正本
  if(!res.base.pass||res.base.rc!==0) throw new Error("沙箱正本不绿（rc="+res.base.rc+"）⇒ 沙箱/仪器坏，不读数");
  res.patch=patchShell();
  const p=runX("patched",true);
  res.patchedRc=p.rc; res.patchedPass=p.pass; res.counts=p.counts||{};
  if(!p.pass||p.rc!==0) throw new Error("插行后不绿（rc="+p.rc+"）⇒ 探针改了行为，不读数");
  if(p.log!==res.base.log) throw new Error("自校验②红：插行前后差分仪日志不同 ⇒ 探针改了派发/周期，不读数");
  res.selfcheck={ insertOnly:true, logsIdentical:true };
  const totals={};
  for(const k in res.counts){ const kk=k.split("|")[0]; totals[kk]=(totals[kk]||0)+res.counts[k]; }
  res.totals=totals;
  console.log("probe frames="+FRAMES+" tape="+res.tape+" 正本 sha "+res.patch.pristineSha.slice(0,16)+
              "… 插行后 "+res.patch.patchedSha.slice(0,16)+"…（插 "+res.patch.insertedLines+" 行）");
  console.log("  自校验① 只插行（删行逐字节回正本）：PASS   自校验② 插行前后差分仪日志逐字节相同：PASS");
  console.log("  合计： "+JSON.stringify(totals));
  for(const kk of ["H","REENTER","GE8","GUARDMAX","N","M","S","FIRSTCELL","RIGHTCELL"]){
    const sub=Object.entries(res.counts).filter((e)=>e[0].split("|")[0]===kk)
      .map((e)=>{ const p2=e[0].split("|");
        return [(p2[1]||"")+"|0x"+Number(p2[2]).toString(16)+(p2[3]!==undefined?"|"+p2[3]:""),e[1]]; });
    console.log("  "+kk.padEnd(10)+JSON.stringify(Object.fromEntries(sub)));
  }
  if(JSONOUT){ fs.writeFileSync(JSONOUT,JSON.stringify(res,null,1)); console.log("  json: "+JSONOUT); }
}catch(e){ console.error("探针报错（响亮，不静默）："+e.message); cleanup(); process.exit(2); }
cleanup();
