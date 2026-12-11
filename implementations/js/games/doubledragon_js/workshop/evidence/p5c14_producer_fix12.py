import io
# P5c14 补丁 12：模型把 `jmpi ($2B)` 的操作数当成零页格读了。
# 这张 SPEC 里 jmpi($6C) 的模式是 **a**（16 位绝对址），而 decode() 只对 z/X/Y/I/J 填 o.zp，
# 对 a 填的是 o.addr ⇒ 模型读到 ram[undefined] ＝ 0 ⇒ pc=$0000，被「跑出允许段」当场炸出。
# 顺带把参照机的**页边界怪癖**（$xxFF 时高字节从 $xx00 读，mos6502.js:276）实现进来：
# 本通道 $2B:$2C 不踩这条，但机器与模型必须按同一套规则算，否则换观测带就会分裂。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
old='      case 0x6c: pc=ram[o.zp]|(ram[(o.zp+1)&0xff]<<8); break;  /* jmpi (zp) */'
new='''      case 0x6c:{ const ptr=o.addr;                       /* jmpi abs（模式 a，不是零页！）*/
        const lo=ram[ptr&0x7fff];
        const hi=ram[((ptr&0xff00)|((ptr+1)&0xff))&0x7fff];   /* $xxFF 时高字节留在本页面 */
        pc=lo|(hi<<8); break; }'''
assert s.count(old)==1
s=s.replace(old,new)
io.open(p,"w",encoding="utf-8").write(s)
print("jmpi 口径修正 ok")
