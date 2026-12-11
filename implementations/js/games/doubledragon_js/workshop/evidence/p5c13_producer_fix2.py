import io
p="/home/ft/wzong/workspace/src/games/implementations/js/games/doubledragon_js/workshop/tools/rowhandler_grid.js"
s=io.open(p,encoding="utf-8").read()
i=s.index("const STOREOP={"); j=s.index("/* 存写址／写入值由")
assert i<j
s=s[:i]+s[j:]
io.open(p,"w",encoding="utf-8").write(s)
print("removed dead STOREOP map")
