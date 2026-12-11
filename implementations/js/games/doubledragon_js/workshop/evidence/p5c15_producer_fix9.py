#!/usr/bin/env python3
"""P5c15 生产者修复 9 · 层循环里把当前成员写成裸 `k`

现象：`ReferenceError: k is not defined` @ tools/arithgrid.js:574
      `for(const v of SBV){ const sb=BASE[k].sb.slice(); ... }`

机理：外层循环变量是 `m`（`for(const m of MEMBER_SPEC)`），成员号是 `m.k`；
      模块作用域里另有一个**函数参数**叫 k（`BASEOF=(k,o)`、`LEGSITE` 之类），
      但不是这里的变量。同族风险：`k` 在本文件既是成员号又是 `inp` 首列名，
      裸 `k` 一旦被别的作用域接住（比如将来加一个 `const k=m.k`）就会静默取错值，
      而 SB 层的种子是"每员各自的 BASE.sb"，取错员＝扰动打在错的基准流上，
      G7/G11 的 adv 种数判据会因此失真。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
old = "for(const v of SBV){ const sb=BASE[k].sb.slice();"
new = "for(const v of SBV){ const sb=BASE[m.k].sb.slice();"
assert src.count(old) == 1, "锚点数 != 1"
src = src.replace(old, new, 1)
p.write_text(src)
print("patched sha256=" + hashlib.sha256(src.encode()).hexdigest()[:16])
