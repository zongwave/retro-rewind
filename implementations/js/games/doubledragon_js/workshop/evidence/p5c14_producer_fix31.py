import io
# P5c14 补丁 31：修 fix30 自己写坏的一行 JS。
#   fix30 往 JS 字符串**内部**塞了一对没有转义的双引号（不判"k8 不嵌套"），
#   整份工具因此语法报错——`node --check` 在跑之前就抓住了，没有污染任何产物。
#   改成中文书名号，彻底避开转义（这一族错误在 P5c13 也出现过，凡「补丁里写补丁里的引号」
#   都要当场 --check 一次才算落盘）。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
def rep(old,new,n=1):
    global s
    c=s.count(old); assert c==n,("匹配 %d 处，应为 %d：%s"%(c,n,old[:70])); s=s.replace(old,new)
rep('''不判"k8 不嵌套"''','''不判「k8 不嵌套」''')
io.open(p,"w",encoding="utf-8").write(s)
print("fix31 ok")
