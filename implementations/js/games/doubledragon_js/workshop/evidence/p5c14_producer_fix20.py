import io
# P5c14 补丁 20：模型侧两条 throw 不带现场，炸出来只有一句「跑出允许段 $9d00」，
# 无法复现是哪一个点。把 inp 签名＋派生律的关键量放进报错文本（只影响报错串，不影响产物）。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
def rep(old,new,n=1):
    global s
    c=s.count(old); assert c==n,("匹配 %d 处，应为 %d"%(c,n)); s=s.replace(old,new)
rep('    if(!IN_RANGE(pc)) throw new Error("模型跑出允许段 $"+hex4(pc)+" 轨迹 "+tpath.slice(-26).join(" "));',
    '    if(!IN_RANGE(pc)) throw new Error("模型跑出允许段 $"+hex4(pc)+ctxTag(ctx,d)+" 轨迹 "\n      +tpath.slice(-26).join(" "));')
rep('    if(steps>140) throw new Error("模型步数超出 140，卡在 $"+hex4(pc)+" 轨迹 "+tpath.slice(-26).join(" "));',
    '    if(steps>140) throw new Error("模型步数超出 140，卡在 $"+hex4(pc)+ctxTag(ctx,d)+" 轨迹 "\n      +tpath.slice(-26).join(" "));')
rep('''function execModel(ctx,ram0){''',
'''/* 报错现场标签：把「哪一点＋派生律给出的子流指针／行首字节」一并写进文本，
 * 否则「跑出允许段 $9d00」这种话既不能复现也不能定位。*/
const ctxTag=(ctx,d)=>" inp="+inpOf(ctx)+" 子指针$"+hex4(d.s)+"(kind="+d.sKind+")"
  +" 行首=$"+hex(d.rowObs===undefined?readAbs(ctx,global.RAM0PROBE||new Uint8Array(0),d.s):d.rowObs)
  +" y2=$"+hex(d.y2)+" 内联址$"+hex4(d.iAddr);
function execModel(ctx,ram0){''')
io.open(p,"w",encoding="utf-8").write(s)
print("ctxTag ok")
