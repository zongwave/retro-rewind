import io
# P5c14 补丁 1：重写 execMachine 的主循环。
# 第一版有三处自己写给自己的坑：
#  ① steps 在预算检查与步后各加一次 ⇒ 每步计两次（机器侧 steps 恒为模型两倍，会被 G-N6 抓到）；
#  ② minSp 的比较式 `cpu.sp>0xf0&&minSp>cpu.sp` 是多余的半截逻辑，低 sp 时反而漏更新；
#  ③ 留了两段占位 if（`retSp===null&&pcs[...]===m.jsr` 与 `minSp=minSp`），什么也不做却让人
#     以为「栈平衡已经在这里判了」——判据挪进 N10，占位删掉。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
i=s.index("  let steps=0,minSp=ctx.sp&0xff")
j=s.index("/* ── 模型", i) if "/* ── 模型" in s[i:] else s.index("const spAfterPush")
old=s[i:s.index("  const spAfterPush")]
new='''  let steps=0,minSp=ctx.sp&0xff,cls="budget",adv=null,xtgt=null,hops=0;
  let sObs=null,rowObs=null,retSp=null,retP=null,returned=false;
  const pcs=[],stores=[];
  for(;;){ const pc=cpu.pc&0xffff;
    if(!IN_RANGE(pc)){ cls="left"; xtgt=pc; break; }
    if(pc===0xb139){ if(returned){ cls="ret"; adv=cpu.a; xtgt=pc; break; }
      if(++steps>STEP_BUDGET){ cls="budget"; xtgt=pc; break; }
      hops++; pcs.push(pc); cpu.step();
      if(cpu.sp<minSp) minSp=cpu.sp; continue; }
    if(++steps>STEP_BUDGET){ cls="budget"; xtgt=pc; break; }
    if(cpu.crashed){ cls="crash"; xtgt=pc; break; }
    /* 两处**机器侧独立读数**：进派发头那一刻的 $29:$2A（＝切过去的子流指针），
     * 以及 `asl` 之前那一刻的 A（＝子流行首字节）。N8 用它们对拍派生律。*/
    if(pc===0xae66&&sObs===null) sObs=mem[0x29]|(mem[0x2a]<<8);
    if(pc===0xae6a&&rowObs===null) rowObs=cpu.a;
    if(pc===K0){ const lo=mem[0x100+((cpu.sp+1)&0xff)],hi=mem[0x100+((cpu.sp+2)&0xff)];
      if(!returned&&(lo|(hi<<8))+1===m.ret) returned=true; }
    if(pc===m.ret&&returned&&retSp===null){ retSp=cpu.sp; retP=mem[0x29]|(mem[0x2a]<<8); }
    pcs.push(pc);
    const so=storeOf(pc,cpu);
    cpu.step();
    if(so) stores.push(so);
    if(cpu.sp<minSp) minSp=cpu.sp; }
  setPrg(pgSave);
  const wface=faceOf0(snap,mem.subarray(RAM_LO,RAM_LO+RAM_N));
  return {cls,steps,adv,xtgt,hops,minSp,returned,sObs,rowObs,retSp,retP,pcs,stores,wface,
    status:cpu.status,sp:cpu.sp,a:cpu.a,x:cpu.x,y:cpu.y,
    p29:mem[0x29],p2a:mem[0x2a],p2b:mem[0x2b],p2c:mem[0x2c],
    pEntry29:ctx.p29,pEntry2a:ctx.p2a,spEntry:ctx.sp&0xff}; }
'''
assert s.count(old)>0
s=s[:i]+new+"\n"+s[s.index("/* ── 模型"):] if "/* ── 模型" in s else s[:i]+new+s[j:]
io.open(p,"w",encoding="utf-8").write(s)
print("execMachine 主循环重写 ok")
