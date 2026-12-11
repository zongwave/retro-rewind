import io
# P5c14 补丁 4：**补丁 3 自己又写错一条语义**——它把 $B5（lda zp,X）改成了
# `x=0; y=sz(ram[(zp+y)&0xff])`，既清了 X 又用错寄存器，正是补丁 3 第 ⑥ 条批评的那种
# 「写错的语义比没转写更坏」。k17 的 `$bf,$12` 走的正是这条，所以它一跑就会错在偏移索引上。
# 记这一条是为了留个证据：**自查改语义时，改完必须能指名它服务哪条指令**，否则就删成抛错。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
old='      case 0xb5: x=0; y=sz(ram[(o.zp+y)&0xff]); break;         /* ldy zp,X 见下 */'
new='      case 0xb5: a=sz(ram[(o.zp+x)&0xff]); break;              /* lda zp,X  */'
assert s.count(old)==1
s=s.replace(old,new)
io.open(p,"w",encoding="utf-8").write(s)
print("0xb5 语义改正 ok")
