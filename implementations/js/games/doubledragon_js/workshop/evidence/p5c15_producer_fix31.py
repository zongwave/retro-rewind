#!/usr/bin/env python3
"""P5c15 生产者修复 31 · fix30 的自检写成了自指

fix30 加的"无证人声明不许悬空"自检写成 EAROWS.some(...)，但 EAROWS 是在循环**里面**逐条
push 的：轮到声明站点自己时它还没进表 ⇒ 恰好把该被豁免的那两条判成悬空。这就是"对不存在的
东西恒假"这一族的又一例（fix22 的 WIT["-pos"]、fix26 的已删字段），只是这次假的是我自己
刚立的守卫，而且它把唯一合法的两条声明全部否掉。修法＝改用 rec（循环开始前就填好的记账表），
并加一行注释说明为什么不能用 EAROWS。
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
rep("""    if(decl&&!EAROWS.some((r)=>r.key===key)) EABAD.push("无证人声明 "+key+" 是悬空豁免（站点不存在）");""",
    """    /* ★查表用 rec（循环前填好），不能用 EAROWS：EAROWS 是本循环逐条 push 的，
     *   轮到声明站点自己时它还没进表 ⇒ 会把唯一该豁免的两条判成悬空（fix30 就是这么错的）。*/
    if(decl&&!rec[key]) EABAD.push("无证人声明 "+key+" 是悬空豁免（机器侧没这个站）");""")
apply_edits()
after = hashlib.sha256(src.encode()).hexdigest()
p.write_text(src)
print("arithgrid.js  before", before)
print("arithgrid.js  after ", after)
assert before != after, "空操作：sha256 未变"
