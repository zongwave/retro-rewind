#!/usr/bin/env python3
"""P5c15 生产者修复 10 · 注释里写 `r*/p*` 把块注释提前闭合

现象：`node --check` 立刻报 SyntaxError: Invalid or unexpected token（617 行）。
机理：块注释里出现 `*/`（我想写的是"r 星 斜杠 p 星"这两类列名）＝注释在句中终止，
      后面半句中文成了代码。这类错**只会硬失败**，属便宜错；
      真正怕的是注释里出现 `/*` 之类只改变"注释从哪开始"的写法——那才会静默吞掉代码。
      纪律：注释里不写星斜杠组合，列名一律写全名。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
old = "/* 探针签名＝决策类输出。**故意不含** r*/p* 透传列（见本文件头 add2 说明第三条）。*/"
new = "/* 探针签名＝决策类输出。**故意不含** r 系/p 系透传观察列（见 add2 说明第三条）。*/"
assert src.count(old) == 1, "锚点数 != 1"
src = src.replace(old, new, 1)
p.write_text(src)
print("patched sha256=" + hashlib.sha256(src.encode()).hexdigest()[:16])
