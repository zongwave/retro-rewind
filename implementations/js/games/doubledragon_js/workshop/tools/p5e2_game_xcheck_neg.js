"use strict";
/* P5e2/P5e3 · 复刻本体 ⇄ oracle 差分仪的**负对照驱动器**（issue #2 复审「重要限制」第 4 条）
 *
 * 背景：issue #2 最新那条审核意见的第四条限制说"本工具不运行游戏复刻本体 ⇒ 不能替代游戏
 * 行为/画面差分测试"。差分仪本体 tools/machine_xcheck.js 早就在跑复刻并与 jsnes oracle
 * lock-step 逐帧对拍，但它从没进过 ci_js_battery.sh，也从没有过**负对照**——一条只会打印
 * PASS 的门，和一台咬不动的差分仪，在闸门账上长得一模一样。本工具就是那枚牙。
 *
 * 机理（三件缺一不可，顺序固定）：
 *   ① 在 $SB 下搭一座**沙箱**：只把差分仪需要的东西搬进去（差分仪与 rom_image 是真副本，
 *      boards/ 是符号链接，translated/blocks.json 与 game/gen/* 按需真副本/符号链接），
 *      全部内容再下沉一层到 $SB/x/ —— 因为差分仪里地道层是
 *      require("../../idiom/index.js")（从 tools/ 往上两级），下沉后它读到的是
 *      $SB/idiom 这份**沙箱副本**，正本地道层一字不碰。
 *      为什么非得是沙箱而不是给差分仪加 --blocks/--idiom-dir：machine_xcheck.js 的
 *      blocks/gen/idiom 路径是 __dirname 硬编码的，而它已被
 *      evidence/p5d1_gate_selfcheck_checksums.txt 与 evidence/p5d8_current.sha256 钉住
 *      （sha eacae86f…）⇒ 改它的字节要连带动两本已发布台账；沙箱让差分仪**一字未改**，
 *      被改的只是它读到的复刻侧产物。
 *   ② 先跑**沙箱正本**：未改动的沙箱必须 PASS（P5b167⑤ 的纪律——BASE 必须先绿，
 *      否则"红"可能只是沙箱搭坏了）。
 *   ③ 再跑**突变副本**：只改复刻侧一枚指令的翻译/一层外壳的形状，oracle 侧一无所知
 *      （ROM 由 romdata+codeconst 重建且 md5 自校 ⇒ 双侧 ROM 逐位相同；`--rom` 改的是
 *      双侧，不能当负对照）。
 *      突变分两型，判据相反，都必须在结尾**还原复绿**之外另有闭环：
 *        · 语义突变（--expect CAUGHT）：差分仪必须退 1 并打印 MACHINE XCHECK FAIL，
 *          且首枚分叉帧 ≤ --max-first-fail（牙钝到很晚才咬＝CAUGHT_LATE＝红）。
 *        · 等价突变（--expect EQUIVALENT）：按设计**不该**被咬（改的是语义等价的形状），
 *          正本绿＋负腿也绿 ⇒ VERDICT EQUIVALENT（rc=0）。它的用处是把"MISSED 不等于
 *          仪器失灵"这件事钉成读数；哪天真被咬住 ⇒ NOT_EQUIVALENT＝rc=1＝配方/台账过期。
 *
 * 四条腿（--route）：
 *   translated   ：translated/blocks.json 里 blocks["129941"]（phys $1FB95）的 [0xA5]→[0xA4]
 *                  （LDA $F1 → LDY $F1）；flags --translated；期望 CAUGHT（实测首叉帧 133）。
 *   compiled     ：game/gen/dd2.prg.gen.js 里 M[129941] 函数体的 `c.a=v;`→`c.y=v;`；
 *                  flags --compiled；期望 CAUGHT（实测首叉帧同为 133，两条路线互校）。
 *   idiom        ：沙箱副本 idiom/shell.js 单区间外壳里的派发键
 *                  `const ph=c.physOf(c.pc);`→`const ph=c.physOf((c.pc+1)&0xffff);`；
 *                  flags --compiled --idiom；期望 CAUGHT（实测首叉帧 0＝上带即崩 KIL）。
 *                  ★地道层的指令语义仍走 c.compiled[ph]（回退 c.step()）⇒ 这枚突变改的是
 *                  "外壳拿什么键去查编译表"，是真语义突变，不是形状突变。★
 *   idiom-span   ：同一区域的边界守卫 `if(ph<lo||ph>=hi) return;`→`if(ph<lo||ph>hi) return;`
 *                  （右移一格＝例程尾后那一格改由编译派发执行，按 span 设计语义等价）；
 *                  flags --compiled --idiom；期望 **EQUIVALENT**。
 *                  ★这枚就是"地道层 span/边界按设计语义透明"的读数：咬不住不是牙钝，
 *                  是设计如此；把它做成常驻门，才免得将来把 MISSED 误读成仪器失灵。★
 *
 * 配方漂移一律**响亮报错**（rc=2）而不是静默放行：锚点不唯一／突变串不唯一／原文与钉住的
 * 期望不等（含 idiom 区域整体 sha 不符）⇒ 立刻红，绝不"改不动就算过"。
 *
 * 用法：node tools/p5e2_game_xcheck_neg.js --route translated|compiled|idiom|idiom-span
 *          --sb DIR [--frames 600] [--tape tapes/tape_script.json] [--max-first-fail 300]
 *          [--json F] [--keep]   （缺省跑完删沙箱；--keep 保留以便人看）
 * 退出码：0＝正本绿且结论与 --route 的期望一致（CAUGHT 腿被咬住／EQUIVALENT 腿未被咬）；
 *         1＝结论与期望相反（CAUGHT 腿没咬住＝差分仪失效，或被咬得太晚，或 EQUIVALENT 腿
 *            被咬住＝span 等价的台账过期）；
 *         2＝用法错／配方对不上／沙箱正本不绿（＝本工具或仪器坏了，不是复刻坏了）。*/
const fs=require("fs"), path=require("path"), cp=require("child_process"), crypto=require("crypto");

const W=path.join(__dirname,"..");                 // workshop 根
const DD=path.join(W,"..");                        // doubledragon_js 根（idiom/ 在这里）
function arg(name,dflt){ const i=process.argv.indexOf(name); return i>=0?process.argv[i+1]:dflt; }
const ROUTE=arg("--route","");
const SB=path.resolve(arg("--sb",""));
const FRAMES=parseInt(arg("--frames","600"),10);
const TAPE=path.resolve(arg("--tape",path.join(W,"tapes/tape_script.json")));
const MAXFF=parseInt(arg("--max-first-fail","300"),10);
const JSONOUT=arg("--json","");
const KEEP=process.argv.includes("--keep");
/* 路线表：flags＝差分仪开关；expect＝这条腿**应该**被咬住还是**应该**咬不住。
 * 坑（照登）：--idiom 单独给无效，machine_xcheck.js 只在 cmpOn 分支里挂 idiom，
 * 所以地道层两条腿的 flags 必须是 --compiled --idiom 两枚一起。 */
const ROUTES={
  translated:  { flags:["--translated"],             expect:"CAUGHT" },
  compiled:    { flags:["--compiled"],               expect:"CAUGHT" },
  idiom:       { flags:["--compiled","--idiom"],     expect:"CAUGHT" },
  "idiom-span":{ flags:["--compiled","--idiom"],     expect:"EQUIVALENT" }
};
function usage(msg){ if(msg) console.error("用法错："+msg); console.error(
  "p5e2_game_xcheck_neg.js --route translated|compiled|idiom|idiom-span --sb DIR"+
  " [--frames N] [--tape T] [--max-first-fail N] [--json F] [--keep]");
  process.exit(2); }
if(!ROUTES[ROUTE]) usage("--route 只能是 translated / compiled / idiom / idiom-span");
const FLAGS=ROUTES[ROUTE].flags, EXPECT=ROUTES[ROUTE].expect;
if(!SB||!FS()) usage("--sb DIR 必填（沙箱根，跑批请放 $OUT 下）");
function FS(){ try{ fs.mkdirSync(SB,{recursive:true}); return true; }catch(e){ return false; } }
// 安全卫兵：本工具会往 --sb 里写文件、并在结尾 rm -rf 整个 --sb ⇒ 绝不允许指向仓库
const WABS=path.resolve(W);
if(SB===WABS||SB===path.dirname(WABS)||SB.startsWith(WABS+path.sep)||SB==="/"||SB===path.parse(SB).root)
  usage("--sb 不能在仓库内、不能是根目录（本工具会写入并在结尾删除该目录）："+SB);
if(!Number.isInteger(FRAMES)||FRAMES<=0) usage("--frames 需正整数");
if(!Number.isInteger(MAXFF)||MAXFF<0) usage("--max-first-fail 需非负整数");
if(!fs.existsSync(TAPE)) usage("带子不存在："+TAPE);
const sha256=(p)=>crypto.createHash("sha256").update(fs.readFileSync(p)).digest("hex");
const shaTxt=(s)=>crypto.createHash("sha256").update(s).digest("hex");

/* 锚点：phys $1FB95 是 600 帧 tape_script 上跑得最热的一枚指令（1.5M 次/600 帧，
 * 由 tools/p5e2_game_xcheck_neg.js 自带的 blockHits 探针实测，读数见 evidence/p5e2_game_xcheck.md）。
 * 前两条路线各钉一份"原文必须长这样"，对不上＝配方漂了。
 * 后两条路线钉的是 idiom/shell.js **单区间外壳区域**的边界：区域头那行唯一，区域尾标记
 * `shell.__idioShell=1;` 在单区间/多区间两个 shell 里各出现一次 ⇒ 取"头之后的第一次出现"。
 * 为什么必须按区域定位（血泪）：`const ph=c.physOf(c.pc);`、`if(c.blockStop …)`、
 * `if(fn) fn(c); else c.step();` 这些行在两个 shell 里**各出现一次**，整文件不唯一；
 * 整文件 replace 会同时改到多区间外壳（那是另一层语义），或者被"出现 2 次"的卫兵挡死。
 * 区域整体 sha 一并钉住 ⇒ 外壳内部任何漂移（哪怕与突变点无关）都会先在这里响亮报错。 */
const ANCHOR=129941;                                 // phys $1FB95
const IDIOM_REL="idiom/shell.js";                    // 相对 doubledragon_js 根
const IDIOM_REGION_HEAD="const lo=spans[0][0], hi=spans[0][1];";
const IDIOM_REGION_TAIL="shell.__idioShell=1;";
const IDIOM_REGION_SHA="1977979b796565d5b868b01385bc18ed4fa777e0ec314f3c1da25b942084a358";
const MUT={
  translated:{ rel:"translated/blocks.json",
    wantOpcode:0xA5, opcode:0xA4,
    wantText:"A5 (LDA $F1) -> A4 (LDY $F1)" },
  compiled:{  rel:"game/gen/dd2.prg.gen.js",
    fnHead:"M[129941]=function LFB95(c){",
    wantBody:"M[129941]=function LFB95(c){\n  c.fetchConst(0xA5);\n  { const ea=c.fetchConst(0xF1);const v=c.read(ea); c.a=v; c.nz(v); }\n  c.edge();\n};",
    from:"c.a=v;", to:"c.y=v;",
    wantText:"LDA $F1 的效果写 a -> 写 y（同长度、同操作数、只换寄存器）" },
  idiom:{ idiomFind:"const ph=c.physOf(c.pc);",
    idiomTo:"const ph=c.physOf((c.pc+1)&0xffff);",
    wantText:"单区间外壳的编译表派发键 pc -> pc+1（外壳查错例程＝语义突变）" },
  "idiom-span":{ idiomFind:"if(ph<lo||ph>=hi) return;",
    idiomTo:"if(ph<lo||ph>hi) return;",
    wantText:"例程 span 右界 ph>=hi -> ph>hi（尾后一格交回编译派发＝按设计语义等价）" }
};

/* ---------- 沙箱（内容整体在 $SB/x 下，地道层副本在 $SB/idiom，见文件头①） ---------- */
const X=path.join(SB,"x");
const cpFile=(src,dst)=>{ fs.mkdirSync(path.dirname(dst),{recursive:true}); fs.writeFileSync(dst,fs.readFileSync(src)); };
const ln=(target,link,dir)=>{ fs.mkdirSync(path.dirname(link),{recursive:true});
  if(!fs.existsSync(link)) fs.symlinkSync(target,link,dir?"dir":"file"); };
function cpTree(src,dst){ fs.mkdirSync(dst,{recursive:true});
  for(const e of fs.readdirSync(src,{withFileTypes:true})){
    const a=path.join(src,e.name), b=path.join(dst,e.name);
    if(e.isDirectory()) cpTree(a,b); else cpFile(a,b); } }
function buildSandbox(){
  cpFile(path.join(W,"tools/machine_xcheck.js"), path.join(X,"tools/machine_xcheck.js"));
  cpFile(path.join(W,"tools/rom_image.js"),      path.join(X,"tools/rom_image.js"));
  ln(path.join(W,"boards"), path.join(X,"boards"), true);
  // translated/：blocks.json 必须是真副本（它就是突变点）；js/ 只被 --rendered 用，链过去即可
  cpFile(path.join(W,"translated/blocks.json"),  path.join(X,"translated/blocks.json"));
  if(fs.existsSync(path.join(W,"translated/js")))
    ln(path.join(W,"translated/js"), path.join(X,"translated/js"), true);
  // game/gen/：三件不动的链过去，prg.gen.js 先链（正本跑完再换成真突变件）
  for(const f of ["dd2.romdata.gen.js","dd2.codeconst.gen.js","dd2.code.ranges.json"])
    ln(path.join(W,"game/gen/"+f), path.join(X,"game/gen/"+f), false);
  ln(path.join(W,"game/gen/dd2.prg.gen.js"), path.join(X,"game/gen/dd2.prg.gen.js"), false);
  // 地道层：整树真副本 ⇒ $SB/idiom（差分仪从 $SB/x/tools 往上两级正好取到它）。
  // 四条腿一律拷：id 两条要改它，tr/cmp 两条虽不加载它，也让四条腿的沙箱形状一致。
  cpTree(path.join(DD,"idiom"), path.join(SB,"idiom"));
}
/* ---------- 突变（复刻侧独有，oracle 无从得知） ---------- */
/* 地道层区域的通用替换：区域锚定＋原文钉 sha＋出现次数钉＝1，任何不符 rc=2。 */
function applyIdiomMutation(m){
  const src=path.join(DD,IDIOM_REL);
  const txt=fs.readFileSync(src,"utf8");
  const headIdx=txt.indexOf(IDIOM_REGION_HEAD);
  if(headIdx<0||txt.indexOf(IDIOM_REGION_HEAD,headIdx+1)>=0) throw new Error(
    "配方漂移：idiom/shell.js 里区域头出现 "+(headIdx<0?0:txt.split(IDIOM_REGION_HEAD).length-1)+
    " 次，需恰 1 次："+IDIOM_REGION_HEAD);
  const tailIdx=txt.indexOf(IDIOM_REGION_TAIL,headIdx);
  if(tailIdx<0) throw new Error("配方漂移：区域头之后找不到区域尾标记 `"+IDIOM_REGION_TAIL+"`");
  const region=txt.slice(headIdx,tailIdx+IDIOM_REGION_TAIL.length);
  const regionSha=shaTxt(region);
  if(regionSha!==IDIOM_REGION_SHA) throw new Error(
    "配方漂移：单区间外壳区域整体 sha "+regionSha+" ≠ 钉住的 "+IDIOM_REGION_SHA+
    "\n---实测区域---\n"+region);
  const n=region.split(m.idiomFind).length-1;
  if(n!==1) throw new Error("配方漂移：区域内 `"+m.idiomFind+"` 出现 "+n+" 次，需恰 1 次");
  const mutated=txt.slice(0,headIdx)+region.replace(m.idiomFind,m.idiomTo)+
                txt.slice(tailIdx+IDIOM_REGION_TAIL.length);
  if(mutated===txt) throw new Error("配方漂移：替换后文本与原文相同（突变空转）");
  const dst=path.join(SB,"idiom","shell.js");
  const before=sha256(src);
  fs.writeFileSync(dst,mutated);
  return { target:IDIOM_REL, anchor:"shell.js 单区间外壳区域 sha "+IDIOM_REGION_SHA.slice(0,16)+"…",
           mutation:m.wantText, pristineSha:before, mutatedSha:sha256(dst),
           pristineBytes:fs.statSync(src).size };
}
function applyMutation(){
  const m=MUT[ROUTE];
  if(ROUTE==="idiom"||ROUTE==="idiom-span") return applyIdiomMutation(m);
  const dst=path.join(X,m.rel);
  if(ROUTE==="translated"){
    const j=JSON.parse(fs.readFileSync(path.join(W,m.rel),"utf8"));
    const cur=j[String(ANCHOR)];
    if(!Array.isArray(cur)||cur.length!==1) throw new Error(
      "配方漂移：blocks.json["+ANCHOR+"] 不是单指令块，实测 "+JSON.stringify(cur));
    if(cur[0]!==m.wantOpcode) throw new Error(
      "配方漂移：blocks.json["+ANCHOR+"][0]=0x"+cur[0].toString(16)+"，钉的是 0x"+m.wantOpcode.toString(16));
    const before=sha256(path.join(W,m.rel));
    j[String(ANCHOR)]=[m.opcode];
    fs.writeFileSync(dst,JSON.stringify(j));
    return { target:m.rel, anchor:"blocks["+ANCHOR+"]", mutation:m.wantText, pristineSha:before,
             mutatedSha:sha256(dst), pristineBytes:fs.statSync(path.join(W,m.rel)).size };
  }
  const src=path.join(W,m.rel); const txt=fs.readFileSync(src,"utf8");
  const parts=txt.split(m.fnHead);
  if(parts.length!==2) throw new Error("配方漂移：prg.gen.js 里 "+m.fnHead+" 出现 "+(parts.length-1)+" 次，需恰 1 次");
  const endIdx=parts[1].indexOf("\n};");
  if(endIdx<0) throw new Error("配方漂移：锚点函数体后面找不到 `\\n};`");
  const body=m.fnHead+parts[1].slice(0,endIdx+3);
  if(body!==MUT.compiled.wantBody) throw new Error(
    "配方漂移：锚点函数体与钉住的原文不同：\n---实测---\n"+body+"\n---钉住---\n"+MUT.compiled.wantBody);
  const n=body.split(m.from).length-1;
  if(n!==1) throw new Error("配方漂移：函数体里 `"+m.from+"` 出现 "+n+" 次，需恰 1 次");
  const mutated=txt.replace(body, body.replace(m.from,m.to));
  if(mutated===txt) throw new Error("配方漂移：替换后文本与原文相同（突变空转）");
  if(Buffer.byteLength(mutated)!==Buffer.byteLength(txt)) throw new Error("配方漂移：突变改变了文件长度（不该）");
  const before=sha256(src);
  fs.rmSync(dst);                       // 拆掉指向仓内正本的符号链接
  fs.writeFileSync(dst,mutated);
  return { target:m.rel, anchor:"prg.gen.js M["+ANCHOR+"] LFB95", mutation:m.wantText,
           pristineSha:before, mutatedSha:sha256(dst), pristineBytes:fs.statSync(src).size };
}
/* ---------- 跑差分仪 ---------- */
function xcheck(tag,flags){
  const log=path.join(SB,tag+".log");
  const args=[path.join(X,"tools/machine_xcheck.js"),String(FRAMES),...flags,
              "--buf-every","1","--tape",TAPE];
  const r=cp.spawnSync(process.execPath,args,{cwd:SB,encoding:"utf8",maxBuffer:1<<28});
  fs.writeFileSync(log,(r.stdout||"")+(r.stderr?"\n--stderr--\n"+r.stderr:""));
  const out=(r.stdout||"")+(r.stderr||"");
  /* 首叉帧＝**第一条分叉行**。坑（照登）：差分仪每 32 帧打一条 `frame 31: ok (…)`,
   * 首版用 `^frame (\d+)` 抓到的是那条 ok 行 ⇒ firstFailFrame 恒 31，是个假读数。
   * 分叉行的形状只有三种：`frame F (cyc …): …` / `frame F: FRAMEBUFFER diff …` / `frame F: crash …`。*/
  const isFailLine=(l)=>/^frame \d+/.test(l)&&!/: ok \(/.test(l)&&!/: RESET /.test(l);
  const fl=out.split("\n").find(isFailLine);
  const firstFail=fl?/^frame (\d+)/.exec(fl):null;
  const rec={ rc:r.status===null?-1:r.status, log:path.basename(log),
    pass:/MACHINE XCHECK PASS/.test(out), failMarker:/MACHINE XCHECK FAIL/.test(out),
    crash:/crash O=|crash M=/.test(out),
    firstFailFrame:firstFail?parseInt(firstFail[1],10):null,
    firstFailText:fl?fl.slice(0,200):null,
    bufChecks:(/buf checks=(\d+)/.exec(out)||[])[1]||null,
    tail:out.trim().split("\n").slice(-2).join(" | ").slice(0,400) };
  // 地道层两条腿：必须证明外壳**真的挂上了**（否则"没咬住"可能只是 idiom 压根没加载）
  if(flags.includes("--idiom")){
    const g=/idiom: (\d+) 例程/.exec(out);
    rec.idiomRoutines=g?parseInt(g[1],10):null;
    if(rec.idiomRoutines===null) throw new Error(
      "仪器读数异常：带 --idiom 却没打印 `idiom: N 例程` ⇒ 地道层没挂上，本结果不作数");
  }
  return rec;
}
/* ---------- 主流程 ---------- */
function cleanup(){ if(KEEP) console.log("  sandbox kept: "+SB); else fs.rmSync(SB,{recursive:true,force:true}); }
if(!fs.existsSync(path.join("/home/ft/wzong/workspace/src/_tools/headless/node_modules/jsnes/dist/jsnes.js")))
  usage("oracle（jsnes）不在盘上——这道门的前提是差分仪能装 oracle；缺 oracle 请由跑批报 NA，不是本门红");
// json 里**不写沙箱路径**（连 basename 都不写）：那玩意每次跑/每台机器都不同 ⇒ 产物无法逐字节
// 复现就进不了台账。沙箱位置由 --sb 现场决定，跑批的 stdout 里有；件里只留可复现的量。
// ★键集与 P5e2 那两份已发布件**逐字节兼容**（P5e3 没往顶层加任何键，flags/expect 只进 stdout
// 不进 json）⇒ evidence/p5e2_neg_translated.json 与 _compiled.json 不必重钉，重跑必须 cmp 相同。
const res={ route:ROUTE, frames:FRAMES, tape:path.relative(W,TAPE),
            maxFirstFail:MAXFF,
            instrument:"tools/machine_xcheck.js", instrumentSha:sha256(path.join(W,"tools/machine_xcheck.js")) };
try{
  buildSandbox();
  res.positive=xcheck("positive",FLAGS);
  if(!res.positive.pass||res.positive.rc!==0){
    res.verdict="SANDBOX_NOT_GREEN";
    console.error("沙箱正本不绿（rc="+res.positive.rc+"）⇒ 沙箱/仪器坏了，本结果不作数，也不得读成复刻有分叉");
    console.error("   tail: "+res.positive.tail);
    if(JSONOUT) fs.writeFileSync(JSONOUT,JSON.stringify(res,null,1));
    process.exitCode=2; cleanup(); return;
  }
  res.mutation=applyMutation();
  res.negative=xcheck("negative",FLAGS);
  const caught=res.negative.rc!==0 && res.negative.failMarker;
  const prompt=res.negative.firstFailFrame!==null && res.negative.firstFailFrame<=MAXFF;
  if(EXPECT==="CAUGHT"){
    res.verdict=(caught&&prompt)?"CAUGHT":(caught?"CAUGHT_LATE":"MISSED");
  }else{
    // EQUIVALENT 腿：正本绿（上面已判）＋负腿也绿 ⇒ 等价；被咬住 ⇒ 台账过期，红。
    if(!res.negative.pass||res.negative.rc!==0) res.verdict="NOT_EQUIVALENT";
    else res.verdict="EQUIVALENT";
  }
  res.caught=!!caught; res.prompt=!!prompt;
  console.log("route="+ROUTE+" flags="+FLAGS.join(" ")+" expect="+EXPECT+" frames="+FRAMES+" tape="+res.tape);
  console.log("  positive(sandbox pristine): rc="+res.positive.rc+" PASS buf checks="+res.positive.bufChecks+
              (res.positive.idiomRoutines!=null?" idiom 例程="+res.positive.idiomRoutines:""));
  console.log("  mutation: "+res.mutation.anchor+" — "+res.mutation.mutation);
  console.log("            pristine sha "+res.mutation.pristineSha.slice(0,16)+"… -> mutated "+res.mutation.mutatedSha.slice(0,16)+"…");
  console.log("  negative: rc="+res.negative.rc+" failMarker="+res.negative.failMarker+
              " firstFailFrame="+res.negative.firstFailFrame+" (<= "+MAXFF+"?) crash="+res.negative.crash+
              (res.negative.idiomRoutines!=null?" idiom 例程="+res.negative.idiomRoutines:""));
  console.log("  VERDICT "+res.verdict);
  if(JSONOUT) fs.writeFileSync(JSONOUT,JSON.stringify(res,null,1));
}catch(e){ console.error("配方/沙箱报错（响亮，不静默）："+e.message); cleanup(); process.exit(2); }
cleanup();
if(res.verdict!==EXPECT) process.exitCode=1;
