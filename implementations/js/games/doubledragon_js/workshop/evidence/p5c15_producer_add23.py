#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5c15 add23 生产者：把"观测带地图"登记进清单。

与 add16..add22 同形：不改 tools/arithgrid.js。零改动不靠口头——PASS1 从清单权威行现读期望值逐条
比对（期望值不手抄），通道或前几件被动过就拒跑。UNCHANGED＝add22 那份 30 件（从 add22 生产者现读，不手抄）
＋add22 自己的三件＝33 件。
两趟式：PASS1 前置（现场＝权威行、清单尚无 add23 段、两件新产物哈希与预期一致、读数全绿且成形）；
PASS2 形状（追加后整份清单自审失配 0）；本件自己的哈希行由第二趟补登记，再跑必须拒。
★QUOTE 沿用 add18 立下的槛：注记里引用的每个读数都以子串回产物现核，抄错一位拒跑。
"""
import hashlib, io, os, re, sys

W = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CHK = os.path.join(W, "evidence", "p5c15_checksums.txt")
ME = os.path.abspath(__file__)
PAD = "evidence/p5c15_add23_bandmap.txt"
TOOL = "tools/band_survey_pad2007.js"
UNCHANGED = ["tools/arithgrid.js", "tapes/dd2_arith_grid_v1.jsonl",
             "tapes/dd2_arith_grid_v1.gate.txt", "evidence/p5c15_gate.txt",
             "tools/openbus_lineage_falsify.js", "evidence/p5c15_add14_falsify.txt",
             "tools/io_fence_beyond_probe.js", "evidence/p5c15_add16_probe.txt",
             "evidence/p5c15_producer_add16.py", "evidence/p5c15_producer_add16b.py",
             "tools/openbus_rule_discriminate.js", "evidence/p5c15_add17_probe.txt",
             "evidence/p5c15_producer_add17.py", "tools/io_band_survey.js",
             "evidence/p5c15_add18_survey.txt", "evidence/p5c15_add18_shortband_fail.txt",
             "evidence/p5c15_producer_add18.py", "tools/io_prev_disambiguate.js",
             "tools/io_prev_disambiguate_negctl.js", "evidence/p5c15_add19_probe.txt",
             "evidence/p5c15_add19_negctl.txt", "evidence/p5c15_producer_add19.py",
             "tools/io_source_census.js", "evidence/p5c15_add20_census.txt",
             "tools/io_source_census_negctl.js", "evidence/p5c15_add20_negctl.txt",
             "evidence/p5c15_producer_add20.py", "tools/io_ppudata_lifecycle.js",
             "evidence/p5c15_add21_ppudata.txt", "evidence/p5c15_producer_add21.py",
             "tools/io_pad_state_model.js", "evidence/p5c15_add22_padmodel.txt",
             "evidence/p5c15_producer_add22.py"]
NEW_FILES = {"tools/band_survey_pad2007.js": "d149d6ec", PAD: "3365df74"}
# 注记里出现过的读数，逐个回产物里现核（抄错一位就拒跑）
QUOTE = [
    "[结构守卫] 16/16 命中源码",
    "# ★覆盖面＝34 个带文件归并出 20 条互异观测带（归并依据＝观测签名相同且输入流逐帧全等，见\"带的互异性\"一节）；下面",
    "[带的互异性＝覆盖面记账] 34 个带文件按\"本件量到的全部观测量\"归并成 20 条互异观测带 ⇒ ★本图真正的覆盖面是",
    "      8 个文件同签名：tape_L00.json＝tape_advL2.",
    "[C3 与 C4 是不是同一条缺口] 全库 34 条带里有 33 条带\"计数 >=8 的读\"与\"OUT0 按住的读\"**逐笔",
    "      全库 34 条带**零带**有样本＝57492 笔 $2007 读里 0 笔命中这一支　★观测性零",
    "      有样本 33/34 条带（分母＝全库 1396816 笔手柄读），最早出现在第 146 帧：tap",
    "      全库 34 条带**零带**有样本＝174636 笔 $4016 写里 0 笔命中这一支　★观测性",
    "      有样本 34/34 条带（分母＝全库 174636 笔 $4016 写），最早出现在第 2 帧：t",
    "      全库 34 条带**零带**有样本＝1396816 笔手柄读里 0 笔命中这一支　★观测性零：这些",
    "      全库 34 条带**零带**有样本＝0 笔端口 2 按键读里 0 笔命中这一支　★**口径性零**：本件按既",
    "[poke 喂入对账] 全库 34 条带的 doc.pokes 共 73 笔写，落在本窗内 7 笔；本件实际经过喂入点 7 笔＝写入 7＋越",
    "[旧件已知缺陷登记] poke 按 w.addr/w.value 取会静默丢（本库全部 poke 都是数组形状）：io_",
    "  PASS  [全局] 窗口自检：已覆盖的条件里若有首次出现落在窗口最后 10%（>=2700 帧",
    "本件 PASS：扫了 34 个带文件（归并出 20 条互异观测带，组内输入流逐帧全等）共 102000 帧，$2007 ",
]
SHAPE = {"pass": 14, "lines": 215, "bytes": 39457}
HEAD_MARK = "add23＝观测带地图"

BLOCK = r'''# ── add23＝观测带地图（band_survey_pad2007；通道一字未动）
# 动机＝add21/add22 各留下一串"本带没样本"的缺样本登记，可没人回答"换哪条带才有证人"。本件把 tapes/
#   全库 34 个带文件在 3000 帧窗内各跑一台新鲜机器，对八项目标条件逐条给"哪几条带有样本／全库
#   零带（且带分母）"。不取证、不判定、不进闸门表、不写 tapes/、不命名 R-*、不碰 Game::tick()。
# 口径＝与 add16..add22 一致：只喂 doc.frames→端口 1 与 doc.pokes，不带 doc.resets；frames2 只登记不喂
#   （没有任何声明说 frames2 是端口 2 的按键流，宁可留零证人也不猜）。3000 帧窗口由数据顶出来
#   （add21 最后一笔 $2007 读在第 2390 帧），且带窗口自检断言：已覆盖条件的首次出现若落在最后 10% ⇒ 红。
# ★读数一·覆盖面记账：34 个带文件按"本件量到的全部观测量"只归并出 20 条互异观测带，最大一组
#   8 个文件互为冗余证人。归并不许只看观测量相同，必须由"组内输入流（逐帧按键＋逐笔 poke）
#   逐帧全等"这条独立见证撑着，否则等于把观测量看不见的差异抹掉。⇒ 覆盖表里"有样本 N/34"的分母
#   是文件数，不是独立证人数；虚报 1.7 倍。
# ★读数二·add21 那两条分支换带也验不了：C1 名表支／C2 调色板支在全库 57492 笔 $2007 读里 0 笔
#   ⇒ "换个观测带去动态验名表/调色板"这条路在现有回放库上是死的，只剩合成激励一条路（add22 那 37 笔
#   合成脚本的路子）。这是本图最有用的一条否定结论：它把下一批的选项砍掉一半。
# ★读数三·C5／C7 在回放库上根本取不到证人：gap<=1 的 $4016 写在全库 174636 笔里 0 笔、锁存高 3 位换值
#   在 1396816 笔手柄读里 0 笔 ⇒ 这两条不是"还没找到带"，是回放的写法不产这种事件；要与它们交手，
#   得先有能规定 poke 与 CPU 周期形状的合成带。
# ★读数四·C3 与 C4 是同一条缺口的两个名字：33/34 条带上"计数 >=8 的读"与"OUT0 按住的读"逐笔
#   同批（联合计数与两条边际三者相等）⇒ 短路那句 return 把计数冻在 >=8 上，add22 把它们分列两条登记，
#   其实是同一件事写了两遍。
# ★读数五·覆盖表是必要非充分口径：C6（put 周期的 $4016 写）34/34 条带全有样本、最早第 2 帧，
#   可 add22 已经量过"把那条通道改成常数也改不出一个读回值" ⇒ 有样本 ≠ 能证伪，本表只说"值得拿去做反事实"。
# ★读数六·C8 是口径性零，不是观测性零：端口 2 按键读恒 0 笔是"本件按既有口径根本不产这种事件"，
#   换带不会带来证人——图上把这种零与观测性零分行印，就是为了不让人拿它当"已证"。
# ★本批自查·两处，都属"分母/覆盖面"级别：
#   ① 初版把逐带三计数相等只印不断言（add22 立的规矩：自检不许只印出来给人看）⇒ 补 6 条逐带断言，并给
#      每条零带配分母："零带"必须说清是在多少笔同类事件上没见到。
#   ② 地图按文件名数带＝虚报覆盖面（见读数一）⇒ 补观测签名归并＋输入流独立见证（共 2 条覆盖面断言）。
# ★本批抓到的口径缺陷（连带旧件勘误）＝poke 被静默丢掉：库内 73 笔 poke 写全是 [[addr,val],…]
#   数组形状，而 add21／add22 与本件初版都按 w.addr/w.value 取值 ⇒ 判据恒假、整笔 poke 不落地；本库有
#   7 条带在窗内带着一笔 poke（add22 自己跑的 advL4 在 12000 帧窗内有 12 笔）。本件已改成
#   按位置取＋逐笔到账对账＋doc 侧独立见证（新增 2 条断言）。旧两件哈希已锁进清单，不偷偷改：缺陷连同
#   现算的命中处数印在产物里，勘误另做更正件。边界要说清——这不推翻 add21/add22 的等价结论（参照机与
#   模型吃的是同一条被削弱的输入流，差分照旧自洽），推翻的是它们"已喂 doc.pokes"那句口径。
# 现场读数：evidence/p5c15_add23_bandmap.txt（215 行／39457 字节，两跑逐字节相同，14 条
#   断言全 PASS）；单带约 26s／3000 帧，34 条带一趟约 15 分钟（计时只进 stderr，不进产物）。
# ★对通道决策的影响：边界不变（②只到 io 栅栏）。下一批候选：① 名表／调色板两条分支只剩合成激励；
#   ② C5／C7 同样要能规定 poke 与周期形状的合成带；③ 给 add21／add22 的 poke 喂入做勘误更正件；
#   ④ $E0 bit4 的手柄来源（多轮推荐未做，不得与"快慢道翻转充要输入"合并）；⑤ $81CA bank 归属勘正。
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
OWN = "evidence/p5c15_producer_add23.py"
if HEAD_MARK in old and sha(ME) not in old:
    io.open(CHK, "a", encoding="utf-8").write(sha(ME) + "  " + OWN + "\n")
    print("已登记本生产者自己的哈希行（add23 段上一趟已落盘，这一趟不重复改注记）")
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
pp = os.path.join(W, PAD)
if os.path.exists(pp):
    raw = io.open(pp, "rb").read()
    txt = raw.decode("utf-8")
    lines = txt.split("\n")
    if "本件 PASS" not in txt:
        pre.append("读数里没有\"本件 PASS\"＝它自己就没通过，不能登记成结论")
    for line in lines:
        if line.startswith("  FAIL  "):
            pre.append("读数里有红断言：" + line.strip()[:120])
    for q in QUOTE:
        if q not in txt:
            pre.append("注记引用的读数在产物里找不到：" + q)
    nA = len([l for l in lines if l.startswith("  PASS  ")])
    if nA != SHAPE["pass"] or len(lines) - 1 != SHAPE["lines"] or len(raw) != SHAPE["bytes"]:
        pre.append("产物形状与注记不符：断言 PASS 行 " + str(nA) + "（注记写 " + str(SHAPE["pass"])
                   + "）／行数 " + str(len(lines) - 1) + "（注记写 " + str(SHAPE["lines"]) + "）／字节 "
                   + str(len(raw)) + "（注记写 " + str(SHAPE["bytes"]) + "）")
    if "$$" in txt or "undefined" in txt or "NaN" in txt or "[object" in txt:
        pre.append("产物里有 $$／undefined／NaN／[object＝格式化助手又叠了一层 $ 或某个值没取到，这份读数不能登记")
if HEAD_MARK in old:
    pre.append("清单里已有 add23 段＝本件不幂等")
if pre:
    print("PASS1 拒跑：前置不成立")
    die(pre)
print("PASS1 前置成立：" + str(len(UNCHANGED)) + " 件现场哈希＝清单权威行（期望值现读，通道四件在内）；"
      "两件新产物哈希与预期一致；读数全绿（" + str(SHAPE["pass"]) + " 条断言、" + str(SHAPE["lines"])
      + " 行、" + str(SHAPE["bytes"]) + "B，无 $$／undefined／NaN）且注记引用读数 " + str(len(QUOTE))
      + " 项逐个命中；清单尚无 add23 段")

new = old.rstrip("\n") + "\n" + BLOCK.rstrip("\n") + "\n"
for rel in [TOOL, PAD]:
    new += sha(os.path.join(W, rel)) + "  " + rel + "\n"
io.open(CHK, "w", encoding="utf-8").write(new)
print("已追加 add23 注记与两件哈希行；再跑本件必须拒（第三趟拒）")
