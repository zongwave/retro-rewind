import io
# P5c14 补丁 15：机器侧没有 s/row 两个字段（只有 sObs/rowObs，且没进派发头时是 null）
# ⇒ codeOf 里 hex(undefined) 又炸一次。这一列**必须有哨兵**：$ffff/$ff 表示「这一点根本没
# 走到派发头」，不能填 0（0 是合法的子指针低字节／合法行首字节）。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
old='    sObs,rowObs,retSp,retP,pcs,stores,wface,'
assert s.count(old)==1
s=s.replace(old,'    sObs,rowObs,s:sObs===null?0xffff:sObs,row:rowObs===null?0xff:rowObs,\n    retSp,retP,pcs,stores,wface,')
s=s.replace('sentinel:"ea=ffff 表示该槽没有存写；dv 无哨兵（写入值本身可以是 $FF）"',
 'sentinel:"ea=ffff＝该槽没有存写（dv 无哨兵，写入值可以是 $FF）；s=ffff／row=ff／retSp=ff／retP=ffff＝这一点没走到派发头或没回到自己的返回站"')
io.open(p,"w",encoding="utf-8").write(s)
print("s/row 列与哨兵 ok")
