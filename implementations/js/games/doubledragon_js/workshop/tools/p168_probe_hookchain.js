"use strict";
/* P5b168 探针（**不跑录像带**，秒级）：p166 门族 8 个编译表门的"跨 boot 遗留钩件"机理单独钉死，与三带长跑解耦。
 * 三条腿（p5b167 探针的 5 门版扩到 p166 的 8 门全族，并把"一次派发记几笔"逐门化）：
 *  A 同一张表：两次 boot（第二次＝录像带 resets 的处理路径）后 machine.cpu.compiled 是**同一个对象**
 *    （machine.enableCompiled 里 `this.cpu.compiled=require(genPath)`，Node require 缓存）。
 *  B 不对称重置：boot2 时 applyIdioms 把 **idiom 入口**门表项重置回 shell ⇒ 首轮钩件消失；
 *    **非 idiom 入口**门没人重置 ⇒ 表项**身份等于**首轮装的钩件＝遗留。归类由 idiom 名册现推，逐门核；
 *    顺带记录 applyIdioms 把首轮钩件当"原件"写进 mod.gen / shell.__idioOrig 的同族污染。
 *  C 一次派发记几笔：boot2 装钩后直接调用表项一次（`cpu.step()` 的编译档派发就是 `const fn=this.compiled[ph]; fn(this)`）
 *    ——逐非 idiom 门各一次：v2 口径（base＝当前表项）⇒ 本门计数 +2 且自嵌套 1；v3 fixed 口径（base＝首轮原件）⇒ +1 且 0。
 *    对照组＝真原件上只装一层再调一次 ⇒ 1/0。派发目标只取非 idiom 门（idiom 门两档都是单层，无需重复量）。
 * 用法：node p168_probe_hookchain.js --style v2|v3   （预期不符即抛＝会红的腿） */
const path=require("path");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); if(i>=0&&i+1>=argv.length) throw new Error("参数缺值 "+n); return i>=0?argv[i+1]:d;};
const STYLE=arg("--style","");
if(!(STYLE==="v2"||STYLE==="v3")) throw new Error("--style 只认 v2|v3");
const W=path.resolve(__dirname,"..");
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const IDIOM=require(path.join(W,"..","idiom","index.js"));
const hex5=b=>"ph$"+b.toString(16);
const GATES=[{n:"g245",ph:0x14245},{n:"g263",ph:0x14263},{n:"g26d",ph:0x1426d},{n:"g317",ph:0x14317},
  {n:"g503",ph:0x14503},{n:"g110",ph:0x14110},{n:"g116",ph:0x14116},{n:"gnmi",ph:0x1ec26}];
const IS_IDIOM={},ROUTINE={};
for(const mod of IDIOM) for(const rt of (mod.routines||[])){ IS_IDIOM[rt.entryPhys]=true; ROUTINE[rt.entryPhys]=rt.name||"?"; }
const SHELL={};
for(const mod of IDIOM) for(const rt of (mod.routines||[])) if(mod.functions) SHELL[rt.entryPhys]=mod.functions[rt.entryPhys];
const CNT={},NEST={},ACT={};
for(const g of GATES){ CNT[g.n]=0; NEST[g.n]=0; ACT[g.n]=0; }
function mkBody(name){ return function body(c,orig){ ACT[name]++;   // 出栈必须跨过 orig()：否则包装链的内层永远看不到外还挂着
  try{ if(ACT[name]>1) NEST[name]++; CNT[name]++; return orig(c); } finally{ ACT[name]--; } }; }
const PRISTINE=new Map();
function mk(){ const mm=new Machine(require("./rom_image.js").readRom([]));
  mm.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(W,"game/gen/dd2.code.ranges.json"),idiom:IDIOM,erase:true}); return mm; }
function install(M,g){ let base;
  if(STYLE==="v2"){ base=M[g.ph]; }                                   // v2/p166：base＝当前表项
  else { let p=M[g.ph]; while(p&&p.__p168Hook) p=p.__p168Base;        // v3 fixed：解链到原件
    if(!PRISTINE.has(g.ph)) PRISTINE.set(g.ph,p); base=PRISTINE.get(g.ph); }
  const w=(c)=>mkBody(g.n)(c,base); w.__p168Hook=1; w.__p168Base=base; M[g.ph]=w; return w; }
function layers(fn){ let n=0; while(fn&&fn.__p168Hook){ n++; fn=fn.__p168Base; } return n; }
const out={style:STYLE};
/* boot1 */
const m1=mk(), M1=m1.cpu.compiled;
const H1={}; for(const g of GATES) H1[g.n]=install(M1,g);
out.boot1={tableIsomorphic:Object.keys(M1).length>0,
  layers:Object.fromEntries(GATES.map(g=>[hex5(g.ph),layers(M1[g.ph])]))};
for(const g of GATES) if(out.boot1.layers[hex5(g.ph)]!==1) throw new Error("boot1 层数≠1 "+hex5(g.ph));
/* boot2（＝tape.resets 命中时 boot() 走的路径） */
const m2=mk(), M2=m2.cpu.compiled;
if(M2!==M1) throw new Error("A 腿失败：两次 boot 的 cpu.compiled 不是同一张对象");
out.sameCompiledTable=true;
const boot2pre={}, taint={};
for(const g of GATES){ const cur=M2[g.ph], idi=!!IS_IDIOM[g.ph];
  const row={idiomEntry:idi,routine:ROUTINE[g.ph]||null,leftoverHook:cur===H1[g.n],layers:layers(cur),
    isShell:!!(cur&&cur.__idioShell),isThisShell:cur===SHELL[g.ph]};
  // B 腿逐门核（归类由名册现推）：idiom 入口⇒遗留钩件已消失且表项就是本轮 shell；非 idiom⇒表项身份＝首轮钩件、层数 1
  if(idi){ if(row.leftoverHook) throw new Error("B 腿失败（idiom 门仍留首轮钩件）："+hex5(g.ph));
    if(!row.isThisShell) throw new Error("B 腿失败（idiom 门未被 applyIdioms 重置回 shell）："+hex5(g.ph)+" "+JSON.stringify(row));
    if(row.layers!==0) throw new Error("B 腿失败（idiom 门装前层数≠0）："+hex5(g.ph)+" "+row.layers); }
  else { if(!row.leftoverHook) throw new Error("B 腿失败（非 idiom 门表项不是首轮遗留钩件）："+hex5(g.ph)+" "+JSON.stringify(row));
    if(row.layers!==1) throw new Error("B 腿失败（非 idiom 门装前层数≠1）："+hex5(g.ph)+" "+row.layers); }
  boot2pre[hex5(g.ph)]=row; }
for(const mod of IDIOM){ if(!mod.gen) continue;
  for(const rt of (mod.routines||[])){ const g=mod.gen[rt.entryPhys];
    if(g&&g.__p168Hook) taint[hex5(rt.entryPhys)]="gen<-首轮钩件";
    const sh=SHELL[rt.entryPhys];
    if(sh&&sh.__idioOrig&&sh.__idioOrig.__p168Hook) taint[hex5(rt.entryPhys)]=(taint[hex5(rt.entryPhys)]||"")+"+__idioOrig<-首轮钩件"; } }
out.boot2pre=boot2pre; out.genTaint=taint;
/* C 腿：boot2 装钩后，逐非 idiom 门各一次派发（＝按 step() 的口径调用表项一次） */
const H2={}; for(const g of GATES) H2[g.n]=install(M2,g);
const chainAfter={}; for(const g of GATES) chainAfter[hex5(g.ph)]=layers(M2[g.ph]);
const dispatch={};
for(const g of GATES){ if(IS_IDIOM[g.ph]) continue;
  CNT[g.n]=0; NEST[g.n]=0; let threw=null;
  try{ M2[g.ph](m2.cpu); }catch(e){ threw=String(e&&e.message||e).slice(0,80); }
  dispatch[g.n]={fires:CNT[g.n],nested:NEST[g.n],chain:chainAfter[hex5(g.ph)],threw}; }
out.afterBoot2Install={chain:chainAfter,dispatch};
/* 对照组：真原件上只装一层再调一次（逐非 idiom 门） */
const control={};
for(const g of GATES){ if(IS_IDIOM[g.ph]) continue;
  let f=M2[g.ph]; while(f&&f.__p168Hook) f=f.__p168Base;
  CNT[g.n]=0; NEST[g.n]=0;
  try{ ((c)=>mkBody(g.n)(c,f))(m2.cpu); }catch(e){}
  control[g.n]={fires:CNT[g.n],nested:NEST[g.n]}; }
out.controlPristine=control;
/* 期望：v2 双层⇒一次派发本门 fires=2 nested=1；v3 单层⇒1/0；原件对照＝1/0 */
const want=STYLE==="v2"?{fires:2,nested:1}:{fires:1,nested:0};
for(const g of GATES){ if(IS_IDIOM[g.ph]) continue; const k=g.n;
  if(!control[k]||control[k].fires!==1||control[k].nested!==0)
    throw new Error("对照组不是 1/0："+k+" "+JSON.stringify(control[k]));
  const d=dispatch[k];
  if(d.fires!==want.fires||d.nested!==want.nested)
    throw new Error("C 腿不符 style="+STYLE+" 门="+k+" 实测 "+JSON.stringify(d)+" 期望 fires="+want.fires+"/nested="+want.nested);
  const expChain=STYLE==="v2"?2:1;
  if(d.chain!==expChain) throw new Error("链层数不符 "+hex5(g.ph)+"="+d.chain+" 期望 "+expChain+" style="+STYLE); }
for(const g of GATES) if(IS_IDIOM[g.ph]&&chainAfter[hex5(g.ph)]!==1)
  throw new Error("idiom 入口在 boot2 也该只有一层："+hex5(g.ph)+"="+chainAfter[hex5(g.ph)]);
console.log("PROBE_PASS "+JSON.stringify(out));
