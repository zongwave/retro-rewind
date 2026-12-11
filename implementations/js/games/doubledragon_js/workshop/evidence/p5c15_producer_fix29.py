#!/usr/bin/env python3
"""P5c15 fix29 · clob 字段名与实现不一致：报的是"程序自己写了某格"，不是"种植互撞"

事故形状＝**注释与实现分家**（JS 不会替我核对语义）：
  clobbers() 的注释写"种植序里我打算给 C 格的值被**后面的种植**盖掉了多少格"，
  但 execMachine 传进去的是**跑完之后**的 mem ⇒ 实际报的是"程序写了某个被种过的格"。
  实测后果＝k1/k2 的每一条点都"被覆写"（体内本来就要 sta $2B），
  于是"用 clob 过滤别名污染点"这件事根本不存在：G11 的决策码种数会全空（实测 dec=0）。

修法＝把比较对象换成**跑前的种植快照 snap**（同一份 pl、同一个判据，只换比较对象），
程序自己的写面仍由 G8（律算存写表 ⟺ 机器写面）负责，两件事不再混在一个字段里。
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

rep("""/* 别名/覆写登记：种植序里"我打算给 C 格的值"被后面的种植盖掉了多少格 */""",
    """/* 种植互撞登记：种植序里"我打算给 C 格的值"被**后面的种植**盖掉了多少格。
 * ★比较对象必须是**跑前**的种植快照：拿跑完的内存比，报的是"程序自己写了这格"
 *   （k1/k2 体内本来就要 sta $2B ⇒ 每条点都算覆写），那个是 G8 的写面，不是别名。
 *   这个字段是 G11 无关性矩阵的过滤器：互撞的点上"某一格的值变了"必然连带别的格，
 *   拿它判"死值"会假报警，所以这类点从决策码种数里摘出去，另由 G15 公开。*/""")
rep("""    clob:clobbers(ctx,mem.subarray(RAM_LO,RAM_LO+RAM_N),pl),cells:c}; }""",
    """    clob:clobbers(ctx,snap,pl),cells:c}; }""")
apply_edits()
after = hashlib.sha256(src.encode()).hexdigest()
assert before != after, "空操作：改前改后同一个 sha256（fix15 教训）"
p.write_text(src)
print("fix29（clob 改比跑前种植快照）")
print("  before sha256=" + before)
print("  after  sha256=" + after)
