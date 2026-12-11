"""P5c15 生产者修复 19 · `new Set("a b"+"c d".split(" "))` — split 绑得比 + 紧，Set 收到的是**字符串**

现象：G0 报"用到的 29 个操作码里越出覆盖域 29 个"，而且列出来的正是那 29 个 op 本身
      ——白名单一条都没匹配上。

机理：`new Set("10 18 … bd" + " c5 c8 … f0".split(" "))`
      `.split()` 的优先级高于 `+`，所以先 split 第二段，再和第一段字符串相加 ⇒
      结果是**一个长字符串**，`new Set(字符串)` 按**字符**迭代 ⇒
      集合里是 {"1","0"," ","8","4","c",…}，任何两位 hex 串都不在里面。
      这条判据于是变成"恒假"，与 fix4 的"空结果看着正常"是同一族：
      判据永远失败也会永远失败得很安静——本次是我把 29 个 op 全列出来才发现不对。
      修法：括号包住拼接再 split。

顺带纠正一个**写在散文里的数字**：上一批口径把这张表叫"28 个操作码白名单"，
按 token 实际数是 **29** 个（10 18 29 30 38 45 4c 5d 75 84 85 90 95 9d a0 a4 a6 a8 a9
b0 b1 b5 bd c5 c8 c9 e5 e6 f0）。⇒ 判据文本里的数量改成从集合自己算，
不再手抄；下一批要改这张表时，条数会跟着变，不会出现"数字没跟着改"的假事实。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
old = '''const WHITELIST=new Set("10 18 29 30 38 45 4c 5d 75 84 85 90 95 9d a0 a4 a6 a8 a9 b0 b1 b5 bd"+
  " c5 c8 c9 e5 e6 f0".split(" "));'''
new = '''const WHITELIST=new Set(("10 18 29 30 38 45 4c 5d 75 84 85 90 95 9d a0 a4 a6 a8 a9 b0 b1 b5 bd"
  +" c5 c8 c9 e5 e6 f0").split(" "));   /* ★括号：split 绑得比 + 紧（见 fix19）*/'''
assert src.count(old) == 1
src = src.replace(old, new, 1)
src = src.replace('"，用到的 "+OPS_USED_OP.length+" 个操作码里越出 28-op 覆盖域 "'
                  '++OPS_OUTSIDE_OP.length+" 个 ["',
                  '"，用到的 "+OPS_USED_OP.length+" 个操作码里越出覆盖域（域内 "'
                  '+WHITELIST.size+" 个）"+OPS_OUTSIDE_OP.length+" 个 ["', 1)
src = src.replace('''  "，用到的 "+OPS_USED_OP.length+" 个操作码里越出 28-op 覆盖域 "+OPS_OUTSIDE_OP.length+" 个 ["''',
                  '''  "，用到的 "+OPS_USED_OP.length+" 个操作码里越出覆盖域（域内 "+WHITELIST.size+" 个）"
  +OPS_OUTSIDE_OP.length+" 个 ["''', 1)
after = hashlib.sha256(src.encode()).hexdigest(); assert before != after
p.write_text(src)
print("before=" + before[:16] + " after=" + after[:16])
