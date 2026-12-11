"""P5c15 生产者修复 34 · fix33 把同一个括号漏了第二次

fix33 的说明里写着"`[...new Set(...)` 少了 `]`"，改完却没真的补上 `]`——同一处错第二次。
这说明我的自检方式有问题：只读文本不跑机器。本件起每件补丁跑完立刻
`node --check tools/arithgrid.js`（纯语法门，0.1s），过了再跑全量。
写法也换成块体箭头，少一层嵌套就少一处能漏的括号。
"""
import pathlib, hashlib, subprocess
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
old = '''  +"；const 定值分布 "+JSON.stringify(BITSCAN.map((b)=>BITNAME[b]+"{"+[...new Set(
    STATROWS_OUT.filter((r)=>r.cls==="const"&&r.bit===BITNAME[b]).map((r)=>r.constVal))
    .join("|")+"}").join(" "))'''
new = '''  +"；const 定值分布 "+JSON.stringify(BITSCAN.map((b)=>{ const vs=new Set();
    for(const r of STATROWS_OUT) if(r.cls==="const"&&r.bit===BITNAME[b]) vs.add(r.constVal);
    return BITNAME[b]+"{"+[...vs].join("|")+"}"; }).join(" "))'''
assert src.count(old) == 1, "锚点命中 %d 次（应 1）" % src.count(old)
src = src.replace(old, new, 1)
after = hashlib.sha256(src.encode()).hexdigest()
p.write_text(src)
subprocess.run(["node", "--check", "tools/arithgrid.js"], check=True)   # ★纯语法门
print("arithgrid.js  before", before)
print("arithgrid.js  after ", after)
assert before != after, "空操作：sha256 未变"
