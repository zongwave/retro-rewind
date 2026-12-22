"use strict";
/* P5b167 探针（**不跑录像带**，秒级）：把 p166⑤/b167-v2 那 10106 差额的机理单独钉死，与三带长跑解耦。
 * 三条腿：
 *  A 同一张表：两次 boot（第二次＝录像带 resets 的处理路径）后 machine.cpu.compiled 是**同一个对象**
 *    （machine.enableCompiled 里 `this.cpu.compiled=require(genPath)`，Node require 缓存）。
 *  B 不对称重置：boot2 时 applyIdioms 把 idiom 入口（ph$14317/ph$14263）表项重置回 shell ⇒ 首轮钩件消失；
 *    非 idiom 入口（ph$1426d/ph$1ec26）没人重置 ⇒ 表项**身份等于**首轮装的钩件＝遗留。顺带记录
 *    applyIdioms 把首轮钩件当"原件"写进 mod.gen / shell.__idioOrig 的同族污染。
 *  C 一次派发记几笔：按 v2 口径（base＝当前表项）在 boot2 装钩后，直接调用表项一次
 *    ——cpu.step() 的编译档派发就是 `const fn=this.compiled[ph]; fn(this)`——计数 +2 且钩件自嵌套 1 次；
 *    按 v3 fixed 口径（base＝首轮解链原件）同一调用 +1 且自嵌套 0。原件本身作对照组 +1/0。
 * 用法：node p167_probe_hookchain.js --style v2|v3   （预期不符即抛＝会红的腿） */
const path=require("path");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); if(i>=0&&i+1>=argv.length) throw new Error("参数缺值 "+n); return i>=0?argv[i+1]:d;};
const STYLE=arg("--style","");
if(!(STYLE==="v2"||STYLE==="v3")) throw new Error("--style 只认 v2|v3");
const W=path.resolve(__dirname,"..");
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const IDIOM=require(path.join(W,"..","idiom","index.js"));
const hex5=b=>"ph$"+b.toString(16);
const GATES=[{n:"g263",ph:0x14263},{n:"g26d",ph:0x1426d},{n:"g317",ph:0x14317},{n:"gnmi",ph:0x1ec26},{n:"girq",ph:0x1ec34}];
const IS_IDIOM={};
for(const mod of IDIOM) for(const rt of mod.routines) IS_IDIOM[rt.entryPhys]=true;
const SHELL={};
for(const mod of IDIOM) for(const rt of mod.routines) if(mod.functions) SHELL[rt.entryPhys]=mod.functions[rt.entryPhys];
let CNT=0,NEST=0,ACT=0;
function body(c,orig){ ACT++;               // 出栈必须跨过 orig()：否则包装链的内层永远看不到外还挂着
  try{ if(ACT>1) NEST++; CNT++; return orig(c); } finally{ ACT--; } }
const PRISTINE=new Map();
function mk(){ const mm=new Machine(require("./rom_image.js").readRom([]));
  mm.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(W,"game/gen/dd2.code.ranges.json"),idiom:IDIOM,erase:true}); return mm; }
function install(M,ph){ let base;
  if(STYLE==="v2"){ base=M[ph]; }                                   // v2/p166：base＝当前表项
  else { let p=M[ph]; while(p&&p.__p167Hook) p=p.__p167Base;        // v3 fixed：解链到原件
    if(!PRISTINE.has(ph)) PRISTINE.set(ph,p); base=PRISTINE.get(ph); }
  const w=(c)=>body(c,base); w.__p167Hook=1; w.__p167Base=base; M[ph]=w; return w; }
function layers(fn){ let n=0; while(fn&&fn.__p167Hook){ n++; fn=fn.__p167Base; } return n; }
const out={style:STYLE};
/* boot1 */
const m1=mk(), M1=m1.cpu.compiled;
const H1={}; for(const g of GATES) H1[g.n]=install(M1,g.ph);
out.boot1={tableIsomorphic:Object.keys(M1).length>0,layers:Object.fromEntries(GATES.map(g=>[hex5(g.ph),layers(M1[g.ph])]))};
for(const g of GATES) if(out.boot1.layers[hex5(g.ph)]!==1) throw new Error("boot1 层数≠1 "+hex5(g.ph));
/* boot2（＝tape.resets 命中时 boot() 走的路径） */
const m2=mk(), M2=m2.cpu.compiled;
if(M2!==M1) throw new Error("A 腿失败：两次 boot 的 cpu.compiled 不是同一张对象");
out.sameCompiledTable=true;
const boot2pre={}, taint={};
for(const g of GATES){ const cur=M2[g.ph];
  boot2pre[hex5(g.ph)]={idiomEntry:!!IS_IDIOM[g.ph],leftoverHook:cur===H1[g.n],layers:layers(cur),
    isShell:!!(cur&&cur.__idioShell),isThisShell:cur===SHELL[g.ph]}; }
for(const mod of IDIOM){ if(!mod.gen) continue;
  for(const rt of mod.routines){ const g=mod.gen[rt.entryPhys];
    if(g&&g.__p167Hook) taint[hex5(rt.entryPhys)]="gen<-首轮钩件";
    const sh=SHELL[rt.entryPhys];
    if(sh&&sh.__idioOrig&&sh.__idioOrig.__p167Hook) taint[hex5(rt.entryPhys)]=(taint[hex5(rt.entryPhys)]||"")+"+__idioOrig<-首轮钩件"; } }
out.boot2pre=boot2pre; out.genTaint=taint;
/* C 腿：boot2 装钩后，一次派发（＝按 step() 的口径调用表项一次）记几笔 */
const H2={}; for(const g of GATES) H2[g.n]=install(M2,g.ph);
const chainAfter={}; for(const g of GATES) chainAfter[hex5(g.ph)]=layers(M2[g.ph]);
CNT=0; NEST=0; H2.g26d(m2.cpu);
out.afterBoot2Install={chain:chainAfter,oneDispatch:{fires:CNT,nested:NEST}};
/* 对照组：真原件上只装一层再调一次（原件本身不带计数体，直接调它当然 0 笔） */
let f26d=M2[0x1426d]; while(f26d.__p167Hook) f26d=f26d.__p167Base;
CNT=0; NEST=0; ((c)=>body(c,f26d))(m2.cpu);
out.controlPristine={fires:CNT,nested:NEST};
/* 期望：v2 双层⇒一次派发 fires=2 nested=1；v3 单层⇒1/0；原件对照＝1/0 */
if(out.controlPristine.fires!==1||out.controlPristine.nested!==0) throw new Error("对照组不是 1/0："+JSON.stringify(out.controlPristine));
const want=STYLE==="v2"?{fires:2,nested:1}:{fires:1,nested:0};
if(out.afterBoot2Install.oneDispatch.fires!==want.fires||out.afterBoot2Install.oneDispatch.nested!==want.nested)
  throw new Error("C 腿不符：style="+STYLE+" 实测 "+JSON.stringify(out.afterBoot2Install.oneDispatch)+" 期望 "+JSON.stringify(want));
const exp26d=STYLE==="v2"?2:1;
if(out.afterBoot2Install.chain["ph$1426d"]!==exp26d) throw new Error("链层数不符 ph$1426d="+out.afterBoot2Install.chain["ph$1426d"]+" 期望 "+exp26d);
if(out.afterBoot2Install.chain["ph$14317"]!==1) throw new Error("idiom 入口在 boot2 也该只有一层，实测 "+out.afterBoot2Install.chain["ph$14317"]);
if(!boot2pre["ph$1426d"].leftoverHook) throw new Error("B 腿失败：boot2 时 ph$1426d 表项不是首轮遗留钩件");
if(!boot2pre["ph$14317"].isThisShell) throw new Error("B 腿失败：boot2 时 ph$14317 没被 applyIdioms 重置回 shell");
if(boot2pre["ph$1426d"].idiomEntry||boot2pre["ph$1ec26"].idiomEntry) throw new Error("B 腿前提变了：这两个门现在是 idiom 入口，名册要重推");
console.log("PROBE_PASS "+JSON.stringify(out));
