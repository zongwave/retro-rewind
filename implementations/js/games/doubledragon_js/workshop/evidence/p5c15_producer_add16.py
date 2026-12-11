#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5c15 add16 生产者：把代价测量件登记进清单。

★这一件与前面几件不同：它**不改** tools/arithgrid.js。add15 之后那条候选写的是
  「要么让②在 io 栅栏后续跑、要么把『②只到栅栏』明写成通道边界——两者都要先动
   LAWBAD.domain＝通道语义变更，得单独一批说清代价再动」。本件负责"说清代价"，
  于是它对通道的改动必须是零——这个零不是口头声明，是 PASS1 里的哈希前置断言：
  只要通道六件里有任何一件被本批动过，生产者直接拒绝跑。

两趟式（沿用本批次纪律）：
  PASS1 验前置：通道六件哈希＝add15 入库态；清单里还没有 add16 段；两件新产物哈希＝预期。
  PASS2 验形状：追加之后整份清单自审（每条权威哈希行逐条核文件实际哈希），失配必须为 0。
生产者的 OLD/NEW 块一律 raw 三引号（清单文本里有反斜杠与 JS 片段）。
"""
import hashlib, io, os, re, sys

W = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))   # workshop 根
CHK = os.path.join(W, "evidence", "p5c15_checksums.txt")
ME = os.path.abspath(__file__)

# ── 通道六件：本批一律不许动。★期望值**不写死在本件里**，从清单的权威哈希行现读——
# 生产者第一趟跑就被自己这条抓了一次：手抄的 golden 前缀少了一位（167e2a63 ↔ 现场 167e2f93），
# 于是"验零改动"的前置断言先去红了一个根本不存在的改动。写死读数这条缺陷形状连前置断言都污染。
UNCHANGED = [
    "tools/arithgrid.js",
    "tapes/dd2_arith_grid_v1.jsonl",
    "tapes/dd2_arith_grid_v1.gate.txt",
    "evidence/p5c15_gate.txt",
    "tools/openbus_lineage_falsify.js",
    "evidence/p5c15_add14_falsify.txt",
]
# ── 本批两件新产物：哈希＝写完它们时的值（改了就重跑本件，别改清单里的旧哈希）──
NEW_FILES = {
    "tools/io_fence_beyond_probe.js": "6bd1db4f",
    "evidence/p5c15_add16_probe.txt": "1a9522c7",
}

BLOCK = r'''# ── add16＝代价测量件：让实现②越过 io 栅栏按开总线读数续跑，究竟要付什么（通道一字未动）
# 问题从 add15 的候选来：那条写的是"要么让②在栅栏后续跑、要么把『②只到栅栏』明写成通道边界——
#   两者都要先动 LAWBAD.domain＝通道语义变更，得单独一批说清代价再动"。本件只做"说清代价"这一半：
#   tools/arithgrid.js／golden／闸门文本／G1..G20 判据全部逐字节未动（跑前跑后各核一次，见下）。
# 做法＝复制工具→临时副本改五处（M1 模型 io 栅栏改成"按上一条事务驱动值返回并续跑"；M3 续跑失败
#   改成照记不崩＋首条 io 读数按 ioPred 形状交给 G20；M5 在 one() 把 md 置 null **之前**摘出口现场；
#   M0/M2/M4 记账与清零）→跑三遍：baseline／beyond／control（开总线读数故意写 0）。
# ★读数一·接上②技术上够：beyond 那遍模型把机器 8 次 io 读**整条**复算出来（址＋值逐次全对，
#   4/4 点吻合，锁存来源每条都是 read$002a），且 4/4 跑到出口、出口现场十列与机器全同
#   ＝那 4 点"不判"不是因为②算不出来。control 0/4，且读数写 0 之后**后续 io 址都变了**
#   （k3 读到 $4003 而非 $4002、k4 读到 $4005 而非 $4003）＝io 读数会反过来决定后面读到哪个 io 址。
# ★读数二·代价可以精确写：闸门红集合 baseline 0/21 → beyond 2/21，新增红的正是预言那两条——
#   G2-machine-vs-model（"两份独立实现连『能不能算』都不一致的点 4"）与 G20-io-lineage-model-side
#   （"观察点 k1..k4 不是 law 与 model 同时 IOFENCE"）＝这条不变量的代价＝这两条闸门换一种说法。
# ★读数三·光接②不产生判定点：末行 points/判定/观察 三列一字未动（14212/14208/4）＝一条判定要
#   两份实现同时给出口码，而③（闭式律）没有总线历史这个输入。⇒ 下一批要选的不是"接不接②"，
#   而是"给判定加第二级（②单边 vs 机器）"还是"让③也长出总线历史（82 列加一列）"。
# ★边界（不许说过头）：以上只在当前观测带（4 点 8 读）成立，"开总线读数＝上一条事务值"换带会不会变，
#   本件没有证据；M3 的"照记不崩"是**探针对自己的放宽**，不是对通道的建议；本件不进闸门表。
# 探针绊了三处并如实修（形状都在清单既有缺陷清单里）：① 塞给 G20 的预测对象缺 tx 字段⇒整遍跑崩在
#   hex4(undefined)；② md 被置 null 那句跑在 IO_LINK.push 前面，不提前摘就永远拿到 null（"到出口"
#   能报而"差哪几列"永远印不出）；③ 断言把"闸门红的权威退出码 rc=1"当成崩溃，又把 cmp 结果里不存在
#   的 mdo 字段当证据（hand/h 那一族）。另删一条在汇总行缺失时恒真的占位断言（假可证伪）。
# 现场读数：baseline 21/21 全绿；beyond 19/21（红 G2、G20）；control 19/21；本件 rc=0；两跑读数
#   逐字节相同；点行 14,212 条与 add13 之前那版基准 cmp 相同；tapes/ 两份哈希跑前跑后未变。
# 零改动直证（前缀）：工具 5a579920／golden 167e2a63／闸门文本 cb13bd9f／证据闸门文本 259538ce／
#   反向验证件 aab7cd88／其读数 5b07ff29——六件跑前跑后同哈希，本批没有任何一件被改写。
# 下一批候选：① 判定加第二级（②单边 vs 机器）——仍属通道语义变更，但代价现在有账可查；
#   ② 让③长出总线历史＝第三条实现的口径要重写，代价比①大；③ HANDOFF 是否压缩仍由用户定。
'''

def sha(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()

def die(msgs):
    for m in msgs:
        print("  · " + m)
    sys.exit(1)

# ── PASS1：前置断言 ────────────────────────────────────────────────────────────
old = io.open(CHK, encoding="utf-8").read()
pre = []
audit_pat = re.compile(r"^([0-9a-f]{64})  (\S+)$")
recorded = {}
for line in old.split("\n"):
    m = audit_pat.match(line)          # 注释行以 # 开头，天然不匹配＝旧哈希注释不参与
    if m:
        recorded[m.group(2)] = m.group(1)
for rel in UNCHANGED:
    p = os.path.join(W, rel)
    if rel not in recorded:
        pre.append("通道文件不在清单权威行里，前置断言没依据：" + rel)
        continue
    got = sha(p)
    if got != recorded[rel]:
        pre.append("通道文件被本批动过：" + rel + " 清单记 " + recorded[rel][:8] + " 现场 "
                   + got[:8] + "＝add16 声明『零改动』，改动即撤件重做")
for rel, want in list(NEW_FILES.items()):
    p = os.path.join(W, rel)
    if not os.path.exists(p):
        pre.append("新产物缺席：" + rel + "（本件登记的是已写完的件，不是计划中的件）")
        continue
    got = sha(p)
    if not got.startswith(want):
        pre.append("新产物哈希与清单预期不符：" + rel + " 期望前缀 " + want + " 实测 " + got[:8]
                   + "＝件在生产者写完后又改过，清单会登记一个追不上现场的哈希")
if "add16＝代价测量件" in old:
    pre.append("清单里已经有 add16 段＝本件不幂等，重复追加会给出两份互相矛盾的读数")
if pre:
    print("PASS1 拒跑：前置不成立")
    die(pre)
print("PASS1 前置成立：通道六件哈希＝清单权威行（期望值现读，不是手抄）；两件新产物哈希与预期一致；"
      "清单尚无 add16 段")

# ── 追加 ───────────────────────────────────────────────────────────────────────
lines = [old.rstrip("\n") + "\n"]
lines.append(BLOCK.rstrip("\n") + "\n")
for rel in ["tools/io_fence_beyond_probe.js", "evidence/p5c15_add16_probe.txt",
            "evidence/p5c15_producer_add16.py"]:
    p = os.path.join(W, rel) if not rel.endswith("producer_add16.py") else ME
    lines.append(sha(p) + "  " + rel + "\n")
new = "".join(lines)
io.open(CHK, "w", encoding="utf-8").write(new)
print("已追加 add16 段＋3 条哈希行；清单 " + str(len(old.encode("utf-8"))) + "B → "
      + str(len(new.encode("utf-8"))) + "B（纯追加，删除 "
      + str(len([1 for l in old.split("\n") if l not in new.split("\n")])) + " 行）")

# ── PASS2：整份清单自审（权威哈希行逐条核实际文件）────────────────────────────
pat = re.compile(r"^([0-9a-f]{64})  (\S+)$")
audit = 0
mis = []
for line in new.split("\n"):
    m = pat.match(line)          # 注释行以 # 开头，天然不匹配＝历史注释里的旧哈希不动
    if not m:
        continue
    audit += 1
    p = os.path.join(W, m.group(2))
    if not os.path.exists(p):
        mis.append("清单指向的文件不存在：" + m.group(2))
    elif sha(p) != m.group(1):
        mis.append("哈希对不上：" + m.group(2) + "（清单 " + m.group(1)[:8] + " 实际 " + sha(p)[:8] + "）")
print("PASS2 自审：" + str(audit) + " 条权威哈希行，失配 " + str(len(mis)))
if mis:
    die(mis)
