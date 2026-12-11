#!/usr/bin/env python3
"""P5c15 生产者修复 33 · fix32 的 G17 闸门有两处表达错（其中一处让工具直接跑不起来）

① SyntaxError：const 定值分布那个表达式的数组字面量没闭合（`[...new Set(...)` 少了 `]`），
   括号不配对 ⇒ node 加载阶段就抛。这是最便宜的一类错——机器当场抓到，没有静默风险；
   但它说明"写完不跑就登记"是不行的，本批从此每件改完立刻跑一遍再看输出。
② dep 明细里印了 `r.constVal`，而 constVal 只在 cls==="const" 时才有值，dep 行永远是 null
   ⇒ 这是 fix26（引用已删字段）/fix30（样例只打印没变化的列）同一族：字段与它要说明的
   那一档不匹配。dep 行真正要说的是**依赖集**，所以只留 D。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
EDITS = []
def rep(old, new, n=1): EDITS.append((old, new, n))
rep('''  +JSON.stringify(STATROWS_OUT.filter((r)=>r.cls==="dep").map((r)=>"k"+r.k+"/"+r.tag+"/"+r.bit
    +"←"+r.D.join("+")+"@"+r.constVal))
  +"；const 定值分布 "+JSON.stringify(Object.fromEntries(BITSCAN.map((b)=>[BITNAME[b],
    [...new Set(STATROWS_OUT.filter((r)=>r.cls==="const"&&r.bit===BITNAME[b]).map((r)=>r.constVal))])))''',
'''  +JSON.stringify(STATROWS_OUT.filter((r)=>r.cls==="dep").map((r)=>"k"+r.k+"/"+r.tag+"/"+r.bit
    +"←"+r.D.join("+")))   /* dep 行只印依赖集：constVal 是 const 档专属字段（fix26/fix30 同族）*/
  +"；const 定值分布 "+JSON.stringify(BITSCAN.map((b)=>BITNAME[b]+"{"+[...new Set(
    STATROWS_OUT.filter((r)=>r.cls==="const"&&r.bit===BITNAME[b]).map((r)=>r.constVal))
    .join("|")+"}").join(" "))''')
for old, new, n in EDITS:
    assert src.count(old) == n, ("锚点命中 %d 次（应 %d）：%s" % (src.count(old), n, old[:70]))
for old, new, n in EDITS: src = src.replace(old, new, n)
after = hashlib.sha256(src.encode()).hexdigest()
p.write_text(src)
print("arithgrid.js  before", before)
print("arithgrid.js  after ", after)
assert before != after, "空操作：sha256 未变"
