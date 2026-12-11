import io
# P5c14 补丁 33：golden 的 raw 段从「$8000–$FFFF 一段」换成**整张 PRG**（bank 址）。
# 起因（Rust 侧独立重跑时撞出来的，不是 JS 侧自己发现的）：
#   fix32 只列了 PRG[$8000..$10000]，注释写「flat 址＝逻辑址（只在 pg=4,5,14,15 时成立）」——
#   这句只对窗口 0/1 成立。pg=4,5,14,15 下窗口 2（$C000–$DFFF）的真身是 bank 14
#   （off $1C000）、窗口 3 是 bank 15（off $1E000），都不在那一段里。
#   ILHI 层把内联 16 位对送进 $FE00/$FF00/$FF40/$FF80/$FFC0/$FFFE/$FFFF 这些址，
#   派发头 `lda ($29),Y` 就去读窗口 3 的行首字节：机器读得到（pgOf→bank 15），
#   读回来 (row&$7F)!=0 ⇒ 整点转观察（obs_why.row）。而按 fix32 那段裸址表重跑的读者
#   **看不见那几个字节**，只能在「拒判」和「瞎猜」之间选——12 个点。
#   读者的盲区不是机器的盲区，就不能拿它当不判的理由：机器看得见也判了。
#   ⇒ raw 段补成整张 PRG，bank 址列出，pgOf 同式自解；读者于是永不比机器瞎。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
def rep(old,new,n=1):
    global s
    c=s.count(old); assert c==n,("匹配 %d 处，应为 %d：%s"%(c,n,old[:70])); s=s.replace(old,new)
rep('''const RAW_LINE=JSON.stringify({t:"raw",lo:"8000",hi:"10000",
  note:"卡带视口 $8000–$FFFF 按 flat 址＝逻辑址列出（只在 pg="+PG0.join(",")+" 时成立）；"
    +"读者可据此独立重解派发头 $AE66、$"+hex(TBL,4)+" 表、四张偏移表与各员反汇编",
  hex:(function(){ let s2=""; for(let a=0x8000;a<0x10000;a++) s2+=hex(PRG[a]); return s2; })()});''',
'''const BANK=0x2000;
const RAW_LINE=JSON.stringify({t:"raw",lo:"0",hi:hex(PRG.length,5),bank:BANK,
  note:"整张 PRG "+PRG.length+" 字节＝"+(PRG.length/BANK)+" 个 "+hex(BANK,4)
    +"B bank，按 bank 址列出：bank b 在 off b*"+hex(BANK,4)+"；逻辑址 a 在 pg 下读 "
    +"PRG[pg[(a-$8000)>>13]*"+hex(BANK,4)+"+(a&$1FFF)]（与本工具 pgOf 同式，"
    +"pg="+PG0.join(",")+" 只是其中一种映射）。"
    +"上一版只列 $8000–$FFFF，等价于只给 bank 4/5：pg="+PG0.join(",")+" 下窗口 2/3 的"
    +"真身是 bank 14/15（off $1c000/$1e000），不在那段里，于是 ILHI 层把子流指针送进 "
    +"$FExx/$FFxx 的 12 个点，读者按那段重跑时会落在自己看不见的字节上，而机器读得到、"
    +"也照样判了（(row&$7F)!=0 ⇒ 观察）。读者的盲区不是机器的盲区 ⇒ 整张入库。"
    +"读者据此可独立重解派发头 $AE66、$"+hex(TBL,4)+" 表、四张偏移表与各员反汇编",
  hex:(function(){ const h=[]; for(let a=0;a<PRG.length;a++) h.push(hex(PRG[a]));
    return h.join(""); })()});''')
io.open(p,"w",encoding="utf-8").write(s)
print("fix33 ok")
