import io
# P5c14 补丁 5：判据表达式自身的三处错（这类错的方向是**让判据变松或恒假**，不会让对拍变红，
# 所以只能靠读码＋「判据必须能被打红」的构造性检查抓）：
#  ① `mm.retSp!==(mm.spEntry-4)&0xff` —— 运算符优先级：`!==` 比 `&` 紧，实际算的是
#     `(retSp!==(spEntry-4)) & 0xff`，即拿布尔值跟 255 按位与 ⇒ 恒真/恒假由运气决定。
#     两处（预测腿与观察腿）都错了。
#  ② k17 的 adv 期望值写成 `(m.entry, (p29|p2a<<8)+1)`——逗号表达式把 m.entry 丢了，
#     而且括号里没有整体 &0xffff。期望值本身算错 ⇒ 判据会拿错的期望去对。
#  ③ 两处 adv 期望各写一遍（预测腿一份、观察腿一份），一份对一份错也不会被发现 ⇒ 提成 advWant()
#     单点定义，两条腿共用。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
old1='    if(mm.retSp!==(mm.spEntry-4)&0xff||mm.minSp!==((mm.spEntry-4)&0xff)||mm.sp!==mm.spEntry) LAWBAD.n10++;\n    if(mm.retP!==mm.sObs||mm.xtgt!==0xb139||mm.hops!==0) LAWBAD.n11++;\n    const advWant=(m.advKind==="lit")?m.advLit:readAbs(ctx,ram,(m.entry,(ctx.p29|(ctx.p2a<<8))+1));\n    if(mm.adv!==advWant) LAWBAD.n12++;\n'
new1='''    if(mm.retSp!==bal(mm.spEntry)||mm.minSp!==bal(mm.spEntry)||mm.sp!==mm.spEntry) LAWBAD.n10++;
    if(mm.retP!==mm.sObs||mm.xtgt!==0xb139||mm.hops!==0) LAWBAD.n11++;
    if(mm.adv!==advWant(ctx,ram,m)) LAWBAD.n12++;
'''
assert s.count(old1)==1, "old1"
s=s.replace(old1,new1)
old2='''    if(mm.cls==="ret"&&(mm.retSp!==((mm.spEntry-4)&0xff)||mm.minSp!==((mm.spEntry-4)&0xff)
      ||mm.sp!==mm.spEntry)) LAWBAD.n10++;
    if(mm.cls==="ret"&&(mm.retP!==mm.sObs||mm.xtgt!==0xb139)) LAWBAD.n11++;
    if(mm.cls==="ret"){ const advWant=(m.advKind==="lit")?m.advLit
      :readAbs(ctx,ram,((ctx.p29|(ctx.p2a<<8))+1)&0xffff); if(mm.adv!==advWant) LAWBAD.n12++; } }'''
new2='''    if(mm.cls==="ret"&&(mm.retSp!==bal(mm.spEntry)||mm.minSp!==bal(mm.spEntry)
      ||mm.sp!==mm.spEntry)) LAWBAD.n10++;
    if(mm.cls==="ret"&&(mm.retP!==mm.sObs||mm.xtgt!==0xb139)) LAWBAD.n11++;
    if(mm.cls==="ret"&&mm.adv!==advWant(ctx,ram,m)) LAWBAD.n12++; } }'''
assert s.count(old2)==1, "old2"
s=s.replace(old2,new2)
old3='function diffChars(a,b){ const out=[];'
new3='''/* 返回现场与出口 sp 的**唯一**算式：本员体内压两字节（暂存指针对）＋ jsr 压两字节
 * ⇒ 回到自己的返回站时 sp 应恰好回到 入口-4，出口再回到入口。写成一处的理由是
 * 「两处各写一遍就会有一处写错」（本文件 §6b 第 ① 条）。*/
const bal=(spEntry)=>(spEntry-4)&0xff;
/* adv 的期望值，两条腿共用：字面量腿直接取 ROM 立即数；k17 取**还原主流之后**的
 * 主流第 1 字节（(p29)|(p2a<<8) ＋ 1，越窗时读 ROM 视口）。*/
const advWant=(ctx,ram,m)=>m.advKind==="lit"?m.advLit
  :readAbs(ctx,ram,((ctx.p29|(ctx.p2a<<8))+1)&0xffff);
function diffChars(a,b){ const out=[];'''
assert s.count(old3)==1, "old3"
s=s.replace(old3,new3)
io.open(p,"w",encoding="utf-8").write(s)
print("判据表达式修正 ok")
