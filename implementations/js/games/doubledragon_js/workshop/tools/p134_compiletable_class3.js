"use strict";
/* P5b133 量具：编译表 orig/own 分类的扩站复算（p132 的超集，p132 工具字节不动）。
 * 动机：① 五件历史量具（p114/p120/p122d/p122e/p126b）把钩装在 boot() 内，带内 reset 会再 boot 再挂
 *   ⇒ 需要知道它们挂的站点在第二次 boot 后坐的是哪一类（判定式沿用 p132：
 *   虚增 ⇔ 站点∈own ∧ 窗内有 reset ∧ 该站复位后有执行笔数）。
 *   ② 领域线（Bacon）自报 domain_trace.js 的 wrap() 无重入护栏：其九站（$9E38＋四轴入口/RTS 各 8）
 *   一并分类，供其对「我这侧站点＝own」的断言有盘上证人可钉。
 * 与 p132 的差异：站点表扩充＋每个 tag 增 classResolved（按 ph 解析，别名 tag 不再是 null）
 *   ＋基线对账：与已入库 evidence/p5b133_compiletable_class2.json 的 boot2_class 逐 tag 相等
 *   （tableSharedAcrossBoots 同样断言）——扩站若动了旧分类，本工具红。
 * 用法: node tools/p133_compiletable_class2.js [--out=]
 * 射程：同 p132——只答"钩装在哪一类格上"，不答任何游戏行为。
 */
const path=require("path"),fs=require("fs");
const WS=path.join(__dirname,"..");
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const MODS=require(path.join(WS,"../idiom/index.js"));
const GEN=path.join(WS,"game/gen/dd2.prg.gen.js");
const readRom=require(path.join(WS,"tools/rom_image.js")).readRom;
const POS=process.argv.slice(2).filter(a=>!a.startsWith("--"));
if(POS.length) throw new Error("未识别的位置参数（本工具只收 --k=v）："+POS.join(" "));
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const BASE=path.join(WS,arg("baseline","evidence/p5b133_compiletable_class2.json"));
/* 基线 34 tag（p132 原表，逐字照抄以做对账；分类结果必须逐 tag 相等） */
const SITES=[
  ["p128:gate0422",0x10507],
  ["p129:E0",0x0a101],["p129:E1",0x0a129],["p129:W1",0x0a14f],["p129:W2",0x0a152],
  ["p129:T1",0x0a156],["p129:R0",0x0a121],["p129:AD",0x0a112],
  ["p130:TAIL",0x0a0e1],["p130:JMPF9",0x0a0de],["p130:WALK",0x0a0e8],["p130:C20F",0x0a20f],
  ["p130:EARLY",0x0a0eb],["p130:E0",0x0a101],["p130:J1",0x0a12b],["p130:J2",0x0a200],
  ["p130:RT",0x0a1a3],["p130:CLC",0x0a1c3],["p130:SEC",0x0a1c5],["p130:T1",0x0a156],
  ["p131:GATE0435",0x0a0d7],["p131:TAIL",0x0a0e1],["p131:JSRW",0x0a0e8],["p131:A20F",0x0a20f],
  ["p131:FAM",0x0a1f9],["p131:FAMJSR",0x0a200],["p131:FAMBCS",0x0a1fe],
  ["misc:kern9E38",0x09e38],["misc:entry0800e",0x0800e],["misc:scan08058",0x08058],
  ["misc:entry08000",0x08000],["misc:pf34",0x1fc34],["misc:tb43",0x1fc43],["misc:handoff080AD",0x080ad]];
/* 扩站：五件真暴露工具的钩站点（逐件从源码 hook()/wrap() 调用行提得）＋领域线九站 */
const EXTRA=[
  ["p114:8c50",0x18c50],["p114:8c5b",0x18c5b],["p114:8c60",0x18c60],["p114:8c64",0x18c64],
  ["p114:8c6b",0x18c6b],["p114:8c70",0x18c70],["p114:8c91",0x18c91],["p114:8c9b",0x18c9e],
  ["p114:8cac",0x18cac],["p114:8cbd",0x18cbd],["p114:8cb9",0x18cb9],["p114:8ccb",0x18ccb],
  ["p114:8ce4",0x18ce4],["p114:bbac",0x1bbac],["p114:bbb7",0x1bbb7],["p114:bbbd",0x1bbbd],
  ["p114:bbd2",0x1bbd2],["p114:bbd4",0x1bbd4],["p114:bbde",0x1bbde],["p114:bc08",0x1bc08],
  ["p114:bc0d",0x1bc0d],
  ["p120:80c3",0x100c3],["p120:82f0",0x102f0],["p120:8307",0x10307],["p120:8315",0x10315],
  ["p120:8318",0x10318],["p120:8330",0x10330],["p120:8332",0x10332],["p120:8339",0x10339],
  ["p120:833b",0x1033b],["p120:8395",0x10395],["p120:8398",0x10398],["p120:89b3",0x109b3],
  ["p122d:head",0x10318],["p122d:fine",0x10332],
  ["p122e:head",0x10318],["p122e:fine",0x10332],
  ["p126b:head",0x10318],["p126b:fine",0x10332],
  ["domain:kern9E38",0x09e38],["domain:Xplus",0x09f30],["domain:XplusRTS",0x09f49],
  ["domain:Yplus",0x09f4a],["domain:YplusRTS",0x09f63],["domain:Xminus",0x09f64],
  ["domain:XminusRTS",0x09f7d],["domain:Yminus",0x09f7e],["domain:YminusRTS",0x09f97],["domain:rd080c7",0x080c7]];
const ALL=SITES.concat(EXTRA);
let m,cpu,boots=0;
const ORIG=new Map(),OWN=new Map(),TABLE=[],CLS=new Map();
function boot(){
  m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  cpu=m.cpu;boots++;TABLE.push(cpu.compiled);
  const cls={},seen=new Set();
  for(const [tag,ph] of ALL){
    if(seen.has(ph)){cls[tag]=null;continue;} seen.add(ph);
    const cur=cpu.compiled[ph];
    if(boots===1){
      cls[tag]=typeof cur;
      if(typeof cur==="function"){ORIG.set(ph,cur);const base=cur;
        const w=(c)=>base(c);w.__dd2depth=1;OWN.set(ph,w);cpu.compiled[ph]=w;}
    } else {
      cls[tag]= cur===ORIG.get(ph) ? "orig" : cur===OWN.get(ph) ? "own"
        : (typeof cur==="function"?"foreign":typeof cur);
    }
    if(cls[tag]!==null)CLS.set(ph,cls[tag]);
  }
  return cls;
}
const boot1=boot();
for(let f=0;f<200;f++){ m.setButtons(1,0); m.frame(); }
const boot2=boot();
for(let f=0;f<200;f++){ m.setButtons(1,0); m.frame(); }
/* 基线对账：p132 入库件逐 tag 相等；不等即红（扩站不得动旧分类） */
const baseDoc=JSON.parse(fs.readFileSync(BASE,"utf8"));
const baseDiff=[];/* 基线＝p133 class2：全部 sites[].classResolved 逐 ph 相等 */
if(baseDoc.tableSharedAcrossBoots!==TABLE.every(t=>t===TABLE[0]))
  baseDiff.push("tableSharedAcrossBoots");
for(const bs of baseDoc.sites){
  if(!bs.inBaseline) continue;
  const got=boot2[bs.tag], want=baseDoc.boot2_class[bs.tag];
  if(got!==want) baseDiff.push(bs.tag+":got="+got+" want="+want);
}
if(baseDiff.length) throw new Error("基线对账红："+baseDiff.join(" | "));
const uniqPh=new Set(ALL.map(([,ph])=>ph));
const tally={};for(const ph of uniqPh){const c=CLS.get(ph);if(c)tally[c]=(tally[c]||0)+1;}
const OUT={schema:"dd2-p134-compiletable-class3/v1",
  tableSharedAcrossBoots:TABLE.every(t=>t===TABLE[0]),
  boots,framesPerBoot:200,
  baseline:{file:path.relative(WS,BASE),baselineTags:SITES.length,diff:baseDiff},
  boot1_types:boot1,boot2_class:boot2,
  tallyExtra:(()=>{const t={};const u=new Set();for(const [tag,ph] of EXTRA){
    if(u.has(ph)||SITES.some(([,p])=>p===ph))continue;u.add(ph);
    const c=CLS.get(ph);if(c)t[c]=(t[c]||0)+1;}return t;})(),
  sites:ALL.map(([t,ph])=>({tag:t,ph:"ph$"+ph.toString(16),phNum:ph,
    class:boot2[t]===undefined?CLS.get(ph):boot2[t],
    classResolved:CLS.get(ph),
    inBaseline:SITES.some(([x])=>x===t)}))};
if(arg("out")) fs.writeFileSync(arg("out"),JSON.stringify(OUT,null,1));
console.log(JSON.stringify({tableShared:OUT.tableSharedAcrossBoots,
  baselineDiff:baseDiff.length,tally,tallyExtra:OUT.tallyExtra,
  extraOwn:EXTRA.filter(([t,ph])=>CLS.get(ph)==="own").map(([t])=>t),
  extraOrig:EXTRA.filter(([t,ph])=>CLS.get(ph)==="orig").map(([t])=>t),
  extraOther:EXTRA.filter(([t,ph])=>CLS.get(ph)!=="own"&&CLS.get(ph)!=="orig").map(([t,ph])=>t+":"+CLS.get(ph))},null,1));
