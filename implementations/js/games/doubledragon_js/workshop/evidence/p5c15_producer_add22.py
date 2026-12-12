#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5c15 add22 生产者：把"手柄组（$4016/$4017）的状态清单"登记进清单。

与 add16..add21 同形：不改 tools/arithgrid.js。零改动不靠口头——PASS1 从清单权威行现读期望值逐条
比对（期望值不手抄），通道或前几件被动过就拒跑。UNCHANGED 这次把 add21 那三件也一并列入。
两趟式：PASS1 前置（现场＝权威行、清单尚无 add22 段、两件新产物哈希与预期一致、读数全绿且成形）；
PASS2 形状（追加后整份清单自审失配 0）；本件自己的哈希行由第二趟补登记，再跑必须拒。
★QUOTE 沿用 add18 立下的槛：注记里引用的每个读数都以子串回产物现核，抄错一位拒跑。
"""
import hashlib, io, os, re, sys

W = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CHK = os.path.join(W, "evidence", "p5c15_checksums.txt")
ME = os.path.abspath(__file__)
PAD = "evidence/p5c15_add22_padmodel.txt"
UNCHANGED = ["tools/arithgrid.js", "tapes/dd2_arith_grid_v1.jsonl", "tapes/dd2_arith_grid_v1.gate.txt",
             "evidence/p5c15_gate.txt", "tools/openbus_lineage_falsify.js",
             "evidence/p5c15_add14_falsify.txt", "tools/io_fence_beyond_probe.js",
             "evidence/p5c15_add16_probe.txt", "evidence/p5c15_producer_add16.py",
             "evidence/p5c15_producer_add16b.py", "tools/openbus_rule_discriminate.js",
             "evidence/p5c15_add17_probe.txt", "evidence/p5c15_producer_add17.py",
             "tools/io_band_survey.js", "evidence/p5c15_add18_survey.txt",
             "evidence/p5c15_add18_shortband_fail.txt", "evidence/p5c15_producer_add18.py",
             "tools/io_prev_disambiguate.js", "tools/io_prev_disambiguate_negctl.js",
             "evidence/p5c15_add19_probe.txt", "evidence/p5c15_add19_negctl.txt",
             "evidence/p5c15_producer_add19.py", "tools/io_source_census.js",
             "evidence/p5c15_add20_census.txt", "tools/io_source_census_negctl.js",
             "evidence/p5c15_add20_negctl.txt", "evidence/p5c15_producer_add20.py",
             "tools/io_ppudata_lifecycle.js", "evidence/p5c15_add21_ppudata.txt",
             "evidence/p5c15_producer_add21.py"]
NEW_FILES = {"tools/io_pad_state_model.js": "435fdf53", PAD: "005b2e5d"}
# 注记里出现过的读数，逐个回产物里现核（抄错一位就拒跑）
QUOTE = [
    "[结构守卫] 23/23 命中源码",
    "正解逐笔对拍 113248/113248（差异 0 笔）；状态三点分岔：读决策前 0／读之后 0／写之后 0",
    "末态五个变量 [s1,s2,OUT0,lastWrite,lastWriteCycle]：参照机 4:8:1:1:201　正解模型 4:8:1:1:201　相同",
    "合成带覆盖：计数 >=8 的读 10 笔／OUT0 按住的读 8 笔／端口 2 读 14 笔／put 周期写推迟 4 次／旧写路命中 4 次／边沿执行 写时 3＋sync 3＋旧写 1＝清零 3 次",
    "分得出  规则反事实：OUT0=1 时不再短路回第 0 位（仍按移位计数取位）（设备流第 36 笔起分岔）",
    "××× 通道退化：把 \">1 周期\" 判据当恒真（不看 CPU 周期差）　400 本／19200 事件：读回值分歧 7 本",
    "判定 本带读回改不动，但 400 本×48 事件穷举找得到反例（读回值分歧 7/400 本）＝规则确有牙，是这两条带都没踩到",
    "判定 本带读回改不动，但合成带与穷举里没有总线锁存＝三条渠道都是空判据，改由本盘直测量判",
    "▸ 读时锁存高 3 位　＝ 合成口径类：本带只见过一个取值、合成带与穷举里没有总线锁存＝三个渠道都是空判据，由直测量说话",
    "高 3 位取值分布 $40 113248 笔",
    "总线锁存 dataBus 变动 端口1 0/56624、端口2 0/56624",
    "八格 PPU 现场（add20 的 snap 字段表）有差 端口1 0/56624、端口2 79328/56624，逐格 dot 56320／line 22909／s0Hit 82／overflow 17",
    "按下帧数这笔账必须与机器自己的按键格逐帧相等（实测本带按下帧 9472/12000，与机器按键格不符 0 帧）",
    "本带按键流有 9406/12000 帧处于按下（逐位按下帧数 283 467 0 12 2448 1519 3987 4379）",
    "按键流逐位覆盖：第 2 位在本带 12000 帧里从没按下",
    "▸ 移位计数 joy1StrobeState/joy2StrobeState　＝ 本带要带（最大 213003/226496 笔）　探针 3 条",
    "▸ 移位计数过 8 之后　＝ 本带与穷举（400 本）都改不动读回值＝实现②不必区分",
    "读回流签名 $4016/$395366ff/$6f5395a0　$4017/$d53083a0/$d53083a0",
    "[缺样本清单]（共 22 条",
    "本件 PASS：模型自己演化五个状态＋两个按键数组，在两盘带上把 226496 笔手柄读回值逐笔预测命中",
]
SHAPE = {"pass": 36, "lines": 247, "bytes": 38115}
HEAD_MARK = "add22＝手柄组（$4016/$4017）的状态清单"

BLOCK = r'''# ── add22＝手柄组（$4016/$4017）的状态清单（io_pad_state_model；通道一字未动）
# 动机＝add20 的 io 分类账说手柄两口占 io 读 62%（各 56624 笔）、add21 末尾把它列为下一批首选：
#   "实现②要过长 io 栅栏得长出哪些机器状态"这一问，第一块该量的是手柄。本件给一组可执行的清单，
#   三条独立问题分开记：① 状态够不够（模型自己演化五个变量＋两个按键数组，逐笔预测读回值；状态
#   分岔在决策前／读后／写后三个点单独记）② 通道必不必得（CPU 周期差／APU put-get 相位／锁存高 3
#   位／按键流各做退化反事实）③ 规则有没有牙（逐条规则反事实）。不判定、不进闸门表、不碰通道、
#   不写 tapes/、不命名 R-*。
# 口径＝模型只吃四样：io 事件（写值/读址）＋机器 CPU 周期与 put-get 相位＋读时锁存 dataBus＋磁带
#   按键流；带首那五个初值是从机器快照灌进去的（灌初值不是推演，带首之前的历史不在本件范围内）。
#   自然带之外另造两条独立证人通道：37 笔事件合成脚本（同一份喂参照机与模型，cycles 摆在脚本指定
#   值上、不开帧）＋定种子 LCG 造 400 本×48 事件的穷举扫描。自然带踩不到的两类分支在这里必须有证人。
# ★读数一·状态清单闭合：五格（joy1/2StrobeState、joypadOutputBit0、joypadLastWrite、
#   joypadLastWriteCycle）＋两个 controllers[w].state[8]，在两盘 12000 帧上把 226496 笔手柄读回值
#   逐笔预测命中 113248/113248×2，且状态在决策前/读后/写后三个点与机器零分岔；守卫 23/23。
# ★读数二·本批最值钱的建模发现＝OUT0 被按住期间移位计数冻住：_joyRead 里
#   "if(joypadOutputBit0) return state[0]" 在推进计数之前就 return，短路那一支根本不走 ++。
#   自然带踩不到这一支（>=8 读只在端口 1 出现 2835/2938 笔、OUT0 短路的读 2835/2938 笔，两盘上把
#   短路删掉读回值一条不变＝本带白给），只有合成带有证人（设备流第 36 笔起分岔）。合成带第一版就
#   是被这条绊倒的：读数逐笔对、末态 s1 模型 6 vs 机器 4 ⇒ "读数全同"绝不等于"状态推演闭合"。
# ★读数三·闭包判据落在格上，不落在单条反事实上：反事实"移位计数过 8 是否推进"改不动任何读回值
#   （本带 0/226496、合成带只在计数那格留痕、穷举 400 本零分歧）＝这条实现②不必区分；但它所属的
#   "移位计数"那一格仍由"1→0 边沿不清零"撑住（本带 213003/226496 笔），照旧要带。
# ★读数四·合成口径类是空判据，不能拿去宣布不必区分：两条"高 3 位取哪一份锁存"在合成带/穷举里
#   根本没有 dataBus 可比 ⇒ 判据改用自然带直测量：高 3 位 113248 笔全是 $40；从 bus.read 入口到
#   应答站入口这段窗里 dataBus 变动 0+0 笔（DMA 没在窗里 fetch）。
# ★读数五·两件事分开记，不许合并成一句"同步不对称"：窗内 dataBus 0 笔（它参与读回值合成）＝这一格
#   进应答站前已定死；而窗内 PPU 八格现场 $4016 有差 0/56624、$4017 有差 79328/56624（逐格 dot 56320／
#   line 22909／s0Hit 82／overflow 17）＝add20 那句"0/56624 vs 56320/56624"的机理落在 openBus 那一格，
#   而 openBus 不参与手柄读回值的合成。两盘独立：输入流已分岔（$113a681a vs $e3e2c57b），$4016 读回流
#   不同＝手柄读是本带两盘差异的通路；$4017 读回流同形（端口 2 没吃到按键流）。
# ★本批登记的缺陷形状（三处都在打印层，其中一处直接造出假绿断言）：
#   ① 按下帧数是个恒 0 的死计数——S.btnNz/S.btnBits 声明后从没自增，于是那条按下位断言永远绿，还印
#   出"按键流有 0/12000 帧处于按下，而按下位读回 6879 笔"这种自相矛盾的话。修完是 9472/12000 帧按下，
#   并补一条"与机器自己的按键格逐帧互校"的记账断言（不符 0 帧）；记账活了才登记得出新缺样本：两盘
#   12000 帧里按键第 2 位从没按下 ⇒ controllers[1].state 那格只有松开值 0x40 的证人。
#   ② 每盘表格的"判定"一栏把"穷举同分"写死，可同一份文档上面的穷举行明明白白写着这两条有 7/400 本
#   读回值反例＝一份文档自己跟自己矛盾；改成现读穷举的实际裁决（verdictOf）。
#   ③ 合成口径类被归进"本带与穷举都改不动读回值＝实现②不必区分"，而穷举对它们根本是空判据（不适
#   用）⇒ 措辞降格为"三个渠道都是空判据，由直测量说话"。
#   通例：任何"穷举××"的结论必须由穷举自己的返回值说话，不许在打印处写死；声明了计数器不等于记了
#   账，凡拿它当分母的断言都要有一条独立通道互校。
# ★缺样本 22 条（两盘各 11，露在清单末尾）：">1 周期"判据为假的写 0 笔、put/get 相位在自然带上改
#   不出读回、高 3 位只取过 $40 一种、>=8 浮高只有端口 1 有样本、OUT0 短路那一支本带白给、端口 2
#   按键位零证人、按键第 2 位从没按下。这些是"本带看不见"，不是"已证"。
# 现场读数：evidence/p5c15_add22_padmodel.txt（247 行／38,115 字节，两跑逐字节相同，36 条断言全 PASS）；
#   全带耗时 bot10 108.7s／advL4 112.0s（只进 stderr，不进产物）。
# ★对通道决策的影响：边界不变（②只到 io 栅栏）。手柄这组的答案＝要带五格＋按键数组；本带白给 5 条
#   （">1 周期"判据／APU 相位／锁存高 3 位两份／>=8 浮高／OUT0 短路）——白给只是"本带改不出读回"，
#   换个现场就要带，一条都不许当成已证。
# ★口径提醒（与运动线 R-MOVE-1 那条"数值对≠系统对"同理）：本件 226496/226496 只证明"给定 io 事件
#   流＋CPU 周期＋相位＋锁存＋按键流时，手柄读回值可复算"，不证明实现②已能自己产生这些事件；
#   真去实现时定位仍分两层：状态演化错 vs 事件流来源错。
# 下一批候选：① 名表／调色板两条 $2007 分支要动态验（换观测带，tapes/ 里有 tape_2p／tape_fuzz_long／
#   tape_gameover／tape_bot6／tape_L00／bootsape_empty 等）；② 手柄移位计数 >=8 与按住不放同样要换带；
#   ③ $E0 bit4 的手柄来源（多轮推荐未做，不得与"快慢道翻转充要输入"合并）；④ $81CA bank 归属勘正。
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
OWN = "evidence/p5c15_producer_add22.py"
if HEAD_MARK in old and sha(ME) not in old:
    io.open(CHK, "a", encoding="utf-8").write(sha(ME) + "  " + OWN + "\n")
    print("已登记本生产者自己的哈希行（add22 段上一趟已落盘，这一趟不重复改注记）")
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
    pre.append("清单里已有 add22 段＝本件不幂等")
if pre:
    print("PASS1 拒跑：前置不成立")
    die(pre)
print("PASS1 前置成立：" + str(len(UNCHANGED)) + " 件现场哈希＝清单权威行（期望值现读，通道五件在内）；"
      "两件新产物哈希与预期一致；读数全绿（" + str(SHAPE["pass"]) + " 条断言、" + str(SHAPE["lines"])
      + " 行、" + str(SHAPE["bytes"]) + "B，无 $$／undefined／NaN）且注记引用读数 " + str(len(QUOTE))
      + " 项逐个命中；清单尚无 add22 段")

new = old.rstrip("\n") + "\n" + BLOCK.rstrip("\n") + "\n"
for rel in ["tools/io_pad_state_model.js", PAD]:
    new += sha(os.path.join(W, rel)) + "  " + rel + "\n"
io.open(CHK, "w", encoding="utf-8").write(new)
print("已追加 add22 注记与两件哈希行；再跑本件必须拒（第三趟拒）")
