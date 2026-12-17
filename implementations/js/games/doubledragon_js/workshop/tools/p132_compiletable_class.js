"use strict";
/* P5b132 量具：编译表「第二次 boot 之后格上坐着谁」分类探针（机制证人，不是行为读数）。
 * 背景（P5b131 §④B 发现、P5b132 定性）：cpu.compiled 是 require(DD2_PRG_GEN) 出来的**跨 Machine 共享表**
 *   （本工具第一颗牙＝tableSharedAcrossBoots 直接钉这件事）。工具在 boot() 里挂钩时，
 *   带内每次 reset 都会再 boot() 一次再挂一遍。此时格上坐着的可能是：
 *     orig      ＝ enableCompiled 把共享原件写回该格 ⇒ 旧写法（在格上现值上再包一层）也只包到原件，计数不虚增；
 *     own       ＝ 上一轮我自己装的钩还留在格上 ⇒ 旧写法把它当原件再包一层 ⇒ 该站此后每次执行计两笔＝虚增；
 *     foreign   ＝ 第三方（idiom 重写等）叠在中间。
 *   ⇒ 一个量具的历史数字是否可信，取决于它挂的站点落在哪一类 ＋ 那条带窗口内有没有 reset。
 * 用法: node tools/p132_compiletable_class.js [--out=]
 * 射程：只回答"钩装在哪一类格上"，不回答任何游戏行为；两次 boot 之间只跑 200 帧空按键，
 *   分类与跑多少帧无关（orig 由 enableCompiled 决定，与执行无关）。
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
/* 站点表：本批被审的三个量具（p128/p129/p130）＋ p131 的四点 ＋ 别的线常挂的点 */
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
let m,cpu,boots=0;
const ORIG=new Map(),OWN=new Map(),TABLE=[];
function boot(){
  m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  cpu=m.cpu;boots++;TABLE.push(cpu.compiled);
  const cls={},seen=new Set();
  for(const [tag,ph] of SITES){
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
  }
  return cls;
}
const boot1=boot();
for(let f=0;f<200;f++){ m.setButtons(1,0); m.frame(); }
const boot2=boot();
for(let f=0;f<200;f++){ m.setButtons(1,0); m.frame(); }
const uniqTags=SITES.filter(([t,ph],i)=>SITES.findIndex((x)=>x[1]===ph)===i).map(([t])=>t);
const tally={};for(const t of uniqTags){const c=boot2[t];if(c)tally[c]=(tally[c]||0)+1;}
const OUT={schema:"dd2-p132-compiletable-class/v1",
  tableSharedAcrossBoots:TABLE.every(t=>t===TABLE[0]),
  boots,framesPerBoot:200,
  boot1_types:boot1,boot2_class:boot2,tally,
  sites:SITES.map(([t,ph])=>({tag:t,ph:"ph$"+ph.toString(16),phNum:ph,class:boot2[t]}))};
if(arg("out")) fs.writeFileSync(arg("out"),JSON.stringify(OUT,null,1));
console.log(JSON.stringify({tableShared:OUT.tableSharedAcrossBoots,tally,
  own:uniqTags.filter(t=>boot2[t]==="own"),orig:uniqTags.filter(t=>boot2[t]==="orig"),
  other:uniqTags.filter(t=>boot2[t]!=="own"&&boot2[t]!=="orig")},null,1));
