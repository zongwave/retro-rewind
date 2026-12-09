"use strict";
/* P5b27 族 C（bank6 的 log$8020 槽环 × log$8081 远向量跳板）**到达条件**分析器
 * 只读 farreach.js 的 jsonl，零规则落地：不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden/idiom。
 * [C0] 输入自检（事件计数/帧覆盖/写面归属三口径：指令基址命中、唯一候选、归属不明）
 * [C1] 环入口恒等：两副本各自直接计数＋第 0 层 caller＋当时窗映射；跨窗站点侧与入口侧守恒
 * [C2] 圈级决策四元组 (ring,X,b7_3c,b7_36) × 结果分类＋每个决策点的正反样本（缺哪一维就写负面证据）
 * [C3] 跳板恒等：入口==rts＋派发；表读/jmpi/目标例程与静态 [T9] 逐项核对；$43&$7f 值域 vs 表长
 * [C4] $43 bit7 转移矩阵＋每次派发前最后一次 $43 写手归属（按槽）
 * [C5] $36/$3c 门字段写站归属与生命周期，对照静态 [T10] 普查（带内执行/未执行）
 * [C6] 影子重放写面完备（与帧末快照逐槽比较）
 * [C7] 与 P5b26 fardisp 同帧窗交叉对拍（K/N/写面多重集）＋与已发表数对照
 * [C8] 残洞与未检验汇总
 * 用法: node tools/farreach2.js <jsonl>
 *       node tools/farreach2.js --diff base.jsonl iv.jsonl
 *       node tools/farreach2.js --xcheck farreach.jsonl fardisp.jsonl */
const fs=require("fs");
const SS=require("./selector_static.js");
const FS=require("./fardisp_static.js");
const argv=process.argv.slice(2);
const NL=String.fromCharCode(10);
const pad5=(p)=>{ if(typeof p==="number") return "ph$"+p.toString(16).padStart(5,"0");
  const m2=/^ph\$([0-9a-f]+)$/.exec(String(p)); return m2?("ph$"+m2[1].padStart(5,"0")):String(p); };
const cnt=(a,k)=>a.reduce((m,x)=>{const v=typeof k==="function"?k(x):x[k];m[v]=(m[v]||0)+1;return m;},{});
const ms=(a)=>JSON.stringify(Object.entries(a).sort());
if(argv.includes("--diff")){ diffMain(argv[argv.indexOf("--diff")+1],argv[argv.indexOf("--diff")+2]); process.exit(0); }
if(argv.includes("--forks")){ const iF=argv.indexOf("--forks"); forksMain(argv[iF+1],argv[iF+2]); process.exit(0); }
if(argv.includes("--xcheck")){ const i=argv.indexOf("--xcheck"); xcheck(argv[i+1],argv[i+2]); process.exit(0); }
const FILE=argv[0]; if(!FILE){ console.error("用法: node tools/farreach2.js <jsonl> | --diff base iv | --forks base iv | --xcheck A B"); process.exit(1); }
const L=fs.readFileSync(FILE,"utf8").trim().split(NL).map((x)=>JSON.parse(x)).sort((a,b)=>a.s-b.s);
const by=(t)=>L.filter((x)=>x.t===t);
console.log("# P5b27 族 C 到达条件 动态层分析  jsonl="+FILE+"  行数="+L.length);
const Z=by("Z"), FR=by("F"), A=by("A"), LP=by("L"), B=by("B"), R=by("R"),
      T=by("T"), S=by("S"), H=by("H"), WD=by("W"), JJ=by("J"), K=by("K"), NN=by("N"), EE=by("E");
/* ── [C0] ─────────────────────────────────────────────────────────────────── */
console.log(NL+"## [C0] 输入自检");
console.log("  事件计数="+ms(cnt(L,"t")));
const fmin=Math.min(...FR.map((x)=>x.f)), fmax=Math.max(...FR.map((x)=>x.f));
const fset=new Set(FR.map((x)=>x.f)); let gap=0; for(let f=fmin;f<=fmax;f++) if(!fset.has(f)) gap++;
console.log("  帧末快照帧域="+fmin+"-"+fmax+" 共 "+FR.length+" 条  覆盖缺口="+gap+"  重复="+(FR.length-fset.size));
{ const unres=Z.filter((x)=>x.txt==="(未反解)").length, ind=Z.filter((x)=>x.indirect).length;
  const own=Z.filter((x)=>!x.own).length, ambq=Z.filter((x)=>x.arr==="?").length;
  const ambOnly=Z.filter((x)=>x.ambOnly).length, multi=Z.filter((x)=>x.ncand>1);
  console.log("  写事件（总线级，只在带内入册）="+Z.length+"  未反解="+unres+"  间接寻址="+ind+"  写手例程未归属="+own);
  console.log("  归属口径三分：指令基址命中数组基址="+(Z.length-ambOnly-ambq)+
    "  仅靠「址只被一个数组覆盖」归属="+ambOnly+"  归属不明 arr=?="+ambq);
  console.log("  址落在两个数组重叠区的事件="+multi.length+" 按址="+ms(cnt(multi,"addr"))+
    "（重叠区＝$3c＝$36,6/$3c,0 与 $43＝$3c,7/$43,0；归属一律看指令基址，不看候选次序）");
  const perSlot={}; for(const x of Z){ const o=perSlot[x.arr]=perSlot[x.arr]||{}; o[x.slot]=(o[x.slot]||0)+1; }
  console.log("  带内按数组="+ms(cnt(Z,"arr"))+"  按数组×槽="+JSON.stringify(perSlot));
  console.log("  带外（frame<"+fmin+"）的写**本量具不入册**，故影子重放只从窗口首个快照播种，比较域＝带内。"); }
/* ── [C1] 环入口恒等 ───────────────────────────────────────────────────────── */
console.log(NL+"## [C1] 环入口恒等（两份 log$8020 副本各自直接计数；「跨窗 jsr 落进哪一份」不再靠排除法）");
{ const BNK={6:0x18000,4:0x10000};
  for(const cp of [6,4]){ const e=A.filter((x)=>x.copy===cp);
    console.log("  copy"+cp+"（bank"+cp+" ph$"+BNK[cp].toString(16)+"）入口="+e.length+
      "  窗映射 bk0="+ms(cnt(e,"bk0"))+"（预期 bk0="+(BNK[cp]/0x2000)+"）"+
      "  每帧次数分布="+ms(Object.values(cnt(e,"f")).reduce((a,v)=>{a[v]=(a[v]||0)+1;return a;},{})));
    console.log("    第 0 层 caller="+ms(cnt(e,(x)=>x.c0?x.c0.ph+"@"+(x.c0.own||"?"):"(无)")));
    console.log("    第 1 层 caller="+ms(cnt(e,(x)=>x.c1?x.c1.ph+"@"+(x.c1.own||"?"):"(无)"))); }
  console.log("  跨窗站点侧 [J]（调用当时的 bk0 决定落点＝bk0*0x2000+$20 落进哪份副本）：");
  const jk={}; for(const j of JJ){ const cp=j.bk0*0x2000===0x18000?6:(j.bk0*0x2000===0x10000?4:("窗"+j.bk0));
    const k=j.nm+" bk0="+j.bk0+"→copy"+cp; jk[k]=(jk[k]||0)+1; }
  console.log("    "+ms(jk));
  console.log("  固定窗跳板 [W]（jsr $FC83 内部）st="+ms(cnt(WD,"st"))+"  js8000 时 bk0="+ms(cnt(WD.filter((x)=>x.st==="js8000"),"bk0")));
  const w4=WD.filter((x)=>x.st==="js8000"&&x.bk0===8).length, w6=WD.filter((x)=>x.st==="js8000"&&x.bk0===12).length;
  const a6=A.filter((x)=>x.copy===6).length, a4=A.filter((x)=>x.copy===4).length;
  const j6=JJ.filter((x)=>x.bk0*0x2000===0x18000).length, j4=JJ.filter((x)=>x.bk0*0x2000===0x10000).length,
        jx=JJ.length-j6-j4;
  console.log("  守恒一 copy6="+a6+" vs 站点侧(跨窗落 copy6)="+j6+" ⇒ 差="+(a6-j6));
  console.log("  守恒二 copy4="+a4+" vs 跨窗落 copy4="+j4+" ＋ far_wrap js8000(bk0=8)="+w4+
    " ⇒ 合计="+(j4+w4)+" 差="+(a4-j4-w4));
  console.log("  守恒三 两副本入口之和="+(a6+a4)+" vs 跨窗站点落两副本="+(j6+j4)+" 加固定窗跳板落点="+(w4+w6)+
    " 落点出两副本之外的站点="+jx);
  console.log("  （W 的 bk0 是**改页之后**在 js$8000 处采的：lda #$04/jsr $ff2d 已把窗切到 bank4 ⇒ 同一句 jsr $FC83 无论由环 1 还是环 2 发出，都落进 bank4 的 ph$10000 跳板→copy4 入口，＝族 C 与族 B 的耦合点）"); }
/* ── [C2] 圈级决策 ─────────────────────────────────────────────────────────── */
console.log(NL+"## [C2] 圈级决策四元组 × 结果分类（一个 [L] 圈首到下一个 [L] 圈首之间＝一圈）");
const laps=[]; { let cur=null;
  for(const e of L){ if(e.t==="L"){ if(cur) laps.push(cur); cur={s:e.s,ring:e.ring,X:e.X,b7_3c:e.b7_3c,b7_36:e.b7_36,
      b7_43:e.b7_43,l7:e.l7,f:e.f,v316X:e.v316X,v30fX:e.v30fX,v4aX:e.v4aX,v369X:e.v369X,ev:[]}; continue; }
    if(cur) cur.ev.push(e); }
  if(cur) laps.push(cur); }
const has=(lp,t,st)=>lp.ev.some((e)=>e.t===t&&(st===undefined||e.st===st));
const btkn=(lp,nm)=>{ const b=lp.ev.find((e)=>e.t==="B"&&e.nm===nm); return b?b.tkn:null; };
for(const lp of laps){ const g=lp.ring===1?"gate1":"gate2";
  lp.skip=btkn(lp,g)===1;
  lp.leg=lp.skip?"跳过(扫描门)":(has(lp,"R","in")?"改写腿 $8061":(has(lp,"T")?"跳板 $8081":"(未进入任何腿)"));
  lp.fc83=has(lp,"W","in")?1:0;
  if(lp.skip){ lp.out="跳过(扫描门)"; }
  else if(lp.leg==="改写腿 $8061"){ lp.out="改写腿(不派发)"; }
  else if(lp.ring===2){ lp.out=lp.fc83?"环 2 只 jsr $FC83（体内没有跳板腿）":"环 2 过了扫描门却没跑 jsr $FC83"; }
  else if(has(lp,"S","jmpi")){ lp.out="派发(jmpi)"; }
  else if(btkn(lp,"t43")===1){ lp.out="跳板 rts($43 bit7=0)"; }
  else if(btkn(lp,"t7f")===1){ lp.out="跳板 rts(l7=$7f)"; }
  else { lp.out="跳板但无 jmpi 也无 rts 判据"; } }
console.log("  圈数="+laps.length+"  按环="+ms(cnt(laps,"ring"))+"  结果分类="+ms(cnt(laps,"out")));
console.log("  决策点 1（槽扫描门 $3C,X bit7）：b7_3c × 是否跳过="+JSON.stringify(laps.reduce((a,x)=>{a["b7="+x.b7_3c+"/"+(x.skip?"跳过":"进入")]=(a["b7="+x.b7_3c+"/"+(x.skip?"跳过":"进入")]||0)+1;return a;},{})));
{ const g1=laps.filter((x)=>x.ring===1), g2=laps.filter((x)=>x.ring===2);
  const cell=(a)=>({b7_1:a.filter((x)=>x.b7_3c===1).length,b7_0:a.filter((x)=>x.b7_3c===0).length,
    mixed:a.filter((x)=>x.b7_3c===1&&x.skip).length+a.filter((x)=>x.b7_3c===0&&!x.skip).length});
  console.log("    环 1（槽 0/1）"+JSON.stringify(cell(g1))+"  环 2（槽 4/5/6）"+JSON.stringify(cell(g2))+
    "  mixed≠0 即该字段单独不足以决定扫描（须查明伴随条件）"); }
{ const r1=laps.filter((x)=>!x.skip&&x.ring===1);
  console.log("  决策点 2（改写腿/跳板分流 $36,X bit7；只在进入扫描的环 1 圈内可见）：b7_36 × 腿="+
    JSON.stringify(cnt(r1,(x)=>"b7="+x.b7_36+"/"+x.leg)));
  console.log("    带内改写腿样本="+(r1.filter((x)=>x.leg==="改写腿 $8061").length)+
    "  跳板样本="+(r1.filter((x)=>x.leg==="跳板 $8081").length)+
    "  ⇒ 若改写腿样本为 0，则「$36,X bit7 决定分流」在自然运行里**缺正样本**，只能靠干预（见 --fld 0x36 --or 0x80）"); }
{ const tt=laps.filter((x)=>x.leg==="跳板 $8081");
  const trow=(x)=>{ const t=x.ev.find((e)=>e.t==="T"&&!e.st); return t?{b7:t.b7_43,l7:t.l7}:null; };
  const drift=tt.filter((x)=>{ const t=trow(x); return t&&t.b7!==x.b7_43; });
  console.log("  圈首快照的 $43 与跳板读取时刻的 $43：bit7 不一致的跳板圈="+drift.length+"/"+tt.length+
    "（同一圈内先跑 jsr $FC83→bank4 tick 链，$43,X 可能在读点之前被改写 ⇒ 决策变量只能取读点现场，不能取圈首）");
  console.log("  决策点 3（跳板内 $43,X，取读点现场）：b7 × 结果="+ms(cnt(tt,(x)=>{ const t=trow(x); return "b7="+(t?t.b7:"?")+"/"+x.out; })));
  console.log("    l7 值域（读点现场）="+(tt.length?"["+Math.min(...tt.map((x)=>{const t=trow(x);return t?t.l7:-1;}))+","+Math.max(...tt.map((x)=>{const t=trow(x);return t?t.l7:-1;}))+"]":"(无)")+
    "  l7=0 的跳板圈="+tt.filter((x)=>{const t=trow(x);return t&&t.l7===0;}).length+"  l7=$7f="+tt.filter((x)=>{const t=trow(x);return t&&t.l7===0x7f;}).length+
    "（静态判据：and #$7f 后**只**与 #$7f 比较 ⇒ l7=0 不是 rts 出口，会走表项 k=0）"); }
{ const det=(keyf,label,only)=>{ const g={};
      for(const lp of laps){ if(only&&!only(lp)) continue; const k=keyf(lp); (g[k]=g[k]||new Set()).add(lp.out); }
      const bad=Object.entries(g).filter(([,v])=>v.size>1);
      console.log("    "+label+"：分组="+Object.keys(g).length+"  同组内结果不唯一="+bad.length+
        (bad.length?NL+"      "+bad.slice(0,6).map((x)=>x[0]+" → "+[...x[1]].join(" | ")).join(NL+"      "):"")); };
    console.log("  确定性核查（同一决策输入不应出现两种结果；不唯一＝还有未建模的条件在起作用）：");
    det((x)=>"ring"+x.ring+"/X"+x.X+"/b7_3c="+x.b7_3c+"/b7_36="+x.b7_36,"按 (ring,X,b7_3c,b7_36)");
    det((x)=>"ring"+x.ring+"/b7_3c="+x.b7_3c+"/b7_36="+x.b7_36+"/b7_43="+x.b7_43,"按 (ring,b7_3c,b7_36,b7_43)");
    det((x)=>{ const t=x.ev.find((e)=>e.t==="T"&&!e.st); return "X"+x.X+"/b7="+(t?t.b7_43:"-")+"/l7="+(t?t.l7:"-"); },
      "按 (X,b7,l7)（只看进入跳板的圈，取读点现场）",(x)=>x.leg==="跳板 $8081"); }
{ const sp=laps.filter((x)=>x.fc83); console.log("  圈内 jsr $FC83 执行="+sp.length+"/"+laps.length+"（环 1 与环 2 各有一处；扫描门落空的圈不该有）"+
    "  按环="+ms(cnt(sp,"ring"))+"  结果分类="+ms(cnt(sp,"out"))); }
/* ── [C3] 跳板恒等 ─────────────────────────────────────────────────────────── */
console.log(NL+"## [C3] 跳板恒等与静态 [T9] 逐项核对");
{ const Tin=T.filter((x)=>!x.st), Trts=T.filter((x)=>x.st==="rts");
  const Sj=S.filter((x)=>x.st==="jmpi"), St=S.filter((x)=>x.st==="tbl");
  const b43=B.filter((x)=>x.nm==="t43"), b7f=B.filter((x)=>x.nm==="t7f");
  console.log("  入口="+Tin.length+"  rts="+Trts.length+"  表读="+St.length+"  jmpi="+Sj.length+
    "  目标例程入口(H)="+H.length);
  console.log("  bpl($43 bit7=0) tkn="+ms(cnt(b43,"tkn"))+"  beq(l7=$7f) tkn="+ms(cnt(b7f,"tkn")));
  const early=(b43.filter((x)=>x.tkn===1).length)+(b7f.filter((x)=>x.tkn===1).length);
  console.log("  恒等一 入口==rts？ "+(Tin.length===Trts.length?"是":"否（差 "+(Tin.length-Trts.length)+"）")+
    "  ⇒ 跳板被调用后必定经 ph$180a3 收口（派发的目标 RTS 弹回假返回址 $80a2→+1＝$80a3，与提前 rts 走同一条尾，故入口与 rts 一一对应）");
  console.log("  恒等二 入口 == jmpi+提前rts？ "+(Tin.length===Sj.length+early?"是":"否（差 "+(Tin.length-Sj.length-early)+"）")+
    "  jmpi="+Sj.length+" 提前rts="+early);
  console.log("  恒等三 表读==jmpi？ "+(St.length===Sj.length?"是":"否（差 "+(St.length-Sj.length)+"）"));
  { let bad=0; const rows=[];
    for(const x of St){ const row=FS.T9ITEMS[x.k];
      if(!row||x.tgt!==row.log||x.own!==row.routine){ bad++; if(rows.length<6)
        rows.push("f"+x.f+" k="+x.k+" 动态 "+x.tgt+"@"+(x.own||"?")+" 静态 "+(row?row.log+"@"+row.routine:"(表外)")); } }
    console.log("  表读与静态跳表逐项不符="+bad+(bad?NL+"    "+rows.join(NL+"    "):"（每一次表读都与 [T9] 表项一致）")); }
  { const l7s=St.map((x)=>x.k).filter((v)=>v!==undefined);
    console.log("  表索引 k 值域="+(l7s.length?"["+Math.min(...l7s)+","+Math.max(...l7s)+"]":"(无)")+
      "  静态表长="+FS.T9LEN+" ⇒ 越界="+(l7s.filter((k)=>k<0||k>=FS.T9LEN).length)+
      "  命中项="+ms(cnt(St,"k"))+"  未命中表项="+(FS.T9LEN-new Set(St.map((x)=>x.k)).size)+
      "（静态 96 项清单不是运行清单）"); }
  { const pair=[]; for(const j of Sj){ const h=H.find((x)=>x.s>j.s&&x.s-j.s<=3); pair.push([j.own,h?h.own:"(无 H)",j.own===(h?h.own:null)]); }
    const bad=pair.filter((x)=>!x[2]);
    console.log("  jmpi 目标与紧随其后的 [H] 归属不符="+bad.length+(bad.length?" 抽样："+bad.slice(0,4).map((x)=>x[0]+"→"+x[1]).join(" ; "):"")); }
  { const t7=Trts.filter((x)=>x.b7_43===1&&x.l7===0x7f).length, t0=Trts.filter((x)=>x.b7_43===0).length;
    console.log("  rts 现场：b7=0（bit7 检查落空）="+t0+"  b7=1 且 l7=$7f="+t7+
      "  b7=1 其它 l7（＝派发后目标 RTS 弹回）="+(Trts.length-t0-t7)); } }
/* ── [C4] $43 bit7 与写手归属 ─────────────────────────────────────────────── */
console.log(NL+"## [C4] $43 选择子：bit7 转移矩阵＋每次派发前最后一次写手归属");
{ const w=Z.filter((x)=>x.arr==="43");
  console.log("  带内 $43 写（总线级）="+w.length+"  bit7 转移="+ms(cnt(w,"tr"))+"  按槽×转移="+
    JSON.stringify(w.reduce((a,x)=>{(a["s"+x.slot]=a["s"+x.slot]||{})[x.tr]=(a["s"+x.slot][x.tr]||0)+1;return a;},{})));
  console.log("  写手站分布="+ms(cnt(w,(x)=>(x.ip||x.pc)+" "+(x.txt||"")+"["+(x.own||"无主")+"]")));
  const neg=w.filter((x)=>x.tr==="0→1"), back=w.filter((x)=>x.tr==="1→0");
  console.log("  置负（0→1）站="+ms(cnt(neg,(x)=>(x.ip||"?")+"["+(x.own||"无主")+"]"))+
    "  解除（1→0）站="+ms(cnt(back,(x)=>(x.ip||"?")+"["+(x.own||"无主")+"]")));
  { const Sj=S.filter((x)=>x.st==="jmpi"); const seen=new Set(); const attr={}, noW=[];
    for(const j of Sj){ const ad=0x43+j.X; let last=null;
      for(const e of w){ if(e.s>=j.s||e.addr!==ad) continue; last=e; }
      if(last){ const k=(last.ip||last.pc)+" "+(last.txt||"")+"["+(last.own||"无主")+"] slot"+j.X;
        attr[k]=(attr[k]||0)+1; seen.add(j.s); } else noW.push("f"+j.f+" X="+j.X); }
    console.log("  派发 jmpi 共 "+Sj.length+" 次，其前带内可见 $43 写手="+seen.size+" 次，带内无写手（初值来自带外播种）="+noW.length);
    console.log("  按「派发前最后一次写手」="+ms(attr));
    if(noW.length) console.log("    无写手样本抽样："+noW.slice(0,6).join(" ; ")); }
  { const pre=Z.filter((x)=>x.arr==="43"&&x.slot===0).slice(0,4).map((x)=>"f"+x.f+" "+x.tr+" "+x.txt+"@"+(x.own||"?"));
    console.log("  槽 0 的 $43 头四次写：" + (pre.join(" ; ")||"(无)")); } }
/* ── [C5] 门字段写站 ───────────────────────────────────────────────────────── */
console.log(NL+"## [C5] 门字段 $36/$3c 写站归属（对照静态 [T10] 全 ROM 普查）");
for(const [nm,arrname,stat] of [["$36","36",FS.T10W36],["$3c","3c",FS.T10W3C]]){
  const w=Z.filter((x)=>x.arr===arrname);
  console.log("  "+nm+" 带内写="+w.length+"  bit7 转移="+ms(cnt(w,"tr"))+"  按槽="+ms(cnt(w,"slot")));
  console.log("    写手站分布="+ms(cnt(w,(x)=>(x.ip||x.pc)+" "+(x.txt||"")+"["+(x.own||"无主")+"]")));
  { const flip={}; for(const x of w) if(x.bpre!==x.bpost)
      { const k=pad5(x.ip||x.pc)+" "+x.txt+"["+(x.own||"无主")+"] s"+x.slot+" "+x.tr; flip[k]=(flip[k]||0)+1; }
    console.log("    翻动 bit7 的写站（门字段真正开门/关门的那一下）="+(Object.keys(flip).length?ms(flip):"(无)")+
      "  ⇒ 没有翻动样本＝该门在本带只有单侧取值，缺正反对照"); }
  const done=new Set(w.map((x)=>x.ip).filter(Boolean).map(pad5));
  const statSet=stat.map((c)=>pad5(c.ph));
  const hit=statSet.filter((p)=>done.has(p)); const miss=statSet.filter((p)=>!done.has(p));
  const extra=[...done].filter((p)=>!statSet.includes(p));
  console.log("    口径：数组域＝监视地址段本身，槽＝addr−base 只是偏移；段内的同址异变量标量写（inc $3b、sta $3a、sta $3e,X 等）同样进普查，不能按「门字段」二次筛掉");
  console.log("    静态 "+statSet.length+" 站里带内执行 "+hit.length+" 站；带内出现但不在静态普查="+extra.length+
    (extra.length?" 抽样："+extra.slice(0,5).join(" "):"")+
    "（未执行≠不存在）");
  if(miss.length<=12&&miss.length) console.log("    带内未执行："+miss.join(" ")); }
{ const r1=LP.filter((x)=>x.ring===1);
  const perX={}; for(const x of r1){ (perX["X"+x.X]=perX["X"+x.X]||{b7:new Set(),v:new Set()}); perX["X"+x.X].b7.add(x.b7_3c); perX["X"+x.X].v.add(x.b7_36); }
  console.log("  环 1 圈首现场按槽：$3C,X bit7 取值集合 / $36,X bit7 取值集合="+
    JSON.stringify(Object.fromEntries(Object.entries(perX).map(([k,v])=>[k,"3c bit7∈{"+[...v.b7]+"} 36 bit7∈{"+[...v.v]+"}"]))));
  console.log("  ⇒ 某个 bit7 只取到一个值＝该决策点在本带缺正反样本（负面证据），干预才能补上另一侧。"); }
/* ── [C6] 影子重放 ─────────────────────────────────────────────────────────── */
console.log(NL+"## [C6] 影子重放＝写面完备性（带内；$3d 不在监视面，q36[7] 不参与比较）");
{ const SNAP=[["q36",0x0036,7],["q3c",0x003c,8],["q43",0x0043,7],["q4a",0x004a,9],["q30f",0x030f,7],["q316",0x0316,7]];
  const snaps=FR.slice().sort((a,b)=>a.s-b.s); if(!snaps.length){ console.log("  无快照"); }
  else{ const st={}; for(const [k,,len] of SNAP) st[k]=snaps[0][k].slice(0,len);
    const RG=SNAP.map(([k,b,len])=>({k,b,e:b+len-1}));
    let expect=1,bad=0,ncmp=0,first=null;
    for(const e of L){ if(e.s<=snaps[0].s) continue;
      if(e.t==="F"){ const Bn=snaps[expect]; if(!Bn) break;
        for(const [k,,len] of SNAP) for(let i=0;i<len;i++){ ncmp++;
          if(st[k][i]!==Bn[k][i]){ bad++; if(!first) first="f"+Bn.f+" "+k+"["+i+"] 重放="+st[k][i]+" 实测="+Bn[k][i]; } }
        expect++; continue; }
      if(e.t==="PK"||e.t==="Z"){ for(const rg of RG) if(e.addr>=rg.b&&e.addr<=rg.e) st[rg.k][e.addr-rg.b]=e.v; } }
    if(expect!==snaps.length) console.log("  ⚠ 重放只走到第 "+expect+"/"+snaps.length+" 个快照＝事件流尾部异常");
    console.log("  比较 "+ncmp+" 槽次  失配="+bad+(bad?"  首处："+first:"（带内写面对这些数组完备：每次帧末变化都有写事件支撑）")); } }
/* ── [C7] 与已发表数对照 ───────────────────────────────────────────────────── */
console.log(NL+"## [C7] 与已发表数对照（精确多重集对拍走 --xcheck 模式）");
{ const published={play1:{N:2361,K:1620,Kd:911},advL3:{N:3203,K:1955,Kd:1585}};
  const f0=FR.length?FR[0].f:0;
  const tag=f0<=4000?"play1":"advL3"; const P=published[tag];
  console.log("  带起点 f"+f0+" ⇒ 参照 "+tag+" 已发表数（窗口须一致：play1 3227-6000／advL3 18000-20000）");
  console.log("  [N] bank2 扫描环路由="+NN.length+"（已发表 "+P.N+"）  [K] 内核="+K.length+
    "（已发表 "+P.K+"）  其中 d>0="+K.filter((x)=>!x.zero).length+"（已发表 "+P.Kd+"）  d=0 早返="+K.filter((x)=>x.zero).length);
  console.log("  [K] 第 0 层 caller 分布="+ms(cnt(K,(x)=>x.c0?x.c0.ph+"@"+(x.c0.own||"?"):"(无)")));
  console.log("  [E] 族 A 入口="+EE.length+"  [H] 跳表目标入口="+H.length+"  [A] 环入口="+A.length);
  console.log("  派发目标按例程（H）="+ms(cnt(H,"own"))); }
/* ── [C8] 未检验与残洞 ─────────────────────────────────────────────────────── */
console.log(NL+"## [C8] 未检验项与负面证据");
{ const r1=laps.filter((x)=>x.ring===1), r2=laps.filter((x)=>x.ring===2);
  const slots=new Set(LP.map((x)=>x.X));
  console.log("  带内被扫到的槽 X="+[...slots].sort().join(",")+"（环 1 期望 {0,1}，环 2 期望 {4,5,6}；槽 2/3 属 bank4 main_slot_scan_a1d3）");
  console.log("  改写腿 [R]="+R.length+"  rts61="+R.filter((x)=>x.st==="rts").length+"  sta43="+R.filter((x)=>x.st==="sta").length+
    "  ⇒ "+(R.length===0?"本带**没有**改写腿样本：$36,X bit7 只观测到 0，分流门的另一侧只能由干预产生":"改写腿有样本"));
  console.log("  环 2 扫描门落空圈="+(r2.filter((x)=>x.skip).length)+"/"+r2.length+
    "  环 1 扫描门落空圈="+(r1.filter((x)=>x.skip).length)+"/"+r1.length);
  const noK=laps.filter((x)=>x.out==="派发(jmpi)").length;
  console.log("  派发圈="+noK+"  派发之后带内出现 [K] 内核调用的圈="+
    laps.filter((x)=>x.out==="派发(jmpi)"&&x.ev.some((e)=>e.t==="K")).length+
    "（低值＝派发到含运动尾 handler 的表项在本带很少命中，不是矛盾，只是没样本）"); }
console.log(NL+"（本分析器不命名 R-MOVE-2、不连接 Game::tick()、不改 Rust、不动 golden 与 idiom）");
/* ── [L3] 干预对照 ───────────────────────────────────────────────────────── */
function diffMain(baseF,ivF){
  const Aa=fs.readFileSync(baseF,"utf8").trim().split(NL).map((x)=>JSON.parse(x));
  const Bb0=fs.readFileSync(ivF,"utf8").trim().split(NL).map((x)=>JSON.parse(x));
  const IV=Bb0.filter((x)=>x.t==="IV"), Bb=Bb0.filter((x)=>x.t!=="IV");
  console.log("# 干预对照 base="+baseF+"("+Aa.length+" 行)  iv="+ivF+"("+Bb0.length+" 行，IV 行 "+IV.length+" 已整行剥除)");
  console.log("  IV 通道="+ms(cnt(IV,"chan"))+"  IV 明细="+IV.slice(0,6).map((x)=>"f"+x.f+" "+x.fld+" s"+x.slot+" "+x.pre+"→"+x.post).join(" ; "));
  const key=(x)=>{ const o={...x}; delete o.s; delete o.iv; return JSON.stringify(o); };
  let first=-1, diff=0; const n=Math.max(Aa.length,Bb.length);
  for(let i=0;i<n;i++){ const a=Aa[i]?key(Aa[i]):"(缺)", b=Bb[i]?key(Bb[i]):"(缺)";
    if(a!==b){ diff++; if(first<0){ first=i;
      console.log("  首个差异位次="+i+NL+"    base="+String(a).slice(0,320)+NL+"    iv  ="+String(b).slice(0,320)); } } }
  console.log("  剥 IV 后逐行比较：差异行="+diff+(diff===0?"  ⇒ 假手术（整带零差异，口径成立）":""));
  const ct=(a)=>a.reduce((m,x)=>{m[x.t]=(m[x.t]||0)+1;return m;},{});
  if(diff) console.log("  事件计数 base="+ms(ct(Aa))+NL+"             iv  ="+ms(ct(Bb)));
  const fa=new Map(Aa.filter((x)=>x.t==="F").map((x)=>[x.f,x])), fb=new Map(Bb.filter((x)=>x.t==="F").map((x)=>[x.f,x]));
  const KEYS=["q36","q3c","q43","q4a","q30f","q316","v3b","bk0","bk1"];
  let firstF=null;
  for(const f of [...fa.keys()].sort((a,b)=>a-b)){ const a=fa.get(f), b=fb.get(f); if(!b) continue;
    const d=KEYS.filter((k)=>JSON.stringify(a[k])!==JSON.stringify(b[k]));
    if(d.length){ firstF={f,d,a,b}; break; } }
  if(firstF){ const slots=[]; for(const k of firstF.d) if(Array.isArray(firstF.a[k]))
      for(let i=0;i<firstF.a[k].length;i++) if(firstF.a[k][i]!==firstF.b[k][i]&&i<firstF.b[k].length)
        slots.push(k+"["+i+"]:"+firstF.a[k][i]+"→"+firstF.b[k][i]);
    const scal=firstF.d.filter((k)=>!Array.isArray(firstF.a[k])).map((k)=>k+":"+firstF.a[k]+"→"+firstF.b[k]);
    console.log("  首个帧末分叉=f"+firstF.f+"  字段="+firstF.d.join(",")+NL+"    差异单元："+(slots.join(" ")||"(标量)").slice(0,600)+(scal.length?"  标量："+scal.join(" "):""));
    console.log("  单变量口径只到该次事件翻转＋本帧末分叉为止；其后计数＝合法级联，不作因果结论。"); }
  else console.log("  帧末快照无分叉"); }
/* ── [C7b] 与 P5b26 fardisp 同帧窗交叉对拍 ─────────────────────────────────── */
function xcheck(fa,fb){
  const Aa=fs.readFileSync(fa,"utf8").trim().split(NL).map((x)=>JSON.parse(x));
  const Bb=fs.readFileSync(fb,"utf8").trim().split(NL).map((x)=>JSON.parse(x));
  const BASES={"41":0x0041,"43":0x0043,"4a":0x004a,"30f":0x030f,"316":0x0316,
    "359":0x0359,"361":0x0361,"369":0x0369,"3e7":0x03e7,"36":0x0036,"3c":0x003c};
  const WSET=new Set(["P","R","U","V","W","S","X","Y","Z"]);
  const inWinOf=(arr)=>{ const fs2=arr.filter((x)=>x.t==="F").map((x)=>x.f); return [Math.min(...fs2),Math.max(...fs2)]; };
  const [a0,a1]=inWinOf(Aa), [b0,b1]=inWinOf(Bb);
  console.log("# 交叉对拍 A="+fa+"（帧域 "+a0+"-"+a1+"）  B="+fb+"（帧域 "+b0+"-"+b1+"）");
  if(a0!==b0||a1!==b1) console.log("  ⚠ 两量具帧窗不一致 ⇒ 下面所有计数都不可直接比，先对齐 --win");
  const mk=(arr,t,pred,key)=>{ const m={}; for(const x of arr) if(x.t===t&&pred(x)) { const k=key(x); m[k]=(m[k]||0)+1; } return m; };
  const cmp=(label,ma,mb)=>{ const ka=new Set([...Object.keys(ma),...Object.keys(mb)]);
    let missA=0,missB=0,bad=0; for(const k of ka){ const x=ma[k]||0,y=mb[k]||0; if(x!==y){ bad++; if(x<y) missA+=y-x; else missB+=x-y; } }
    console.log("  "+label+"：A 侧合计="+Object.values(ma).reduce((p,v)=>p+v,0)+" B 侧合计="+Object.values(mb).reduce((p,v)=>p+v,0)+
      "  逐项不符="+bad+"  A 缺="+missA+"  B 缺="+missB); return bad; };
  cmp("[K] 内核 (f,slot,d)",mk(Aa,"K",()=>true,(x)=>x.f+"/"+x.slot+"/"+x.d),mk(Bb,"K",()=>true,(x)=>x.f+"/"+x.slot+"/"+x.d));
  cmp("[N] 路由 (f,slot,$43,$0316)",mk(Aa,"N",()=>true,(x)=>x.f+"/"+x.slot+"/"+x.v43+"/"+x.v316),
    mk(Bb,"N",()=>true,(x)=>x.f+"/"+x.slot+"/"+x.v43+"/"+x.v316));
  const waddr=(x)=>x.addr!==undefined?x.addr:((BASES[x.arr]||0)+x.slot);
  const winOK=(arr)=>(x)=>x.f>=Math.min(a0,b0)&&x.f<=Math.max(a0,b1)&&x.f>=b0-1&&x.f<=b1+1;
  const WA={},WB={}; const wa=Aa.filter((x)=>x.t==="Z").filter(winOK(Bb)), wb=Bb.filter((x)=>WSET.has(x.t)).filter(winOK(Aa));
  // A 侧必须套用与 B 侧**同一条**地址过滤：本量具还监视 $36/$3c 两段，而 P5b26 量具不监视，
  // 不过滤就会把 16527 条自家独有的门字段写当成「B 侧缺失」（跨量具对拍的口径纪律第 N 次踩点）。
  const inSeg=(ad)=>(ad>=0x43&&ad<=0x52)||(ad>=0x030f&&ad<=0x031c);
  for(const x of wa){ if(!inSeg(x.addr)) continue; const k=x.f+"/"+x.addr+"/"+x.vpre+"/"+x.v; WA[k]=(WA[k]||0)+1; }
  for(const x of wb){ const ad=waddr(x); if(!(ad>=0x43&&ad<=0x52)&&!(ad>=0x030f&&ad<=0x031c)) continue;
    const k=x.f+"/"+ad+"/"+x.vpre+"/"+x.v; WB[k]=(WB[k]||0)+1; }
  console.log("  （写面交叉只取两量具**共同监视**的地址段 $43..$52 与 $030f..$031c；A 侧＝本批 Z，B 侧＝P5b26 总线写，均不折叠）");
  cmp("写面 (f,addr,pre,post)",WA,WB);
  const fA={},fB={}; const snapA=Aa.filter((x)=>x.t==="F"), snapB=Bb.filter((x)=>x.t==="F");
  const mb=new Map(snapB.map((x)=>[x.f,x])); let ne=0,nn=0;
  for(const a of snapA){ const b=mb.get(a.f); if(!b) continue; for(let i=0;i<7;i++){ nn++; if(a.q43[i]===b.q43[i]) ne++; } }
  console.log("  帧末 $43 逐槽比较：槽次="+nn+" 相等="+ne+" 不等="+(nn-ne));
  console.log("  事件数对照：A[A 环入口]="+Aa.filter((x)=>x.t==="A").length+"（B 无该钩）  A[K]="+Aa.filter((x)=>x.t==="K").length+
    " B[K]="+Bb.filter((x)=>x.t==="K").length+"  A[N]="+Aa.filter((x)=>x.t==="N").length+" B[N]="+Bb.filter((x)=>x.t==="N").length); }
/* ── [L3b] 分叉与多重集差额：剥 IV 行后整体比较，不看次序 ─────────────────────
 * --diff 是逐位比较：真干预少一条事件之后必然整体位移，「差异行」计数在真干预里
 * 没有意义（只有假手术应得 0）。本模式回答两个能证伪的问题：
 *   1) 帧末快照一共在哪些帧分叉（不只第一个）；
 *   2) 事件多重集（忽略 s/ic/lap 三个纯计时字段）双向各缺哪些类型、缺多少条。 */
function forksMain(baseF,ivF){
  const Aa=fs.readFileSync(baseF,"utf8").trim().split(NL).map((x)=>JSON.parse(x));
  const Bb0=fs.readFileSync(ivF,"utf8").trim().split(NL).map((x)=>JSON.parse(x));
  const IV=Bb0.filter((x)=>x.t==="IV"), Bb=Bb0.filter((x)=>x.t!=="IV");
  console.log("# 分叉与多重集差额 base="+baseF+"("+Aa.length+" 行)  iv="+ivF+"("+Bb0.length+" 行，IV 行 "+IV.length+" 已整行剥除)");
  console.log("  IV 明细="+IV.slice(0,6).map((x)=>"f"+x.f+" "+x.fld+" s"+x.slot+" "+x.pre+"→"+x.post+" @"+x.ip).join(" ; "));
  const drop=new Set(["s","ic","lap"]);
  const mkk=(x)=>{ const o={}; for(const k of Object.keys(x).sort()) if(!drop.has(k)) o[k]=x[k]; return x.t+"|"+JSON.stringify(o); };
  const mult=(arr)=>{ const m={}; for(const x of arr){ const k=mkk(x); m[k]=(m[k]||0)+1; } return m; };
  const ma=mult(Aa), mb=mult(Bb);
  const only=(m1,m2)=>{ const out=[]; for(const k of Object.keys(m1)){ const d=(m1[k]||0)-(m2[k]||0); if(d>0) out.push([d,k]); } return out; };
  const oa=only(ma,mb), ob=only(mb,ma);
  const sum=(a)=>a.reduce((p,x)=>p+x[0],0);
  console.log("  多重集（忽略 s/ic/lap）：base 独有="+sum(oa)+" 条  iv 独有="+sum(ob)+" 条  base 合计="+Aa.length+" iv 合计="+Bb.length);
  const byt=(a)=>ms(a.reduce((m,x)=>{const t=x[1].split("|")[0];m[t]=(m[t]||0)+x[0];return m;},{}));
  if(oa.length) console.log("    base 独有按类型="+byt(oa)+"  抽样："+oa.slice(0,4).map((x)=>"×"+x[0]+" "+x[1].slice(0,200)).join(NL+"      "));
  if(ob.length) console.log("    iv 独有按类型="+byt(ob)+"  抽样："+ob.slice(0,4).map((x)=>"×"+x[0]+" "+x[1].slice(0,200)).join(NL+"      "));
  const fa=new Map(Aa.filter((x)=>x.t==="F").map((x)=>[x.f,x])), fb=new Map(Bb.filter((x)=>x.t==="F").map((x)=>[x.f,x]));
  const KEYS=["q36","q3c","q43","q4a","q30f","q316","v3b","bk0","bk1"];
  const forks=[];
  for(const f of [...fa.keys()].sort((a,b)=>a-b)){ const a=fa.get(f), b=fb.get(f); if(!b) continue;
    const d=KEYS.filter((k)=>JSON.stringify(a[k])!==JSON.stringify(b[k])); if(d.length) forks.push({f,d,a,b}); }
  console.log("  帧末快照分叉帧数="+forks.length+"/"+fa.size+
    "  首帧="+(forks.length?"f"+forks[0].f:"(无)")+"  末帧="+(forks.length?"f"+forks[forks.length-1].f:"(无)"));
  const iFm=argv.indexOf("--fmax"); const FMAX=iFm>=0?Number(argv[iFm+1]):20;
  for(const x of forks.slice(0,FMAX)){ const cells=[];
    for(const k of x.d) if(Array.isArray(x.a[k])) for(let i=0;i<Math.min(x.a[k].length,x.b[k].length);i++)
      if(x.a[k][i]!==x.b[k][i]) cells.push(k+"["+i+"]:"+x.a[k][i]+"→"+x.b[k][i]);
    const scal=x.d.filter((k)=>!Array.isArray(x.a[k])).map((k)=>k+":"+x.a[k]+"→"+x.b[k]);
    console.log("    f"+x.f+"  字段="+x.d.join(",")+"  单元="+(cells.join(" ")||"(标量)").slice(0,300)+(scal.length?"  标量="+scal.join(" "):"")); }
  if(forks.length>FMAX) console.log("    …其余 "+(forks.length-FMAX)+" 帧略（--fmax 可调）");
  console.log("  注：$43,X 槽 0 与 $3c,X 槽 7 同一字节（0x43），q3c[7]/q43[0] 成对出现＝一格不是两格。"); }
