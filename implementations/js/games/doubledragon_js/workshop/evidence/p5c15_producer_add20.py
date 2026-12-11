#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5c15 add20 生产者：把"io 读回值的来源分类账＋五模式反向验证件"登记进清单。

与 add16..add19 同形：不改 tools/arithgrid.js。零改动不靠口头——PASS1 从清单权威行现读期望值逐条
比对（期望值不手抄），通道或前几件被动过就拒跑。UNCHANGED 这次把 add19 那四件也一并列入。
两趟式：PASS1 前置（现场＝权威行、清单尚无 add20 段、四件新产物哈希与预期一致、两件读数各自成形）；
PASS2 形状（追加后整份清单自审失配 0）；本件自己的哈希行由第二趟补登记，再跑必须拒。
★QUOTE 沿用 add18 立下的槛：注记里引用的每个读数都以子串回产物现核，抄错一位拒跑。
"""
import hashlib, io, os, re, sys

W = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CHK = os.path.join(W, "evidence", "p5c15_checksums.txt")
ME = os.path.abspath(__file__)
CENSUS = "evidence/p5c15_add20_census.txt"
NEG = "evidence/p5c15_add20_negctl.txt"
UNCHANGED = ["tools/arithgrid.js", "tapes/dd2_arith_grid_v1.jsonl", "tapes/dd2_arith_grid_v1.gate.txt",
             "evidence/p5c15_gate.txt", "tools/openbus_lineage_falsify.js",
             "evidence/p5c15_add14_falsify.txt", "tools/io_fence_beyond_probe.js",
             "evidence/p5c15_add16_probe.txt", "evidence/p5c15_producer_add16.py",
             "evidence/p5c15_producer_add16b.py", "tools/openbus_rule_discriminate.js",
             "evidence/p5c15_add17_probe.txt", "evidence/p5c15_producer_add17.py",
             "tools/io_band_survey.js", "evidence/p5c15_add18_survey.txt",
             "evidence/p5c15_add18_shortband_fail.txt", "evidence/p5c15_producer_add18.py",
             "tools/io_prev_disambiguate.js", "tools/io_prev_disambiguate_negctl.js",
             "evidence/p5c15_add19_probe.txt", "evidence/p5c15_add19_negctl.txt"]
NEW_FILES = {"tools/io_source_census.js": "e775fcbd", CENSUS: "4a8daa7d",
             "tools/io_source_census_negctl.js": "f98f5c04", NEG: "d9262adc"}
# 注记里出现过的读数，逐个回产物里现核（抄错一位就拒跑）
QUOTE = [
    "sync 现场复算中 180797/180797（100.0%）；raw 现场复算中 180797/180797（100.0%）",
    "sync 现场复算中 181513/181513（100.0%）",
    "总线锁存 107160（58.7%）　openBus 锁存 29548（16.2%）　PPU 读缓冲 13202（7.2%）",
    "$4016 现场有差 0/56624 笔，$4017 却有差 56320/56624 笔",
    "$2007 共 1846 笔，其中读回值正好＝读前 ppu.readBuffer 的有 1846/1846（条条如此）",
    "io 读把外部总线改写 75483/182643 笔，没改写 107160 笔",
    "本盘 io 读里只靠总线锁存解释得了 58.7%，add18 那条无条件命题的反例占 41.3%（raw 口径）",
    "读 $2002 把 ppu.openBus 改写成刚返回的值 67549/67549 笔",
    "读 $2002 把 vblank 清零 11889/67549 笔",
    "$2002 读前 s0Hit=1  16459/67549",
    "$2002 读前 overflow=1  9778/67549",
    "手柄 OUT0 拉住（held，只出 state[0]）  2835/113248",
    "手柄移位计数>=8（0/113248）",
    "[缺样本清单]（共 6 条",
    "唯一址 4 个  _regLoad 入口 182643 次",
    "整组本带 0 笔读：PPUWO（PPU 写只读口）　OAMDATA（PPU OAM 口 $2004）　APUSTAT（APU 状态口 $4015）　FLOAT（APU 写只读口 $4000-$4014）",
]
QUOTE_NEG = [
    "〔base〕不带任何破坏时主件必须全绿（实测退出码 0、红 0 条）",
    "〔st〕只抹状态口 bit5 不许抹平两盘差异（实测不同帧 首帧 2604／共 281 帧，独立性断言红 0 条）",
    "〔pad〕把手柄读退化成常数后两盘差异必须归零（实测 带内无／共 0 帧）",
    "〔map〕两条映射一起破坏时两盘差异必须归零（实测 带内无／共 0 帧）",
    "〔traj〕只歪状态演化不许把两盘差异抹平或打塌（实测 首帧 2631／共 316 帧，基线 首帧 2604／共 336 帧",
    "〔map〕[复算不中的位分布行] 共 4 行（bit0..bit7 计数）",
    "两盘 io 事件流在带内必须真的不同（不同帧 0/3000）",
    "手柄移位计数>=8  21872/43744",
    "⇒ 本带两盘的 io 可观测差异全部经过手柄读回值",
    "〔pad〕红条按类别必须＝0/2/1/0",
]
HEAD_MARK = "add20＝io 读回值的来源分类账"

BLOCK = r'''# ── add20＝io 读回值的来源分类账（自然长带上逐笔打来源标签；反向件分五个模式；通道一字未动）
# 动机＝add19 量到参照实现在 io 带上是"三条来源选一＋手柄口按位混合"，留下一句：真要长出一级，
#   先长的是"来源选择"这一层。本件不挑规则，改成把自然回放里每一笔 io 读回值逐笔记账，回答一个
#   具体问题：实现②要跨过 io 栅栏，到底得长出哪些机器状态。不判定、不进闸门表、不碰通道、
#   不写 tapes/、不命名 R-*。
# 口径＝每笔读记两份读前现场：raw＝刚进 bus.read 时；sync＝PPU catchUp／DMA 抖完、答案算出之前
#   （挂 bus._regLoad 入口，取窗口里最后一次）。★_regLoad 入口次数与 io 读次数逐盘相等
#   （bot10 182643／advL4 183359）＝每次 io 读都真进过寄存器装载口，现场不漏笔。
# ★读数一·有来源模型的组两盘全部独立复算中：bot10 180797/180797、advL4 181513/181513（raw 同分）
#   ＝PPUSTATUS 组由 vblank|s0Hit|overflow＋openBus 低 5 位给全，PAD 组由移位计数＋OUT0＋按键状态给全。
#   这句话只到"给定读前现场，读回值没有第二种可能"，不是"模型能预测轨迹"（见反向件 traj 模式）。
# ★读数二·跨栅栏要的是分址选源，不是某条来源单独上位：三条候选各自单独解释力只有总线锁存 58.7%、
#   openBus 锁存 16.2%、PPU 读缓冲 7.2%，没有一条过半（两盘同形）；"只靠总线锁存解释不了的那 41.3%"
#   与 add18 那条无条件命题的反例是同一批址的两种记法，不是新事实——两批数字互相咬上才算对上账。
# ★读数三·机器侧新事实（本批最有用）：两个手柄口的同步不对称——$4016 现场有差 0/56624 笔，
#   $4017 却有差 56320/56624 笔＝memory.js read() 那句同步条件把 $4017 单独列了进去：读 2 号口先把
#   PPU 追平，读 1 号口不追平。⇒ 实现②若把两个口写成同一条同步路径，读 $4017 的现场就与参照机不同。
# ★读数四·$2007 只缺一格缓冲：本带 1846 笔（占 io 读 1.0%），读回值条条＝读前 ppu.readBuffer
#   （1846/1846）⇒ 把这组纳入复算只需再长 ppu.readBuffer 一格；但本件没验这格缓冲何时被刷新，
#   这句话只在这 1846 笔上成立，不是刷新时机的结论。
# ★读数五·io 读本身就是总线事务（副作用账）：182643 笔里 75483 笔把外部总线改写（41.3%，正是 add18
#   那条反例的同一个数）；读 $2002 的 67549 笔条条把 ppu.openBus 改写成刚返回的值，其中 11889 笔顺手
#   把 vblank 清零。⇒ 模型把 io 读当纯函数，下一笔读 openBus／vblank 必错。
# ★缺样本 6 条（两盘各 3，露在清单末尾而不是藏在正文）：手柄移位计数>=8 与 >=9 恒 0（第八位以后
#   线浮高那一支没对上账）；PPUWO／OAMDATA／APUSTAT／FLOAT 四组整组 0 笔 ⇒ "读之前必须先跑 PPU 时序
#   同步"这条在自然带上无法验证（OAM 口一条样本都没有）。这些是"本带看不见"，不是"已证"。
# ★反向验证件（tools/io_source_census_negctl.js）五个模式各跑一次主件：〔base〕不破坏（同带长参照）／
#   〔st〕只抹 readStatus 的 bit5／〔pad〕只把 Bus._joyRead 退化成常数 $12／〔map〕st＋pad／
#   〔traj〕移位计数每读一次走两格（映射一字未改）。红条按四类记账（状态口复算／手柄复算／两盘独立性／
#   其它），期望 base 0、st 2、pad 3、map 5、traj 0，五个模式"其它"类一律 0 条、十四条源码守卫一律
#   全绿（守卫只读文本，行为被换掉它不响）；traj 那条绿还必须有凭据——主件自己印的"移位计数>=8"桶
#   两盘都得非零（基线恒 0），否则就是钩子没生效的白给绿。
# ★本批最值钱的一课·映射类破坏为什么会连"两盘 io 事件流必须不同"一起红：主件那条断言的帧签名把
#   读回的字节编进了哈希（址＋值），把 _joyRead 变成常数就把两盘差异抹平（pad/map 模式实测 0/3000，
#   基线 336 帧）＝机械后果，不是那张表定位不了。修法不是放宽期望，而是加两个单破坏模式把机理量出来：
#   〔st〕只抹 bit5 时差异 281 帧仍在且独立性绿；〔pad〕变常数时归零且独立性红 ⇒ 顺带一条新事实：
#   本带两盘的 io 可观测差异全部经过手柄读回值（址与次数两盘逐帧相同）。
# ★本批登记的缺陷形状：① 反向件的期望必须拿"同带长的不破坏基线"（〔base〕）作参照——第一版只跑
#   map，3000 帧下把主件那条独立性断言当成"破坏扩散"，其实那带输入刚在 2604 帧分岔、基线本来就紧；
#   ② 只改状态演化的破坏，状态跟随型仪器照不出来：traj 第一版让 _syncJoypadOutput 空转，因
#   _joyWrite 里另有一份 1→0 清零，轨迹几乎没变、>=8 桶仍 0，绿成白给 ⇒ 这类破坏要换步进/映射类，
#   且绿必须由主件自己的桶撑住；③ traj 的两盘差异不许要求等于基线（实测 316 vs 336、首差帧 2631 vs
#   2604）：轨迹一变读回的字节就变、签名跟着变，只要求不被抹平不打塌，这个差值本身就是读数；
#   ④ 结构守卫抄错源码文本（把 _joyWrite 的 prevBit 版当成 _syncJoypadOutput）会恒红 ⇒ 守卫逐条现跑；
#   ⑤ 自检拿自己的清单作证：「缺样本是否露脸」原先在整份文本 indexOf，而清单本身已落纸 ⇒ 必须落纸前
#   取 TXT0 且只在各盘自己那段里查；⑥ 不复算的组印成「sync 复算 0/N」会被读成复算全错 ⇒ 印
#   「—（该组不复算）」；⑦ 断言文案写成不等号会让 PASS 行读起来像报错。
# 现场读数：evidence/p5c15_add20_census.txt（269 行／31,228 字节，两跑逐字节相同，47 条断言全 PASS）；
#   反向件 evidence/p5c15_add20_negctl.txt（97 行／12,997 字节，两跑相同，42 条验收全 PASS）。
# ★对通道决策的影响：边界不变（②只到 io 栅栏），但"栅栏这一侧要长出什么"现在有账了——vblank／
#   s0Hit／overflow／openBus／ppu.readBuffer 一格／手柄移位计数＋OUT0＋按键状态，加一条分址选源的
#   规则，再加 $4016 与 $4017 的同步不对称。这是"要长什么"的清单，不是规则本身。
# 下一批候选：① 把 $2007 纳入复算（先补 readBuffer 的刷新时机取证）；② 手柄＋状态口两组（占 io 读
#   99%）做成实现②的第一批状态；③ 移位计数>=8 那一支换观测带才有样本；④ HANDOFF 是否压缩仍由用户定。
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
OWN = "evidence/p5c15_producer_add20.py"
if HEAD_MARK in old and sha(ME) not in old:
    io.open(CHK, "a", encoding="utf-8").write(sha(ME) + "  " + OWN + "\n")
    print("已登记本生产者自己的哈希行（add20 段上一趟已落盘，这一趟不重复改注记）")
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
cp_ = os.path.join(W, CENSUS)
if os.path.exists(cp_):
    raw = io.open(cp_, "rb").read()
    txt = raw.decode("utf-8")
    lines = txt.split("\n")
    if "本件 PASS" not in txt:
        pre.append("分类账读数里没有\"本件 PASS\"＝它自己就没通过，不能登记成结论")
    for line in lines:
        if line.startswith("  FAIL  "):
            pre.append("分类账读数里有红断言：" + line.strip()[:120])
    for q in QUOTE:
        if q not in txt:
            pre.append("注记引用的读数在分类账产物里找不到：" + q)
    nA = len([l for l in lines if l.startswith("  PASS  ")])
    if nA != 47 or len(lines) - 1 != 269 or len(raw) != 31228:
        pre.append("分类账产物的形状与注记不符：断言 PASS 行 " + str(nA) + "（注记写 47）／行数 "
                   + str(len(lines) - 1) + "（注记写 269）／字节 " + str(len(raw)) + "（注记写 31228）")
    if "$$" in txt or "undefined" in txt or "NaN" in txt:
        pre.append("分类账产物里有 $$／undefined／NaN＝格式化助手又叠了一层 $ 或某个值没取到，这份读数不能登记")
np = os.path.join(W, NEG)
if os.path.exists(np):
    raw2 = io.open(np, "rb").read()
    txt2 = raw2.decode("utf-8")
    l2 = txt2.split("\n")
    if "本件 PASS：破坏映射时主件恰好红在对应的复算断言上" not in txt2:
        pre.append("反向件自己没通过＝它没能证明主件有牙，不能登记成结论")
    for line in l2:
        if line.startswith("  FAIL  "):
            pre.append("反向件里有红断言（那说明主件对改坏的参照实现没反应到预期位置）：" + line.strip()[:120])
    for q in QUOTE_NEG:
        if q not in txt2:
            pre.append("注记引用的读数在反向件产物里找不到：" + q)
    nB = len([l for l in l2 if l.startswith("  PASS  ")])
    if nB != 42 or len(l2) - 1 != 97 or len(raw2) != 12997:
        pre.append("反向件形状与注记不符：验收 PASS 行 " + str(nB) + "（注记写 42）／行数 "
                   + str(len(l2) - 1) + "（注记写 97）／字节 " + str(len(raw2)) + "（注记写 12997）")
    if "$$" in txt2 or "undefined" in txt2 or "NaN" in txt2:
        pre.append("反向件产物里有 $$／undefined／NaN，这份读数不能登记")
if HEAD_MARK in old:
    pre.append("清单里已有 add20 段＝本件不幂等")
if pre:
    print("PASS1 拒跑：前置不成立")
    die(pre)
print("PASS1 前置成立：" + str(len(UNCHANGED)) + " 件现场哈希＝清单权威行（期望值现读）；四件新产物哈希与预期一致；"
      "分类账读数全绿（47 条断言、269 行、31,228B，无 $$）且注记引用读数 " + str(len(QUOTE)) + " 项逐个命中；"
      "反向件红得恰好在位置上（引用读数 " + str(len(QUOTE_NEG)) + " 项命中、42 条验收全 PASS）；清单尚无 add20 段")

new = old.rstrip("\n") + "\n" + BLOCK.rstrip("\n") + "\n"
for rel in ["tools/io_source_census.js", CENSUS, "tools/io_source_census_negctl.js", NEG]:
    new += sha(os.path.join(W, rel)) + "  " + rel + "\n"
io.open(CHK, "w", encoding="utf-8").write(new)
print("已追加 add20 段＋4 条哈希行；清单 " + str(len(old.encode("utf-8"))) + "B → "
      + str(len(new.encode("utf-8"))) + "B（删除行 "
      + str(len([1 for l in old.split("\n") if l and l not in new.split("\n")])) + "）")
n, mis = audit(new)
print("PASS2 自审：" + str(n) + " 条权威哈希行，失配 " + str(len(mis)))
if mis:
    die(mis)
