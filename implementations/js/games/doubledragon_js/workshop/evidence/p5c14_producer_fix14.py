import io
# P5c14 补丁 14：机器侧 adv 只在 ret 类赋值，其余三类是 null ⇒ codeOf 里 hex(undefined) 炸。
# 改成「非 ret 类填停表瞬间的 A」，并在 head.enc 里写明这一列的两套含义——
# 留 null 会让编码出现看不见的空洞，留 0 会跟真的 adv=0 混。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
old='  return {cls,steps,adv,xtgt,hops,minSp,returned,sObs,rowObs,retSp,retP,pcs,stores,wface,'
assert s.count(old)==1
s=s.replace(old,'  return {cls,steps,adv:adv===null?(cpu.a&0xff):adv,xtgt,hops,minSp,returned,\n    sObs,rowObs,retSp,retP,pcs,stores,wface,')
s=s.replace('''    cls:{ret:0,chain:1,left:2,budget:3,crash:4},''',
'''    cls:{ret:0,chain:1,left:2,budget:3,crash:4},
    advColumn:"ret 类＝交给推进尾的 adv；chain/left/budget/crash 类＝停表瞬间的 A（只登记）",''')
io.open(p,"w",encoding="utf-8").write(s)
print("adv 列口径 ok")
