"use strict";
/* P5e2 · 复刻本体 ⇄ oracle 差分仪的**负对照驱动器**（issue #2 复审「重要限制」第 4 条）
 *
 * 背景：issue #2 最新那条审核意见的第四条限制说"本工具不运行游戏复刻本体 ⇒ 不能替代游戏
 * 行为/画面差分测试"。差分仪本体 tools/machine_xcheck.js 早就在跑复刻并与 jsnes oracle
 * lock-step 逐帧对拍，但它从没进过 ci_js_battery.sh，也从没有过**负对照**——一条只会打印
 * PASS 的门，和一台咬不动的差分仪，在闸门账上长得一模一样。本工具就是那枚牙。
 *
 * 机理（三件缺一不可，顺序固定）：
 *   ① 在 $SB 下搭一座**沙箱**：只把差分仪需要的东西搬进去（差分仪与 rom_image 是真副本，
 *      boards/ 是符号链接，translated/blocks.json 与 game/gen/* 按需真副本/符号链接）。
 *      为什么非得是沙箱而不是给差分仪加 --blocks：machine_xcheck.js 的 blocks/gen 路径是
 *      __dirname 硬编码的，而它已被 evidence/p5d1_gate_selfcheck_checksums.txt 与
 *      evidence/p5d8_current.sha256 钉住（sha eacae86f…）⇒ 改它的字节要连带动两本已发布台账；
 *      沙箱让差分仪**一字未改**，被改的只是它读到的复刻侧产物。
 *   ② 先跑**沙箱正本**：未改动的沙箱必须 PASS（P5b167⑤ 的纪律——BASE 必须先绿，
 *      否则"红"可能只是沙箱搭坏了）。
 *   ③ 再跑**突变副本**：只改复刻侧一枚指令的翻译，oracle 侧一无所知（ROM 由 romdata+
 *      codeconst 重建且 md5 自校 ⇒ 双侧 ROM 逐位相同；`--rom` 改的是双侧，不能当负对照）。
 *      突变必须让差分仪退 1 并打印 MACHINE XCHECK FAIL，且首枚分叉帧 ≤ --max-first-fail。
 *
 * 两条腿＝两条执行路线各一次（同一枚指令 ph$1FB95 的 LDA $F1 → LDY $F1）：
 *   translated：translated/blocks.json 里 blocks["129941"] 的 [0xA5]→[0xA4]（只作用于复刻侧）；
 *   compiled  ：game/gen/dd2.prg.gen.js 里 M[129941] 函数体的 `c.a=v;`→`c.y=v;`。
 *
 * 配方漂移一律**响亮报错**（rc=2）而不是静默放行：锚点不唯一／突变串不唯一／原文与钉住的
 * 期望不等 ⇒ 立刻红，绝不"改不动就算过"。
 *
 * 用法：node tools/p5e2_game_xcheck_neg.js --route translated|compiled --sb DIR
 *          [--frames 600] [--tape tapes/tape_script.json] [--max-first-fail 300] [--json F]
 *          [--keep]        （缺省跑完删沙箱；--keep 保留以便人看）
 * 退出码：0＝正本绿且突变被咬住；1＝负对照没咬住（差分仪失效）或首叉太晚；
 *         2＝用法错／配方对不上／沙箱正本不绿（＝本工具或仪器坏了，不是复刻坏了）。*/
const fs=require("fs"), path=require("path"), cp=require("child_process"), crypto=require("crypto");

const W=path.join(__dirname,"..");                 // workshop 根
function arg(name,dflt){ const i=process.argv.indexOf(name); return i>=0?process.argv[i+1]:dflt; }
const ROUTE=arg("--route","");
const SB=path.resolve(arg("--sb",""));
const FRAMES=parseInt(arg("--frames","600"),10);
const TAPE=path.resolve(arg("--tape",path.join(W,"tapes/tape_script.json")));
const MAXFF=parseInt(arg("--max-first-fail","300"),10);
const JSONOUT=arg("--json","");
const KEEP=process.argv.includes("--keep");
function usage(msg){ if(msg) console.error("用法错："+msg); console.error(
  "p5e2_game_xcheck_neg.js --route translated|compiled --sb DIR [--frames N] [--tape T] [--max-first-fail N] [--json F] [--keep]");
  process.exit(2); }
if(!["translated","compiled"].includes(ROUTE)) usage("--route 只能是 translated 或 compiled");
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
 * 两条路线各钉一份"原文必须长这样"，对不上＝配方漂了。 */
const ANCHOR=129941;                                 // phys $1FB95
const MUT={
  translated:{ rel:"translated/blocks.json",
    wantOpcode:0xA5, opcode:0xA4,
    wantText:"A5 (LDA $F1) -> A4 (LDY $F1)" },
  compiled:{  rel:"game/gen/dd2.prg.gen.js",
    fnHead:"M[129941]=function LFB95(c){",
    wantBody:"M[129941]=function LFB95(c){\n  c.fetchConst(0xA5);\n  { const ea=c.fetchConst(0xF1);const v=c.read(ea); c.a=v; c.nz(v); }\n  c.edge();\n};",
    from:"c.a=v;", to:"c.y=v;",
    wantText:"LDA $F1 的效果写 a -> 写 y（同长度、同操作数、只换寄存器）" }
};

/* ---------- 沙箱 ---------- */
const cpFile=(src,dst)=>{ fs.mkdirSync(path.dirname(dst),{recursive:true}); fs.writeFileSync(dst,fs.readFileSync(src)); };
const ln=(target,link,dir)=>{ fs.mkdirSync(path.dirname(link),{recursive:true});
  if(!fs.existsSync(link)) fs.symlinkSync(target,link,dir?"dir":"file"); };
function buildSandbox(){
  cpFile(path.join(W,"tools/machine_xcheck.js"), path.join(SB,"tools/machine_xcheck.js"));
  cpFile(path.join(W,"tools/rom_image.js"),      path.join(SB,"tools/rom_image.js"));
  ln(path.join(W,"boards"), path.join(SB,"boards"), true);
  // translated/：blocks.json 必须是真副本（它就是突变点）；js/ 只被 --rendered 用，链过去即可
  cpFile(path.join(W,"translated/blocks.json"),  path.join(SB,"translated/blocks.json"));
  if(fs.existsSync(path.join(W,"translated/js")))
    ln(path.join(W,"translated/js"), path.join(SB,"translated/js"), true);
  // game/gen/：三件不动的链过去，prg.gen.js 先链（正本跑完再换成真突变件）
  for(const f of ["dd2.romdata.gen.js","dd2.codeconst.gen.js","dd2.code.ranges.json"])
    ln(path.join(W,"game/gen/"+f), path.join(SB,"game/gen/"+f), false);
  ln(path.join(W,"game/gen/dd2.prg.gen.js"), path.join(SB,"game/gen/dd2.prg.gen.js"), false);
}
/* ---------- 突变（复刻侧独有，oracle 无从得知） ---------- */
function applyMutation(){
  const m=MUT[ROUTE]; const dst=path.join(SB,m.rel);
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
function xcheck(tag,routeFlag){
  const log=path.join(SB,tag+".log");
  const args=[path.join(SB,"tools/machine_xcheck.js"),String(FRAMES),routeFlag,"--buf-every","1","--tape",TAPE];
  const r=cp.spawnSync(process.execPath,args,{cwd:SB,encoding:"utf8",maxBuffer:1<<28});
  fs.writeFileSync(log,(r.stdout||"")+(r.stderr?"\n--stderr--\n"+r.stderr:""));
  const out=(r.stdout||"")+(r.stderr||"");
  /* 首叉帧＝**第一条分叉行**。坑（照登）：差分仪每 32 帧打一条 `frame 31: ok (…)`,
   * 首版用 `^frame (\d+)` 抓到的是那条 ok 行 ⇒ firstFailFrame 恒 31，是个假读数。
   * 分叉行的形状只有三种：`frame F (cyc …): …` / `frame F: FRAMEBUFFER diff …` / `frame F: crash …`。*/
  const isFailLine=(l)=>/^frame \d+/.test(l)&&!/: ok \(/.test(l)&&!/: RESET /.test(l);
  const fl=out.split("\n").find(isFailLine);
  const firstFail=fl?/^frame (\d+)/.exec(fl):null;
  return { rc:r.status===null?-1:r.status, log:path.basename(log),
           pass:/MACHINE XCHECK PASS/.test(out), failMarker:/MACHINE XCHECK FAIL/.test(out),
           crash:/crash O=|crash M=/.test(out),
           firstFailFrame:firstFail?parseInt(firstFail[1],10):null,
           firstFailText:fl?fl.slice(0,200):null,
           bufChecks:(/buf checks=(\d+)/.exec(out)||[])[1]||null,
           tail:out.trim().split("\n").slice(-2).join(" | ").slice(0,400) };
}
/* ---------- 主流程 ---------- */
function cleanup(){ if(KEEP) console.log("  sandbox kept: "+SB); else fs.rmSync(SB,{recursive:true,force:true}); }
if(!fs.existsSync(path.join("/home/ft/wzong/workspace/src/_tools/headless/node_modules/jsnes/dist/jsnes.js")))
  usage("oracle（jsnes）不在盘上——这道门的前提是差分仪能装 oracle；缺 oracle 请由跑批报 NA，不是本门红");
// json 里**不写沙箱路径**（连 basename 都不写）：那玩意每次跑/每台机器都不同 ⇒ 产物无法逐字节
// 复现就进不了台账。沙箱位置由 --sb 现场决定，跑批的 stdout 里有；件里只留可复现的量。
const res={ route:ROUTE, frames:FRAMES, tape:path.relative(W,TAPE),
            maxFirstFail:MAXFF, instrument:"tools/machine_xcheck.js", instrumentSha:sha256(path.join(W,"tools/machine_xcheck.js")) };
try{
  buildSandbox();
  res.positive=xcheck("positive",ROUTE==="translated"?"--translated":"--compiled");
  if(!res.positive.pass||res.positive.rc!==0){
    res.verdict="SANDBOX_NOT_GREEN";
    console.error("沙箱正本不绿（rc="+res.positive.rc+"）⇒ 沙箱/仪器坏了，本结果不作数，也不得读成复刻有分叉");
    console.error("   tail: "+res.positive.tail);
    if(JSONOUT) fs.writeFileSync(JSONOUT,JSON.stringify(res,null,1));
    process.exitCode=2; cleanup(); return;
  }
  res.mutation=applyMutation();
  res.negative=xcheck("negative",ROUTE==="translated"?"--translated":"--compiled");
  const caught=res.negative.rc!==0 && res.negative.failMarker;
  const prompt=res.negative.firstFailFrame!==null && res.negative.firstFailFrame<=MAXFF;
  res.verdict=(caught&&prompt)?"CAUGHT":(caught?"CAUGHT_LATE":"MISSED");
  res.caught=!!caught; res.prompt=!!prompt;
  console.log("route="+ROUTE+" frames="+FRAMES+" tape="+res.tape);
  console.log("  positive(sandbox pristine): rc="+res.positive.rc+" PASS buf checks="+res.positive.bufChecks);
  console.log("  mutation: "+res.mutation.anchor+" — "+res.mutation.mutation);
  console.log("            pristine sha "+res.mutation.pristineSha.slice(0,16)+"… -> mutated "+res.mutation.mutatedSha.slice(0,16)+"…");
  console.log("  negative: rc="+res.negative.rc+" failMarker="+res.negative.failMarker+
              " firstFailFrame="+res.negative.firstFailFrame+" (<= "+MAXFF+"?) crash="+res.negative.crash);
  console.log("  VERDICT "+res.verdict);
  if(JSONOUT) fs.writeFileSync(JSONOUT,JSON.stringify(res,null,1));
}catch(e){ console.error("配方/沙箱报错（响亮，不静默）："+e.message); cleanup(); process.exit(2); }
cleanup();
if(res.verdict!=="CAUGHT") process.exitCode=1;
