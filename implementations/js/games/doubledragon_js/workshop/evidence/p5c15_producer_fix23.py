"""P5c15 生产者修复 23 · G9 的 vary/dead 判据形状不成立：改成三方向闭合＋多扰动

首跑 G9：varyBad=74（"律说读了、机器扰动无反应"）、deadBad=0。逐条看完，
74 条里**没有一条是律读错**，全是判据本身要求了不可能成立的事：

① **"律在这一条探针上读了这一格"≠"改这一格的值一定改变输出"**。
   最清楚的例子是 k4 的 lt 腿里的 $43,x：它确实被读（$aef0 附近的 cmp 序列要拿它判成员），
   但在"本来就不是成员"这条腿上，把它改成 0x5b / +1 / 翻转 bit7（&$7F 之后还是非成员）
   三种扰动**都不改变腿**，于是输出逐位相同。这是"读了但在这条路上被丢弃"，
   不是律虚胖。原来那条按 (探针 × 类) 逐点判 vary 的判据把这两种情况混成一类，
   于是一定假报警。
② **单一扰动 X xor $5a 不够**：
   钉负腿的探针里 $4A,x=$80，xor $5a → $da 仍是负 ⇒ 判不出"读了"；
   流指针 $29:$2A xor $5a 把整块流搬到新址，块里的值跟着一起搬 ⇒ 读到的值不变，
   也判不出"读了"。⇒ 改成每格三种扰动（xor $5a／+1／xor $80），
   "读过"= 至少一种有反应，"没读"= 三种都无反应。后者才是强判据。

改后的三条判据（谁也不给谁背书）：
  (a) 漏读方向（**逐探针逐类，硬失败**）：律在这条探针没读的格，三种扰动必须全无反应。
      这个方向是**可靠的**——没读到的格不可能影响输出，与扰动选哪几种无关。
  (b) 类级正向（**按成员并集**）：律声明读过的类，必须至少在一根探针上被
      至少一种扰动证实。落在探针级会假报警（见①），落在类级正是 READABLE 契约的原话。
  (c) 三方对表：**手写契约 READABLE ⟺ 律自己的读集 ⟺ 机器证实的读集**，
      三个集合必须一模一样。虚胖的类会停在"律读了、机器没证实"，
      漏读的类会撞 (a)。单向比"律 vs 机器"或"契约 vs 机器"都留一半空档。
逐探针逐类的"读了但这条路无反应"改成**公开登记**（inert 列表＋每条探针计数），
不再当失败——它是"这条腿把那个值丢弃了"的正面证据，下一批要用它说明腿的语义。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
i = src.index("const PERTSTAT=")
j = src.index("/* ── G17 status 位透传")
NEW = r"""/* 三种扰动：xor $5a／+1／xor $80。"读过"＝至少一种有反应；"没读"＝三种都无反应。
 * 单一扰动不够——钉腿的探针里扰动经常保持那位不变（详见 fix23）。*/
const PERT_DELTAS=[["xor5a",(v)=>v^0x5a],["plus1",(v)=>(v+1)&0xff],["xor80",(v)=>v^0x80]];
const PERTSTAT={runs:0,deadOk:0,deadBad:0,aliasSkip:0,unplanted:0,inert:0,
  deadBadList:[],inertList:[],perProbe:[]};
const READSEEN={}; const READLAW={};
for(const m of MEMBER_SPEC){ const seen=READSEEN[m.k]=new Set();
  const lawCls=READLAW[m.k]=new Set();
  for(const pr of PROBES[m.k]){ const base=probePoint(m.k,pr);
    const rdSet=new Set(base.law.reads);
    const addrOf=(cls)=>{ const e=base.pl.intend.get(cls); return e?e[0]:null; };
    const byAddr=new Map();
    for(const cls of CLASSES){ const a=addrOf(cls); if(a===null) continue;
      if(!byAddr.has(a)) byAddr.set(a,[]); byAddr.get(a).push(cls); }
    let pv=0,pd=0,pi=0;
    for(const cls of CLASSES){ const a=addrOf(cls);
      if(a===null||a>=RAM_N){ PERTSTAT.unplanted++; continue; }
      if((byAddr.get(a)||[]).length>1){ PERTSTAT.aliasSkip++; continue; }
      const want=rdSet.has(a);
      if(want) lawCls.add(cls);
      /* 扰动写在**基现场**上：值就是机器将要读到的值（fix12 立的口径）*/
      let effects=0;
      for(const [dname,fn] of PERT_DELTAS){
        const c2=Object.assign({},base.ctx,{sb:base.ctx.sb.slice()});
        if(cls.startsWith("st")) c2.sb[+cls.slice(2)]=fn(c2.sb[+cls.slice(2)]);
        else c2[PERT_FIELD[cls]]=fn(c2[PERT_FIELD[cls]]);
        if(probeSig(execMachine(c2))!==base.sig) effects++;
        PERTSTAT.runs++; }
      if(!want&&effects>0){ PERTSTAT.deadBad++;
        PERTSTAT.deadBadList.push("k"+m.k+"/"+pr.tag+"/"+cls+"("+effects+"/3)"); }
      else if(!want) { PERTSTAT.deadOk++; pd++; }
      else if(effects>0){ seen.add(cls); pv++; }
      else { PERTSTAT.inert++; pi++;
        PERTSTAT.inertList.push("k"+m.k+"/"+pr.tag+"/"+cls); }
      }
    PERTSTAT.perProbe.push({k:m.k,tag:pr.tag,leg:base.law.leg,cls:base.mm.cls,
      vary:pv,dead:pd,inert:pi}); } }
/* (c) 三方对表：手写契约 ⟺ 律自己的读集 ⟺ 机器证实的读集。
 * 三个都不许有差额：契约是"我以为这四位各读什么"，律是"我写出来的读集"，
 * 机器是"扰动实验看到的读集"。任何两个相同、第三个不同，都说明还有一处没对齐。*/
const READ_CONTRACT={}; const READ_CONTRACT_BAD=[];
for(const m of MEMBER_SPEC){ const want=READABLE[m.k].cells.concat(
    READABLE[m.k].st.map((y)=>"st"+y)).sort();
  const law=[...READLAW[m.k]].sort(); const seen=[...READSEEN[m.k]].sort();
  const diff=(a,b)=>a.filter((x)=>!b.includes(x));
  READ_CONTRACT[m.k]={want,law,seen,
    law_minus_want:diff(law,want),want_minus_law:diff(want,law),
    seen_minus_law:diff(seen,law),law_minus_seen:diff(law,seen)};
  const c=READ_CONTRACT[m.k];
  for(const key of ["law_minus_want","want_minus_law","seen_minus_law","law_minus_seen"])
    if(c[key].length) READ_CONTRACT_BAD.push("k"+m.k+" "+key+"["+c[key].join(",")+"]"); }
"""
p.write_text(src[:i] + NEW + src[j:])
s2 = p.read_text(); after = hashlib.sha256(s2.encode()).hexdigest(); assert before != after
print("before=" + before[:16] + " after=" + after[:16])
