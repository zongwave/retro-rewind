import io
# P5c14 补丁 16：retP 忘了写宽度 ⇒ 值是三位十六进制（如 $680）时编码短一格。
# 「每点比一次 .length」那条自查就是为这个准备的：它比 CODE_FIELDS 的首尾相接自检更靠后，
# 但抓的是**生成端**的宽度，而字段表抓的是**声明端**的宽度，两个都要有。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
old='+hex(o.retSp===null?0xff:o.retSp)+hex(o.retP===null?0xffff:o.retP)'
assert s.count(old)==1
s=s.replace(old,'+hex(o.retSp===null?0xff:o.retSp)+hex(o.retP===null?0xffff:o.retP,4)')
io.open(p,"w",encoding="utf-8").write(s)
print("retP 宽度 ok")
