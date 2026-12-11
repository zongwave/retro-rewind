#!/usr/bin/env python3
"""P5c15 生产者修复 7 · arithgrid.js 首跑即 TypeError：给 const 数组赋值

现象（工具连闸门都没跑到，属"最便宜也最该被机器抓到"的一类）：
    TypeError: Assignment to constant variable.
      at ... tools/arithgrid.js:125
      MEMBERS_LIT=a.slice(0,4).map((s)=>parseInt(s,16));

机理：`const MEMBERS_LIT=[]` 之后整段是"先校验再填充"的写法——校验在块内，
填充在块尾。const 保护的是绑定不是内容，所以要么 push，要么改 let。

为什么选 push 不选 let：这个数组后面只被读（`new Set(MEMBERS_LIT)`／G4 打印），
一旦被重新赋值，`MEMBER_SET` 与它会脱钩（MEMBER_SET 在下一行按它建）；
push 让"内容变了但引用没变"成为唯一可能，也就让"校验之后还想换集合"
这种改动必须显式写出来，而不是悄悄换个数组。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
old = "  MEMBERS_LIT=a.slice(0,4).map((s)=>parseInt(s,16)); }"
new = "  for(const s of a.slice(0,4)) MEMBERS_LIT.push(parseInt(s,16)); }"
assert src.count(old) == 1, "锚点数 != 1"
src = src.replace(old, new, 1)
p.write_text(src)
print("patched sha256=" + hashlib.sha256(src.encode()).hexdigest()[:16])
