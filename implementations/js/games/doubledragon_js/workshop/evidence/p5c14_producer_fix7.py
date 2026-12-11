import io
# P5c14 补丁 7：编码表里的 `sr` 是**没人读也没人写**的死字段（种植用的是 sub 块第 0 格）。
# 留着它，读者会以为另有一格「子流行首字节」的种植口径，而实际没有 ⇒ 删掉。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
s2=s.replace('["sr",2],["sb0",2]','["sb0",2]').replace('hex(c.sr),hex(c.sb[0])','hex(c.sb[0])')
assert s2!=s
# 顺带：CTX 里删掉 sr 默认值
s3=s2.replace("f0f:0x00,\n  p29:0x00","f0f:0x00,\n  p29:0x00")
io.open(p,"w",encoding="utf-8").write(s3)
print("死字段 sr 删除 ok")
