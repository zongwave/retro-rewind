"use strict";
/* P5b60 分析层：用静态配方＋动态现场复算四个 sty $43,X 站的臂决策（纯取证，零规则落地）。
 * 输入＝tools/armcond_sty_life.js 的事件流＋tools/armcond_sty_static.js 的静态名册。
 * 与静态层共用 tools/armcond_recipe.js 那一份求值实现（两边各写一份＝自证）。
 * 判据（每条独立成行，FAIL/OBS 进末行集合）：
 *   C0 采集自检：走向未归类／总线写未反解＝0；零样本层降 OBS（不升格成"成立"）
 *   C1 值归属：站点写入值＝本次调用内最后一条 ldy #imm 的立即数（＝写入那一刻的 Y），且不出该站 ldy 值域
 *   C2 flags→走向：用分支自己的旗标现场复算 6502 分支语义（极性只有 takenOf 一份实现），与实测一致
 *   C3 配方复算：用静态配方＋算子现场复算走向，与实测一致；缺读数／同一次调用内算子执行多笔＝单列，不当证人
 *   C4 jsr 臂：静态点名的那条 jsr，其返回址带回的进位＝分支现场进位，且走向＝该进位
 *   C5 S↔W 恒等：站点执行数＝总线反解出的该站写指令次数，且写入值多重集相同
 * 本层不证明因果（无定点干预）、不证明 jsr 子程序内部谓词语义、不给玩法语义。
 * 用法: node tools/armcond_sty_pred.js --life /tmp/p5b60_life0.jsonl --label band0 [--pinout /tmp/p5b60_pred0.json] */
const fs=require("fs"),path=require("path");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const LABEL=arg("--label","band");
const SS=require("./selector_static.js");
const {evalRecipe,takenOf}=require("./armcond_recipe.js");
const SNAP=JSON.parse(fs.readFileSync(arg("--snap",path.join(__dirname,"..","evidence","p5b60_static.json")),"utf8"));
const EV=fs.readFileSync(arg("--life"),"utf8").trim().split("\n").filter((x)=>x!=="").map((x)=>JSON.parse(x));
const PH=(x)=>parseInt(String(x).replace("ph$",""),16);
/* ── 静态名册展开：分支址 → 配方／来源／站点 ─────────────────────────────── */
const BRMAP=new Map(), SITEVALS=new Map();
for(const st of SNAP.sites){ SITEVALS.set(st.ph,new Set());
  for(const e of st.entries){ for(const l of e.ldys) if(l.imm!==null&&l.imm!==undefined) SITEVALS.get(st.ph).add(l.imm);
    for(const row of e.guards.concat(e.arms)){
      if(!BRMAP.has(row.ph)) BRMAP.set(row.ph,{ph:row.ph,mn:row.mn,target:row.target,site:st.ph,
        routine:st.routine,recipes:[],srcKinds:new Set(),srcPhs:new Set()});
      const it=BRMAP.get(row.ph); it.recipes.push(row.recipe);
      const sk=row.srcKind||(row.src?row.src.kind:null);
      const sp=(row.srcPh!==undefined)?row.srcPh:(row.src?row.src.ph:null);
      it.srcKinds.add(sk); if(sp!==undefined&&sp!==null) it.srcPhs.add(sp); } } }
const RECOMP=[...BRMAP.keys()].filter((k)=>BRMAP.get(k).recipes.some((r)=>r.ok)).sort((a,b)=>a-b);
const UNSUP=[...BRMAP.keys()].filter((k)=>!BRMAP.get(k).recipes.some((r)=>r.ok)).sort((a,b)=>a-b);
const BS=EV.filter((l)=>l.t==="B"), SS_=EV.filter((l)=>l.t==="S"), LS=EV.filter((l)=>l.t==="L"),
  WS=EV.filter((l)=>l.t==="W"), ES=EV.filter((l)=>l.t==="E"), FR=EV.filter((l)=>l.t==="F");
const FAIL=[],OBS=[],INFO=[];
const has=(id)=>FAIL.some((x)=>x.startsWith(id+":"));
/* ── C0 采集自检 ───────────────────────────────────────────────────────── */
{ let other=0; for(const l of BS) if(l.side==="other") other++;
  const unresW=WS.filter((l)=>!l.ip).length;
  if(other) FAIL.push("C0:分支落点未归类 "+other+" 条（反汇编/跨度有洞）");
  if(unresW) FAIL.push("C0:$43..$49 总线写未反解 "+unresW+" 笔");
  const cnt={E:ES.length,B:BS.length,L:LS.length,S:SS_.length,W:WS.length};
  const zero=Object.keys(cnt).filter((k)=>cnt[k]===0);
  if(zero.length) OBS.push("C0:零样本层 "+zero.join("/")+"（本带没有证人，相关判据降 OBS）");
  console.log("C0 采集自检 "+(has("C0")?"FAIL":"PASS")+" 事件 "+JSON.stringify(cnt)+
    " 帧窗 "+FR.length+" other="+other+" 未反解W="+unresW+(zero.length?" OBS零样本层="+zero.join("/"):"")); }
/* ── C1 值归属 ─────────────────────────────────────────────────────────── */
const c1={bySite:{}};
{ let n=0,nolast=0,noCall=0;
  for(const l of SS_){ n++; const rec=c1.bySite[l.site]||(c1.bySite[l.site]={n:0,match:0,noLdy:0,mismatch:0,outOfSet:0,vals:{}});
    rec.n++; const vk="0x"+l.post.toString(16); rec.vals[vk]=(rec.vals[vk]||0)+1;
    if(l.post!==l.preY) rec.mismatch++;                       /* sty 写的就是 Y：写入值必须等于那一刻的 Y */
    if(!l.ldy){ rec.noLdy++; nolast++; if(l.eSeq===null) noCall++; continue; }
    if(l.ldy.imm===l.post) rec.match++; else rec.mismatch++;
    const want=SITEVALS.get(PH(l.site));
    if(want&&!want.has(l.post)) rec.outOfSet++; }
  const mis=Object.values(c1.bySite).reduce((a,v)=>a+v.mismatch,0);
  const out=Object.values(c1.bySite).reduce((a,v)=>a+v.outOfSet,0);
  if(mis) FAIL.push("C1:写入值≠本次调用最后一条 ldy 立即数（或≠Y）共 "+mis+" 笔");
  if(out) FAIL.push("C1:写入值越出该站 ldy 值域 "+out+" 笔");
  if(!n) OBS.push("C1:本带没有 sty 执行样本");
  if(nolast) INFO.push("C1 无 ldy 现场的 sty "+nolast+" 笔（其中无入口事件 "+noCall+" 笔）＝单列，不作证人");
  console.log("C1 值归属 "+(has("C1")?"FAIL":(n?"PASS":"OBS"))+" sty="+n+
    " 逐站="+JSON.stringify(c1.bySite)+" 无ldy现场="+nolast+" 其中无入口="+noCall); }
/* ── C2 flags→走向 ────────────────────────────────────────────────────── */
{ let n=0,mis=0,inv=0; const miss=[];
  for(const l of BS){ const want=takenOf(l.mn,{N:l.n,Z:l.z,C:l.c,V:l.v,bad:false});
    if(want===null){ inv++; continue; }
    n++; if(want!==(l.taken===1)) mis++, miss.push(l.br+"@"+l.f+" 现场N"+l.n+"Z"+l.z+"C"+l.c+" 实测"+l.side); }
  if(inv) FAIL.push("C2:"+inv+" 条不是可判定相对分支");
  if(mis) FAIL.push("C2:实测走向与现场旗标矛盾 "+mis+" 条 "+JSON.stringify(miss.slice(0,5)));
  if(!n) OBS.push("C2:本带没有分支样本");
  console.log("C2 flags→走向 "+(has("C2")?"FAIL":(n?"PASS":"OBS"))+" 分支="+n+" 矛盾="+mis); }
/* ── C3 配方复算 ───────────────────────────────────────────────────────── */
const c3={byBr:{}};
{ let ok=0,bad=0,ambig=0,nfold=0,foldMis=0,missBr=0,unsupSeen=0;
  for(const l of BS){ const it=BRMAP.get(PH(l.br));
    if(!it){ missBr++; continue; }
    const rec=c3.byBr[l.br]||(c3.byBr[l.br]={n:0,ok:0,bad:0,ambig:0,unsup:0,fold:0,foldMis:0,why:{}});
    rec.n++; const rc=it.recipes.find((r)=>r&&r.ok);
    if(!rc){ rec.unsup++; unsupSeen++; continue; }
    if(rc.fold){ rec.fold++; nfold++; if(rc.fold.taken!==(l.taken===1)) foldMis++, rec.foldMis++; }
    const keys=(rc.keys||[]);
    const ambigKeys=keys.filter((k)=>k!=="entry_a"&&((l.nObs&&l.nObs[k])||0)>1);
    const zeroKeys=keys.filter((k)=>k!=="entry_a"&&!(l.obs&&l.obs[k]));
    const memNull=keys.filter((k)=>k!=="entry_a"&&l.obs&&l.obs[k]&&l.obs[k].mem===null&&
      rc.ops.some((o)=>o.ph!==null&&!o.entry&&("ph$"+o.ph.toString(16))===k&&
        (o.op==="a_load"||o.op==="ld_mem"||o.op==="cmp_mem")));
    if(ambigKeys.length){ rec.ambig++; ambig++;
      const wk="同调用内多笔 "+ambigKeys.join(","); rec.why[wk]=(rec.why[wk]||0)+1; continue; }
    if(zeroKeys.length||memNull.length){ rec.bad++; bad++;
      const wk=(zeroKeys[0]||memNull[0]||"?")+" 缺读数"; rec.why[wk]=(rec.why[wk]||0)+1; continue; }
    const r=evalRecipe(rc.ops,(k)=>l.obs[k]||null,(l.entryA===undefined?null:l.entryA));
    const t=takenOf(l.mn,r);
    if(r.bad||t===null){ rec.bad++; bad++; rec.why["配方缺输入"]=(rec.why["配方缺输入"]||0)+1; continue; }
    if(t!==(l.taken===1)){ rec.bad++; bad++;
      const wk="复算"+(t?"taken":"fall")+"≠实测"+l.side; rec.why[wk]=(rec.why[wk]||0)+1; }
    else { rec.ok++; ok++; } }
  const noObs=RECOMP.filter((ph)=>!c3.byBr["ph$"+ph.toString(16)]);
  if(foldMis) FAIL.push("C3:静态定死的走向与实测矛盾 "+foldMis+" 条");
  if(bad) FAIL.push("C3:配方复算与实测不一致或缺读数 "+bad+" 条 "+
    JSON.stringify(Object.entries(c3.byBr).filter(([,v])=>v.bad).map(([k,v])=>[k,v.bad,v.why])).slice(0,6));
  if(missBr) FAIL.push("C3:分支不属静态名册 "+missBr+" 条（采集名册比静态宽，先查两边）");
  if(noObs.length) OBS.push("C3:本带零样本的可复算分支 "+noObs.length+"/"+RECOMP.length+" "+
    noObs.map((x)=>"ph$"+x.toString(16)).join(" "));
  console.log("C3 配方复算 "+(has("C3")?"FAIL":"PASS")+" 名册 可复算 "+RECOMP.length+"/不支持 "+UNSUP.length+
    " 本次 一致="+ok+" 不一致或缺读数="+bad+" 同调用多笔="+ambig+" 定死条="+nfold+" 定死矛盾="+foldMis+
    " 不支持臂样本="+unsupSeen);
  console.log("C3 逐分支="+JSON.stringify(c3.byBr)); }
/* ── C4 jsr 臂 ─────────────────────────────────────────────────────────── */
{ const jsrBr=[...BRMAP.values()].filter((it)=>it.srcKinds.has("jsr"));
  let n=0,cMis=0,dMis=0,noRet=0;
  for(const l of BS){ const it=BRMAP.get(PH(l.br));
    if(!it||!it.srcKinds.has("jsr")) continue;
    n++;
    const want=[...it.srcPhs].map((x)=>"ph$"+(x+3).toString(16)).filter((k)=>l.jsrC&&l.jsrC[k]);
    if(!want.length){ noRet++; continue; }
    const jc=l.jsrC[want[want.length-1]];
    if(jc.c!==l.c) cMis++;
    if((l.c===1)!==(l.taken===1)) dMis++; }
  if(!jsrBr.length) OBS.push("C4:静态名册里没有 jsr 来源的臂");
  else if(noRet) OBS.push("C4:jsr 臂缺该 jsr 的返回址读数 "+noRet+"/"+n+" 条（同一次调用没走到那条 jsr 的返回址＝不作反证）");
  if(cMis) FAIL.push("C4:jsr 带回的进位≠分支现场进位 "+cMis+" 条（jsr 与分支之间还有别的旗标改写者）");
  if(dMis) FAIL.push("C4:jsr 臂走向≠现场进位 "+dMis+" 条");
  console.log("C4 jsr臂 "+(has("C4")?"FAIL":(n?"PASS":"OBS"))+" jsr来源臂="+jsrBr.length+
    " 本带样本="+n+" 进位矛盾="+cMis+" 走向矛盾="+dMis+" 无返回址读数="+noRet); }
/* ── C5 S↔W 恒等 ───────────────────────────────────────────────────────── */
{ const sN={},wByKey={},bad=[];
  for(const l of SS_) sN[l.site]=(sN[l.site]||0)+1;
  for(const l of WS){ if(!l.ip) continue; wByKey[l.ip]=(wByKey[l.ip]||0)+1; }
  for(const st of SNAP.sites){ const k="ph$"+st.ph.toString(16);
    if((sN[k]||0)!==(wByKey[k]||0)) bad.push(k+" S="+(sN[k]||0)+" W="+(wByKey[k]||0)); }
  const sm={},wm={};
  for(const l of SS_){ const k=l.site+":"+l.post.toString(16); sm[k]=(sm[k]||0)+1; }
  for(const l of WS){ if(!l.ip) continue; const k=l.ip+":"+l.v.toString(16); wm[k]=(wm[k]||0)+1; }
  for(const k of Object.keys(sm)) if((wm[k]||0)!==sm[k]) bad.push("值多重集失配 "+k+" S="+sm[k]+" W="+(wm[k]||0));
  for(const k of Object.keys(wm)) if(!(k in sm)&&sN[k.split(":")[0]]) bad.push("W 多出 "+k+"="+(wm[k]));
  if(bad.length) FAIL.push("C5:站点执行与总线写不恒等 "+bad.slice(0,6).join(" | "));
  const w4site={}; for(const st of SNAP.sites){ const k="ph$"+st.ph.toString(16); if(wByKey[k]) w4site[k]=wByKey[k]; }
  console.log("C5 S↔W 恒等 "+(has("C5")?"FAIL":"PASS")+" 逐站 S="+JSON.stringify(sN)+" W="+JSON.stringify(w4site)); }
console.log("INFO "+INFO.join("  "));
console.log("label="+LABEL+" FAIL="+JSON.stringify(FAIL)+" OBS="+JSON.stringify(OBS));
if(arg("--pinout")){ const sortk=(o)=>{ if(Array.isArray(o)) return o.map(sortk);
    if(o&&typeof o==="object"){ const r={}; for(const k of Object.keys(o).sort()) r[k]=sortk(o[k]); return r; } return o; };
  fs.writeFileSync(arg("--pinout"),JSON.stringify(sortk({label:LABEL,
    events:{E:ES.length,B:BS.length,L:LS.length,S:SS_.length,W:WS.length,F:FR.length},
    recomp:RECOMP.map((x)=>"ph$"+x.toString(16)),unsup:UNSUP.map((x)=>"ph$"+x.toString(16)),c1,c3,
    fail:FAIL,obs:OBS}),null,1)+"\n"); }
process.exit(FAIL.length?1:0);
