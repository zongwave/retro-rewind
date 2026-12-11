#!/usr/bin/env python3
"""fix39：汇总行的 `判定` 把观察点减了两遍（点数口径分家）。

发现方式＝**解析自己刚写出的 golden**（与 fix37 同一做法，这次抓的是第二个量）：
  golden 有 14200 条点行，工具自计 points=14196 观察=4 ⇒ 14196+4=14200 才对得上；
  可汇总行写的是 points=14196 判定=14192 观察=4，而 14192+4=14196≠14200。
根因＝`points++` 只在**判定点**那条路径上执行（观察点在 return 前就返回了），
于是 points 本来就是"判定数"，而汇总与 head.counts 又各减了一次 obsOnly。
第八段登记的 points=14188 判定=14176 观察=12 同样差一个观察数（真值是 14200/14188/12）。

改法（口径唯一化，不是把数字抄圆）：
  ① points 定义为**全部记录数**（判定＋观察）：观察点那条返回路径也累加；
  ② 判定＝points−obsOnly 这句从此才成立，G2 文案与 head.counts 自动跟着对；
  ③ 汇总行多印一列 `点行=`＝层循环真正落盘的点行数，并把 `points===点行数` 变成硬自检：
     两条计数路径（one() 的累加 ⟺ LAYER_POINTS 的行数）必须撞上——这道检查本段之前不存在，
     所以"差一个观察数"这件事在产物里安静地活了两批。
"""
import hashlib, subprocess, sys, pathlib
TOOL = pathlib.Path("tools/arithgrid.js")
EDITS = [
 ("let points=0,obsOnly=0,whyBad=0,storeFaceBad=0;",
  "/* fix39：points＝**全部记录数**（判定＋观察），obsOnly 是其中属观察域的那部分\n"
  " * ⇒ 判定＝points−obsOnly。此前 points 只在判定点上累加（观察点在 return 前返回），\n"
  " * 而汇总行与 head.counts 又各减一次 obsOnly＝观察被减了两遍；golden 的 14200 条点行\n"
  " * ＝14196 判定＋4 观察，是产物自己揭出这句话不成立（fix37 同一发现方式）。\n"
  " * 下面那条 points===LAYER_POINTS.length 的硬自检是本段新加的，缺了它这两批都看不见。*/\n"
  "let points=0,obsOnly=0,whyBad=0,storeFaceBad=0;"),
 ("    obsOnly++; if(!OBS_ALLOWED[why]) whyBad++;\n    return {mm,md:null,law:null,cm,cd:null,why}; }",
  "    obsOnly++; points++; if(!OBS_ALLOWED[why]) whyBad++;\n"
  "    return {mm,md:null,law:null,cm,cd:null,why}; }   /* fix39：观察点也是一条记录 */"),
 ('const GTEXT=G.map((g)=>(g.ok?"PASS ":"FAIL ")+g.id+"  "+g.note).join("\\n")+"\\n"',
  '/* 两条计数路径必须撞上：one() 的逐点累加 ⟺ 层循环落盘的点行数。差一个观察数就是\n'
  ' * fix39 修的那个形状，所以这里不判"看起来合理"，直接抛。*/\n'
  'if(points!==LAYER_POINTS.length) throw new Error("计数分家：points="+points\n'
  '  +" ≠ 点行数 "+LAYER_POINTS.length+"（有一条 one() 没落成点行，或累加漏了某条返回路径）");\n'
  'const GTEXT=G.map((g)=>(g.ok?"PASS ":"FAIL ")+g.id+"  "+g.note).join("\\n")+"\\n"'),
 ('  +"points="+points+" 判定="+(points-obsOnly)+" 观察="+obsOnly+" fails="+fails.length+"\\n";',
  '  +"points="+points+" 判定="+(points-obsOnly)+" 观察="+obsOnly\n'
  '  +" 点行="+LAYER_POINTS.length+" fails="+fails.length+"\\n";'),
]
def sha(b): return hashlib.sha256(b).hexdigest()
raw = TOOL.read_bytes(); before = sha(raw); src = raw.decode("utf8")
bad = ["锚点命中 %d 次：%s" % (src.count(o), o[:64]) for o, n in EDITS if src.count(o) != 1]
if bad:
    print("PASS1 FAIL"); [print("  ", x) for x in bad]; sys.exit(1)
print("PASS1 ok：%d 处锚点全部唯一命中" % len(EDITS))
for o, n in EDITS: src = src.replace(o, n)
out = src.encode("utf8"); after = sha(out)
assert after != before, "改后哈希与改前相同＝空操作"
TOOL.write_bytes(out)
print("sha256 改前", before); print("sha256 改后", after)
g = subprocess.run(["node", "--check", "tools/arithgrid.js"], capture_output=True, text=True)
print("node --check rc=", g.returncode)
if g.returncode: print(g.stderr[:2000]); sys.exit(2)
print("语法门 PASS")
