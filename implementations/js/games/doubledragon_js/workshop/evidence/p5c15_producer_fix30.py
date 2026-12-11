#!/usr/bin/env python3
"""P5c15 生产者修复 30 · add7 的两处自造错误

① G14 的无证人声明键写成了 "3@0xaf0b"，而站点键的构造是 k+"@"+hex4(pc)（hex4 不带 "0x"）
   ⇒ 声明永远命中不到，闸门以"没有区分证人"红。这类错的形状很眼熟：P5c14 的 head.idxSrc
   写成裸数 11/12（想表达零页格 $11/$12）——声明里的**地址形状字段**必须与工具自己的构造
   口径逐字符对齐，光看着像没用。修法＝声明键改成 hex4 的形态，并且给声明加一条自检
   （声明里的每个键必须是真实站点，否则红＝防止将来站点改名后声明变成悬空豁免）。
② G12 的分家样例打印的是 aOut/status，但 k2/alias11 那处分家实际不在这些列上——打印出来
   两行数字一模一样，人看了会以为"没分家"或者去查错的地方。这是"注释与实现分家"的同族
   （P5c15 fix29）。修法＝dCode 拆成字段表，样例只打印**真的不同的字段**及两边的值。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
EDITS = []
def rep(old, new, n=1): EDITS.append((old, new, n))
def apply_edits():
    global src
    for old, new, n in EDITS:
        assert src.count(old) == n, ("锚点命中 %d 次（应 %d）：%s" % (src.count(old), n, old[:70]))
    for old, new, n in EDITS: src = src.replace(old, new, n)

# ① 声明键形态对齐 hex4（不带 0x），并加"声明不许悬空"自检
rep("""const EA_NOWIT={"3@0xaf0b":"成员腿 sta $43,x：本带该腿 X≤$81，未越页（另一腿 over=1）",
                "4@0xaf5c":"成员腿 sta $43,x：同上"};""",
    """const EA_NOWIT={"3@af0b":"成员腿 sta $43,x：本带该腿 X≤$81，未越页（同一站的另一条腿 over=1）",
                "4@af5c":"成员腿 sta $43,x：同上"};""")
rep("""    if(decl&&g.dist>0) EABAD.push(key+" 无证人声明已过时：现在区分证人 "+g.dist+" 条");""",
    """    if(decl&&g.dist>0) EABAD.push(key+" 无证人声明已过时：现在区分证人 "+g.dist+" 条");
    if(decl&&!EAROWS.some((r)=>r.key===key)) EABAD.push("无证人声明 "+key+" 是悬空豁免（站点不存在）");""")
# ② 分家样例只打印真的不同的字段
rep("""const dCode=(o)=>[o.cls,o.steps,hex(o.status),hex(o.sp),hex(o.adv&0xff),hex(o.aOut),
  hex(o.xOut),hex(o.yOut),o.merged.map((x)=>hex4(x.ea)+hex(x.dv)).join(" ")].join("|");""",
    """/* dCode 拆成字段表：样例只打印**真的不同的那几列**及两边取值。首版直接打印 aOut/status，
 * 而 k2/alias11 那处分家不在这些列上 ⇒ 样例两行数字一模一样，看着像"没分家"（fix29 同族）。*/
const D_FIELDS=[["cls",(o)=>o.cls],["steps",(o)=>String(o.steps)],["status",(o)=>hex(o.status)],
  ["sp",(o)=>hex(o.sp)],["adv",(o)=>hex(o.adv&0xff)],["aOut",(o)=>hex(o.aOut)],
  ["xOut",(o)=>hex(o.xOut)],["yOut",(o)=>hex(o.yOut)],
  ["merged",(o)=>o.merged.map((x)=>hex4(x.ea)+hex(x.dv)).join(" ")]];
const dCode=(o)=>D_FIELDS.map(([,f])=>f(o)).join("|");
const dDiff=(a,b)=>D_FIELDS.filter(([,f])=>f(a)!==f(b)).map(([n,f])=>n+" 机"+f(a)+" 模"+f(b));""")
rep("""        if(ex.length<3) ex.push(pr.tag+"{机 a="+hex(mmr.aOut)+" st="+hex(mmr.status)
          +" 模 a="+hex(mdr.aOut)+" st="+hex(mdr.status)+"}"); } }""",
    """        if(ex.length<3) ex.push(pr.tag+"{"+dDiff(mmr,mdr).join("，")+"}"); } }""")
apply_edits()
after = hashlib.sha256(src.encode()).hexdigest()
p.write_text(src)
print("arithgrid.js  before", before)
print("arithgrid.js  after ", after)
assert before != after, "空操作：sha256 未变"
