#!/usr/bin/env python3
"""P5c15 生产者修复 36 · fix35 自造了一处**假绿**缺陷，连同两处小错一起改掉

fix35 的 BODY 是我一次性手写的，里面有三个问题，其中第 ③ 个是这批里最危险的一处：

① 语法：一条违例文本的两个字符串字面量之间漏了 `+`
     ...+"＝写手吃的标志其实来自入口，"
        "回溯口径或 OP_WRITES 有问题");     ← 两串之间没有 +
   ⇒ tools/arithgrid.js 从 c3895bf3→04be9e33 之后根本过不了 node --check。
   fix34 才把语法门引进来，这次它立刻抓到了——这就是那道门存在的理由。

② 死代码：const fo=[]; ops.forEach((mn,j)=>{ for(const x of fedOps([mn].slice(0,1))) void x; });
   逐条喂单元素数组给 fedOps ⇒ 每次回溯长度都是 1，永远得不到任何结论，结果丢进空数组。
   真正有用的是下一行 fedOps(ops)。留着它只会让下一个读代码的人以为"这里核过什么"。

③ ★假绿：if(pred==="local") STAT_BAD.push(null); 紧跟一行 STAT_BAD.splice(0,STAT_BAD.length);
   这两行合起来的净效果＝**把 drift、预测⟺实测失配等此前累积的全部违例静默清空**，
   而 G17 的判据正是 STAT_BAD.length===0。写的时候我就知道它是错的（注释里也写了"是错的"），
   打算"下一件再删"——但这恰恰是它最危险的地方：**工具会全绿，而且绿得毫无破绽**。
   判据表被清空 ⇒ 后面"三分类零证人"那条 push 是清空之后唯一进得来的一条，
   读出来的违例数永远只反映最后一段代码，前面 222 个判决行的判定全部作废。
   ⇒ 两行一起删。这不是"删掉一条多余的判据"，而是"删掉一条让所有判据失效的语句"。
   教训登记：占位代码不许进判据表所在的执行路径；要留占位就留在不可能影响判据的地方，
   或者干脆不留——"稍后修"的占位在工具全绿时永远不会被想起来。

改完预期：G17 仍按 fix35 的收紧口径判，222 个判决行的双向判据与 dep 零证人登记不变。
"""
import pathlib, hashlib, subprocess
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
EDITS = []
def rep(old, new, n=1): EDITS.append((old, new, n))

# ① 漏掉的 +
rep('''      +pred+"），实测 "+cls+" 依赖集 "+JSON.stringify(D)+"＝写手吃的标志其实来自入口，"
      "回溯口径或 OP_WRITES 有问题");''',
'''      +pred+"），实测 "+cls+" 依赖集 "+JSON.stringify(D)+"＝写手吃的标志其实来自入口，"
      +"回溯口径或 OP_WRITES 有问题");''')

# ② 死代码
rep('''      const fo=[]; ops.forEach((mn,j)=>{ for(const x of fedOps([mn].slice(0,1))) void x; });
      const fedL=fedOps(ops);''',
'''      const fedL=fedOps(ops);''')

# ③a 占位 push
rep('''    if(pred==="local") STAT_BAD.push(null);   /* 占位：见下方 PRED_WIT，local 不产生违例 */
''', '''''')

# ③b 清空违例表
rep('''STAT_BAD.splice(0,STAT_BAD.length);   /* ★见 fix35 说明：上一行那个占位是错的，整表重建前先清掉 */
''', '''/* fix36：此处原有 STAT_BAD.splice(0,STAT_BAD.length)（fix35 自造）已删除。
 * 它会把前面所有已累积违例清空，而 G17 的判据就是这张表为空 ⇒ 判据被自己作废。
 * STAT_BAD 从这里继续累积后面的"零证人"检查，中途不清空。*/
''')

# 两趟式：先把全部锚点校验完，全中才统一替换（add4 起定的规矩，防半成品）
for old, new, n in EDITS:
    assert src.count(old) == n, ("锚点命中 %d 次（应 %d）：%s" % (src.count(old), n, old[:70]))
for old, new, n in EDITS: src = src.replace(old, new, n)

# 替换后自检：三处禁止的形状必须在**代码**里消失（注释里提到它们是我留的勘误说明，不算）。
# 只按整行剥注释判，不看全文字符串——否则这条自检会被自己的注释绊倒（本件第一版就是这么失败的）。
def code_lines(t):
    for ln in t.splitlines():
        s = ln.strip()
        if s.startswith("/*") or s.startswith("*") or s.startswith("//"): continue
        yield s
CL = list(code_lines(src))
for banned in ['STAT_BAD.splice', 'STAT_BAD.push(null)', 'const fo=[]', 'void x']:
    assert not any(banned in s for s in CL), "禁止形状仍在代码里：" + banned
assert '"回溯口径或 OP_WRITES 有问题"' in src
# 违例表在代码里只剩两种用法：累积（push 若干处）与读取（G17 判据 + 注记各一次）
assert sum("STAT_BAD.push" in s for s in CL) >= 5, "违例累积点数量异常"
assert sum("STAT_BAD.length" in s for s in CL) == 2, "违例表读取点异常（应只有 G17 判据与注记两处）"

after = hashlib.sha256(src.encode()).hexdigest()
p.write_text(src)
subprocess.run(["node", "--check", "tools/arithgrid.js"], check=True)
print("arithgrid.js  before", before)
print("arithgrid.js  after ", after)
assert before != after, "空操作：sha256 未变"
