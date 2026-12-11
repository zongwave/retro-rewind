#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5c15 add17 生产者：把"本带能不能鉴别开总线规则"这件读数登记进清单。

本件与 add16 同形：不改 tools/arithgrid.js。零改动不是口头声明——PASS1 从清单权威行现读期望值
逐条比对（期望值不手抄，add16b 刚为手抄错过一次），只要通道或 add16 那两件被动过就拒跑。
两趟式：PASS1 前置（现场＝权威行、清单尚无 add17 段、两件新产物哈希与预期一致）；
PASS2 形状（追加后整份清单自审失配 0；本件自己的哈希行随后一趟补登记，指向最终落盘的内容）。
"""
import hashlib, io, os, re, sys

W = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CHK = os.path.join(W, "evidence", "p5c15_checksums.txt")
ME = os.path.abspath(__file__)
UNCHANGED = ["tools/arithgrid.js", "tapes/dd2_arith_grid_v1.jsonl", "tapes/dd2_arith_grid_v1.gate.txt",
             "evidence/p5c15_gate.txt", "tools/openbus_lineage_falsify.js",
             "evidence/p5c15_add14_falsify.txt", "tools/io_fence_beyond_probe.js",
             "evidence/p5c15_add16_probe.txt", "evidence/p5c15_producer_add16.py",
             "evidence/p5c15_producer_add16b.py"]
NEW_FILES = {"tools/openbus_rule_discriminate.js": "aea46a7c",
             "evidence/p5c15_add17_probe.txt": "31c95000"}

BLOCK = r'''# ── add17＝本带**能不能**鉴别"io 读回值是哪条规则给的（openbus_rule_discriminate；通道一字未动）
# 动机＝add16 那条"开总线读数＝上一条事务驱动的值"是 8/8 吻合，可本带这 8 次 io 读全落在 $4000..$4005，
#   而读回值**全是 $40**——$40 又正好是这些地址自己的高字节。一条规则在本带没有对手，它的"验证通过"
#   就只是**还没被试过第二次**；把这种规则写进通道＝把一个没有对手的说法当规则。
# 做法＝复制工具→只加记账（读的那一瞬间顺手记下每条候选规则的预测值，候选里唯一允许看实读值的是
#   正对照 oracle）→跑两遍（第二遍把 addrHi 的来源整个换成 prev.value）。正解那遍 21 条闸门全绿
#   ＝记账零侧效；两份产物落系统临时目录，tapes/ 未写。
# ★读数一·三条候选在本带都没有对手：latchPrev（G19 口径）／dataBusPre（G13 口径）／addrHi（被读址高字节）
#   各自 8/8，预测序列全是 40×8。addrHi 与 latchPrev 给出不同预测的次数＝0；把 addrHi 的实现整个换成
#   prev.value 再跑一遍，addrHi 的预测序列**逐条一动不动**＝本带从来没检验过这个来源，两者可以互换。
# ★读数二·候选不是别名（否则整件白跑）：addrLo 0/8、aReg 0/8、prevWr 1/8、zero 0/8、pull 0/8，
#   彼此有区分力的规则对 25 对；正对照 oracle 8/8＝比较机制没坏。
# ★读数三·这**不推翻 add14**：G19 那条证的是"比事务流复算"与"比 dataBus"是两条独立实现的通道
#   （offByOne 错法红一个绿一个）。本件证的是另一件事——在本带这两个量**取值相同**。所以"G19 8/8"
#   不能读成"上一条事务值这条规则被独立验证过"：本带没有任何数据能把它们分开。
# ★对①②两条通道语义变更的直接影响：判定加第二级（②单边 vs 机器）或让③长出总线历史，都得先写下一条
#   开总线规则；而本带给不出选哪条的依据。⇒ 前置任务不是改判定形状，是**找一条能让 addrHi 与
#   latchPrev 分手的观测带**（流基址指向非 $40 高字节、或读到真会驱动总线的外设口），那是取证带的扩展。
# ★本件自己绊了三处，其中一处是新的缺陷形状：① 产物名起成 .jsonl.golden 被工具自己的 --out 形状门
#   崩掉（两遍全崩、闸门一条没印出来）；② 来源敏感性自检第一版写 (prev.value>>8)&0xff——一个字节右移
#   8 位恒为 0，是退化表达式，不但测不出"换来源读数动不动"，还会反过来印出"本带确实检验过来源"这种
#   **假证人**：★反向验证件自己也能造出假证人，自检的表达式必须核"它真的依赖那个来源"；
#   ③ 两次按缩进猜锚点猜错（一次 AssertionError、一次把跨行字符串的引号拆断，靠语法门拦下）。
# 现场读数：8 条记录，地址集合 [$4005 $4001×4 $4002 $4000 $4003]，读回值集合 [$40]；两跑读数逐字节
#   相同；无临时件残留；十件现场哈希＝清单权威行（含 add16 那四件）。本件不进闸门表。
# 下一批候选：① 找让 addrHi 与 latchPrev 分手的带（本批读数是它的立项依据）；② 判定加第二级、
#   ③ 长出总线历史——都排在这条之后；③ HANDOFF 是否压缩仍由用户定。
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
OWN = "evidence/p5c15_producer_add17.py"
if "add17＝本带**能不能**鉴别" in old and sha(ME) not in old:
    io.open(CHK, "a", encoding="utf-8").write(sha(ME) + "  " + OWN + "\n")
    print("已登记本生产者自己的哈希行（add17 段上一趟已落盘，这一趟不重复改注记）")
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
if "add17＝本带**能不能**鉴别" in old:
    pre.append("清单里已有 add17 段＝本件不幂等")
if pre:
    print("PASS1 拒跑：前置不成立")
    die(pre)
print("PASS1 前置成立：十件现场哈希＝清单权威行（期望值现读）；两件新产物哈希与预期一致；清单尚无 add17 段")

new = old.rstrip("\n") + "\n" + BLOCK.rstrip("\n") + "\n"
for rel in ["tools/openbus_rule_discriminate.js", "evidence/p5c15_add17_probe.txt"]:
    new += sha(os.path.join(W, rel)) + "  " + rel + "\n"
io.open(CHK, "w", encoding="utf-8").write(new)
print("已追加 add17 段＋2 条哈希行；清单 " + str(len(old.encode("utf-8"))) + "B → "
      + str(len(new.encode("utf-8"))) + "B（删除行 "
      + str(len([1 for l in old.split("\n") if l and l not in new.split("\n")])) + "）")
n, mis = audit(new)
print("PASS2 自审：" + str(n) + " 条权威哈希行，失配 " + str(len(mis)))
if mis:
    die(mis)
