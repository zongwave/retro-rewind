import io
# P5c14 补丁 19（执行版，取代未执行的 fix18 草稿）：写面口径分两套字母。
#   预测点：ret 类体内只可能写 $29/$2A/$2B/$2C 四格 ⇒ 超出 4 格＝真信号，照抛。
#   观察点：子链在别人体内跑，写面天然任意大 ⇒ 换摘要码（点数＋址异或），完整写面另存点行 wf 字段。
# 并补两件 fix18 草稿没做的事：① 调用点跟上 codeOf 的第三参数；② G11 里 want 非 null 的层
# 必须全是预测点（否则「输出码 1 种」是摘要的算术不是律）。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
def rep(old,new,n=1):
    global s
    c=s.count(old)
    assert c==n,("匹配 %d 处，应为 %d：%s"%(c,n,old[:60]))
    s=s.replace(old,new)

rep('''function codeOf(o,count){
  if(o.wface.length>FACE_SLOTS)
    throw new Error("写面超出 "+FACE_SLOTS+" 址："+o.wface.map((a)=>hex4(a)).join(","));''',
'''/* 写面摘要的**两套字母**（head.enc 里同步声明）：
 *   预测点＝"|"+四个 4 位址。ret 类体内只可能写 $29/$2A/$2B/$2C 四格 ⇒ 超出＝真信号，照抛。
 *   观察点＝"|OBS"+点数 4 位+址异或 4 位+"00000"（子链在别人体内跑，写面可以任意大；
 *            完整写面不在码里，在点行的 wf 字段）。
 * 两套字母互斥（"OBS" 不是十六进制）⇒ 码串本身就能分辨这一点是被预测的还是只登记的。*/
const obsFaceDigest=(w)=>{ let ax=0;
  for(const a of w) ax^=a;
  return "|OBS"+hex(w.length,4)+hex(ax,4)+"00000"; };
function codeOf(o,count,predicted){
  if(predicted&&o.wface.length>FACE_SLOTS)
    throw new Error("预测点写面超出 "+FACE_SLOTS+" 址："+o.wface.map((a)=>hex4(a)).join(","));''')

rep('''  const face="|"+[0,1,2,3].map((i)=>i<o.wface.length?hex(o.wface[i],4):"ffff").join("");''',
'''  const face=predicted
    ?"|"+[0,1,2,3].map((i)=>i<o.wface.length?hex(o.wface[i],4):"ffff").join("")
    :obsFaceDigest(o.wface);''')

rep('  if(md){ cm=codeOf(mm,false); cd=codeOf(md,false); bad=diffChars(cm,cd);',
    '  if(md){ cm=codeOf(mm,false,true); cd=codeOf(md,false,true); bad=diffChars(cm,cd);')
rep('  } else { obsOnly++; cm=codeOf(mm,false);',
    '  } else { obsOnly++; cm=codeOf(mm,false,false);')

rep('''function layer(id,opt){ LAYERS.push({id,pts:0,codes:new Set()});
  const cur=LAYERS[LAYERS.length-1];
  return (ctx)=>{ const r=one(ctx,{layer:id}); cur.pts++; cur.codes.add(r.cm);
    LAYER_POINTS.push(JSON.stringify({t:"p",layer:id,k:ctx.k,inp:inpOf(ctx),
      mcode:r.cm,rcode:r.md?r.cd:null,cls:r.mm.cls,hops:r.mm.hops,steps:r.mm.steps}));''',
'''function layer(id,opt){ LAYERS.push({id,pts:0,obs:0,codes:new Set()});
  const cur=LAYERS[LAYERS.length-1];
  return (ctx)=>{ const r=one(ctx,{layer:id}); cur.pts++; cur.codes.add(r.cm);
    if(!r.md) cur.obs++;
    LAYER_POINTS.push(JSON.stringify({t:"p",layer:id,k:ctx.k,inp:inpOf(ctx),
      mcode:r.cm,rcode:r.md?r.cd:null,cls:r.mm.cls,hops:r.mm.hops,steps:r.mm.steps,
      wfn:r.mm.wface.length,wf:r.mm.wface.map(hex4).join(",")}));''')

rep('''  let bad=[],lines=[];
  for(const c of chk){ if(c.want!==null&&c.codes!==c.want) bad.push(c.id+"("+c.codes+"≠"+c.want+")");
    lines.push(c.id+"="+c.codes+(c.want===null?"（只登记不判）":"（应 "+c.want+"）")+"["+c.why+"]"); }''',
'''  let bad=[],lines=[];
  for(const c of chk){ const obs=byId[c.id].obs;
    /* 立律的层必须**全是预测点**：观察点走摘要字母，摘要会把两个不同现场折成同一个码，
     * 那种点上的「输出码只有 1 种」是摘要的算术，不是律。*/
    if(c.want!==null&&obs>0) bad.push(c.id+"(层内观察点 "+obs+"＞0 ⇒ 该层不可立律)");
    else if(c.want!==null&&c.codes!==c.want) bad.push(c.id+"("+c.codes+"≠"+c.want+")");
    lines.push(c.id+"="+c.codes+(c.want===null?"（只登记不判）":"（应 "+c.want+"）")
      +"[obs="+obs+"]["+c.why+"]"); }''')

rep('''    face_slots:FACE_SLOTS,merged_max:MERGED_MAX,''',
'''    face_slots:FACE_SLOTS,merged_max:MERGED_MAX,
    face_alpha:"预测点 \\\"|\\\"+4×4 位址（超出 4 格＝抛）；观察点 \\\"|OBS\\\"+count4+xor4+\\\"00000\\\"；两套字母互斥",''')

rep('''  layer_summary:LAYERS.map((l)=>({id:l.id,pts:l.pts,codes:l.codes.size})),
  ms:Date.now()-T0};''',
'''  layer_summary:LAYERS.map((l)=>({id:l.id,pts:l.pts,obs:l.obs,codes:l.codes.size}))};''')

io.open(p,"w",encoding="utf-8").write(s)
print("写面两套字母＋G11 全预测点＋head 去 ms ok")
