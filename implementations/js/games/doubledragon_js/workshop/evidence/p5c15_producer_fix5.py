#!/usr/bin/env python3
"""P5c15 生产者补丁 5 · 补丁 4 的**没修完**：解码端 o.imm 仍按 "c" 设

补丁 4 把三处**消费端**判据从 "c" 改成 "i"，却没动**生产端** decode()：
    else if(md==="c") o.imm=PRG[a+1];      ← 立即数模式是 "i"，这行永远不执行
⇒ o.imm 恒 undefined ⇒ describe() 里 hex(o.imm) 当场 TypeError。

这一条值得留着：补丁 4 之后工具**至少崩了**，比它修之前的"静默空结果"诚实得多。
同一个错误口径（"c"＝立即数）在文件里被写了四处，只改三处就剩一处，
而唯一被抓出来的是会抛异常的那处——其余三处的错向（空判据、丢操作数、
脏引用面）是补丁 4 靠通读代码找到的，不是被闸门抓到的。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithshape.js"); src = p.read_text()
old = '  else if(md==="c") o.imm=PRG[a+1];'
new = '  else if(md==="i") o.imm=PRG[a+1];        /* 补丁 5：立即数模式字母是 i */'
assert src.count(old) == 1, "锚点问题"
src = src.replace(old, new, 1)
p.write_text(src)
print("patched sha256=" + hashlib.sha256(src.encode()).hexdigest()[:16])
