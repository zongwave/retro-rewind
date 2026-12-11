import io
# P5c14 补丁 28：收尾清理（零行为改动）。
#  ① fix26 把参照机侧的 minSp 换成「入口-净压栈最大深度」之后，execMachine 里那个逐指令采样
#     的局部 minSp 与三处 `if(cpu.sp<minSp)` 成了死代码。留着最坏的情况是**以后有人拿它当读数**
#     ——那正是本批修掉的那条错误口径（每指令采样在入口 sp 小的时候跨 $00 回绕）。删干净。
#  ② fix27 的 G15 注释里混进两个繁体字（「東西」），改回「东西」。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
def rep(old,new,n=1):
    global s
    c=s.count(old); assert c==n,("匹配 %d 处，应为 %d：%s"%(c,n,old[:70])); s=s.replace(old,new)
rep('''  let steps=0,minSp=ctx.sp&0xff,cls="budget",adv=null,xtgt=null,hops=0;''',
    '''  let steps=0,cls="budget",adv=null,xtgt=null,hops=0;   /* 最深点见 RUN_MAXDEPTH，不逐指令采 sp */''')
rep('''      if(cpu.sp<minSp) minSp=cpu.sp; continue; }''',
    '''      continue; }''')
rep('''    if(so) stores.push(so);
    if(cpu.sp<minSp) minSp=cpu.sp; }''',
    '''    if(so) stores.push(so); }''')
rep('''未证的東西背书''','''未证的东西背书''')
io.open(p,"w",encoding="utf-8").write(s)
print("fix28 ok")
