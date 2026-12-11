"""P5c15 生产者修复 27 · 闸门 note 还引用 fix24 改名的 PERT_DELTAS

fix24 把 PERT_DELTAS 拆成 STD_DELTAS／PTR_DELTAS 两套，闸门文本里那处
`PERT_DELTAS.length` 没跟着改 ⇒ ReferenceError（这次是硬失败，算运气好：
它写在 note 里，不改变任何判定，只让工具跑不出报告）。
连续三条（fix22 的 WIT["-pos"]、fix26 的 varyOk/varyBad、本条）都是同一件事：
**改名/删字段之后，引用点不会自己消失，而 JS 对不存在的属性只给 undefined。**
⇒ 本批收尾时在证据文档立一条纪律：删判据字段必须同时 grep 字段名，
   并让 G18 之外再有一条「判据引用完整性」自查（下一批做，登记为待办）。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
old = '× 每类 "+PERT_DELTAS.length+" 种扰动）；"'
new = '× 每类 "+STD_DELTAS.length+"/"+PTR_DELTAS.length+" 种扰动）；"'
assert src.count(old) == 1
src = src.replace(old, new, 1)
after = hashlib.sha256(src.encode()).hexdigest(); assert before != after
p.write_text(src)
print("before=" + before[:16] + " after=" + after[:16])
