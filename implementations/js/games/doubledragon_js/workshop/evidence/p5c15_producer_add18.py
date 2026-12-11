#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5c15 add18 生产者：把"长带上 io 读回值到底谁能解释"这件读数登记进清单。

本件与 add16/add17 同形：不改 tools/arithgrid.js。零改动不靠口头——PASS1 从清单权威行现读期望值
逐条比对（期望值不手抄），通道或前两件被动过就拒跑。
★本件另加一条新槛：注记里引用的**每一个读数**都以子串形式回到产物里现核（QUOTE）。add16b 的教训是
哈希不许手抄；同一件事对数字一样成立——注记里的数字抄错一位，比没写数字更糟。
两趟式：PASS1 前置（现场＝权威行、清单尚无 add18 段、三件新产物哈希与预期一致、两件读数各自成形）；
PASS2 形状（追加后整份清单自审失配 0）；本件自己的哈希行由第二趟补登记，再跑必须拒。
"""
import hashlib, io, os, re, sys

W = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CHK = os.path.join(W, "evidence", "p5c15_checksums.txt")
ME = os.path.abspath(__file__)
SURVEY = "evidence/p5c15_add18_survey.txt"
SHORT = "evidence/p5c15_add18_shortband_fail.txt"
UNCHANGED = ["tools/arithgrid.js", "tapes/dd2_arith_grid_v1.jsonl", "tapes/dd2_arith_grid_v1.gate.txt",
             "evidence/p5c15_gate.txt", "tools/openbus_lineage_falsify.js",
             "evidence/p5c15_add14_falsify.txt", "tools/io_fence_beyond_probe.js",
             "evidence/p5c15_add16_probe.txt", "evidence/p5c15_producer_add16.py",
             "evidence/p5c15_producer_add16b.py", "tools/openbus_rule_discriminate.js",
             "evidence/p5c15_add17_probe.txt", "evidence/p5c15_producer_add17.py"]
NEW_FILES = {"tools/io_band_survey.js": "b87833a0", SURVEY: "c2926d93", SHORT: "5eb399e7"}
# 注记里出现过的读数，逐个回产物里现核（抄错一位就拒跑）
QUOTE = [
    "带长] 本次带长 12000 帧／带最长 60000 帧＝20.0%",
    "输入首个差异帧 2604",
    "不同帧数 首帧 2604／共 8750 帧（分母 12000）",
    "io 带 [$2000,$4017] 读 182643 次，唯一址 4 个",
    "io 带 [$2000,$4017] 读 207633 次，唯一址 4 个",
    "带内 poke 12/12 根，带外 0 根",
    "prev     吻合  107160/182643",
    "prev     吻合  130311/207633",
    "addrHi   吻合  107160/182643",
    "addrLo   吻合      18/182643",
    "addrLo   吻合     156/207633",
    "prev|addrHi       不同       0/182643",
    "prev|addrHi       不同       0/207633",
    "的 io 读＝182643/182643 条（100.0%）",
    "的 io 读＝207633/207633 条（100.0%）",
    "本带有 75483 条反例（占 41.3%）",
    "本带有 77322 条反例（占 37.2%）",
    "$2002（66775 条反例／共 67549 读）",
    "$2007（1829 条反例／共 1846 读）",
    "$4016（8619 条反例／共 69216 读）",
    "全程能被\"上一条事务值\"解释的址：$4017",
]
HEAD_MARK = "add18＝把 add17 那句\"本带鉴别不了\"搬到 12,000 帧长带上量"

BLOCK = r'''# ── add18＝把 add17 那句"本带鉴别不了"搬到 12,000 帧长带上量（io_band_survey；通道一字未动）
# 动机＝add17 的整带只有 8 次 io 读、全在 $4000..$4005、读回值全 $40，三条规则谁都没有对手。留下的
#   问题不是"这条规则对不对"，而是"它在哪些址上有对手"。长带回放里 CPU 每帧都要摸 PPU／手柄口，
#   那些址上的读回值就是候选对手。本件不判定、不进闸门表、不碰通道，也不写 tapes/。
# ★读数一·"读回值＝上一条事务值"作为**无条件命题**被否证：两盘 io 读 182,643 / 207,633 次，唯一址
#   四个（$2002 $4016 $4017 $2007）；反例 75,483 条（41.3%）/ 77,322 条（37.2%）。反例集中在 $2002
#   （PPU 状态，66,775/67,549 全反）与 $2007（PPU 数据，1,829/1,846），另有 $4016 的 $41×6,879 条
#   （手柄位）——设备在应答的址，前一笔的值不算。⇒ 通道里那句 prose 只能写成带条件规则。
# ★读数二·add17 那个"分不清来源"**没解决，而且原因第一次被量出来**：prev 与 addrHi 在两盘上分手
#   0 条（0/182,643、0/207,633）。机理是实测不是推断——"紧邻前一笔正是 pc−1 处那次取指、取回的又
#   正是本址高字节"的 io 读占 100.0%（182,643/182,643；207,633/207,633）。绝对寻址的 io 读，紧邻的
#   前一笔天然就是操作数高字节那一笔取指 ⇒ 两派同预测是结构后果，不是这条带的运气。要让它们分手，
#   必须让前一笔不是那次取指（写后立即读／变址跨页／读被 IRQ 插在两条指令之间），换观测带撞不出来。
# ★读数三·"多盘"这次是机器判据不是文件名：两盘输入首差帧 2604，io 事件流（逐帧次数＋(址,值)滚动
#   哈希）不同 8,750/12,000 帧，advL4 的 12 根 poke 全落带内且落点经总线读路核过。30 帧短带里两盘
#   读数逐字相同——那不是巧合而是输入逐帧相同，所以本件把"输入首差帧必须在带内＋io 事件流必须不同"
#   写成断言：短带跑它直接 FAIL（读数留档在 p5c15_add18_shortband_fail.txt，rc=1）。
# ★其它对照：addrLo 只有 18/182,643 与 156/207,633 吻合，zero/pull 两条常数负对照分别 11,630/20
#   与 11,689/158，正对照 oracle 两盘都 100%＝比较机制没坏。$4000..$4005 子集在自然回放里 0 次读
#   ＝与 add17 的交叉核对**不适用**（既不当证据也不算反证），这句话由工具自己印出来。
# ★对通道决策的影响：prev 与 addrHi 之间，本程序给不出裁判 ⇒ "②只到 io 栅栏"应当明写成通道边界，
#   而不是硬挑一条规则；判定加第二级／让③长出总线历史这两条路，前置条件都是"先有一个能分开庭审的
#   现场"，本批把它的形状写清楚了（不是换带，是换寻址方式或换事务次序）。
# ★本件自己绊了四处，两处是新的缺陷形状：① 磁带 poke 被写进 m.cpu.mem——那个对象不存在。30/600 帧
#   自测一路绿，因为 advL4 第一根 poke 在第 6334 帧；崩掉之后两遍输出都是**空文件**，cmp 照样报
#   "逐字节相同"⇒ 新纪律：自测带必须覆盖被声称的那条路径，cmp 之前先核输出非空；
#   ② 规则预测器查表时 addrHi/addrLo 落进只含 zero/pull 的常数表，取到 undefined ⇒ 恒不命中，
#   印出"址高字节 吻合 0/105,485""全程能被址高字节解释的址：（无）"这种**假否证**（add17 那条
#   (prev.value>>8)&0xff 恒 0 的孪生形状：退化表达式会反过来造证人）⇒ 现由六例合成行自检
#   ＋"区分力计数⟺总分不吻合"逐规则互校钉住；③ RULE_PAIRS 是扁平 15 项却拿 RULES 下标去索引，
#   键名错位使同一键被重复累加，印出"不同 46,865/12,431"这种分母比分子小的读数；④ 头注里那句
#   "12,000 帧是 70 万个对象、正式帧数先撞内存"是没测过的推断，真崩的是 poke——现改成两点标定
#   （66MB@1 帧→122MB@1200 帧，外推 0.6GB 并明写是外推值），聚合版实测 rss 104MB／峰值 104MB。
# 现场读数：evidence/p5c15_add18_survey.txt（182 行；同参数两跑 19,175 字节逐字节相同，重跑命令印在
#   第一行；计时与 rss 走 stderr，不进产物）。措辞修正前后各跑一遍，数值行逐行相同、只有判读那三行
#   由 diff 证明被改写＝改的是说法不是样本。三件现场哈希＝清单权威行；本件不进闸门表。
# 下一批候选：① 造"前一笔不是取指的 io 读"（写后立即读／变址跨页／IRQ 插在取指与读之间）——这是
#   prev vs addrHi 唯一可能的裁判；② 判定加第二级、③ 长出总线历史仍排在这条之后；
#   ③ HANDOFF 是否压缩仍由用户定。
'''

def sha(p):
    return hashlib.sha256(io.open(p, "rb").read()).hexdigest()

def die(ms):
    for m in ms:
        print("  · " + m)
    sys.exit(1)

def audit(txt):
    n = 0
    mis = []
    for line in txt.split("\n"):
        m = re.match(r"^([0-9a-f]{64})  (\S+)$", line)
        if not m:
            continue
        n += 1
        p = os.path.join(W, m.group(2))
        if not os.path.exists(p):
            mis.append("缺席 " + m.group(2))
        elif sha(p) != m.group(1):
            mis.append("失配 " + m.group(2))
    return n, mis

old = io.open(CHK, encoding="utf-8").read()
OWN = "evidence/p5c15_producer_add18.py"
if HEAD_MARK in old and sha(ME) not in old:
    io.open(CHK, "a", encoding="utf-8").write(sha(ME) + "  " + OWN + "\n")
    print("已登记本生产者自己的哈希行（add18 段上一趟已落盘，这一趟不重复改注记）")
    n, mis = audit(io.open(CHK, encoding="utf-8").read())
    print("PASS2 自审：" + str(n) + " 条权威哈希行，失配 " + str(len(mis)))
    if mis:
        die(mis)
    sys.exit(0)

pre = []
rec = {}
for line in old.split("\n"):
    m = re.match(r"^([0-9a-f]{64})  (\S+)$", line)
    if m:
        rec[m.group(2)] = m.group(1)
for rel in UNCHANGED:
    if rel not in rec:
        pre.append("不在权威行里，无从对照：" + rel)
    elif sha(os.path.join(W, rel)) != rec[rel]:
        pre.append("文件被动过：" + rel + " 清单 " + rec[rel][:8] + " 现场 " + sha(os.path.join(W, rel))[:8])
for rel, want in NEW_FILES.items():
    if not os.path.exists(os.path.join(W, rel)):
        pre.append("新产物缺席：" + rel + "（登记的是已写完的件，不是计划中的件）")
    elif not sha(os.path.join(W, rel)).startswith(want):
        pre.append("新产物与预期不符：" + rel + " 期望 " + want + " 现场 " + sha(os.path.join(W, rel))[:8]
                   + "＝件在生产者写完后又改过，清单会登记追不上现场的哈希")
# 两件读数的形状：一件必须全绿，一件必须**红在那两条独立性断言上**
sp = os.path.join(W, SURVEY)
if os.path.exists(sp):
    txt = io.open(sp, encoding="utf-8").read()
    if "本件 PASS" not in txt:
        pre.append("长带读数里没有\"本件 PASS\"＝它自己就没通过，不能登记成结论")
    for line in txt.split("\n"):
        if line.startswith("  FAIL  "):
            pre.append("长带读数里有红断言：" + line.strip())
    for q in QUOTE:
        if q not in txt:
            pre.append("注记引用的读数在产物里找不到：" + q)
    for tag in ["════ 带 tape_bot10.json", "════ 带 tape_advL4.json"]:
        if tag not in txt:
            pre.append("长带读数缺一条盘的段落：" + tag)
tp = os.path.join(W, SHORT)
if os.path.exists(tp):
    txt2 = io.open(tp, encoding="utf-8").read()
    if "本件 PASS" in txt2:
        pre.append("短带件竟然全绿＝那两条独立性断言根本不咬，反向验证不成立")
    reds = [l for l in txt2.split("\n") if l.startswith("  FAIL  ")]
    if len(reds) != 2 or "两盘输入在带内必须真的分岔" not in reds[0] or "io 事件流在带内必须真的不同" not in reds[1]:
        pre.append("短带件红的不是那两条独立性断言（实测 " + str(len(reds)) + " 条红）＝反向验证形状不对")
    if "--frames 30" not in txt2:
        pre.append("短带件没印出它自己的参数 --frames 30＝读者无法重放")
if HEAD_MARK in old:
    pre.append("清单里已有 add18 段＝本件不幂等")
if pre:
    print("PASS1 拒跑：前置不成立")
    die(pre)
print("PASS1 前置成立：十三件现场哈希＝清单权威行（期望值现读）；三件新产物哈希与预期一致；"
      "长带读数全绿且注记引用读数逐个命中；短带件红在那两条独立性断言上；清单尚无 add18 段")

new = old.rstrip("\n") + "\n" + BLOCK.rstrip("\n") + "\n"
for rel in ["tools/io_band_survey.js", SURVEY, SHORT]:
    new += sha(os.path.join(W, rel)) + "  " + rel + "\n"
io.open(CHK, "w", encoding="utf-8").write(new)
print("已追加 add18 段＋3 条哈希行；清单 " + str(len(old.encode("utf-8"))) + "B → "
      + str(len(new.encode("utf-8"))) + "B（删除行 "
      + str(len([1 for l in old.split("\n") if l and l not in new.split("\n")])) + "）")
n, mis = audit(new)
print("PASS2 自审：" + str(n) + " 条权威哈希行，失配 " + str(len(mis)))
if mis:
    die(mis)
