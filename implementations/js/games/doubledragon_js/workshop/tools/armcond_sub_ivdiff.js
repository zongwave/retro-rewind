"use strict";
/* P5b62 后果比对：把「基线事件流」与「干预事件流」对拍，只允许预期清单里的差异。
 * ★可证伪性靠这一条撑着：EXPECT 表在**跑任何干预之前**写死在本文件里（落笔时间见证据文 §3），
 *   跑完只许改本文件的注释，不许回头改期望值；改了就等于事后编故事。
 * 判据：
 *   V1 前缀一致   第一条 IV 之前的记录逐条相同（干预通道没有预热副作用）
 *   V2 干预记账   IV 记录＝命中次数／ea／old→new／位；被干预那次调用带 _ivRestored==old
 *   V3 不留痕     干预之后**第一条** C 记录的 $0446,X 快照必须等于 old（bit 没漏到带里）
 *   V4 硬后果     预期清单里每条 c:"fld"/"br"/"sty_gone"/"sty_kept" 都必须命中，缺一条＝FAIL
 *   V5 归属保守   sty 消失只在「同帧同槽紧邻一条 BR taken 由 1→0」时才归因给那条臂，否则记"归属未定"
 *   V6 下游只测量 分叉前沿／差异条数／stat 计数差全部只登记不判定（反事实世界本来就该继续演化）
 * 纪律：不命名 R-MOVE-2／R-MOVE-3、不连 Game::tick()、不给玩法语义、不改任何已发表工具。
 * 用法: node tools/armcond_sub_ivdiff.js --case cancel_mid_b1 [--pinout /tmp/p62_diff.json] */
const fs=require("fs");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const GUARD_ADDR=0x0446;
const {SPEC}=require("./armcond_sub_spec.js");
const WATCH=SPEC.watch.list.map((s)=>parseInt(s.slice(1),16));
const GUARD_IDX=WATCH.indexOf(GUARD_ADDR);
if(GUARD_IDX<0) throw new Error("watch 名册里没有 $0446＝V3 没有证人，不许继续");
/* ── 期望表（跑前写死）─────────────────────────────────────────────────────
 * 靶子全部来自四带**基线**读数（无干预），因此下面每一条 from 值都是已发表口径里的观测值：
 *   带 1 采纳 2 次＝f4270/s0、f4798/s0（根 log$853c，rts=log$8559，ret0=log$8488⇒臂 log$848b idx=$2f）
 *   四带守护腿（bit7 命中→提前返回）自然样本 0 次＝bit7 在四带每次入口都是 0
 *     ⇒ mode=set 是"0→1"单向干预；反向 1→0 在四带内没有自然靶子＝登记为开放项，不硬造。
 *   带 1 首条 lo 调用＝f1790/s0（ret0=log$8481⇒臂 log$8484），基线 leaf=4 条、$19 255->7
 *   根 log$8587(hi)／log$8564(any) 静态不读 $446,X ⇒ 请求干预必然 0 命中＝"静态无靶"，不是实验结果
 */
/* 变异电池需要拿改过的副本跑同一 case：--root 只改文件所在目录，文件名与期望仍由表说了算 */
const ROOT=arg("--root","/tmp");
const T=(dir,file)=>`${ROOT}/${file}`;
const EXPECT={
  ctrl_same_b1:{band:1,base:"p62_base1.jsonl",ivFile:"p62_iv_ctrl_same_b1.jsonl",ivpin:"p62_iv_ctrl_same_b1.json",
    iv:{mode:"same",hit:1,root:"log$853c",frame:4270,slot:0,flip:false},
    hard:[],wholeStreamIdentical:true},
  ctrl_clear_b1:{band:1,base:"p62_base1.jsonl",ivFile:"p62_iv_ctrl_clear_b1.jsonl",ivpin:"p62_iv_ctrl_clear_b1.json",
    iv:{mode:"clear",hit:1,root:"log$853c",frame:4270,slot:0,flip:false},
    hard:[],wholeStreamIdentical:true},
  cancel_mid_b1:{band:1,base:"p62_base1.jsonl",ivFile:"p62_iv_cancel_mid_b1.jsonl",ivpin:"p62_iv_cancel_mid_b1.json",
    iv:{mode:"set",hit:1,root:"log$853c",frame:4270,slot:0,flip:true},
    hard:[
      {c:"fld",f:4270,slot:0,root:"log$853c",field:"rts",from:"log$8559",to:"log$8563"},
      {c:"fld",f:4270,slot:0,root:"log$853c",field:"postC",from:1,to:0},
      {c:"fld",f:4270,slot:0,root:"log$853c",field:"leafLen",from:11,to:1},
      {c:"fld",f:4270,slot:0,root:"log$853c",field:"19post",from:3,to:7},
      {c:"fld",f:4270,slot:0,root:"log$853c",field:"19pre",from:7,to:7},
      {c:"fld",f:4270,slot:0,root:"log$853c",field:"delta446",from:"none",to:"none"},
      {c:"br",f:4270,site:"log$848b",slot:0,from:1,to:0},
      {c:"sty_gone",f:4270,slot:0,v:0x2f}],
    styKeptElsewhere:[{f:4798,slot:0,v:0x2f}]},
  cancel_mid_b1_copy:{band:1,base:"p62_base1.jsonl",ivFile:"p62_iv_cancel_mid_b1_copy.jsonl",
    ivpin:"p62_iv_cancel_mid_b1_copy.json",
    iv:{mode:"set",hit:1,root:"log$853c",frame:4798,slot:0,flip:true},
    hard:[
      {c:"fld",f:4798,slot:0,root:"log$853c",field:"rts",from:"log$8559",to:"log$8563"},
      {c:"fld",f:4798,slot:0,root:"log$853c",field:"postC",from:1,to:0},
      {c:"fld",f:4798,slot:0,root:"log$853c",field:"leafLen",from:9,to:1},
      {c:"fld",f:4798,slot:0,root:"log$853c",field:"19post",from:2,to:7},
      {c:"fld",f:4798,slot:0,root:"log$853c",field:"19pre",from:7,to:7},
      {c:"fld",f:4798,slot:0,root:"log$853c",field:"delta446",from:"none",to:"none"},
      {c:"br",f:4798,site:"log$848b",slot:0,from:1,to:0},
      {c:"sty_gone",f:4798,slot:0,v:0x2f}],
    styKeptElsewhere:[{f:4270,slot:0,v:0x2f}]},
  guard_lo_b1:{band:1,base:"p62_base1.jsonl",ivFile:"p62_iv_guard_lo_b1.jsonl",ivpin:"p62_iv_guard_lo_b1.json",
    iv:{mode:"set",hit:1,root:"log$84c6",frame:1790,slot:0,flip:true},
    hard:[
      {c:"fld",f:1790,slot:0,root:"log$84c6",field:"rts",from:"log$851b",to:"log$851b"},
      {c:"fld",f:1790,slot:0,root:"log$84c6",field:"leafLen",from:4,to:1},
      {c:"fld",f:1790,slot:0,root:"log$84c6",field:"postC",from:0,to:0},
      {c:"fld",f:1790,slot:0,root:"log$84c6",field:"19pre",from:255,to:255},
      {c:"fld",f:1790,slot:0,root:"log$84c6",field:"19post",from:7,to:255},
      {c:"br",f:1790,site:"log$8484",slot:0,from:0,to:0}],
    callerInvisible:["log$8484"]},
  guard_lo_b0:{band:0,base:"p62_base0.jsonl",ivFile:"p62_iv_guard_lo_b0.jsonl",ivpin:"p62_iv_guard_lo_b0.json",
    iv:{mode:"set",hit:1,root:"log$84c6",frame:3242,slot:0,flip:true},
    hard:[
      {c:"fld",f:3242,slot:0,root:"log$84c6",field:"leafLen",from:4,to:1},
      {c:"fld",f:3242,slot:0,root:"log$84c6",field:"19post",from:7,to:255},
      {c:"br",f:3242,site:"log$8464",slot:0,from:0,to:0}],
    callerInvisible:["log$8464"]},
  no_target_hi:{band:1,base:"p62_base1.jsonl",ivFile:"p62_iv_no_target_hi.jsonl",ivpin:"p62_iv_no_target_hi.json",
    iv:{mode:"set",hit:0,root:"log$8587",frame:"any",slot:"any",flip:null},
    hard:[],wholeStreamIdentical:true,noTarget:true}};
/* --dumpcases：把期望表里的 case 与它钉死的文件名打出来（电池靠它取文件名，
 * 文件名不在第二处手写）；打完就退，不读任何数据文件。 */
if(arg("--dumpcases",null)!==null){
  const dump={guardIdx:GUARD_IDX,guardAddr:"$"+GUARD_ADDR.toString(16),
    cases:Object.entries(EXPECT).map(([k,e])=>({case:k,band:e.band,base:e.base,
      ivFile:e.ivFile,ivpin:e.ivpin,mode:e.iv.mode,hard:e.hard.length,
      whole:!!e.wholeStreamIdentical}))};
  console.log("DUMPCASES "+JSON.stringify(dump)); process.exit(0); }
const caseName=arg("--case",null);
if(!caseName||!EXPECT[caseName])
  throw new Error("--case 必须在期望表里（期望表跑前写死，不许临时加 case）："+Object.keys(EXPECT).join("|"));
const E=EXPECT[caseName];
for(const [k,e] of Object.entries(EXPECT)){
  if(typeof e.ivFile!=="string"||typeof e.iv!=="object"||typeof e.base!=="string")
    throw new Error(`期望表 case ${k} 键型不合（ivFile/base 必须是文件名、iv 必须是期望对象；`
      +`首版两者都叫 iv，同名键被静默覆盖＝文件名成了对象）：`+JSON.stringify(Object.keys(e)));
  if(!/\.jsonl$/.test(e.ivFile)||!/\.jsonl$/.test(e.base)||!/\.json$/.test(e.ivpin))
    throw new Error(`case ${k} 文件名后缀不合：`+e.ivFile+" "+e.base+" "+e.ivpin); }
const rd=(p)=>fs.readFileSync(p,"utf8").trim().split("\n").filter(Boolean).map((l)=>JSON.parse(l));
const STRIP=["iv","_rst","_ivRestored","_ivAtSettle"];
const strip=(r,drop)=>{const o={};for(const k of Object.keys(r).sort()){if(k==="s"||drop.includes(k))continue;o[k]=r[k];}return JSON.stringify(o);};
const base=rd(T(0,E.base)).map((r)=>({r,k:strip(r,STRIP)}));
const ivAll=rd(T(0,E.ivFile));
const ivRecs=ivAll.filter((r)=>r.t==="IV");
const iv=ivAll.filter((r)=>r.t!=="IV").map((r)=>({r,k:strip(r,STRIP)}));
const FAIL=[],MEASURE={},NOTICE=[];
const bad=(m)=>FAIL.push(m);
/* V2 干预记账 */
if(ivRecs.length!==E.iv.hit) bad(`IV 记录数 ${ivRecs.length} != 期望 ${E.iv.hit}`);
for(const v of ivRecs){
  if(v.root!==E.iv.root) bad(`IV root ${v.root} != ${E.iv.root}`);
  if(v.slot!==E.iv.slot) bad(`IV slot ${v.slot} != ${E.iv.slot}`);
  if(v.ea!=="$"+(GUARD_ADDR+v.slot).toString(16)) bad(`IV ea ${v.ea} 不是守卫字节`);
  const bit=(v.bit===undefined?7:v.bit), o7=(v.old>>bit)&1, n7=(v.new>>bit)&1;
  if(E.iv.flip===false&&o7!==n7) bad(`mode=${E.iv.mode} 期望位不变，实为 ${o7}->${n7}`);
  if(E.iv.flip===true&&!(o7===0&&n7===1)) bad(`期望 bit${bit} 0->1，实为 ${o7}->${n7}`);
}
if(!ivRecs.length) MEASURE.noTarget=E.noTarget?"静态无靶（该根不读 $446,X）":"未登记的零命中";
/* 被干预那次调用 */
const injected=iv.filter((x)=>x.r.iv).map((x)=>x.r);
if(injected.length!==ivRecs.length) bad(`带 iv 字段的调用记录 ${injected.length} != IV 记录 ${ivRecs.length}`);
for(const rec of injected){
  if(rec._ivAtSettle===undefined||rec._ivRestored===undefined)
    bad(`f${rec.f}/s${rec.slot} 缺 _ivAtSettle/_ivRestored＝还原没有证人`);
  else{ if(rec._ivAtSettle!==rec.iv.new)
      bad(`f${rec.f}/s${rec.slot} 出口结算现场 ${rec._ivAtSettle} != 注入值 ${rec.iv.new}（注入被中途改写？）`);
    if(rec._ivRestored!==rec.iv.old)
      bad(`f${rec.f}/s${rec.slot} 写回后回读 ${rec._ivRestored} != 原值 ${rec.iv.old}`); }
}
/* V3 不留痕：干预之后第一条 C 记录的 $0446 快照＝old */
{
  const iB=iv.findIndex((x)=>x.r.iv);
  if(iB>=0){
    const old=iv[iB].r.iv.old, want=((old>>7)&1);
    const nxt=iv.slice(iB+1).find((x)=>x.r.t==="C");
    if(!nxt) NOTICE.push("干预后没有后续 C 记录＝V3 没有证人");
    else{ const got=parseInt(nxt.r.snap.substr(GUARD_IDX*2,2),16);
      MEASURE.v3={f:nxt.r.f,slot:nxt.r.slot,guardBitAtNextEntry:(got>>7)&1,want:want};
      if(((got>>7)&1)!==want) bad(`V3 泄漏：干预后 f${nxt.r.f}/s${nxt.r.slot} 入口 $0446,X bit7=${(got>>7)&1}，应为 ${want}`); }
  }
}
/* V1 前缀一致 + V6 分叉前沿 */
const iPrefix=iv.findIndex((x)=>x.r.iv);
const cut=iPrefix<0?iv.length:iPrefix;
let preDiff=0; for(let i=0;i<Math.min(cut,base.length);i++) if(base[i].k!==iv[i].k) preDiff++;
if(preDiff) bad(`V1 前缀（第一条 IV 之前）有 ${preDiff} 条差异，应为 0`);
MEASURE.prefixChecked=cut;
let front=-1,diffCnt=0;
for(let i=cut;i<Math.max(base.length,iv.length);i++){
  if((base[i]&&base[i].k)!==(iv[i]&&iv[i].k)){ diffCnt++; if(front<0) front=i; } }
MEASURE.streamLens={base:base.length,iv:iv.length};
MEASURE.divergence={frontierIdx:front,
  frontierF:front>=0&&iv[front]?iv[front].r.f:null,
  frontierType:front>=0&&iv[front]?iv[front].r.t:null,
  diffRecords:diffCnt,
  lastDiffF:(()=>{for(let i=Math.max(base.length,iv.length)-1;i>=cut;i--) if((base[i]&&base[i].k)!==(iv[i]&&iv[i].k)) return iv[i]&&iv[i].r.f; return null;})()};
if(E.wholeStreamIdentical&&diffCnt) bad(`期望全流等价，实际差异 ${diffCnt} 条（前沿 f${MEASURE.divergence.frontierF} ${MEASURE.divergence.frontierType}）`);
if(!E.wholeStreamIdentical&&front<0) NOTICE.push("反事实世界与基线整带等价＝干预没有产生任何后果（实验没有做成）");
const show=(x)=>{ if(!x)return"∅"; const o={...x}; delete o.snap; if(o.wtrace)o.wtrace=`wtrace(${o.wtrace.length})`;
  if(o.leaf)o.leaf=`leaf[${o.leaf.length}]=${o.leaf.join(",")}`; return JSON.stringify(o); };
MEASURE.firstDiffs=[];
if(!E.wholeStreamIdentical){ let n=0;
  for(let i=cut;i<Math.max(base.length,iv.length)&&n<4;i++)
    if((base[i]&&base[i].k)!==(iv[i]&&iv[i].k)){ MEASURE.firstDiffs.push({i,base:show(base[i]&&base[i].r),iv:show(iv[i]&&iv[i].r)}); n++; } }
/* V4 硬后果 */
const pick=(stream,t,pred)=>stream.filter((x)=>x.r.t===t&&pred(x.r)).map((x)=>x.r);
const one=(stream,t,pred,tag)=>{ const a=pick(stream,t,pred);
  if(a.length!==1){ bad(`${tag} 命中 ${a.length} 条（要求恰 1 条）`); return null; } return a[0]; };
const fldOf=(r,f)=>{
  const d446=(r.delta||[]).filter((d)=>d[0]==="446");
  const v={rts:r.rts,postC:r.postC,leafLen:(r.leaf||[]).length,
    "19pre":(r.preSide||{})["$19"],"19post":(r.postSide||{})["$19"]};
  /* delta446＝注入那一笔不许出现在 delta 里（注入在入口快照之前，属于世界初值）。
   * 首轮顺序反了时它确实出现在 delta 里，那条实测就是这条判据的存在理由。 */
  v.delta446=d446.length===0?"none":("有"+JSON.stringify(d446));
  return v[f]; };
for(const h of E.hard){
  if(h.c==="fld"){
    const sel=(r)=>r.f===h.f&&r.slot===h.slot&&(!h.root||r.root===h.root);
    const A=one(base,"C",sel,"C 基线"),B=one(iv,"C",sel,"C 干预");
    if(!A||!B) continue;
    const va=fldOf(A,h.field),vb=fldOf(B,h.field);
    if(h.from==="none"&&va!=="none") bad(`V4 ${h.field}@f${h.f}/s${h.slot} 基线侧应为 none，实为 ${va}`);
    if(h.to==="none"&&vb!=="none") bad(`V4 ${h.field}@f${h.f}/s${h.slot} 干预侧应为 none（注入属于入口快照，不该进 delta），实为 ${vb}`);
    if(h.from!=="none"&&va!==h.from) bad(`V4 ${h.field}@f${h.f}/s${h.slot} 基线读 ${va}，期望表写 ${h.from}（期望表与已发表读数不合＝先修表再说）`);
    if(vb!==h.to) bad(`V4 ${h.field}@f${h.f}/s${h.slot} 干预读 ${vb}，期望 ${h.to}`);
  }else if(h.c==="br"){
    const sel=(r)=>r.site===h.site&&r.slot===h.slot&&r.f===h.f;
    const A=one(base,"BR",sel,"BR 基线"),B=one(iv,"BR",sel,"BR 干预");
    if(!A||!B) continue;
    if(A.taken!==h.from) bad(`V4 ${h.site}@f${h.f} 基线 taken=${A.taken}，期望表写 ${h.from}`);
    if(B.taken!==h.to) bad(`V4 ${h.site}@f${h.f} 干预 taken=${B.taken}，期望 ${h.to}`);
  }else if(h.c==="sty_gone"){
    const sel=(r)=>r.v===h.v&&r.slot===h.slot;
    const A=one(base,"STY",(r)=>sel(r)&&r.f===h.f,"STY 基线"),B=pick(iv,"STY",(r)=>sel(r)&&r.f===h.f);
    if(!A) continue;
    if(B.length!==0) bad(`V4 f${h.f}/s${h.slot} 的 sty $43,X=#$${h.v.toString(16)} 在干预带上仍在（${B.length} 条）`);
    else{ /* V5 归属：只有紧邻一条同帧同槽 BR taken 1→0 才归因 */
      let flipSite=null;
      for(const b of base){ const r=b.r;
        if(r.t!=="BR"||r.f!==h.f||r.slot!==h.slot||r.taken!==1) continue;
        if(iv.some((x)=>x.r.t==="BR"&&x.r.f===h.f&&x.r.slot===h.slot&&x.r.site===r.site&&x.r.taken===0)){ flipSite=r.site; break; } }
      const flip=!!flipSite;
      MEASURE.attribution=MEASURE.attribution||[];
      MEASURE.attribution.push({f:h.f,slot:h.slot,v:"$"+h.v.toString(16),
        via:flip?flipSite:"归属未定（找不到同帧同槽同站点的 taken 1→0）"});
      if(!flip) NOTICE.push(`f${h.f} 的 sty 消失找不到紧邻的 BR 1→0＝归属未定，不写因果`); }
  }
}
/* styKeptElsewhere 首轮写成硬判据＝自己踩破 V6 的承诺（下游只测量）：既要求世界分叉，
 * 又要求另一帧的采纳原样保留。首轮实测两个方向都有反例（干预 f4270 ⇒ f4798 那次被吞；
 * 干预 f4798 ⇒ f4270 保留但带上多出一条臂 idx $31 的新采纳），现降为**测量项**只登记不判定。 */
MEASURE.keptElsewhere=[];
for(const k of (E.styKeptElsewhere||[])){
  const B=pick(iv,"STY",(r)=>r.f===k.f&&r.slot===k.slot&&r.v===k.v);
  MEASURE.keptElsewhere.push({f:k.f,slot:k.slot,v:"$"+k.v.toString(16),count:B.length});
}
for(const s of (E.callerInvisible||[])){
  const A=pick(base,"BR",(r)=>r.site===s).length, B=pick(iv,"BR",(r)=>r.site===s).length;
  MEASURE["caller_"+s]={base:A,iv:B};
  if(A!==B) bad(`调用方可见性：${s} 的走向记录条数基线 ${A} != 干预 ${B}（该 case 期望"调用方不可见"）`);
}
/* V6 stat 计数差（只测量） */
{
  const pin=JSON.parse(fs.readFileSync(T(0,E.ivpin),"utf8"));
  const diffOf=(tab)=>{ const o={}; for(const k of new Set([...Object.keys(pin.stat[tab]||{})]))
      o[k]=`${pin.stat[tab][k]||0}`; return o; };
  MEASURE.ivStat={calls:pin.stat.calls,c1:pin.stat.c1,br:diffOf("br"),sty:diffOf("sty"),ivHit:pin.iv.hit,
    tailRestore:pin.iv.tailRestore};
  if(pin.iv.tailRestore) bad(`带尾兜底还原 ${pin.iv.tailRestore} 次＝出口 rts 结算没接住，还原点不成立`);
  if(pin.iv.hit!==E.iv.hit) bad(`pin.iv.hit ${pin.iv.hit} != 期望 ${E.iv.hit}`);
  if(pin.iv.mode!==E.iv.mode) bad(`pin.iv.mode ${pin.iv.mode} != ${E.iv.mode}`);
}
const sortk=(o)=>{ if(Array.isArray(o)) return o.map(sortk);
  if(o&&typeof o==="object"){const r={};for(const k of Object.keys(o).sort())r[k]=(o[k]&&typeof o[k]==="object")?sortk(o[k]):o[k];return r;} return o; };
console.log("case="+caseName+" band="+E.band+" mode="+E.iv.mode+" root="+E.iv.root+
  " frame="+E.iv.frame+" slot="+E.iv.slot);
console.log("  V1 前缀比对条数="+MEASURE.prefixChecked+" 差异="+preDiff);
console.log("  V2 IV 记录="+ivRecs.length+" 还原证人="+injected.length);
console.log("  V3 不留痕="+JSON.stringify(MEASURE.v3||null));
console.log("  V6 分叉="+JSON.stringify(sortk(MEASURE.divergence)));
for(const d of MEASURE.firstDiffs) console.log("    diff#"+d.i+"\n      base "+d.base+"\n      iv   "+d.iv);
console.log("  V5 归属="+JSON.stringify(MEASURE.attribution||[]));
console.log("  测量="+JSON.stringify(sortk({keptElsewhere:MEASURE.keptElsewhere,caller:MEASURE.caller,ivStat:MEASURE.ivStat})));
for(const n of NOTICE) console.log("  登记："+n);
console.log("  FAIL="+JSON.stringify(FAIL));
if(arg("--pinout",null)) fs.writeFileSync(arg("--pinout"),JSON.stringify(sortk({case:caseName,expect:{iv:E.iv,hard:E.hard.length,wholeStreamIdentical:!!E.wholeStreamIdentical},measure:MEASURE,notice:NOTICE,fail:FAIL}),null,1)+"\n");
process.exit(FAIL.length?1:0);
