import io
# P5c14 补丁 10：种植器两处。
#  ① `d.sb.forEach` —— sb 在 ctx 上，不在派生结果里（derive 根本不返回它）。写成了 d.sb
#     第一跑就 TypeError；这种错好在是**炸**而不是静默。
#  ② 内联第二格与子流块的第 3/4 格可能越过 RAM 窗尾（$07FF 之后）。越过时**跳过那一格**
#     而不是整点抛错：机器那一侧从 $0800 起读的是参照机的 io 区，那是另一套口径，
#     本通道不宣称对它成立（记进不判定）。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
old='''  if(ctx.flag&FLAG.inline&&d.iKind==="ram"){
    if(d.m.sub==="pair") out.push([d.iAddr,ctx.il&0xff,"il"],[(d.iAddr+1)&0xffff,ctx.ih&0xff,"ih"]);
    else out.push([d.iAddr,ctx.il&0xff,"ib"]); }
  if(ctx.flag&FLAG.sub&&d.sKind==="ram")
    d.sb.forEach((v,i)=>out.push([(d.s+i)&0xffff,v&0xff,"sub"+i]));'''
new='''  if(ctx.flag&FLAG.inline&&d.iKind==="ram"){
    out.push([d.iAddr,d.m.sub==="pair"?(ctx.il&0xff):(ctx.il&0xff),"il"]);
    if(d.m.sub==="pair"&&d.iAddr+1<RAM_N) out.push([d.iAddr+1,ctx.ih&0xff,"ih"]); }
  if(ctx.flag&FLAG.sub&&d.sKind==="ram")
    ctx.sb.forEach((v,i)=>{ if(d.s+i<RAM_N) out.push([d.s+i,v&0xff,"sub"+i]); });'''
assert s.count(old)==1
s=s.replace(old,new)
io.open(p,"w",encoding="utf-8").write(s)
print("种植器修正 ok")
