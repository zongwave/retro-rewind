"use strict";
/* P5d4 · gate_installer 的真对象单测＋突变电池（issue #2 2026-12-31 复审新增 P1）
 * 缘起：复审抓到 chainOf 的 opaque 分支——`const m=ms.find(x=>x.baseProp); if(!m){ ... m.mark ... }`
 *   里 m 必为 undefined，一进这条分支就 TypeError ⇒ "报告无法解链的第三方钩"的审计自己先崩。
 *   p5d2 电池里的 k_foreign_hook 只改了运行报告里的 preForeign 字段，**没有真函数对象**，
 *   所以这条异常分支当时无人守。本件补的就是这个缺口：
 *     ① 用真函数对象把 chainOf/scanTable/auditIdiom/repairIdiom/install/uninstall 的边界走满；
 *     ② 带 --mutate：把 gate_installer.js 拷到临时目录打上单点补丁，跑同一套断言看会不会红
 *        （M1 直接回植复审抓到的原缺陷）；--battery 逐条起子进程跑完并数格子。
 * 用法：node tools/gate_installer_selftest.js [--json evidence/gate_installer_selftest.json]
 *       node tools/gate_installer_selftest.js --mutate M1
 *       node tools/gate_installer_selftest.js --battery [--json evidence/gate_installer_selftest.json]
 * 退出码：0 全绿；1 有红格。 */
const fs=require("fs"),os=require("os"),path=require("path"),cp=require("child_process"),
      crypto=require("crypto");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); if(i>=0&&i+1>=argv.length) throw new Error("参数缺值 "+n); return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const SRC=path.join(W,"tools","gate_installer.js");
const sha=p=>crypto.createHash("sha256").update(fs.readFileSync(p)).digest("hex");
const HOOK_MARK="__vendorHook";                    // 别家仪器的钩标记（没有配对 Base 的那种）

/* ---------- 真函数对象构造器 ---------- */
const fn=(name)=>{ const f=function(){ return name; }; f.__name=name; return f; };
const ours=(base,tag)=>{ const w=(c)=>base(c); w.__giHook=tag; w.__giBase=base; return w; };
const foreignWithBase=(base,mark)=>{ const w=function(){ return base; };
  w[mark]=mark; w[mark.slice(0,-4)+"Base"]=base; return w; };
const foreignNoBase=(mark)=>{ const w=function(){ return "opaque"; }; w[mark]=mark; return w; };
/* 合成机：installer 只碰 machine.cpu.compiled ⇒ 一张普通对象表足够 */
const mkMachine=(entries)=>{ const M={}; for(const k of Object.keys(entries)) M[k]=entries[k];
  return {cpu:{compiled:M}}; };
const mkIdiom=(ph,genFn,shellObj)=>([{ routines:[{entryPhys:ph,name:"r"+ph}],
  gen:{[ph]:genFn}, functions:{[ph]:shellObj} }]);

/* ---------- 断言 ---------- */
function assertions(GI){
  const out=[]; const T=(name,fnBody)=>{ try{ const r=fnBody(); out.push({name,ok:!r,msg:r||""}); }
    catch(e){ out.push({name,ok:false,msg:e.constructor.name+": "+e.message}); } };
  const eq=(a,b,what)=>a===b?null:(what+" 期望 "+JSON.stringify(b)+" 实测 "+JSON.stringify(a));
  const j=(o)=>JSON.stringify(o);

  T("T1_pristine",()=>{ const f=fn("orig"); const c=GI.chainOf(f);
    return eq(c.layers,0,"layers")||eq(c.foreign,0,"foreign")||eq(c.opaque,0,"opaque")
      ||eq(c.tailKind,"pristine","tailKind")||eq(j(c.tags),"{}","tags"); });
  T("T2_ours1",()=>{ const b=fn("orig"),w=ours(b,"t1"); const c=GI.chainOf(w);
    return eq(c.layers,1,"layers")||eq(c.ours,1,"ours")||eq(c.opaque,0,"opaque")
      ||eq(j(c.tags),j({"ours:t1":1}),"tags")||eq(c.tail,b,"tail 应是原件"); });
  T("T3_ours2",()=>{ const b=fn("orig"); const c=GI.chainOf(ours(ours(b,"t1"),"t2"));
    return eq(c.layers,2,"layers")||eq(c.ours,2,"ours"); });
  T("T4_foreign_with_base",()=>{ const b=fn("orig"),w=foreignWithBase(b,HOOK_MARK); const c=GI.chainOf(w);
    return eq(c.layers,1,"layers")||eq(c.foreign,1,"foreign")||eq(c.opaque,0,"opaque")
      ||eq(j(c.tags),j({"foreign:__vendorHook":1}),"tags")||eq(c.tail,b,"tail 应解到 base"); });
  /* 复审抓到的最小例：有 …Hook 标记、没有配对 …Base ⇒ 必须能报告，不能抛 */
  T("T5_foreign_no_base",()=>{ const w=foreignNoBase(HOOK_MARK); const c=GI.chainOf(w);
    return eq(c.layers,1,"layers（解不动的一层也要计入，否则全表扫会放过它）")
      ||eq(c.foreign,1,"foreign")||eq(c.opaque,1,"opaque")
      ||eq(j(c.tags),j({"opaque:__vendorHook":1}),"tags")
      ||eq(c.tail,w,"解不动时 tail 应停在原地"); });
  T("T6_ours_over_foreign_no_base",()=>{ const b=fn("orig");
    const c=GI.chainOf(ours(foreignNoBase(HOOK_MARK),"t1"));
    return eq(c.layers,2,"layers")||eq(c.ours,1,"ours")||eq(c.foreign,1,"foreign")
      ||eq(c.opaque,1,"opaque")||eq(c.tailKind,"pristine","tailKind"); });
  T("T7_scanTable_mixed",()=>{ const M={10:fn("p"),11:ours(fn("o"),"t1"),
      12:foreignWithBase(fn("f"),HOOK_MARK),13:foreignNoBase(HOOK_MARK)};
    const r=GI.scanTable(M);
    return eq(r.entries,4,"entries")||eq(r.hooked,3,"hooked（opaque 那枚必须算）")
      ||eq(r.tags["ours:t1"],1,"tags.ours")||eq(r.tags["foreign:__vendorHook"],1,"tags.foreign")
      ||eq(r.tags["opaque:__vendorHook"],1,"tags.opaque"); });
  T("T8_hookMarks_shape",()=>{ const f=fn("x"); f.__notahook=1; const proto={__protoHook:"p"};
    const g=Object.create(proto); g.__ownThing=1;
    return eq(GI.hookMarks(f).length,0,"非 Hook 结尾的属性不该算钩")
      ||eq(GI.hookMarks(g).length,0,"原型链上的钩标记不该算（只认 own）")
      ||eq(GI.hookMarks(null).length,0,"null 不该抛"); });
  T("T9_chainOf_undefined",()=>{ const c=GI.chainOf(undefined);
    return eq(c.layers,0,"layers")||eq(c.tailKind,"undefined","tailKind"); });
  T("T10_chainOf_nonfunction",()=>{ const c=GI.chainOf(42);
    return eq(c.layers,0,"layers")||eq(c.tailKind,"number","tailKind"); });
  T("T11_selfref_guard_throws",()=>{ const w=fn("loop"); w[GI.HOOK]="t"; w[GI.BASE]=w;
    try{ GI.chainOf(w); return "自引用包装链没有按 64 层护栏抛异常"; }
    catch(e){ return /64/.test(e.message)?null:"抛的不是护栏消息："+e.message; } });
  /* installer 遇到解不动的第三方钩：要**可读诊断**（Error＋门名＋tag），不是 TypeError */
  T("T12_install_rejects_opaque_foreign",()=>{ const ph=9000, M={};
    M[ph]=foreignNoBase(HOOK_MARK); const machine={cpu:{compiled:M}};
    const it=GI.createInstaller({gates:[{n:"gX",ph,kind:"std",idiomEntry:false}],
      idiom:[],tag:"selftest",makeHook:()=>(c,o)=>o(c)});
    it.auditTable(machine.cpu.compiled);            // 审计面必须先不抛（能报告）
    try{ it.install(machine); return "install 竟放过了挂在不透明钩上的门表项"; }
    catch(e){ if(e instanceof TypeError) return "抛的是 TypeError（复审原缺陷）："+e.message;
      return /gX/.test(e.message)&&/opaque:__vendorHook/.test(e.message)?null
        :"诊断消息缺门名或 tag："+e.message; } });
  T("T13_auditIdiom_opaque_taint",()=>{ const ph=9001, tainted=foreignNoBase(HOOK_MARK);
    const shell={__idioOrig:tainted};
    const it=GI.createInstaller({gates:[],idiom:mkIdiom(ph,tainted,shell),tag:"selftest",
      makeHook:()=>(c,o)=>o(c)});
    const a=it.auditIdiom();
    return eq(a.checked,1,"checked")||eq(a.taintGen.length,1,"taintGen 应报告")
      ||eq(a.taintGen[0].layers,1,"taintGen.layers")||eq(a.taintOrig.length,1,"taintOrig 应报告")
      ||eq(a.taintGen[0].tags["opaque:__vendorHook"],1,"taintGen 里 opaque tag 要在"); });
  T("T14_install_uninstall_roundtrip",()=>{ const ph=9002, orig=fn("orig"), machine=mkMachine({[ph]:orig,7:fn("other")});
    const it=GI.createInstaller({gates:[{n:"gA",ph,kind:"std",idiomEntry:false}],idiom:[],
      tag:"selftest",makeHook:()=>(c,o)=>o(c)});
    const ins=it.install(machine);
    let e=eq(ins.rows.length,1,"install 行数")||eq(ins.rows[0].postLayers,1,"postLayers")
      ||eq(ins.rows[0].preLayers,0,"preLayers")||eq(it.auditTable(machine.cpu.compiled).hooked,1,"装后 hooked");
    if(e) return e;
    const un=it.uninstall(machine);
    return eq(un.length,1,"uninstall 行数")||eq(un[0].layersAfter,0,"拆后层数")
      ||eq(un[0].mineLeft,false,"拆后表项不该还是我的")||eq(machine.cpu.compiled[ph],orig,"拆后应回到原件同一枚")
      ||eq(it.auditTable(machine.cpu.compiled).hooked,0,"拆后全表钩数"); });
  T("T15_repairIdiom_replants",()=>{ const ph=9003, good=fn("good");
    const id=mkIdiom(ph,good,{__idioOrig:good});           // boot1 起手：idiom 侧是干净的
    const machine=mkMachine({[ph]:good});
    const it=GI.createInstaller({gates:[{n:"gB",ph,kind:"std",idiomEntry:true}],
      idiom:id,tag:"selftest",makeHook:()=>(c,o)=>o(c)});
    let e=eq(it.install(machine).rows[0].postLayers,1,"postLayers");
    if(e) return e;
    /* 复现 p5b167/p5b168 的污染机理：钩件留在表上过夜 ⇒ 下一 boot 的 applyIdioms
       按 `cur.__idioShell?cur.__idioOrig:cur` 取"原件"，把**钩件本身**抄进 mod.gen 与 __idioOrig */
    const leftover=machine.cpu.compiled[ph];
    id[0].gen[ph]=leftover; id[0].functions[ph].__idioOrig=leftover;
    e=eq(it.auditIdiom().taintGen.length,1,"污染应被审出来")
      ||eq(it.auditIdiom().taintOrig.length,1,"__idioOrig 污染应被审出来");
    if(e) return e;
    const rep=it.repairIdiom();
    return eq(rep.length,2,"repaired 应有 mod.gen 与 __idioOrig 两处")
      ||eq(it.auditIdiom().taintGen.length,0,"修完 mod.gen 应干净")
      ||eq(it.auditIdiom().taintOrig.length,0,"修完 __idioOrig 应干净")
      ||eq(id[0].gen[ph],good,"mod.gen 应回到真原件同一枚"); });
  return out;
}

/* ---------- 单点补丁（突变子）---------- */
/* 每条＝{role, from, to, why}；from 必须在源码里恰好出现一次，否则本格直接算红（补丁没打上） */
const PATCHES={
 M1_revert_reviewer_bug:{role:"CAUGHT",why:"回植 2026-12-31 复审抓到的原缺陷（读 m.mark）",
   from:'if(!m){ const mk=String(ms[0].mark); opaque++; foreign++; layers++;\n        tags["opaque:"+mk]=(tags["opaque:"+mk]||0)+1; break; }',
   to:'if(!m){ opaque++; foreign++; tags["opaque:"+m.mark]=(tags["opaque:"+m.mark]||0)+1; break; }'},
 M2_drop_opaque_count:{role:"CAUGHT",why:"少记 opaque 计数",
   from:'if(!m){ const mk=String(ms[0].mark); opaque++; foreign++; layers++;',
   to:'if(!m){ const mk=String(ms[0].mark); foreign++; layers++;'},
 M3_drop_foreign_count:{role:"CAUGHT",why:"opaque 分支少记 foreign（归属丢）",
   from:'if(!m){ const mk=String(ms[0].mark); opaque++; foreign++; layers++;',
   to:'if(!m){ const mk=String(ms[0].mark); opaque++; layers++;'},
 M4_opaque_tag_prefix:{role:"CAUGHT",why:"opaque tag 改名 ⇒ 读数无法按前缀归类",
   from:'tags["opaque:"+mk]=(tags["opaque:"+mk]||0)+1;',
   to:'tags["opaque_:"+mk]=(tags["opaque_:"+mk]||0)+1;'},
 M5_opaque_not_counted_in_layers:{role:"CAUGHT",why:"解不动的一层不计入 layers ⇒ 全表扫放过它",
   from:'if(!m){ const mk=String(ms[0].mark); opaque++; foreign++; layers++;',
   to:'if(!m){ const mk=String(ms[0].mark); opaque++; foreign++;'},
 M6_baseprop_always_present:{role:"CAUGHT",why:"把缺失的 Base 当成存在（hasOwn 判定摘掉）",
   from:'baseProp:hasOwn(fn,bp)?bp:null',
   to:'baseProp:bp'},
 M7_ours_tag_loses_identity:{role:"CAUGHT",why:"ours tag 不再带自家 tag 名",
   from:'const t="ours:"+String(cur[HOOK]);',
   to:'const t="ours";'},
 M8_guard_becomes_break:{role:"CAUGHT",why:"自引用护栏由抛异常改成静默停链",
   from:'if(++guard>64) throw new Error("解链圈数>64：疑似自引用包装链");',
   to:'if(++guard>64) break;'},
 M9_scan_drops_tags:{role:"CAUGHT",why:"scanTable 不再合并逐层 tag ⇒ 聚合读数失真",
   from:'for(const t in c.tags) tags[t]=(tags[t]||0)+c.tags[t];',
   to:'for(const t in c.tags) if(false) tags[t]=(tags[t]||0)+c.tags[t];'},
 M10_uninstall_no_writeback:{role:"CAUGHT",why:"uninstall 不写回原件（残留留在表上）",
   from:'if(cur===MINE.get(g.ph)) M[g.ph]=PRISTINE.get(g.ph);',
   to:'if(false) M[g.ph]=PRISTINE.get(g.ph);'},
 M11_repair_no_replant:{role:"CAUGHT",why:"repairIdiom 只登记不回植",
   from:'if(curGen&&chainOf(curGen).layers){ r.mod.gen[r.ph]=good; repaired.push({ph:r.ph,where:"mod.gen"}); }',
   to:'if(curGen&&chainOf(curGen).layers){ repaired.push({ph:r.ph,where:"mod.gen"}); }'},
 M12_tailkind_shell_label:{role:"BLIND",why:"tail 的 shell 命名没有断言碰（摘掉本项仍全绿＝如实交底）",
   from:'cur.__idioShell?"shell":"pristine"',
   to:'cur.__idioShell?"SHELL":"pristine"'},
 M13_first_hooked_cap:{role:"BLIND",why:"firstHookedKeys 的 16 条上限没有断言碰",
   from:'if(who.length<16) who.push(k);',
   to:'if(who.length<8) who.push(k);'},
 /* 归因勘正（--measure 实测后钉）：本意把 M14 记成盲区，实测红点落在 T13
    （T13 顺手核了 checked==1）⇒ 如实改成 CAUGHT，不冒充"盲区清单"里的一条。 */
 M14_audit_idiom_checked_count:{role:"CAUGHT",why:"名册条数翻倍 ⇒ 红点实测归 T13（auditIdiom.checked）",
   from:'return {checked:ROSTER.length,genSet,origSet,taintGen,taintOrig};',
   to:'return {checked:ROSTER.length*2,genSet,origSet,taintGen,taintOrig};'},
 M15_verify_installed_tail_field:{role:"BLIND",why:"verifyInstalled 的行内容（tail 字段）本件没有断言——"
   +"它归 p5d2/p5d3 运行流的 D 腿管，摘掉本项本件仍全绿＝如实交底",
   from:'entryIsMine:cur===MINE.get(g.ph),tail:c.tailKind}); }',
   to:'entryIsMine:cur===MINE.get(g.ph)}); }'},
};

function patchedCopy(name){
  const dir=fs.mkdtempSync(path.join(os.tmpdir(),"gi_selftest_"));
  const src=fs.readFileSync(SRC,"utf8"); const P=PATCHES[name];
  const n=src.split(P.from).length-1;
  if(n!==1) throw new Error("补丁锚点在源码里出现 "+n+" 次（应为 1）："+name);
  const dst=path.join(dir,"gate_installer.js");
  fs.writeFileSync(dst,src.replace(P.from,P.to));
  return dst;
}
function runAssertions(modPath){
  const GI=require(modPath); const res=assertions(GI);
  const fails=res.filter(r=>!r.ok);
  return {total:res.length,fails:fails.map(f=>f.name+" "+f.msg),res};
}

/* ---------- 入口 ---------- */
if(argv.includes("--mutate")){
  const name=arg("--mutate",""); if(!(name in PATCHES)) throw new Error("--mutate 取值不认识："+name);
  const r=runAssertions(patchedCopy(name));
  console.log("MUTATE "+name+" role="+PATCHES[name].role+" red="+(r.fails.length?"yes":"no")
    +" first="+(r.fails[0]||""));
  process.exit(0);
}
if(argv.includes("--battery")){
  const base=runAssertions(SRC);
  const cells=[{cell:"BASE",role:"BASE",red:base.fails.length?1:0,
    expect:"green",first:base.fails[0]||"",total:base.total}];
  for(const name of Object.keys(PATCHES)){
    const P=PATCHES[name]; let red=0,first="";
    try{ const r=runAssertions(patchedCopy(name)); red=r.fails.length?1:0; first=r.fails[0]||""; }
    catch(e){ red=1; first="补丁/加载失败 "+e.message; }
    cells.push({cell:name,role:P.role,red,expect:P.role==="CAUGHT"?"red":"green",first,why:P.why});
  }
  let bad=0;
  for(const c of cells){
    const wantRed=c.expect==="red"; const ok=wantRed?(c.red===1):(c.red===0);
    c.verdict=ok?(wantRed?"CAUGHT":(c.role==="BASE"?"BASE":"BLIND")):"BAD";
    if(c.verdict==="BAD") bad++;
    console.log(c.cell.padEnd(32)+" "+c.role.padEnd(6)+" expect="+c.expect.padEnd(5)
      +" red="+c.red+" "+c.verdict+" "+String(c.first).slice(0,90));
  }
  const tally={}; for(const c of cells) tally[c.verdict]=(tally[c.verdict]||0)+1;
  console.log("assertions="+base.total+" cells="+cells.length+" TALLY "+JSON.stringify(tally));
  if(argv.includes("--json")){
    const out=path.resolve(arg("--json",""));
    fs.writeFileSync(out,JSON.stringify({schema:"dd2-gate-installer-selftest/v1",
      generatedBy:"tools/gate_installer_selftest.js --battery --json",
      installerSha:sha(SRC),assertions:base.res,cells,tally,
      rerun:"node tools/gate_installer_selftest.js --battery --json evidence/gate_installer_selftest.json"},null,1)+"\n");
    console.log("wrote "+out);
  }
  process.exit(bad?1:0);
}
const r=runAssertions(SRC);
for(const a of r.res) console.log((a.ok?"ok  ":"RED ")+a.name+(a.ok?"":"  "+a.msg));
console.log("SELFTEST "+(r.fails.length?"FAIL":"ok")+" assertions="+r.total+" fails="+r.fails.length);
process.exit(r.fails.length?1:0);
