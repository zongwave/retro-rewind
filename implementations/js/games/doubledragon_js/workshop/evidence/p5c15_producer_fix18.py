"""P5c15 生产者修复 18 · 白名单违例只报条数不报操作码＋白名单本身要写明"谁规定的"

fix14 把统计口径改成 op 之后，G0 报"越出 28 操作码白名单 29 个"却没说是哪 29 个，
判据失败却给不出可核对的对象，等于逼下一批人重跑一遍工具才能看——
G0 是静态判据，静态判据失败时**必须逐条列名**（静态量小到能全列）。

同时把白名单的来历写进注释：28 个 op 是已入库的 tools/arithshape.js 对本族四员
现扫得到的操作码集合（见 evidence/p5c15_shape.txt），不是本批新立的约定；
本批把它当**闭式律与受限模型的覆盖域**用：只要用到的 op 全在域内，
"模型/律覆盖了这四位的全部行为"才有意义。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
old = '''const WHITELIST=new Set("10 18 29 30 38 45 4c 5d 75 84 85 90 95 9d a0 a4 a6 a8 a9 b0 b1 b5 bd"+
  " c5 c8 c9 e5 e6 f0".split(" "));'''
new = '''/* 28 个操作码＝已入库 tools/arithshape.js 对本族四员现扫的集合（p5c15_shape.txt），
 * 不是本批新约。它是"受限模型与闭式律的覆盖域"：用到的 op 必须全在域内，
 * 否则 G2/G3..G8 的"全覆盖"不成立。 */
const WHITELIST=new Set("10 18 29 30 38 45 4c 5d 75 84 85 90 95 9d a0 a4 a6 a8 a9 b0 b1 b5 bd"+
  " c5 c8 c9 e5 e6 f0".split(" "));'''
assert src.count(old) == 1
src = src.replace(old, new, 1)
old2 = '''"四员用到的助记符越出本通道 OFF_OK 白名单 "+OPS_OUTSIDE.length+" 个 ["+OPS_OUTSIDE.join(" ")+"]"+
  "，越出 28 操作码白名单 "+OPS_OUTSIDE_OP.length+" 个；成员判定字面量 "+MEMBERS_LIT.join(","));'''
new2 = '''"四员用到的助记符越出本通道 OFF_OK 白名单 "+OPS_OUTSIDE.length+" 个 ["+OPS_OUTSIDE.join(" ")+"]"+
  "，用到的 "+OPS_USED_OP.length+" 个操作码里越出 28-op 覆盖域 "+OPS_OUTSIDE_OP.length+" 个 ["
  +OPS_OUTSIDE_OP.map((op)=>"$"+hex(op)).join(" ")+"]；成员判定字面量 "+MEMBERS_LIT.join(","));'''
assert src.count(old2) == 1
src = src.replace(old2, new2, 1)
after = hashlib.sha256(src.encode()).hexdigest(); assert before != after
p.write_text(src)
print("before=" + before[:16] + " after=" + after[:16])
