import io
# P5c14 补丁 11：模型加**节点轨迹**（既是排错用的现场，也进 golden 的模型侧，和机器侧
# 的 pcs 对称）；两处 throw 把轨迹尾巴带进消息——「跑出允许段」这种错，只给一个 pc 值
# 等于让人重跑一遍才能定位。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
a='  const stores=[];\n  const sz='
assert s.count(a)==1
s=s.replace(a,'  const stores=[],tpath=[];\n  const sz=')
b='    const o=decode(pc); pc=(pc+o.len)&0xffff; steps++;\n    switch(o.op){'
assert s.count(b)==1
s=s.replace(b,'    const o=decode(pc); tpath.push(hex4(pc)); pc=(pc+o.len)&0xffff; steps++;\n    switch(o.op){')
c='if(!IN_RANGE(pc)) throw new Error("模型跑出允许段 $"+hex4(pc));'
assert s.count(c)==1
s=s.replace(c,'if(!IN_RANGE(pc)) throw new Error("模型跑出允许段 $"+hex4(pc)+" 轨迹 "+tpath.slice(-26).join(" "));')
d='if(steps>140) throw new Error("模型步数超出 140，卡在 $"+hex4(pc));'
assert s.count(d)==1
s=s.replace(d,'if(steps>140) throw new Error("模型步数超出 140，卡在 $"+hex4(pc)+" 轨迹 "+tpath.slice(-26).join(" "));')
e='    s:d.s,row,sObs:d.s,rowObs:row,retSp,retP,wface,stores,'
assert s.count(e)==1
s=s.replace(e,'    s:d.s,row,sObs:d.s,rowObs:row,retSp,retP,wface,stores,tpath,')
io.open(p,"w",encoding="utf-8").write(s)
print("模型轨迹 ok")
