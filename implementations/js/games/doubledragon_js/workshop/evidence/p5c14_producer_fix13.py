import io
# P5c14 补丁 13：**假的 io 读数不许进判据**。readAbs() 对 $0800-$7FFF（既不是 RAM 窗也不是
# 卡带视口）返回 0xcd 占位；N8 的行首字节对拍与 N12 的 adv 对拍都可能拿这个占位去比机器
# 的真实 open-bus 读数 ⇒ 制造假失配。改成先算 ioFree，io 沾边的点只登记不判这三条。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
old='''  /* N8：派生律 vs 机器在派发头处的两路实际读数（**每点都判**，四类出口都判）*/
  if(mm.sObs!==null&&(mm.sObs!==d.s||mm.rowObs!==rowM)) LAWBAD.n8++;'''
new='''  /* io 沾边的点（内联格／子指针／k17 的 adv 源有一格落在 $0800-$7FFF）只登记不判数值：
   * readAbs() 对那一段给的是 0xcd 占位，拿占位去比机器的 open-bus 读数只会造出假失配。*/
  const ioFree=d.iKind!=="io"&&d.sKind!=="io"
    &&rdKind(((ctx.p29|(ctx.p2a<<8))+1)&0xffff)!=="io";
  /* N8：派生律 vs 机器在派发头处的两路实际读数（每个 io-free 点都判，四类出口都判）*/
  if(ioFree&&mm.sObs!==null&&(mm.sObs!==d.s||mm.rowObs!==rowM)) LAWBAD.n8++;'''
assert s.count(old)==1
s=s.replace(old,new)
s=s.replace('    if(mm.adv!==advWant(ctx,ram,m)) LAWBAD.n12++;\n',
            '    if(ioFree&&mm.adv!==advWant(ctx,ram,m)) LAWBAD.n12++;\n')
s=s.replace('    if(mm.cls==="ret"&&mm.adv!==advWant(ctx,ram,m)) LAWBAD.n12++; }\n',
            '    if(ioFree&&mm.cls==="ret"&&mm.adv!==advWant(ctx,ram,m)) LAWBAD.n12++; }\n')
old2='''  if(mm.cls==="ret"&&((rowM&0x7f)!==0)) LAWBAD.n13++;
  if(mm.cls!=="ret"&&((rowM&0x7f)===0)&&mm.sObs!==null) LAWBAD.n13++;'''
new2='''  if(ioFree&&mm.cls==="ret"&&((rowM&0x7f)!==0)) LAWBAD.n13++;
  if(ioFree&&mm.cls!=="ret"&&((rowM&0x7f)===0)&&mm.sObs!==null) LAWBAD.n13++;'''
assert s.count(old2)==1
s=s.replace(old2,new2)
io.open(p,"w",encoding="utf-8").write(s)
print("io-free 口径 ok")
