"""P5c15 生产者修复 25 · fix24 里的 plantMachine 是个**假实验**：存写表被写成空表

fix24 为了让扰动跑在「含阴影的那份 RAM」上，新写了一个 plantMachine()，
但它里的 `storesOf()` 我图省事写成 `return []`。
后果不是报错，是**判据静默变松**：探针签名 = cls/steps/adv/出口 A,X,Y/status/合并存写表，
存写表恒空 ⇒「只改了写入值、出口寄存器没变」那类扰动全部判成无反应
⇒ vary 方向大面积假报警（好在是假报警不是假通过），dead 方向同时变松——
本来该看见的反应看不见，就是「没读」被凭空坐实。
**这类错比崩溃危险得多：工具全绿，判据却是空的。**

自查方式（下一批可直接套）：任何「另写一份跑机器／另写一份取签名」的函数，
必须回答一句「它和正路取的是不是同一批观测量」。本例答案是否——
正路 execMachine 逐站点记 stores，我这份一条都不记。

修法＝不另写驱动，改成 execMachine(ctx, ramPre) 接受**已种好的 RAM**：
扰动实验与主网格共用同一条执行与取数路径，不存在两份口径。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()

def sub(old, new, tag):
    global src
    assert src.count(old) == 1, "锚点数 != 1: " + tag
    src = src.replace(old, new, 1)

i = src.index("/* 在**已经种好**的 ram 上跑参照机")
j = src.index("function probePoint(k,over){")
src = src[:i] + src[j:]

sub('function execMachine(ctx){ const m=MEMBER_SPEC.find((x)=>x.k===ctx.k);\n'
    '  const ram=Uint8Array.from(new Uint8Array(RAM_N)); const pl=plant(ram,ctx);',
    '/* ramPre＝外部已经种好的 RAM（扰动实验要带阴影，见 fix24/fix25）。\n'
    ' * 只换「种」这一步：执行与取数路径与主网格完全同源，不许另写一份驱动。*/\n'
    'function execMachine(ctx,ramPre){ const m=MEMBER_SPEC.find((x)=>x.k===ctx.k);\n'
    '  const ram=ramPre?ramPre:Uint8Array.from(new Uint8Array(RAM_N));\n'
    '  const pl=ramPre?plan(ctx):plant(ram,ctx);', "execmachine_ram")

sub("""  const ram2=Uint8Array.from(new Uint8Array(RAM_N)); plant(ram2,c2);
  shadowPlant(ram2,base.ctx,cls);
  return plantMachine(c2,ram2); }""",
    """  const ram2=Uint8Array.from(new Uint8Array(RAM_N)); plant(ram2,c2);
  shadowPlant(ram2,base.ctx,cls);
  return probeSig(execMachine(c2,ram2)); }""", "perturbed_sig")
sub("""        const ramS=Uint8Array.from(new Uint8Array(RAM_N)); plant(ramS,base.ctx);
        shadowPlant(ramS,base.ctx,cls);
        if(plantMachine(base.ctx,ramS)!==base.sig) PERTSTAT.shadowBaseBad++; }""",
    """        const ramS=Uint8Array.from(new Uint8Array(RAM_N)); plant(ramS,base.ctx);
        shadowPlant(ramS,base.ctx,cls);
        if(probeSig(execMachine(base.ctx,ramS))!==base.sig) PERTSTAT.shadowBaseBad++; }""", "shadow_selfcheck")
after = hashlib.sha256(src.encode()).hexdigest(); assert before != after
p.write_text(src)
print("before=" + before[:16] + " after=" + after[:16])
