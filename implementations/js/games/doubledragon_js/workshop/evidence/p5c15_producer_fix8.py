#!/usr/bin/env python3
"""P5c15 生产者修复 8 · codeOf 把 Map 的**值**当成了 {ea,dv} 记录

现象：首跑第二个错，落在写面编码上——
    TypeError: Cannot read properties of undefined (reading 'toString')
      at hex (tools/arithgrid.js:55)  ←  codeOf (tools/arithgrid.js:413)

机理：`mp=new Map(); mp.set(s.ea,s.dv); const st=[...mp.values()]`
      —— `Map.values()` 给的是**值那一侧**（dv 数字），不是 {ea,dv} 记录，
      于是 `st[i].ea` 是 undefined。写成 `[...mp]`/`.entries()` 才对。

为什么这类错值得单独记：`merge()` 本身已经做了"按址去重、后写胜"，
这里再 map 一遍纯属二次去重；二次去重写错方向时**不会**让对拍变红
（它只是把码串变成 undefined），所以修法是把语义写回"址+值"成对，
并保留 merge 已给的插入序（址序影响码串，码串影响 G2/G11 的种数统计）。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
old = "  const st=[...mp.values()];"
new = "  const st=[...mp.entries()].map(([ea,dv])=>({ea,dv}));   /* ★values() 只有值，没有址 */"
assert src.count(old) == 1, "锚点数 != 1"
src = src.replace(old, new, 1)
p.write_text(src)
print("patched sha256=" + hashlib.sha256(src.encode()).hexdigest()[:16])
