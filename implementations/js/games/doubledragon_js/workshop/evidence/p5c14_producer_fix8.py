import io
# P5c14 补丁 8：输出段引用了不存在的 LAYER_POINTS，还留了一段什么都没写的死块（createWriteStream
# 开了流又不写，靠后面的 writeFileSync 兜底）——写文件只留一条路径，且点行必须在 layer() 里收。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
old='''const LAYERS=[];
function layer(id,opt){ LAYERS.push({id,pts:0,codes:new Set(),rep:null});
  const cur=LAYERS[LAYERS.length-1];
  return (ctx)=>{ const r=one(ctx,{layer:id}); cur.pts++; cur.codes.add(r.cm);
    if(!cur.rep) cur.rep=r; return r; }; }'''
new='''const LAYERS=[],LAYER_POINTS=[];
function layer(id,opt){ LAYERS.push({id,pts:0,codes:new Set()});
  const cur=LAYERS[LAYERS.length-1];
  return (ctx)=>{ const r=one(ctx,{layer:id}); cur.pts++; cur.codes.add(r.cm);
    LAYER_POINTS.push(JSON.stringify({t:"p",layer:id,k:ctx.k,inp:inpOf(ctx),
      mcode:r.cm,rcode:r.md?r.cd:null,cls:r.mm.cls,hops:r.mm.hops,steps:r.mm.steps}));
    return r; }; }'''
assert s.count(old)==1, "layer()"
s=s.replace(old,new)
old2='''{ const out=fs.createWriteStream(OUT);
  out.write(JSON.stringify(head)+"\\n");
  const seen=new Set();
  for(const l of LAYERS) void l; void seen; }
fs.writeFileSync(OUT,JSON.stringify(head)+"\\n");
for(const l of LAYER_POINTS) fs.appendFileSync(OUT,l+"\\n");'''
new2='''fs.writeFileSync(OUT,JSON.stringify(head)+"\\n"+LAYER_POINTS.join("\\n")+"\\n");'''
assert s.count(old2)==1, "write"
s=s.replace(old2,new2)
io.open(p,"w",encoding="utf-8").write(s)
print("输出段收口 ok")
