import io
# P5c14 补丁 17：**口径边界要能表达成「不预测」，不能表达成「炸」**。
# 模型对 $0800-$7FFF（既不在 RAM 窗也不在卡带视口）的读写原来直接 throw ⇒ 整批跑不完。
# 这一类点是真实存在的：例如 P29 层把主流址推到 $07FF，k17 的 adv 源就是 $0800。
# 改成抛 IOFENCE 标记，one() 捕获后整点转观察（不预测），并单独计数进闸门与 head，
# 免得「不预测」的规模被 obsOnly 一个数掩盖掉。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
old='''  const rdAbs=(at)=>{ if(at>=0x8000) return romAt(ctx,at);
    if(at>=RAM_N) throw new Error("模型读到 io 区 $"+hex4(at)+"（参照机那侧不是 RAM 窗，口径要改）");
    return ram[at]; };
  const wr=(at,v)=>{ if(at>=RAM_N) throw new Error("模型写进 io 区 $"+hex4(at));'''
new='''  /* 本通道只对「整条路径都留在 RAM 窗∪卡带视口内」的点立数值判据：碰到 $0800-$7FFF
   * （参照机那侧是 expansion RAM／open bus，不是本通道口径）就抛 IOFENCE，整点转观察。*/
  const rdAbs=(at)=>{ if(at>=0x8000) return romAt(ctx,at);
    if(at>=RAM_N) throw new Error("IOFENCE 模型读到 io 区 $"+hex4(at));
    return ram[at]; };
  const wr=(at,v)=>{ if(at>=RAM_N) throw new Error("IOFENCE 模型写进 io 区 $"+hex4(at));'''
assert s.count(old)==1
s=s.replace(old,new)
old2='  try{ md=execModel(ctx,ram); }catch(e){ if(/不预测/.test(e.message)) md=null; else throw e; }'
new2='''  try{ md=execModel(ctx,ram); }
  catch(e){ if(/不预测/.test(e.message)) md=null;
    else if(/^IOFENCE/.test(e.message)){ md=null; ioFence++; ioFenceLast=e.message; }
    else throw e; }'''
assert s.count(old2)==1
s=s.replace(old2,new2)
s=s.replace('let points=0,obsOnly=0,storeFaceBad=0;','let points=0,obsOnly=0,storeFaceBad=0,ioFence=0,ioFenceLast="";')
s=s.replace('gate("G2-machine-vs-model",fails.length===0,\n  "逐点机器⟺模型："+(points-obsOnly)+" 点判定，失配 "+fails.length+"；观察点 "+obsOnly);',
 'gate("G2-machine-vs-model",fails.length===0,\n  "逐点机器⟺模型："+(points-obsOnly)+" 点判定，失配 "+fails.length+"；观察点 "+obsOnly\n  +"（其中路径触及 $0800-$7FFF 而整点不判 "+ioFence+" 点，最后一条 "+ioFenceLast+"）");')
s=s.replace('gates:G,points,mismatch:fails.length,obs_only:obsOnly,store_merge:storeMerge,',
 'gates:G,points,mismatch:fails.length,obs_only:obsOnly,io_fence:ioFence,store_merge:storeMerge,')
io.open(p,"w",encoding="utf-8").write(s)
print("IOFENCE 口径 ok")
