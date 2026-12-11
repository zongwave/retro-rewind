"""P5c15 生产者修复 16 · fix15 是**空操作**：锚点选在同一行的两侧，删了又插回原地

fix15 的 sha256 与 fix14 完全相同（61504752997a7418）——它"删掉 COL_AT 行、再插回
CLS_CODE 前面"，而 CLS_CODE 恰好在 CODE_FIELDS **之前**，于是净效果是零，
跑起来还是同一个 TDZ 报错。按 P5c14 立的登记口径：
  fix15 ＝未生效草稿（断言全过、文件字节没变），fix16 ＝其执行版。
这条值得留在清单里，因为"补丁脚本执行成功＋打印了 sha256"完全不等于"补丁改到了东西"：
判据必须是**改前改后哈希不同**，而不是脚本没抛异常。
本批起，每件 add/fix 都打印改前/改后两个哈希（add 脚本另附新增行数），不再只印一个。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
line = "const COL_AT=[]; for(const [n,o,wd] of CODE_FIELDS) for(let i=0;i<wd;i++) COL_AT.push(n);\n"
assert src.count(line) == 1, "COL_AT 行数不对"
src = src.replace(line, "", 1)
anchor = '  if(off!==CODE_W) throw new Error("CODE_FIELDS 总宽 "+off+"≠"+CODE_W); }\n'
assert src.count(anchor) == 1, "自检块锚点不对"
src = src.replace(anchor, anchor + line, 1)
after = hashlib.sha256(src.encode()).hexdigest()
assert before != after, "空操作：文件没变"
p.write_text(src)
print("before=" + before[:16] + " after=" + after[:16])
