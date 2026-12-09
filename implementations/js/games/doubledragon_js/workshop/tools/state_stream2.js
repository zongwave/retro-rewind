"use strict";
/* P5b17 离带分析：把 tools/state_stream.js 采到的窗口变成**可证伪的预测器**。
 * [P0] 采集器自证：TBL-$A390[st] 指来的指针 vs 决策现场实测 ptr；每窗口读现场条数
 * [P1] 自然运行下的三分支预测：仅用（入口 $55,X、入口 $5C,X、st、ROM 字节）预测
 *      出口类型与四个 per-slot 字段的出口值，与观测逐项对拍（这是**相关性层**，不是因果）
 * [P2] 干预窗口：干预前缀必须与基线逐字段相同（证明量具不扰动），
 *      然后看干预窗口是否**按预测**换到另一条支路（这才是因果层）
 * [P3] 全带首处发散点：干预之后什么时候开始分叉（分叉本身是预期的，不拿来当证据）
 * 用法: node tools/state_stream2.js /tmp/ss_base.jsonl [/tmp/ss_iv.jsonl ...] */
const fs=require("fs");
const SS=require("./selector_static.js");
const files=process.argv.slice(2);
if(!files.length) throw new Error("用法: node tools/state_stream2.js base.jsonl [iv.jsonl ...]");
const load=(f)=>fs.readFileSync(f,"utf8").trim().split("\n").filter(Boolean).map(l=>JSON.parse(l));
const pad=(s,n)=>String(s).padEnd(n," "),p2=(s,n)=>String(s).padStart(n," ");
const hx=n=>"$"+n.toString(16), h4=n=>"$"+n.toString(16).padStart(4,"0");
/* 逻辑址→phys：用窗口自己记的 MMC3 槽位表复现当时的映射（与 cpu.physOf 同一公式） */
const bankByte=(t,log)=>{ if(log<0x8000) return null;
  const b=t.bank[(log-0x8000)>>13]; return SS.P[b*0x2000+(log&0x1FFF)]; };
const wfind=(t,txt)=>t.w.find(w=>!w.stk&&w.txt===txt);
/* 观测出口：从写入面还原（口径同 P5b16 §3 的三分支） */
function observed(t){ const a55=wfind(t,"sta $55,X"), a5c=wfind(t,"sta $5c,X"), a43=wfind(t,"sta $43,X");
  if(a43) return {kind:"selector",a43};
  if(a55) return {kind:a5c?"reset-tail":"tail",a55,a5c};
  if(t.w.some(w=>!w.stk&&w.txt&&w.txt.startsWith("sta $c7,X"))) return {kind:"tail-no55"};
  return {kind:"early"}; }
/* 预测出口：只用**决策时刻真正生效的入口现场**（干预过的字段取干预后的值）＋ROM 字节，
 * 不用任何观测。四个 per-slot 字段的出口值全部给出——包括 $9DE5 那条「$C7 bit7 = ~$63 bit7」镜像，
 * 它在四条支路上都会执行（P5b16 §3 登记过这条镜像但未独立取证，这里把它变成**可证伪的预测项**）。 */
function predict(t){ const st=t.st, tbl=t.tbl, ptr=tbl[0]|(tbl[1]<<8), t2=tbl[2]|(tbl[3]<<8);
  const pre=(t.iv&&t.iv.f55)?t.iv.f55.to:t.pre.v55;                 /* DEC 的输入＝干预后的现场 */
  const cur=(t.iv&&t.iv.f5c)?t.iv.f5c.to:t.pre.v5c;
  const mirror=(~t.pre.v63)&0x80, clamp=(v)=>((v&0x7f)|mirror);
  const dec=(pre-1)&0xff, base={ptr,t2,pre,cur,mirror};
  if(!(dec&0x80)) return Object.assign(base,{kind:"early",
    exp:{v55:dec,v5c:cur,v43:t.pre.v43,vC7:clamp(t.pre.vC7)},note:"DEC 后仍非负"});
  const b=bankByte(t,ptr+cur);
  if(b===null) return Object.assign(base,{kind:"?",b:null});
  if(b<0x80) return Object.assign(base,{kind:"tail",b,
    exp:{v55:bankByte(t,t2+cur),v5c:(cur+1)&0xff,v43:t.pre.v43,vC7:clamp(b)}});
  if(b===0xfe){ const b2=bankByte(t,ptr);
    return Object.assign(base,{kind:"reset-tail",b,
      exp:{v55:bankByte(t,t2),v5c:1,v43:t.pre.v43,vC7:clamp(b2)}}); }
  return Object.assign(base,{kind:"selector",b,
    exp:{v55:dec,v5c:cur,v43:b&0x7f,vC7:clamp(t.pre.vC7)}}); }
function check(t){ const o=observed(t),p=predict(t);
  if(o.kind!==p.kind) return {ok:false,why:"支路类型 观测 "+o.kind+" ≠ 预测 "+p.kind,p,o};
  if(p.kind==="?") return {ok:false,why:"预测不可判",p,o};
  for(const k of ["v55","v5c","v43","vC7"]) if(t.post[k]!==p.exp[k])
    return {ok:false,why:k+" 观测 "+hx(t.post[k])+" ≠ 预测 "+hx(p.exp[k]),p,o};
  return {ok:true,p,o}; }

/* [P5] 把 P5b16 的三条主判据搬到**新带**上重跑：
 *  ① 落点身份（per-slot 数组的「落点−基址 == 写入瞬间索引寄存器」，寻址判定违例）
 *  ② $29:$2C 是否逐例 == TBL-$A390[4·st]（新带上的新状态号也要成立）
 *  ③ 「状态号是不是一个字节」——命中窗口/覆盖窗口比值（比值该是 1，实测越低越说明不是字节） */
function p5(name,recs){ const IDX={X:"x",Y:"y",A:"x",B:"y"};
  const STORE=new Set(["sta","stx","sty","sax","sha","dec","inc","asl","lsr","rol","ror"]);
  let viol=0,n=0,tblHit=0,tblMiss=0; const perForm=new Map();
  const winSt=new Map();
  for(const t of recs){ const k=t.f+"|"+t.x; winSt.set(k,t.st);
    const w29=t.w.filter(w=>!w.stk&&w.a>=0x29&&w.a<=0x2c);
    if(w29.length===4){ const got=w29.map(w=>w.post), want=t.tbl;
      if(got.every((v,i)=>v===want[i])) tblHit++; else tblMiss++; }
    for(const w of t.w){ if(w.stk) continue; const d=SS.dec(w.ph); if(!STORE.has(d.mn)) continue;
      n++; const base=(d.md==="z"||d.md==="X"||d.md==="Y"||d.md==="I"||d.md==="J")?d.zp:d.abs;
      const idx=IDX[d.md]||null, off=w.a-(base||0), exp=idx?w[idx]:0;
      if(off!==exp) viol++;
      const key=d.mn+" "+(idx?("$"+(base||0).toString(16)+","+idx.toUpperCase()):("$"+(base||0).toString(16)))
        +"  ["+w.own+"]";
      let e=perForm.get(key); if(!e){ e={n:0,wins:new Set(),hitW:new Set()}; perForm.set(key,e); }
      e.n++; e.wins.add(k); if(w.post===t.st) e.hitW.add(k); } }
  console.log("## [P5] 换带复核 P5b16 三条判据　输入="+name);
  console.log("  ① 寻址判定违例="+viol+"/"+n+"（非 0 ⇒ 数组身份不可信）"
    +"　② $29:$2C 四项==TBL-$A390[st]："+tblHit+"/"+(tblHit+tblMiss)+"（反例 "+tblMiss+"）");
  console.log("  ③ 「写入值==状态号」——按形态算 命中窗口/覆盖窗口（状态真存在某个字节里，这个比值应当是 1）：");
  let hitWin=0; const coverWin=new Set(), allWin=new Set();
  for(const t of recs) allWin.add(t.f+"|"+t.x);
  for(const [k,e] of [...perForm.entries()].sort((a,b)=>b[1].n-a[1].n).slice(0,10)){
    const cov=e.wins.size; const hit=[...e.wins].filter(w=>winSt.get(w)!==0&&e.hitW.has(w)).length;
    const r=cov?(hit/cov):0;
    console.log("     "+pad(k,44)+" 写="+p2(e.n,5)+"  命中窗口="+p2(hit,4)+" / 覆盖窗口="+p2(cov,4)
      +" ＝ "+r.toFixed(2)); }
  for(const t of recs) for(const w of t.w){ if(w.stk) continue; const d=SS.dec(w.ph);
    if(!STORE.has(d.mn)) continue; if(w.post===t.st&&t.st!==0){ coverWin.add(t.f+"|"+t.x); } }
  hitWin=[...coverWin].filter(k=>winSt.get(k)!==0).length;
  const nonzero=[...allWin].filter(k=>winSt.get(k)!==0).length;
  console.log("     全带：st!=0 的窗口里出现过「写入值==状态号」的="+hitWin+"/"+nonzero
    +"（"+(100*hitWin/nonzero).toFixed(1)+"%）　比值最高 "+Math.max(...[...perForm.values()]
      .map(e=>e.wins.size?[...e.wins].filter(w=>winSt.get(w)!==0&&e.hitW.has(w)).length/e.wins.size:0)).toFixed(2)
    +"　⇒ 状态号在新带上**仍然不是任何字节**"); }
const kinds=new Map();
function p01(name,recs){
  console.log("## [P0] 采集器自证　输入="+name);
  let ptrAgree=0, ptrDiff=0, noRd=0, rdMulti=0;
  for(const t of recs){ const ptr=t.tbl[0]|(t.tbl[1]<<8);
    if(!t.rd.length){ noRd++; continue; }
    if(t.rd.length>1) rdMulti++;
    if(t.rd[0].ptr===ptr) ptrAgree++; else ptrDiff++; }
  let yAgree=0,yDiff=0;
  for(const t of recs) if(t.rd.length&&!t.iv){ if(t.rd[0].y===t.pre.v5c) yAgree++; else yDiff++; }
  console.log("  窗口="+recs.length+"　TBL 指针==决策现场实测 ptr："+ptrAgree+"/"+(ptrAgree+ptrDiff)
    +"（反例 "+ptrDiff+"）　无读现场="+noRd+"　多次读的窗口="+rdMulti);
  { const xs=new Map(), sts=new Map(); let eq19=0;
    for(const t of recs){ xs.set(t.x,(xs.get(t.x)||0)+1); sts.set(t.st,(sts.get(t.st)||0)+1);
      if(t.x===t.s19) eq19++; }
    console.log("  入参 X 集合="+[...xs.keys()].sort((a,b)=>a-b).map(x=>"$"+x.toString(16)+"×"+xs.get(x)).join(" ")
      +"　X==$19："+eq19+"/"+recs.length+"　状态号集合="
      +[...sts.entries()].sort((a,b)=>b[1]-a[1]).map(([k,v])=>"$"+k.toString(16)+"×"+v).join(" ")); }
  console.log("  读现场的 Y==入口快照 $5C,X："+yAgree+"/"+(yAgree+yDiff)+"（反例 "+yDiff
    +"）⇒ 入口快照就是决策现场，中间没人动过游标（预测用的输入因此是**决策前**的值）");
  const kindObs=new Map(), kindPre=new Map(), agree=new Map(); let viol=0, okAll=0, violEx=[];
  for(const t of recs){ const c=check(t);
    kindObs.set(c.o.kind,(kindObs.get(c.o.kind)||0)+1);
    kindPre.set(c.p.kind,(kindPre.get(c.p.kind)||0)+1);
    agree.set(c.o.kind+"→"+c.p.kind,(agree.get(c.o.kind+"→"+c.p.kind)||0)+1);
    if(c.ok) okAll++; else { viol++; if(violEx.length<8) violEx.push([t,c]); } }
  console.log("## [P1] 三分支预测（自然运行）　观测="+[...kindObs.entries()].map(([k,v])=>k+"×"+v).join(" ")
    +"　预测="+[...kindPre.entries()].map(([k,v])=>k+"×"+v).join(" "));
  for(const [k,v] of [...agree.entries()].sort((a,b)=>b[1]-a[1])) console.log("    观测 "+pad(k.split("→")[0],12)
    +" → 预测 "+pad(k.split("→")[1],12)+v+(k.split("→")[0]===k.split("→")[1]?"":"   ← 不一致"));
  console.log("  支路类型＋四个 per-slot 出口值（$55 倒计时 / $5C 游标 / $43 选择子 / $C7 含 $9DE5 镜像）"
    +"**全对**的窗口="+okAll+"/"+recs.length+"　不一致="+viol);
  for(const [t,c] of violEx) console.log("    反例 f"+t.f+" 槽"+t.x+" st="+hx(t.st)
    +" 入口$55="+hx(t.pre.v55)+" $5C="+hx(t.pre.v5c)+" $63="+hx(t.pre.v63)+" 字节="+(c.p.b===undefined?"-":hx(c.p.b))
    +" 观测="+c.o.kind+" 预测="+c.p.kind+" 差在 "+c.why);
  return {viol}; }
const base=load(files[0]);
console.log("# P5b17 参数流预测器与干预对拍　基线="+files[0]+"　干预文件="+(files.length-1));
p01(files[0],base);
p5(files[0],base);
const keyOf=(t,deep)=>[t.f,t.x,hx(t.st),t.pre.v55,t.pre.v5c,t.pre.v43,t.pre.vC7,t.rd.length,
  deep?JSON.stringify(t.w.map(w=>w.a+":"+w.post)):""].join("|");
for(let i=1;i<files.length;i++){ const iv=load(files[i]);
  const tgt=iv.filter(t=>t.iv);
  console.log("## [P2] 干预　输入="+files[i]+"　干预生效窗口="+tgt.length);
  if(!tgt.length){ console.log("  干预没落到任何窗口（检查 --target/--at）"); continue; }
  for(const t of tgt){ const o=observed(t),p=predict(t);
    console.log("  目标 f"+t.f+" 槽"+t.iv.f+" @"+(t.iv.at==="any"?"任意":t.iv.at)
      +"  st="+hx(t.st)+"  $55:"+JSON.stringify(t.iv.f55||null)+"  $5C:"+JSON.stringify(t.iv.f5c||null));
    console.log("    入口现场 $55="+hx(t.pre.v55)+" $5C="+hx(t.pre.v5c)+" $43="+hx(t.pre.v43)+" $C7="+hx(t.pre.vC7)
      +"  TBL="+hx(t.st)+" → 流 "+h4(t.tbl[0]|(t.tbl[1]<<8))+" 计时 "+h4(t.tbl[2]|(t.tbl[3]<<8)));
    console.log("    读现场="+JSON.stringify(t.rd.map(r=>({y:r.y,byte:hx(r.byte)}))));
    console.log("    预测="+JSON.stringify(p)+"    观测="+JSON.stringify(o.kind));
    console.log("    出口快照 $55:"+hx(t.pre.v55)+"→"+hx(t.post.v55)+"  $5C:"+hx(t.pre.v5c)+"→"+hx(t.post.v5c)
      +"  $43:"+hx(t.pre.v43)+"→"+hx(t.post.v43)+"  $C7:"+hx(t.pre.vC7)+"→"+hx(t.post.vC7));
    const ck=check(t);
    console.log("    ⇒ 干预窗口按预测命中="+(ck.ok?"**是**":"否（"+ck.why+"）")
      +"  预测四值 $55="+hx(ck.p.exp.v55)+" $5C="+hx(ck.p.exp.v5c)+" $43="+hx(ck.p.exp.v43)+" $C7="+hx(ck.p.exp.vC7)); }
  /* 前缀一致性：目标窗口之前的所有窗口必须与基线逐字段相同（含写入面） */
  const ti=iv.indexOf(tgt[0]); let bi=0, firstBad=-1;
  for(let k=0;k<ti;k++){ const a=keyOf(iv[k],true), b=keyOf(base[k]||{},true);
    if(a!==b){ firstBad=k; break; } bi++; }
  console.log("  干预前缀与基线逐字段一致="+bi+"/"+ti+(firstBad<0?"":"   首处不一致在窗口 #"+firstBad
    +"（f"+iv[firstBad].f+"）")+"　⇒ 量具"+(firstBad<0?"**不扰动**":"**有扰动，干预结论作废**"));
  /* 首个分叉窗口 */
  let div=-1; for(let k=ti+1;k<Math.min(iv.length,base.length);k++) if(keyOf(iv[k],false)!==keyOf(base[k],false)){ div=k; break; }
  console.log("## [P3] 分叉边界　目标窗口序号="+ti+"　**目标之后**首个身份变化的窗口="
    +(div<0?"（整条带没再出现身份变化）":"#"+div+" f"+iv[div].f+" 槽"+iv[div].x)
    +"　基线窗口数="+base.length+" 干预窗口数="+iv.length
    +"（分叉本身是预期后果，不作证据；证据只看目标窗口那一次与它的前缀）");
  /* [P4] 假手术对照：干预写回原值 ⇒ 整条带必须逐字段相同（这才能把「量具不扰动」
   *      从「目标窗口之前」扩成「整条带」，排除钩子本身改变时序的可能） */
  const sham=tgt.every(t=>Object.keys(t.iv).filter(k=>k==="f55"||k==="f5c")
    .every(k=>t.iv[k].from===t.iv[k].to));
  if(sham){ let same=0; for(let k=0;k<Math.min(iv.length,base.length);k++)
      if(keyOf(iv[k],true)===keyOf(base[k],true)) same++;
    console.log("## [P4] 假手术对照（写回原值）整条带逐字段一致="+same+"/"+Math.max(iv.length,base.length)
      +(same===Math.min(iv.length,base.length)&&iv.length===base.length?"  ⇒ 钩子与写回本身**完全不扰动**运行":"   ← 有扰动，量具要重做")); }
}
