"use strict";
/* P5d2 · 单一可复用 instrumentation installer + 残留审计（issue #2 的 P0-b 正解）
 * 缘起：p166 把钩件当原件（二次计数）／p167-p168 各自在仪器里手写"解链＋装一层＋装完数层"
 *   ＋各自手写 repairGenTaint ⇒ 安装路径散在三件仪器里，每件的收尾又不一样。
 *   issue #2 的 P0-b 要求把它收敛成**一条**可复用路径：
 *     ① 存原件  ② 每次 boot 前 unwrap  ③ 只装一层  ④ 装后验 depth  ⑤ boot 后审计共享
 *        compiled table 与 idiom shell 是否残留污染。
 * 本件只做**生命周期**，不做业务计数：钩件本体由调用方 makeHook(gate) 交进来。
 * 五条固定动作＝五个公开方法（调用方无权自己碰 cpu.compiled）：
 *   auditTable(machine)   装前/跑后共用：全表扫钩（含**别家仪器**的 __xxxHook 标记）
 *   auditIdiom()          idiom 侧残留：mod.gen / shell.__idioOrig 里有没有钩件（P1-a）
 *   repairIdiom()         把被污染的 mod.gen / __idioOrig 回植真原件并逐条登记（只登记不判红）
 *   install(machine)      unwrap⇒装一层⇒自证链长＝1（strict 下不符即抛）；返回逐门证人行
 *   uninstall(machine)    表项写回原件（本批新动作：boot 收尾 ⇒ 下一轮 applyIdioms 看不见钩件）
 * 关键机理（本批要证的）：applyIdioms 只重置 **idiom 入口**门表项，且它按
 *   `cur.__idioShell ? cur.__idioOrig : cur` 取"原件" ⇒ 任何留在 idiom 入口上的钩件都会
 *   在下一 boot 被当成原件写进 mod.gen / shell.__idioOrig（p5b167/p5b168 的同族污染）。
 *   uninstall 让 boot 收尾回到零残留 ⇒ 污染**根本不发生**，而不是事后再修。
 * 钩标记识别是通用的：own prop `/Hook$/` ＋同名 `…Base` ⇒ 认识自家 `__giHook/__giBase`，
 *   也认识 p166/p167/p168 的 `__p168Hook/__p168Base`（别家遗留＝foreign，必须被审出来）。 */
const HOOK="__giHook", BASE="__giBase";
const hasOwn=(o,k)=>Object.prototype.hasOwnProperty.call(o,k);
function hookMarks(fn){
  const marks=[]; if(typeof fn!=="function"||!fn) return marks;
  for(const k of Object.keys(fn)){
    if(!/Hook$/.test(k)||!hasOwn(fn,k)) continue;
    const bp=k.slice(0,-4)+"Base";
    marks.push({mark:k,baseProp:hasOwn(fn,bp)?bp:null,owner:fn[k]});
  }
  return marks;
}
/* 通用解链：数层＋分层归属（ours/foreign）＋遇不认识的钩且没有 base 指针 ⇒ opaque（无法解，如实报） */
function chainOf(fn){
  let layers=0,ours=0,foreign=0,opaque=0,cur=fn,guard=0; const tags={};
  while(typeof cur==="function"){
    const ms=hookMarks(cur); if(!ms.length) break;
    let nxt;
    if(hasOwn(cur,HOOK)){ ours++; const t="ours:"+String(cur[HOOK]); tags[t]=(tags[t]||0)+1; nxt=cur[BASE]; }
    else { const m=ms.find(x=>x.baseProp);
      /* 有 …Hook 标记但缺同名 …Base＝解不动的第三方/损坏 wrapper：如实登记 opaque 后停链。
       * 2026-12-31 issue #2 复审抓到本分支原写法读的是 `m.mark`（此时 m 必为 undefined）
       * ⇒ 一进这条分支就 TypeError，"报告无法解链"的审计自己先崩。修：用 ms[0].mark
       *   （此处 ms 必非空，上面 `if(!ms.length) break` 已挡）。同时把这一层计入 layers——
       *   否则 scanTable 的 `if(!c.layers) continue` 会把正需要报警的 wrapper 静默放过。 */
      if(!m){ const mk=String(ms[0].mark); opaque++; foreign++; layers++;
        tags["opaque:"+mk]=(tags["opaque:"+mk]||0)+1; break; }
      foreign++; const t="foreign:"+m.mark; tags[t]=(tags[t]||0)+1; nxt=cur[m.baseProp]; }
    layers++; if(++guard>64) throw new Error("解链圈数>64：疑似自引用包装链"); cur=nxt;
  }
  return {layers,ours,foreign,opaque,tags,tail:cur,
    tailKind:typeof cur==="function"?(cur.__idioShell?"shell":"pristine"):(cur===undefined?"undefined":typeof cur)};
}
/* 全表扫钩：整张共享 compiled table，不只我们那几枚门 ⇒ 别家仪器的遗留跑不掉 */
function scanTable(M){
  let entries=0,hooked=0; const tags={},who=[];
  for(const k of Object.keys(M)){ entries++; const f=M[k];
    const c=chainOf(f); if(!c.layers) continue; hooked++;
    for(const t in c.tags) tags[t]=(tags[t]||0)+c.tags[t];
    if(who.length<16) who.push(k); }
  return {entries,hooked,tags,firstHookedKeys:who};
}
function createInstaller(opts){
  // gates 按**引用**持有：boot1 装钩前调用方仍可追加门（p5d2 的 wide 门族就这么长出来的）；装钩后不得改
  const gates=opts.gates, idiom=opts.idiom||[], tag=String(opts.tag||"p5d2"),
        strict=opts.strict!==false, makeHook=opts.makeHook;
  if(typeof makeHook!=="function") throw new Error("createInstaller 需要 makeHook(gate)");
  const PRISTINE=new Map();   // ph -> 首轮解链后的真表项原件（跨 boot 必须是同一枚）
  const PRISTINE_GEN=new Map(); // ph -> boot1 时 mod.gen[ph] 的内容＝idiom 门的真编译原件（回植用）
  const MINE=new Map();       // ph -> 本轮装在表上的钩件（身份证人）
  let boots=0;
  function roster(){ const seen=new Set(), rows=[];
    for(let mi=0;mi<idiom.length;mi++){ const mod=idiom[mi]; if(!mod||!mod.routines) continue;
      for(const rt of (mod.routines||[])){ const key=mi+"|"+rt.entryPhys; if(seen.has(key)) continue; seen.add(key);
        rows.push({mi,mod,ph:rt.entryPhys,name:rt.name||"?",shell:mod.functions?mod.functions[rt.entryPhys]:undefined}); } }
    return rows; }
  const ROSTER=roster();
  function auditTable(M){ return scanTable(M); }
  function auditIdiom(){ // P1-a：逐条扫全名册（不只我们那几枚门）
    const taintGen=[],taintOrig=[]; let genSet=0,origSet=0;
    for(const r of ROSTER){ const curGen=r.mod.gen?r.mod.gen[r.ph]:undefined;
      if(curGen!==undefined){ genSet++; const c=chainOf(curGen); if(c.layers)
        taintGen.push({ph:r.ph,name:r.name,layers:c.layers,tags:c.tags}); }
      const io=r.shell?r.shell.__idioOrig:undefined;
      if(io!==undefined){ origSet++; const c=chainOf(io); if(c.layers)
        taintOrig.push({ph:r.ph,name:r.name,layers:c.layers,tags:c.tags}); } }
    return {checked:ROSTER.length,genSet,origSet,taintGen,taintOrig};
  }
  function repairIdiom(){ // 把污染的 mod.gen / __idioOrig 回植真原件（逐条登记，供"旧口径"档对比）
    const repaired=[];
    for(const r of ROSTER){ const good=PRISTINE_GEN.get(r.ph); if(good===undefined) continue;
      const curGen=r.mod.gen?r.mod.gen[r.ph]:undefined;
      if(curGen&&chainOf(curGen).layers){ r.mod.gen[r.ph]=good; repaired.push({ph:r.ph,where:"mod.gen"}); }
      const io=r.shell?r.shell.__idioOrig:undefined;
      if(io&&chainOf(io).layers){ r.shell.__idioOrig=good; repaired.push({ph:r.ph,where:"__idioOrig"}); } }
    return repaired;
  }
  function install(machine){
    const M=machine.cpu.compiled; boots++;
    const rows=[];
    for(const g of gates){
      const raw=M[g.ph], pre=chainOf(raw);
      let base;
      if(!PRISTINE.has(g.ph)){ base=pre.tail; PRISTINE.set(g.ph,base);
        // 首轮顺手登记 idiom 侧真原件（boot1 的 mod.gen 一定没被我们碰过）
        for(const r of ROSTER) if(r.ph===g.ph&&r.mod.gen&&r.mod.gen[r.ph]!==undefined&&!PRISTINE_GEN.has(r.ph))
          PRISTINE_GEN.set(r.ph,r.mod.gen[r.ph]);
      } else { base=PRISTINE.get(g.ph);
        if(pre.tail!==base&&strict) throw new Error("boot"+boots+" 解链结果与首轮原件不是同一枚："+g.n); }
      if(strict&&pre.foreign) throw new Error("boot"+boots+" 表项上挂着别家仪器的钩："+g.n+" "+JSON.stringify(pre.tags));
      if(typeof base!=="function"){ if(strict) throw new Error("boot"+boots+" 门 "+g.n+" 原件不是函数"); continue; }
      const body=makeHook(g), o=base;
      const w=(c)=>body(c,o); w[HOOK]=tag; w[BASE]=o; w.__giGate=g.n;
      M[g.ph]=w; MINE.set(g.ph,w);
      const post=chainOf(M[g.ph]);
      if(strict&&post.layers!==1) throw new Error("boot"+boots+" 装完链长≠1："+g.n+" layers="+post.layers);
      rows.push({gate:g.n,ph:g.ph,idiomEntry:!!g.idiomEntry,
        preLayers:pre.layers,preOurs:pre.ours,preForeign:pre.foreign,preOpaque:pre.opaque,
        preTags:pre.tags,preTail:pre.tailKind,preIsLeftoverMine:!!(raw&&raw[HOOK]===tag),
        baseKind:chainOf(base).tailKind,postLayers:post.layers,postTags:post.tags,
        entryIsMine:M[g.ph]===MINE.get(g.ph)});
    }
    return {boot:boots,rows,table:scanTable(M)};
  }
  function verifyInstalled(machine){ // 跑完之后、拆钩之前的表态（P0-b 的第④步在"跑过一整 boot 之后"复验）
    const M=machine.cpu.compiled, rows=[];
    for(const g of gates){ const cur=M[g.ph], c=chainOf(cur);
      rows.push({gate:g.n,ph:g.ph,layers:c.layers,tags:c.tags,entryIsMine:cur===MINE.get(g.ph),tail:c.tailKind}); }
    return rows;
  }
  function uninstall(machine){
    const M=machine.cpu.compiled, rows=[];
    for(const g of gates){ const cur=M[g.ph];
      if(cur===MINE.get(g.ph)) M[g.ph]=PRISTINE.get(g.ph);
      rows.push({gate:g.n,ph:g.ph,layersAfter:chainOf(M[g.ph]).layers,mineLeft:M[g.ph]===MINE.get(g.ph)}); }
    MINE.clear();
    return rows;
  }
  return {install,uninstall,verifyInstalled,auditTable,auditIdiom,repairIdiom,chainOf,scanTable,
    get boots(){return boots;}, get rosterSize(){return ROSTER.length;},
    pristineOf:(ph)=>PRISTINE.get(ph), gates};
}
module.exports={createInstaller,chainOf,scanTable,hookMarks,HOOK,BASE};
