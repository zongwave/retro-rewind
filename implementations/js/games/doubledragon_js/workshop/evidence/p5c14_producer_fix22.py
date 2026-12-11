import io
# P5c14 补丁 22：别名域的口径（首个真失配炸出来的）。
# 现象：k8／ALIAS 层 t=$29（X=$11+$6A ⇒ $bf,X 回绕到流指针低字节）这一点，模型算出子指针
#       $040F，闭式派生律给出 $0480。现扫机器代码确认模型是对的：`lda $bf,X` 读到的 $03 把
#       $29 自己盖掉了，随后 `lda ($29),Y` 用的基址就成了 $0403 而不是 $0400。
# 处理：① 给派生律写明定义域（io-free ∧ 偏移索引格没盖上 $11/$12/$29/$2A），别名点整点转观察；
#       ② 不把律改成「读种植后的现场」去追机器——那会让 N8 两侧读同一份现场（P5c13 CV_SLOTS 教训）；
#       ③ 顺带修三处 ctx-vs-现场 的同类错：入口指针与 adv 源一律从种植后的 RAM 读，不从 ctx 抄
#          （别名盖上 $29 时 ctx.p29 根本不是机器看到的入口指针，N9/N12 会假报警）。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
def rep(old,new,n=1):
    global s
    c=s.count(old); assert c==n,("匹配 %d 处，应为 %d：%s"%(c,n,old[:70])); s=s.replace(old,new)

rep('''function derive(ctx){ const m=MEMBERS.find((x)=>x.k===ctx.k);''',
'''/* 闭式派生律的**输入格**：k7/k8 的偏移索引来自 $11、选腿来自 $12；k17 的索引来自 $12
 * （它根本不读 $11——X11@17 那条律就是这么来的）；三员的指针算术都用 $29:$2A。
 * 偏移索引格 `$bf,X` 是零页变址，X≥$41 页内回绕 ⇒ 种植 bf 有可能正好盖住这些输入格。
 * 盖住的那一刻机器做的是「以别名后的现场做指针算术」——实测 k8／X=$6A：`ldy $bf,X` 把 $29
 * 读成 $03，于是 `lda ($29),Y` 的基址成了 $0403，子指针落到 $040F 而不是律给出的 $0480。
 * ⇒ 派生律的定义域要写明排除这些格。排除的方式是整点转观察，**不是**把律改成读种植后的现场
 * 去追机器：那等于让 N8 两侧读同一份现场，独立对拍就没了（P5c13 的 CV_SLOTS 教训）。*/
const LAW_INPUT_CELLS={11:[0x11,0x12,0x29,0x2a],12:[0x12,0x29,0x2a]};
function derive(ctx){ const m=MEMBERS.find((x)=>x.k===ctx.k);''')

rep('''  return {m,X,cellAddr,cellV,y2,P,iAddr,iKind:kd,il,ih,ib,s,
    sKind:s===null?"io":rdKind(s)}; }''',
'''  const aliasBad=!!(ctx.flag&FLAG.cells)
    &&LAW_INPUT_CELLS[m.idxSrc].indexOf(cellAddr)>=0;
  return {m,X,cellAddr,cellV,y2,P,iAddr,iKind:kd,il,ih,ib,s,aliasBad,
    sKind:s===null?"io":rdKind(s)}; }''')

# 入口现场从种植后的 RAM 读（机器侧）
rep('''  const snap=Uint8Array.from(mem.subarray(RAM_LO,RAM_LO+RAM_N));''',
'''  const snap=Uint8Array.from(mem.subarray(RAM_LO,RAM_LO+RAM_N));
  /* 入口现场从**种植后的 RAM** 读，不从 ctx 抄：别名格盖上 $29/$2A 时，ctx.p29 不是机器
   * 真正拿去 pha/还原的那个值，N9 会因此假报警。*/
  const en29=mem[0x29],en2a=mem[0x2a];''')
rep('''    status:cpu.status,sp:cpu.sp,a:cpu.a,x:cpu.x,y:cpu.y,
    p29:mem[0x29],p2a:mem[0x2a],p2b:mem[0x2b],p2c:mem[0x2c],
    pEntry29:ctx.p29,pEntry2a:ctx.p2a,spEntry:ctx.sp&0xff}; }''',
'''    status:cpu.status,sp:cpu.sp,a:cpu.a,x:cpu.x,y:cpu.y,
    p29:mem[0x29],p2a:mem[0x2a],p2b:mem[0x2b],p2c:mem[0x2c],
    pEntry29:en29,pEntry2a:en2a,spEntry:ctx.sp&0xff}; }''')
# 入口现场（模型侧）
rep('''    s:d.s,row,sObs:d.s,rowObs:row,retSp,retP,wface,stores,tpath,
    pEntry29:ctx.p29,pEntry2a:ctx.p2a,spEntry:ctx.sp&0xff}; }''',
'''    s:d.s,row,sObs:d.s,rowObs:row,retSp,retP,wface,stores,tpath,
    pEntry29:ram0[0x29],pEntry2a:ram0[0x2a],spEntry:ctx.sp&0xff}; }''')
# adv 源同理
rep('''const advWant=(ctx,ram,m)=>m.advKind==="lit"?m.advLit
  :readAbs(ctx,ram,((ctx.p29|(ctx.p2a<<8))+1)&0xffff);''',
'''/* k17 的 adv＝还原主流之后主流的第 1 字节：入口指针要从种植现场读（别名盖上 $29 时
 * ctx.p29 不是还原回去的那个址）。*/
const advWant=(ctx,ram,m)=>m.advKind==="lit"?m.advLit
  :readAbs(ctx,ram,((ram[0x29]|(ram[0x2a]<<8))+1)&0xffff);''')

rep('''let points=0,obsOnly=0,storeFaceBad=0,ioFence=0,ioFenceLast="";''',
'''let points=0,obsOnly=0,storeFaceBad=0,ioFence=0,ioFenceLast="";
let aliasPts=0,aliasRetPts=0;''')

rep('''    &&rdKind(((ctx.p29|(ctx.p2a<<8))+1)&0xffff)!=="io";
  /* N8：派生律 vs 机器在派发头处的两路实际读数（每个 io-free 点都判，四类出口都判）*/
  if(ioFree&&mm.sObs!==null&&(mm.sObs!==d.s||mm.rowObs!==rowM)) LAWBAD.n8++;
  let md=null,cm="",cd="",bad=[];
  try{ md=execModel(ctx,ram); }''',
'''    &&rdKind(((ram[0x29]|(ram[0x2a]<<8))+1)&0xffff)!=="io";
  /* 派生律的定义域＝io-free ∧ 非别名域。别名点不预测也不判律：模型「要不要预测」这一步
   * 本身要看子流行首字节，而别名点上律给出的子流址并不是机器用的那个址——若改用机器在
   * $AE6A 的读数来决定预不预测，就是两侧读同一份现场。⇒ 整点转观察，只统计不打分。*/
  const lawDomain=ioFree&&!d.aliasBad;
  if(d.aliasBad){ aliasPts++; if(mm.cls==="ret") aliasRetPts++; }
  /* N8：派生律 vs 机器在派发头处的两路实际读数（定义域内每个点都判，四类出口都判）*/
  if(lawDomain&&mm.sObs!==null&&(mm.sObs!==d.s||mm.rowObs!==rowM)) LAWBAD.n8++;
  let md=null,cm="",cd="",bad=[];
  if(d.aliasBad) md=null;
  else try{ md=execModel(ctx,ram); }''')

rep('''    if(mm.cls==="ret") LAWBAD.n13++;                     /* 说不预测，机器却回来了 */''',
'''    if(lawDomain&&mm.cls==="ret") LAWBAD.n13++;          /* 说不预测，机器却回来了 */''')
rep('''  if(ioFree&&mm.cls==="ret"&&((rowM&0x7f)!==0)) LAWBAD.n13++;
  if(ioFree&&mm.cls!=="ret"&&((rowM&0x7f)===0)&&mm.sObs!==null) LAWBAD.n13++;''',
'''  if(lawDomain&&mm.cls==="ret"&&((rowM&0x7f)!==0)) LAWBAD.n13++;
  if(lawDomain&&mm.cls!=="ret"&&((rowM&0x7f)===0)&&mm.sObs!==null) LAWBAD.n13++;''')

rep('''  "逐点机器⟺模型："+(points-obsOnly)+" 点判定，失配 "+fails.length+"；观察点 "+obsOnly
  +"（其中路径触及 $0800-$7FFF 而整点不判 "+ioFence+" 点，最后一条 "+ioFenceLast+"）");''',
'''  "逐点机器⟺模型："+(points-obsOnly)+" 点判定，失配 "+fails.length+"；观察点 "+obsOnly
  +"（其中路径触及 $0800-$7FFF 而整点不判 "+ioFence+" 点，最后一条 "+ioFenceLast
  +"；别名域 "+aliasPts+" 点不判，其中机器仍返回 "+aliasRetPts+" 点）");''')

rep('''  gates:G,points,mismatch:fails.length,obs_only:obsOnly,io_fence:ioFence,store_merge:storeMerge,''',
'''  alias_domain:{input_cells:{k7:"$11 $12 $29 $2A".split(" "),k17:"$12 $29 $2A".split(" ")},
    points:aliasPts,machine_returned:aliasRetPts,
    why:"偏移索引格 $bf,X 回绕盖上派生律的输入格 ⇒ 机器以别名后的现场做指针算术，闭式律不适用"},
  gates:G,points,mismatch:fails.length,obs_only:obsOnly,io_fence:ioFence,store_merge:storeMerge,''')

rep('''    index_cell:"三员的偏移索引都是 $bf,X 的**零页变址**''',
'''    alias_domain:"派生律只在偏移索引格没盖上 $11/$12/$29/$2A（k17 不读 $11）时描述机器行为；"
      +"盖上时整点转观察（模型不预测、N8/N13 不判），结构律 N9/N10/N11/N12 照判",
    index_cell:"三员的偏移索引都是 $bf,X 的**零页变址**''')

io.open(p,"w",encoding="utf-8").write(s)
print("别名域口径＋ctx/现场三处修正 ok")
