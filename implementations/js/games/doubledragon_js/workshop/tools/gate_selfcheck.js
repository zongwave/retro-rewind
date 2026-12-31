"use strict";
/* 闸门自检电池：证明 workshop 的三条闸门在分叉面前真的会响（12-31 仪器自纠）。
 *
 * 为什么需要它：这台机器上"全绿"曾经是 stdout 上的一行字，不是 rc。
 * 本批实修的缺陷（全部来自实际读码＋电池实测，不是假想）——
 *   D1 machine_xcheck：`MACHINE XCHECK FAIL` 仍退 rc=0 ⇒ 按 rc 判的闸门全是假绿；
 *   D2 machine_xcheck：帧缓冲 diff 只打印不判红 ⇒ 画面分叉照样 PASS；
 *   D3 machine_xcheck：像素只比最后一帧，README 却宣称"逐帧逐像素"（overclaim）；
 *   D4 machine_xcheck：单侧崩溃只打印后 break，fails 仍 0 ⇒ 最后照样打印 PASS；
 *   D5 apu_xcheck：打印 `XCHECK FAIL` 但进程退 0；
 *   D6 compile_diff：打印分歧行之后直接 return ⇒ 进程退 0（除用法错误外恒 0）。
 *
 * 每格跑一条真带子，核 rc（必要时核关键输出行）。两类期望缺一不可：
 *   catch＝注入真分叉后**必须**判红退 1（证明修好了）；
 *   blind＝把对应缺陷按原文回植后**必须**漏放（证明这格不是空断言，并登记旧口径的盲区）；
 *   基线＝无注入必须绿（证明注入器自己没把带子打断）。
 * 注入一律**单侧**（只打复刻侧，与 poke-tape 同性质）：
 *   ram          : 零页 $0000..$0010 成块取反 ⇒ 状态腿必见
 *                  （勘正：先版打 $0400 一枚——那格不在 ram 哈希采样点(每 7 字节)上，
 *                   四帧内双侧行为毫无分叉＝空证人，电池自己先报了 BAD）；
 *   ppuTransient : 32 枚 nametable 字节 + 7 枚调色板，下一帧复原 ⇒ 只有逐帧像素腿看得见
 *                  （状态腿 ram 哈希只采 $0000..$07FF 每 7 字节一枚，不覆盖 VRAM/调色板/OAM/属性表）；
 *   ppuPersist   : 同上但不复原 ⇒ 终检帧也带着画面分叉。
 * 注入器与缺陷回植只写进生成的变体（tools/.selfcheck_mut_*.js，跑完 unlink），生产闸门一字不动；
 * 锚点找不到＝直接抛错（锚点被改写说明电池与被测件已脱钩，不能当成绿）。
 * 用法：node tools/gate_selfcheck.js [--frame F] [--json out.json] [--keep] */
const fs=require("fs"), path=require("path"), crypto=require("crypto"), {spawnSync}=require("child_process");
const TOOLS=__dirname, ROOT=path.join(__dirname,"..");
const KEEP=process.argv.includes("--keep");
const fi=process.argv.indexOf("--frame"), ji=process.argv.indexOf("--json");
const F=fi>=0?parseInt(process.argv[fi+1],10):600;
if(!Number.isInteger(F)||F<60) throw new Error("--frame 需要 >=60 的整数");
const NMX=F+4;
const SRC={mx:"machine_xcheck.js", apu:"apu_xcheck.js", cd:"compile_diff.js"};
const sha256=p=>crypto.createHash("sha256").update(fs.readFileSync(p)).digest("hex").slice(0,16);

/* ---- 缺陷回植 / 分叉注入：都是"文本变换＋锚点必中"，锚点丢了就抛 ---- */
const TRANSFORMS={
  /* machine_xcheck */
  nojudge:{tool:"mx",
    from:'  if(bd.diff){ fails++; console.log("frame buffer MISMATCH',
    to  :'  if(bd.diff){ console.log("frame buffer MISMATCH'},
  noexit:{tool:"mx", from:'if(fails!==0) process.exitCode=1;',
    to:'/* 旧缺陷 D1：FAIL 不改 rc */'},
  nocrashcount:{tool:"mx",
    from:'  if(errO||errM){ fails++; console.log(`frame ${f}: crash',
    to  :'  if(errO||errM){ console.log(`frame ${f}: crash'},
  crashOurs:{tool:"mx",
    from:'  try{ ours.frame(); }catch(e){ errM=String(e); }',
    to  :'  try{ if(f===MUT_F) throw new Error("gate_selfcheck: 复刻侧强制崩溃"); ours.frame(); }catch(e){ errM=String(e); }'},
  /* apu_xcheck */
  apu_norc:{tool:"apu", from:'process.exitCode=(same&&diverge===0)?0:1;',
    to:'/* 旧缺陷 D5：FAIL 不改 rc */'},
  apu_perturb:{tool:"apu",
    from:'const same=JSON.stringify(sO)===JSON.stringify(sM)',
    to  :'sM.last+=1; // 注入：复刻侧末态多走一枚周期 ⇒ 与 oracle 末态不等\nconst same=JSON.stringify(sO)===JSON.stringify(sM)'},
  /* compile_diff */
  cd_norc:{tool:"cd", from:'    process.exitCode=1;', to:'', count:3},
  cd_forcediv:{tool:"cd", from:'  if(bad>=0 || TA.length!==TB.length){',
    to:'  if(true){ // 注入：强制走分歧分支'},
  cd_forcecrash:{tool:"cd",
    from:'  try{ B.frame(); }catch(e){ console.log("B frame"+f+" 抛错:",e.message);',
    to  :'  try{ if(f===MUT_F) throw new Error("gate_selfcheck: 强制抛错"); B.frame(); }catch(e){ console.log("B frame"+f+" 抛错:",e.message);'},
  /* machine_xcheck 单侧注入器 */
  inj:{tool:"mx", from:`let prevO=0,prevM=0,fails=0,bufChecks=0;`, to:null /* 见 INJ_HELPERS */},
};
const INJ_HELPERS=`
/* === gate_selfcheck 注入器（单侧＝只打复刻侧；oracle 侧不动） === */
const MUT_KIND=process.env.MUT_KIND||"none";
let mutSnap=null;
function mutPokePpu(){ mutSnap=[];
  for(let a=0x21c0;a<0x21e0;a++){ mutSnap.push([a,ours.ppu.vramMem[a],"v"]); ours.ppu.vramMem[a]^=0xff; }
  for(let i=1;i<8;i++){ const a=0x3f00+i; mutSnap.push([a,ours.ppu.vramMem[a],"p"]);
    ours.ppu.writeMem(a,(ours.ppu.vramMem[a]^0x11)&0x3f); } }
function mutRestorePpu(){ if(!mutSnap) return;
  for(const [a,v,k] of mutSnap){ if(k==="p") ours.ppu.writeMem(a,v); else ours.ppu.vramMem[a]=v; } mutSnap=null; }
function mutInject(f){
  if(MUT_KIND==="none") return;
  if(f===MUT_F){
    if(MUT_KIND==="ram"){                                    // 永久：状态腿必见
      for(let a=0;a<=0x10;a++) ours.bus.mem[a]^=0xff; }        // 零页成块（$0/$7/$E 落在 ram 哈希采样格上）
    else if(MUT_KIND==="ppuTransient"||MUT_KIND==="ppuPersist") mutPokePpu();
    else throw new Error("未知 MUT_KIND: "+MUT_KIND);
  } else if(f===MUT_F+1&&MUT_KIND==="ppuTransient") mutRestorePpu();
}
`;
const PRE=`\nconst MUT_F=parseInt(process.env.MUT_F||"600",10);\n`;
const INJ_CALL=`  mutInject(f);\n`;

function buildMutant(tool,tag,defects,inject){
  let t=fs.readFileSync(path.join(TOOLS,SRC[tool]),"utf8");
  // 前缀必须落在 "use strict" 之后，否则严格模式会静默失效
  if(/^"use strict";/.test(t)) t=t.replace(/^"use strict";/,m=>m+PRE); else t=PRE+t;
  if(inject!=="none"){
    if(tool!=="mx") throw new Error("单侧注入器目前只支持 machine_xcheck");
    const tr=TRANSFORMS.inj;
    if(!t.includes(tr.from)) throw new Error("注入锚点 1 丢失（machine_xcheck 被改写？先修电池）");
    t=t.replace(tr.from,tr.from+INJ_HELPERS);
    const a2=`  let errO=null,errM=null;`;
    if(!t.includes(a2)) throw new Error("注入锚点 2 丢失");
    t=t.replace(a2,INJ_CALL+a2);
  }
  for(const d of defects){
    const tr=TRANSFORMS[d];
    if(!tr) throw new Error("未知 defect: "+d);
    if(tr.tool!==tool) throw new Error(`defect ${d} 属于 ${tr.tool}，不能装到 ${tool}`);
    const cnt=t.split(tr.from).length-1;
    const want=tr.count||1;
    if(cnt!==want) throw new Error(`缺陷 ${d} 锚点命中 ${cnt} 处，应为 ${want}（被测件已改写？先修电池）`);
    t=t.split(tr.from).join(tr.to);
  }
  const file=path.join(TOOLS,`.selfcheck_mut_${process.pid}_${tag}.js`); // 带 pid：两个实例并行时互不吞件
  fs.writeFileSync(file,t);
  return file;
}

/* ---- 电池格 ---- */
const EV=["--buf","--buf-every","1"], EB=["--buf"], PASS_MX="MACHINE XCHECK PASS";
const CELLS=[
 {name:"BASE",cls:"基线",tool:"mx",mut:[],                          kind:"none",         n:NMX, args:EV, expect:0, text:PASS_MX,
  note:"同一条带子、同一判据，无注入必须绿"},
 {name:"S1",  cls:"catch",tool:"mx",mut:[],                          kind:"ram",          n:NMX, args:EV, expect:1,
  note:"单侧 RAM 分叉 ⇒ 状态腿判红且退 1（D1 修好）"},
 {name:"S2",  cls:"catch",tool:"mx",mut:["crashOurs"],               kind:"none",         n:NMX, args:EV, expect:1,
  note:"复刻侧抛异常而 oracle 没抛 ⇒ 崩溃记账＋判红退 1（D4 修好）"},
 {name:"S3",  cls:"blind",tool:"mx",mut:["crashOurs","nocrashcount"],kind:"none",         n:NMX, args:EV, expect:0, text:"XCHECK PASS",
  note:"登记 D4：崩溃不计数 ⇒ 复刻侧当场崩掉也打印 PASS"},
 {name:"P1",  cls:"catch",tool:"mx",mut:[],                          kind:"ppuTransient", n:NMX, args:EV, expect:1,
  note:"状态同帧相等、只有一帧画面分叉 ⇒ 逐帧像素腿逮住（D3 修好）"},
 {name:"P2",  cls:"blind",tool:"mx",mut:[],                          kind:"ppuTransient", n:NMX, args:EB, expect:0, text:PASS_MX,
  note:"登记 D3：只比最后一帧的旧口径对同一枚分叉视而不见"},
 {name:"P3",  cls:"catch",tool:"mx",mut:[],                          kind:"ppuPersist",   n:NMX, args:EB, expect:1,
  note:"画面分叉留到终检帧 ⇒ 终检判红退 1（D2 修好）"},
 {name:"P4",  cls:"blind",tool:"mx",mut:["nojudge"],                 kind:"ppuPersist",   n:NMX, args:EB, expect:0, text:PASS_MX,
  note:"登记 D2：摘掉终检判红 ⇒ 同一枚分叉又漏放"},
 {name:"X1",  cls:"blind",tool:"mx",mut:["noexit"],                  kind:"ram",          n:NMX, args:EV, expect:0, text:"MACHINE XCHECK FAIL",
  note:"登记 D1：摘掉 rc 腿 ⇒ 报了 FAIL 也照样假绿"},
 {name:"X2",  cls:"blind",tool:"mx",mut:["nojudge","noexit"],        kind:"ppuPersist",   n:NMX, args:EB, expect:0, text:"XCHECK PASS",
  note:"登记 D1+D2+D3：三处旧缺陷叠加 ⇒ 画面分叉直接打印 PASS"},
 {name:"C1",  cls:"catch",tool:"mx",mut:[],                          kind:"ppuTransient", n:NMX, args:["--compiled"].concat(EV), expect:1,
  note:"编译层同样受逐帧像素腿约束"},
 {name:"A1",  cls:"catch",tool:"apu",mut:["apu_perturb"],            kind:"none",         n:600, args:[], expect:1, text:"XCHECK FAIL",
  note:"APU 末态分叉 ⇒ 判红退 1（D5 修好）"},
 {name:"A2",  cls:"blind",tool:"apu",mut:["apu_perturb","apu_norc"], kind:"none",         n:600, args:[], expect:0, text:"XCHECK FAIL",
  note:"登记 D5：旧 apu_xcheck 打印 FAIL 仍退 0"},
 {name:"A0",  cls:"基线",tool:"apu",mut:[],                          kind:"none",         n:600, args:[], expect:0, text:"XCHECK PASS",
  note:"APU 带子无注入必须绿"},
 {name:"D1",  cls:"catch",tool:"cd",mut:["cd_forcediv"],             kind:"none",         n:150, frameAt:100, args:[], expect:1, text:"条指令起分歧",
  note:"逐指令差分报分歧 ⇒ 退 1（D6 修好）"},
 {name:"D2",  cls:"catch",tool:"cd",mut:["cd_forcecrash"],           kind:"none",         n:150, frameAt:100, args:[], expect:1, text:"抛错",
  note:"逐指令差分遇崩溃 ⇒ 退 1（D6 修好）"},
 {name:"D3",  cls:"blind",tool:"cd",mut:["cd_forcediv","cd_norc"],   kind:"none",         n:150, frameAt:100, args:[], expect:0, text:"条指令起分歧",
  note:"登记 D6：旧 compile_diff 报完分歧 return ⇒ 进程仍退 0"},
 {name:"D0",  cls:"基线",tool:"cd",mut:[],                           kind:"none",         n:150, args:[], expect:0, text:"无分歧",
  note:"逐指令差分无注入必须绿"},
];

/* 只回收"这一位跑者"的件 + 一小时前的遗留件（不按名字前缀一把梭，免得并行实例互相吞掉在跑的变体） */
const now=Date.now();
for(const f of fs.readdirSync(TOOLS)){
  if(!f.startsWith(".selfcheck_mut_")) continue;
  const fp=path.join(TOOLS,f);
  if(f.startsWith(`.selfcheck_mut_${process.pid}_`) || now-fs.statSync(fp).mtimeMs>3600000) fs.unlinkSync(fp);
}
let bad=0,caught=0,blinded=0,baseOk=0;
const rows=[], files=new Set();
try{
  for(const c of CELLS){
    const file=buildMutant(c.tool,c.name,c.mut,c.kind); files.add(file);
    const r=spawnSync(process.execPath,[file,String(c.n)].concat(c.args),
      {cwd:ROOT,encoding:"utf8",timeout:1800000,
       env:Object.assign({},process.env,{MUT_KIND:c.kind,MUT_F:String(c.frameAt||F)})});
      // 注：变量名必须是 MUT_F——先版发的是 F，变体取的是 MUT_F，于是短带(cd)的注入帧
      //     永远落不到，D2 整格空跑被自家电池逮住（见 HANDOFF 第二百一十三段⑤(ix)）。
    const out=(r.stdout||"")+(r.stderr||"");
    const rc=r.status===null?-1:r.status;
    let ok=(rc===c.expect);
    if(ok&&c.text) ok=out.includes(c.text);
    const key=out.split("\n").filter(l=>/XCHECK|FRAMEBUFFER|frame buffer|分歧|抛错|MISMATCH/.test(l)).slice(-2).join(" | ");
    console.log(`[${ok?"OK ":"BAD"}] ${c.name.padEnd(4)} ${c.cls.padEnd(3)} ${c.tool.padEnd(3)} rc: expect ${c.expect}${c.text?` + "${c.text}"`:""}  got ${rc}  ${c.note}`);
    console.log(`         ${key}`);
    rows.push({name:c.name,cls:c.cls,tool:c.tool,mut:c.mut,inject:c.kind,frames:c.n,
      args:c.args,expectRc:c.expect,expectText:c.text||null,gotRc:rc,ok,keyLine:key});
    if(!ok) bad++;
    else if(c.cls==="catch") caught++;
    else if(c.cls==="blind") blinded++;
    else baseOk++;
  }
} finally {
  if(!KEEP) for(const f of files){ try{ fs.unlinkSync(f); }catch(e){} }
}
const cnt=k=>CELLS.filter(c=>c.cls===k).length;
console.log(`GATE SELF-CHECK: cells=${CELLS.length} 基线=${baseOk}/${cnt("基线")} catch=${caught}/${cnt("catch")}`
  +` blind-registered=${blinded}/${cnt("blind")} BAD=${bad}`
  +(KEEP?`  [--keep 变体留在 tools/.selfcheck_mut_${process.pid}_*]`:""));
if(ji>=0){
  const tally={cells:CELLS.length,基线:baseOk,catch:caught,blindRegistered:blinded,bad};
  const doc={generatedBy:"tools/gate_selfcheck.js",toolSha:{},frames:{mx:NMX,apu:600,cd:150},
    injectionFrame:F,tally,cells:rows};
  for(const k of Object.keys(SRC)) doc.toolSha[k]=sha256(path.join(TOOLS,SRC[k]));
  fs.writeFileSync(process.argv[ji+1],JSON.stringify(doc,null,1)+"\n");
  console.log("json written:",process.argv[ji+1]);
}
if(bad) process.exitCode=1;
