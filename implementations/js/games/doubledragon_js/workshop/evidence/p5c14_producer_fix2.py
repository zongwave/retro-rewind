import io
# P5c14 补丁 2：**修补丁 1 自己留下的残段**。
# 补丁 1 想删掉旧的收尾段，但它的删除区间取在拼接之后才发现写错——旧 return 还在文件里，
# node --check 直接把语法炸出来（语法检查是这类拼接补丁最便宜的后置闸）。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
i=s.index("const spAfterPush=")
j=s.index("spEntry:ctx.sp&0xff,ram}; }")+len("spEntry:ctx.sp&0xff,ram}; }")
s=s[:i]+s[j:]
io.open(p,"w",encoding="utf-8").write(s)
print("残段清除 ok")
