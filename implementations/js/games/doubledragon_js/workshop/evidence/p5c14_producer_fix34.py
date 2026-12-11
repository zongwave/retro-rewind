import io
# P5c14 补丁 34：head.members[].idxSrc 从**十六进制值的十进制写法**改成 hex 串（"11"/"12"）。
# 起因（Rust 侧对拍撞出来的，不是 JS 侧自己发现的）：
#   MEMBERS 里写 idxSrc:11 / idxSrc:12 —— JS 字面量是**十进制** 11、12，而它想表达的
#   是零页格 $11、$12（真值 17、18）。工具内部只用它做三件事：idxOf 比 m.idxSrc===11 选
#   x11/x2、ALIAS 层同式选格、head 里原样吐出。这三件事都不碰机器，所以 6,684 点的
#   参照机读数与全部 17 条闸门**一个数都没变**——错的只是 head 里那个字段的可读性。
#   但 head 是契约：同一个 head 里 entry/jsr/ret/branches 全是 hex4 串，唯独 idxSrc 是个
#   base 说不清的裸数。Rust 读者拿它跟 nest::Member::idx_src()（真值 0x11=17）对，
#   左边 17 右边 11——这不是模型分歧，是**编码口径自相矛盾**。凡是「地址形状」的字段，
#   用十进制写就等于让 $10 以上说谎。
#   ⇒ 内部常量改成 0x11/0x12（同值真格名），head 吐 hex(m.idxSrc,2) 串，读者按 hex 解。
#   机器行为零改动；golden 只有 head 行的这一个字段变，点数/读数/闸门不动。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
def rep(old,new,n=1):
    global s
    c=s.count(old); assert c==n,("匹配 %d 处，应为 %d：%s"%(c,n,old[:70])); s=s.replace(old,new)
rep('  {k:7,entry:0xafc2,jsr:0xafe7,idxSrc:11,off:"k7",sub:"pair",advLit:0x09,advKind:"lit"},\n'
    '  {k:8,entry:0xb019,jsr:0xb040,idxSrc:11,off:"k8",sub:"rel",advLit:0x05,advKind:"lit"},\n'
    '  {k:17,entry:0xb10f,jsr:0xb129,idxSrc:12,off:null,sub:"pair",advLit:null,advKind:"stream1"}];',
    '  {k:7,entry:0xafc2,jsr:0xafe7,idxSrc:0x11,off:"k7",sub:"pair",advLit:0x09,advKind:"lit"},\n'
    '  {k:8,entry:0xb019,jsr:0xb040,idxSrc:0x11,off:"k8",sub:"rel",advLit:0x05,advKind:"lit"},\n'
    '  {k:17,entry:0xb10f,jsr:0xb129,idxSrc:0x12,off:null,sub:"pair",advLit:null,advKind:"stream1"}];')
rep('const idxOf=(m)=>m.idxSrc===11?"x11":"x12";','const idxOf=(m)=>m.idxSrc===0x11?"x11":"x12";')
rep('  const al=L("ALIAS");   const key=m.idxSrc===11?"x11":"x12";',
    '  const al=L("ALIAS");   const key=m.idxSrc===0x11?"x11":"x12";')
rep('    idxSrc:m.idxSrc,offSrc:m.off,subLaw:m.sub,advKind:m.advKind,advLit:m.advLit,',
    '    idxSrc:hex(m.idxSrc,2),offSrc:m.off,subLaw:m.sub,advKind:m.advKind,\n'
    '    advLit:m.advLit===null?null:hex(m.advLit,2),')
io.open(p,"w",encoding="utf-8").write(s)
print("fix34 ok")
