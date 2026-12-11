"""P5c15 生产者修复 15 · COL_AT 插在 CODE_FIELDS 之前（TDZ）

我把 `const COL_AT=... CODE_FIELDS ...` 锚在 `const CLS_CODE=` 那一行前面，
而 CLS_CODE 在文件里比 CODE_FIELDS **更早** ⇒ const 的暂时性死区直接抛
"Cannot access 'CODE_FIELDS' before initialization"。
这类错只会硬失败（好事）；但它说明一件事：本工具用"模块顶层按顺序执行"的写法，
判据、编码表、统计器互相引用时**顺序就是语义**。
修法＝放到 CODE_FIELDS 自己的宽度自检之后，让"表先自证、再被消费"这个次序显式成立。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
line = "const COL_AT=[]; for(const [n,o,wd] of CODE_FIELDS) for(let i=0;i<wd;i++) COL_AT.push(n);\n"
assert src.count(line) == 1
src = src.replace(line, "", 1)
old = 'const CLS_CODE={exit:0,left:1,budget:2,crash:3,intr:4};'
assert src.count(old) == 1
src = src.replace(old, line + old, 1)
p.write_text(src)
print("patched sha256=" + hashlib.sha256(src.encode()).hexdigest()[:16])
