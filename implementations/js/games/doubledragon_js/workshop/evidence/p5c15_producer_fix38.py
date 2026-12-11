#!/usr/bin/env python3
"""P5c15 生产者修复 38 · 注释里写死的"28 个操作码"三处全是旧的（纯注释件，判据零改动）

写 head.coverDomain 时顺手核了一下三个数：
  静态用到的 op ＝ 29（G0 的 OPS_USED_OP／白名单 WHITELIST.size 都是 29）
  受限模型实现到的 op ＝ 30（MODEL_OPS.size；多出来的那个在本带没有证人）
  注释里三处写的都是 28
所以这不是"差一个"的笔误，是**两个不同的量被同一句 28 糊过去了**：覆盖域（白名单）与
模型实现域本来就不是一张表，模型是超集——而 fix37 的教训刚刚说过"声明与产出必须撞上"，
注释里的写死数字就是另一种声明。

改法不是把 28 改成 29／30（那只是换一组会再次过期的数字），而是**把数量从注释里拿掉**，
只留"去哪儿读数"：G0 的注记与 golden head 的 coverDomain 三个字段。
判据、执行路径、golden 内容都不动（改完重跑闸门文本与 fix37 后逐字节相同）。
"""
import pathlib, hashlib, subprocess
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
EDITS = []
def rep(old, new, n=1): EDITS.append((old, new, n))

rep(''' *   ② 受限指令级模型（本文件 execModel：28 个操作码自己实现一遍，越界即抛）''',
''' *   ② 受限指令级模型（本文件 execModel：MODEL_OPS 里的操作码自己实现一遍，越界即抛）
 *      ★op 个数不写死在注释里（fix38：这里与另两处曾经三处都写 28，而实测静态用到 29、
 *      模型实现 30＝两个不同的量被同一个旧数字糊过去）。读数看 G0 注记与 golden head.coverDomain''')

rep('''/* ── 实现②：受限指令级模型（28 个操作码自己实现，越界即抛）───────────────────''',
'''/* ── 实现②：受限指令级模型（MODEL_OPS 内自己实现，越界即抛；个数见 head.coverDomain）──''')

rep('''/* 28 个操作码＝已入库 tools/arithshape.js 对本族四员现扫的集合（p5c15_shape.txt），
 * 不是本批新约。它是"受限模型与闭式律的覆盖域"：用到的 op 必须全在域内，
 * 否则 G2/G3..G8 的"全覆盖"不成立。 */''',
'''/* 覆盖域＝已入库 tools/arithshape.js 对本族四员现扫的集合（p5c15_shape.txt），不是本批新约。
 * 它是"受限模型与闭式律的覆盖域"：用到的 op 必须全在域内，否则 G2/G3..G8 的"全覆盖"不成立。
 * ★两个量别混（fix38）：WHITELIST＝静态用到的 op；MODEL_OPS＝模型实现到的 op（超集，
 *   多出来的那些在本带没有证人，所以它**不能**当"全覆盖"的凭据）。读数在 G0 与 head.coverDomain。*/''')

for old, new, n in EDITS:
    assert src.count(old) == n, ("锚点命中 %d 次（应 %d）：%s" % (src.count(old), n, old[:70]))
for old, new, n in EDITS: src = src.replace(old, new, n)
# 代码行里不许再有**写死的** op 个数（G0 那句是机器打印的 "+OPS_USED_OP.length+"，合法）。
# 自检写第一版时把短语本身当成违规，被 G0 的注记字符串绊倒——判据要盯"数字写死"，不是盯词。
import re
CL = [l.strip() for l in src.splitlines()
      if not l.strip().startswith(("*", "//", "/*")) and re.search(r"\d+\s*个操作码", l)]
assert not CL, "代码行里仍有写死的 op 个数：" + str(CL)
assert src.count("MODEL_OPS") >= 2 and "coverDomain" in src

after = hashlib.sha256(src.encode()).hexdigest()
p.write_text(src)
subprocess.run(["node", "--check", "tools/arithgrid.js"], check=True)
print("arithgrid.js  before", before)
print("arithgrid.js  after ", after)
assert before != after, "空操作：sha256 未变"
