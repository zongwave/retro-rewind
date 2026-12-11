import io
# P5c14 补丁 21：补丁 20 自己写坏了 ctxTag——为了取行首字节塞了个 global.RAM0PROBE 占位，
# ram 根本没传进来，hex(undefined) 当场炸。改成把 ram0 作为参数传进标签函数。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
def rep(old,new,n=1):
    global s
    c=s.count(old); assert c==n,("匹配 %d 处，应为 %d"%(c,n)); s=s.replace(old,new)
rep('''const ctxTag=(ctx,d)=>" inp="+inpOf(ctx)+" 子指针$"+hex4(d.s)+"(kind="+d.sKind+")"
  +" 行首=$"+hex(d.rowObs===undefined?readAbs(ctx,global.RAM0PROBE||new Uint8Array(0),d.s):d.rowObs)
  +" y2=$"+hex(d.y2)+" 内联址$"+hex4(d.iAddr);''',
'''const ctxTag=(ctx,d,ram0)=>" inp="+inpOf(ctx)+" 子指针$"+hex4(d.s)+"(kind="+d.sKind+")"
  +" 行首=$"+hex(d.s===null?0xff:readAbs(ctx,ram0,d.s))
  +" y2=$"+hex(d.y2)+" 内联址$"+hex4(d.iAddr)+"(kind="+d.iKind+")";''')
rep('ctxTag(ctx,d)+" 轨迹 "','ctxTag(ctx,d,ram0)+" 轨迹 "',2)
io.open(p,"w",encoding="utf-8").write(s)
print("ctxTag 修好")
