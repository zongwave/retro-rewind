import io
# P5c14 补丁 32：golden 里补一行 `raw`（卡带视口 $8000–$FFFF）。
#   Rust 侧要**独立重跑**这条通道（自己的受限转写、自己的读集），就不能回头去读 JS 的
#   rom_image.js——那等于让两份口径共用一个来源。P5c13 的 golden 就是这么带 raw 的，
#   这条通道照同一体例带上；读者也据此能独立重解派发头与四张偏移表。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
def rep(old,new,n=1):
    global s
    c=s.count(old); assert c==n,("匹配 %d 处，应为 %d：%s"%(c,n,old[:70])); s=s.replace(old,new)
rep('''fs.writeFileSync(OUT,JSON.stringify(head)+"\\n"+LAYER_POINTS.join("\\n")+"\\n");''',
'''const RAW_LINE=JSON.stringify({t:"raw",lo:"8000",hi:"10000",
  note:"卡带视口 $8000–$FFFF 按 flat 址＝逻辑址列出（只在 pg="+PG0.join(",")+" 时成立）；"
    +"读者可据此独立重解派发头 $AE66、$"+hex(TBL,4)+" 表、四张偏移表与各员反汇编",
  hex:(function(){ let s2=""; for(let a=0x8000;a<0x10000;a++) s2+=hex(PRG[a]); return s2; })()});
fs.writeFileSync(OUT,JSON.stringify(head)+"\\n"+RAW_LINE+"\\n"+LAYER_POINTS.join("\\n")+"\\n");''')
io.open(p,"w",encoding="utf-8").write(s)
print("fix32 ok")
