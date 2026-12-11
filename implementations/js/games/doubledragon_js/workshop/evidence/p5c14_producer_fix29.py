import io
# P5c14 补丁 29：闸门文本跟着 --out 走。
#   第一版把 gate 文本硬写到 tapes/dd2_nest_grid_v1.gate.txt，于是「拿 --out 指到 /tmp 做确定性
#   复验」这种跑法**仍然会覆写仓库里那份**——复验动作污染被验对象，复验就失去意义了。
#   改成 OUT 的同名 .gate.txt：复跑到 /tmp 就只写 /tmp。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
def rep(old,new,n=1):
    global s
    c=s.count(old); assert c==n,("匹配 %d 处，应为 %d：%s"%(c,n,old[:70])); s=s.replace(old,new)
rep('''fs.writeFileSync(path.join(W,"tapes","dd2_nest_grid_v1.gate.txt"),''',
    '''fs.writeFileSync(OUT.replace(/\\.jsonl$/, ".gate.txt"),''')
io.open(p,"w",encoding="utf-8").write(s)
print("fix29 ok")
