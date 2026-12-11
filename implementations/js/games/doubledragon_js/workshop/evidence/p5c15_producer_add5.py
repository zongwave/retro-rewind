#!/usr/bin/env python3
"""P5c15 生产者新增 5 · 闸门 G18「判据可证伪性」

G3..G8 到现在只有正例。本件把 add4 注进律路的九种**故意的错法**逐探针喂给
**同一份 lawChecks**（one() 里那份，不另抄——另抄一份就会出现"正解过、错法也过"
这种假可证伪，而它是本批唯一能证明"判据本身有效"的手段）：

  ① 范围内必须抓住：每种错法在它声明影响的每个成员上至少抓住一根探针；
     抓不住＝那条律在这批探针上根本没被量到（例如没有 s43=$06，bandIncl 写错也没人知道）。
  ② 范围外必须零串味：错法在没声明的成员上一次都不许抓住。
     抓住＝我声明的适用范围是假的，错法实际改到了别处＝单变量性质不成立。
     （这一条是**反向**判据：它不是"越多越好"，而是"多了就是错"。）
  ③ 正解（w=0）在同一批探针上必须零违例——否则 ①② 都是在比两份都错的东西。

探针现场 PCACHE 只跑一次机器，九个错法复用同一批机器事实：机器事实必须唯一，
否则"某错法没抓住"可能只是因为那次机器跑得不一样。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
ANCHOR = """"路径不出体：判定域内出口类不是 exit 的点 "+LAWBAD.notExit+
  "；机器节点越出本员节点集 "+Object.values(PATHBAD).reduce((a,b)=>a+b,0)+
  "；出口类分布 "+JSON.stringify(CLDIST));
"""
FOOT = ANCHOR + r"""
/* ── G18 判据可证伪性 ──────────────────────────────────────────────────────────
 * 正解过不是证据，"写错了会被抓住"才是。探针机器事实只跑一遍（PCACHE），九个错法共用。*/
const PCACHE={}; for(const m of MEMBER_SPEC)
  PCACHE[m.k]=PROBES[m.k].map((pr)=>({pr,base:probePoint(m.k,pr)}));
const WRONG_NOTE={absWrap:"绝对变址当成零页回绕（$041E,x／$03E7,x／$0063,x 少一个字节页）",
  zpWide:"零页变址当成不回绕（$bf,x／$43,x／$4a,x 跑到 $0100 以上）",
  noClamp:"钳零减式改成真减（A<d 时不再取 0）",
  bandIncl:"成员带上界 [3,6) 写成闭区间 [3,6]",
  bandLo:"成员带下界 3 写成 2",
  bmiFlip:"k4 的 xor bit7 取反（inc $2B 的极性接反）",
  cmpFlip:"$03E7,x 与流[1] 的大小比较取反（bcc⇄bcs）",
  noMask:"成员判定忘记 & $7F（bit7 被当成值的一部分）",
  advIdx:"k1 的 adv 取流第 0 字节（差一错；正解＝流第 1 字节）"};
/* 适用范围＝这条错法在**源码里**只可能改到哪些成员（lawRoute 读该标志的分支在哪一员体内）。
 * ② 判据检验的正是这份声明：漏登记（错法其实影响 k2）与多登记（标志其实没人读）都会红。*/
const WRONG_APPLIES={absWrap:[1,2,3,4],zpWide:[1,3,4],noClamp:[1,2],bandIncl:[3,4],
  bandLo:[3,4],bmiFlip:[4],cmpFlip:[3,4],noMask:[3,4],advIdx:[1]};
const FALSIFY={}; const FALSIFY_MISS=[]; const FALSIFY_LEAK=[]; let FALSIFY_ZERO=0;
const lawViol=(ctx,ram,m,w,mm)=>{ let v;
  try{ v=lawChecks(m,lawRoute(ctx,ram,w),mmFacts(mm)); }
  catch(e){ if(!/^IOFENCE/.test(e.message)) throw e;
    return {n:1,cols:"iofence",io:true}; }      /* 错法声称读 io＝与机器读到的 RAM 不一致 */
  const n=Object.values(v).reduce((a,b)=>a+b,0);
  return {n,cols:Object.entries(v).filter((x)=>x[1]).map((x)=>x[0]+":"+x[1]).join(" "),io:false}; };
for(const wname of Object.keys(WRONG)){ const w=WRONG[wname]; const per={};
  for(const m of MEMBER_SPEC){ let caught=0,io=0; const ex=[];
    for(const ent of PCACHE[m.k]){ const r=lawViol(ent.base.ctx,ent.base.ram,m,w,ent.base.mm);
      if(r.io) io++;
      if(r.n>0){ caught++; if(ex.length<3) ex.push(ent.pr.tag+"["+r.cols+"]"); } }
    per[m.k]={probes:PCACHE[m.k].length,caught,io,examples:ex}; }
  FALSIFY[wname]=per;
  for(const mk of WRONG_APPLIES[wname])
    if(!per[mk].caught) FALSIFY_MISS.push(wname+"@k"+mk+"(0/"+per[mk].probes+")");
  for(const mk of [1,2,3,4]) if(!WRONG_APPLIES[wname].includes(mk)&&per[mk].caught)
    FALSIFY_LEAK.push(wname+"@k"+mk+"("+per[mk].caught+"/"+per[mk].probes+")"); }
for(const m of MEMBER_SPEC) for(const ent of PCACHE[m.k])
  FALSIFY_ZERO+=lawViol(ent.base.ctx,ent.base.ram,m,0,ent.base.mm).n;
const PROBE_N=Object.keys(PROBES).reduce((a,k)=>a+PROBES[k].length,0);
gate("G18-law-falsifiability",
  FALSIFY_MISS.length===0&&FALSIFY_LEAK.length===0&&FALSIFY_ZERO===0,
  "判据可证伪性：九种故意的错法 × "+PROBE_N+" 根探针，判据与 one() 同源（lawChecks 一份，不另抄）；"
  +"抓住的探针数/该员探针数 "+Object.entries(FALSIFY).map(([n,per])=>" "+n+"{"
    +Object.entries(per).map(([k,v])=>"k"+k+":"+v.caught+"/"+v.probes+(v.io?"(io"+v.io+")":"")).join(" ")+"}").join("")
  +"；① 声明范围内一处都没抓住 "+FALSIFY_MISS.length+" "+JSON.stringify(FALSIFY_MISS)
  +"；② 声明范围外串味 "+FALSIFY_LEAK.length+" "+JSON.stringify(FALSIFY_LEAK)
  +"（串味＝错法改到了别处，适用范围声明是假的）；③ 正解违例 "+FALSIFY_ZERO
  +"。错法含义 "+JSON.stringify(WRONG_NOTE)
  +"；抓到的样例 "+JSON.stringify(Object.fromEntries(Object.entries(FALSIFY)
    .map(([n,per])=>[n,Object.entries(per).filter(([,v])=>v.examples.length)
      .map(([k,v])=>"k"+k+" "+v.examples.join(" "))]))));
"""
assert src.count(ANCHOR) == 1, "锚点命中 %d 次" % src.count(ANCHOR)
src = src.replace(ANCHOR, FOOT, 1)
after = hashlib.sha256(src.encode()).hexdigest()
assert before != after, "空操作：改前改后同一个 sha256（fix15 教训）"
p.write_text(src)
print("add5（G18 判据可证伪性闸门）")
print("  before sha256=" + before)
print("  after  sha256=" + after)
