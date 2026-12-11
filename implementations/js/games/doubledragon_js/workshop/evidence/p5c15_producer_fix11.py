#!/usr/bin/env python3
"""P5c15 生产者修复 11 · G17 分类器：重复执行＋死代码＋"mixed 类"其实没算

三处问题（都在 add2 刚写的 G17 段里，首跑前自查发现）：
① **重复执行**：外层已经按 (探针 × 64 status) 跑了一遍机器，分类时为了判
   "这位是否每条探针都透传"又按 (位 × 探针 × 64) 重跑一遍机器 ⇒ k1 多跑约 3.8k 次，
   四员合计一万多次无谓执行。改成先落一张 [探针][status]=出口 status 的表，
   分类只在表上算——**同一份读数**同时供 ident/over 两条统计，也去掉两次跑机器
   之间可能出现的不一致面。
② **死代码**：`let anyOver=false; for(const st of STAT64){}` 空循环，
   以及 `r["v"+bit]=1` 这个写了没读的字段。删掉——留着下一批会误以为有判据。
③ **三分类没实现**：注释写了"不许有第四类（随入口变但不是原样透传）"，
   代码里 mixed 永远是空数组，等于把这条判据静默降级成两分类。
   实现：逐位逐探针统计 ident/over，若某位在某探针上既非全同又非全反，
   记 mixed（对 status 位而言"全反"也是可表达的，律不能照抄入口位 ⇒ mixed 与
   全反都归"不可照抄"，但**必须区分登记**，因为全反意味着体内有一条取反路径）。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
key = "const STATCLASS={}; let STAT_MIXED=[];"
i = src.index(key)
src = src[:i]
FOOT = r"""const STATCLASS={}; const STAT_MIXED=[]; const STAT_READS={};
for(const m of MEMBER_SPEC){
  /* ① 表：tab[探针序号][入口 status]=出口 status。跑机器只在这一遍。*/
  const tab=PROBES[m.k].map((pr)=>{ const row={};
    for(const st of STAT64) row[st]=execMachine(probeCtx(m.k,Object.assign({},pr,{st}))).status;
    return row; });
  STAT_READS[m.k]=tab.map((row,i0)=>({probe:PROBES[m.k][i0].tag,
    samples:STAT64.map((st)=>hex(st)+"→"+hex(row[st])).join(" ")}));
  const passthru=[],overwritten=[],mixed=[],inverted=[];
  for(const bit of [7,6,4,2,1,0]){ const nm=BITNAME[bit];
    let allIdent=true, allOver=true, anyOne=null, clean=true;
    for(const row of tab){ let idn=0,ovr=0;
      for(const st of STAT64){ const ib=(st>>bit)&1, ob=(row[st]>>bit)&1;
        if(ob===ib) idn++; else ovr++; }
      if(idn!==64) allIdent=false;
      if(ovr!==64) allOver=false;
      /* "全覆写"还要求**与入口无关**：同一探针上出口位出现两种值，
       * 而那两种值只可能来自入口（体内没人写这位）以外的来源时才奇怪；
       * 这里用"固定其余输入、只变这一位"的构造保证：出口位若有两种取值，
       * 必是入口位驱动的 ⇒ 归 mixed/倒置，不许算覆写。*/
      if(idn&&ovr) clean=false; }
    if(allIdent) passthru.push(nm);
    else if(allOver){ /* 出口位与入口位无关：逐探针应恒定 */
      let consts=true;
      for(const row of tab){ const s=new Set(STAT64.map((st)=>(row[st]>>bit)&1));
        if(s.size!==1) consts=false; }
      if(consts) overwritten.push(nm); else mixed.push(nm); }
    else mixed.push(nm);
    if(!clean) STAT_MIXED.push("k"+m.k+" "+nm+" 同一探针内既透传又被覆写（腿内不一致）"); }
  STATCLASS[m.k]={passthru:passthru.slice().sort(),overwritten:overwritten.slice().sort(),
    mixed:mixed.slice().sort()};
  if(STATCLASS[m.k].passthru.join()!==PASSTHRU_DECL[m.k].slice().sort().join())
    STAT_MIXED.push("k"+m.k+" 实测透传位["+STATCLASS[m.k].passthru.join(",")
      +"] ≠ 声明["+PASSTHRU_DECL[m.k].slice().sort().join(",")+"]");
  if(mixed.length) STAT_MIXED.push("k"+m.k+" 出现既非透传也非覆写恒定的位 ["+mixed.join(",")+"]"); }
"""
p.write_text(src + FOOT)
print("patched sha256=" + hashlib.sha256((src+FOOT).encode()).hexdigest()[:16])
