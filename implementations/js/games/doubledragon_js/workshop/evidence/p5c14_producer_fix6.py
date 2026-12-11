import io
# P5c14 补丁 6：补丁 5 改观察腿时多留了一个右括号（原文那两个 `}` 一个封内层 if 块、
# 一个封 else；内层 if 块被改成单语句后只剩一个该封的）。node --check 抓到。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
old='    if(mm.cls==="ret"&&mm.adv!==advWant(ctx,ram,m)) LAWBAD.n12++; } }\n'
new='    if(mm.cls==="ret"&&mm.adv!==advWant(ctx,ram,m)) LAWBAD.n12++; }\n'
assert s.count(old)==1
s=s.replace(old,new)
io.open(p,"w",encoding="utf-8").write(s)
print("括号平衡 ok")
