#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5c15 add21 生产者：把"$2007 读回值的刷新时机与真实依赖集"登记进清单。

与 add16..add20 同形：不改 tools/arithgrid.js。零改动不靠口头——PASS1 从清单权威行现读期望值逐条
比对（期望值不手抄），通道或前几件被动过就拒跑。UNCHANGED 这次把 add20 那四件也一并列入。
两趟式：PASS1 前置（现场＝权威行、清单尚无 add21 段、两件新产物哈希与预期一致、读数全绿且成形）；
PASS2 形状（追加后整份清单自审失配 0）；本件自己的哈希行由第二趟补登记，再跑必须拒。
★QUOTE 沿用 add18 立下的槛：注记里引用的每个读数都以子串回产物现核，抄错一位拒跑。
"""
import hashlib, io, os, re, sys

W = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CHK = os.path.join(W, "evidence", "p5c15_checksums.txt")
ME = os.path.abspath(__file__)
PPU = "evidence/p5c15_add21_ppudata.txt"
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
             "evidence/p5c15_add20_negctl.txt", "evidence/p5c15_producer_add20.py"]
NEW_FILES = {"tools/io_ppudata_lifecycle.js": "44e268ee", PPU: "7ff51f03"}
# 注记里出现过的读数，逐个回产物里现核（抄错一位就拒跑）
QUOTE = [
    "第 k 笔读回值＝第 k-1 笔顺带 fetch 的那一格：吻合 1845/1845",
    "当成\"读前就刷（本笔那一格）\"中 929/1845",
    "当成\"缓冲从不刷新（恒第一笔那一格）\"中 273/1845",
    "我按读前现场算的读回值＝机器实读 1846/1846；我算的 fetch 值＝机器读后 readBuffer 1846/1846",
    "readBuffer 检查点 351734018 个（每笔总线读写之后＋每帧末＋每笔 $2007 读之前），检查点之间发生变动 0 次",
    "静态口径：整个 boards/dd2 里对 readBuffer 的赋值点共 4 处——video.js:53、video.js:167、video.js:168、video.js:172",
    "第 167 行  1846 次　该行源码：if(a<0x2000){this.readBuffer=this.vramMem[a]",
    "调用栈里找不到 video.js 帧的写入 0 次（要的就是 0）",
    "这一格的内容最后由谁写（$2007 写在 io 带内，换 bank 拷贝在带外）：CHR 换 bank 拷贝（io 带外） 1846 笔",
    "本带执行 279406 次；它的触发口是 $8000/$8001（实测写 577751 次）",
    "本带执行 275342 次；它的触发口是 $8000/$8001（实测写 569623 次）",
    "写后比对 746 次／无写跳过 1100 次，首岔第 — 帧（差异格 —），带末差异 0 格",
    "读 CHR 区时源码会调 mmap.latchAccess(a) 共 1846 次，但本卡 mmc3.js 的 latchAccess 是空函数",
    "CHR 区的 $2007 写 0 笔（canWriteChr 恒 false）：真的改动显存 0 格",
    "$2007 读的帧分布（每 1000 帧一桶）：第 0k 帧 876 笔　第 1k 帧 538 笔　第 2k 帧 432 笔；第一笔在第 7 帧，最后一笔在第 2390 帧",
    "全部相同＝这一组读在两盘上逐笔同形",
    "窗长怎么来的：--rb-window 1200 与\"最后一笔 $2007 读在第 2390 帧\"取大、再由 --rb-cap 4000 兜底＝2391",
    "同轨迹核验：窗内逐笔签名 $cf0cd950（1846 笔）＝全带那趟前 2391 帧的签名 $cf0cd950",
    "覆盖：窗内 1846 笔／全带 1846 笔（第一笔在第 7 帧，最后一笔在第 2390 帧）",
    "本带按分支归属走到 CHR 分支刷新 1846 笔、名表分支刷新 0 笔、调色板分支刷新 0 笔",
    "[缺样本清单]（共 10 条",
    "[结构守卫] 19/19 命中源码（readData 函数体＝第 163-174 行）",
]
SHAPE = {"pass": 56, "lines": 174, "bytes": 25569}
HEAD_MARK = "add21＝$2007 读回值的刷新时机与真实依赖集"

BLOCK = r'''# ── add21＝$2007 读回值的刷新时机与真实依赖集（io_ppudata_lifecycle；通道一字未动）
# 动机＝add20 留下一句"$2007 共 1846 笔，读回值条条＝读前 ppu.readBuffer ⇒ 把这组纳入复算只缺一格
#   缓冲；但本件没验这格缓冲何时被刷新"。本件去验那半句，并把"只缺一格缓冲"钉成一份可执行的
#   状态清单。三条独立问题分开记：① 刷新时机 ② 链条闭合性＋三种错法的区分力 ③ 依赖集。
#   不判定、不进闸门表、不碰通道、不写 tapes/、不命名 R-*。
# 口径＝两趟两台机器：全带（12000 帧，不装 setter）跑链条/错法/依赖集/检查点；写入站归属窗
#   （2391 帧，另起一台新鲜机器装实例级 setter）跑逐次写入的 video.js 行号归属。窗长不拍脑袋：
#   由"最后一笔 $2007 读落在第几帧"算出来，窗外只要还剩读没被归属就红（实测窗 2391 帧／盖住 1846 笔全部）。
# ★读数一·刷新时机＝这笔读"顺带刷进下一格"：第 k 笔读回值＝第 k-1 笔顺带 fetch 的那一格 1845/1845，
#   两盘同形；独立算的读回值＝机器实读 1846/1846、独立算的 fetch 值＝机器读后 readBuffer 1846/1846。
#   同一条事件流上的三种错法大面积不中：读前就刷 929/1845、缓冲从不刷新 273/1845、名表不查镜像表
#   分母 0（本带没有名表样本）——正解全中而错法只中一半以下，这条链条才有区分力。
# ★读数二·"$2007 只缺一格缓冲"这句要更正（本批最有用）：那一格只是时间层，字节内容层在带外。
#   第二写手＝mmc3.js reloadChr 把 CHR ROM 整块 dst.set 进 ppu.vramMem：本带 bot10 执行 279406 次／
#   advL4 275342 次，触发口是 $8000/$8001（实测写 577751／569623 次），根本不在 io 带 [$2000,$4017] 里
#   ⇒ add20 那张 io 分类账看不见它。这 1846 笔 fetch 到的格子 100% 归"换 bank 拷贝"。
#   ⇒ 实现②要为 $2007 长出的是"一格缓冲＋一个 CHR 内容层（由带外换 bank 决定）"，不是只长一格寄存器。
# ★读数三·显存两个写手各管一片：$2007 写只碰 ≥$2000（镜像目标逐笔现验，越界 0 次），换 bank 拷贝只碰
#   0..$1FFF（源码守卫 8 个 0x400 块＋8*0x400==0x2000 现算）⇒ 影子只维护 ≥$2000 且只在写后比对，
#   全带 746 次写后比对零分岔、带末差异 0 格。CHR 区那侧 $2007 写 0 笔生效（canWriteChr 恒 false，守卫已钉）。
# ★读数四·口径自身有代价（实测，写下来免得下次再试）：给 ppu 实例装访问器，这台机器立刻掉进
#   dictionary mode，400 帧从 4.1s 变 20.7s（5 倍）；改装原型再删自有属性一样慢；窗只装一帧再拆也
#   不恢复（dictionary 是粘的）⇒ 全带改用检查点口径：每笔总线读写后＋每帧末＋每笔 $2007 读前各看
#   一次这一格，351734018 个检查点上 readBuffer 变动 0 次；再配静态枚举＝整个 boards/dd2 只有 4 处
#   对 readBuffer 赋值（video.js:53 构造置 0，167/168/172 全在 readData 体内）。
#   口径限制明写在断言文案里：同一次总线读写内部"换进又换回"检查点照不出来，那一段由 setter 窗负责。
# ★读数五·$2007 读是成簇的，不是每帧都有：1846 笔全落在第 7..2390 帧（876／538／432 三簇），
#   之后 9600 帧这一格一动不动；两盘这一组逐笔签名相同（$cf0cd950）＝两盘独立性在这组上没有证人，
#   别拿本件的 1846 笔去顶 add20 那条两盘 io 事件流断言。
# ★缺样本 10 条（两盘各 5，露在清单末尾）：名表分支／调色板分支 0 样本（⇒ 镜像表与调色板掩码＋
#   openBus 高位这两条只有静态与合成例撑，动态没走过），另两个刷新站（168/172 行）0 样本，
#   渲染行内读 $2007 0 样本（_incV 的另一条分支没验全），锁存副作用因本卡 latchAccess 是空函数
#   在参照机上无法验证。这些是"本带看不见"，不是"已证"。
# ★本批登记的缺陷形状：① stdout 里印"用时 Xs"＝两跑必然不同，这条在两跑对拍前先自查出来并搬到
#   stderr（先前几件的"stdout 逐字节可复现"是口头承诺，这次真去 cmp 才算数）；
#   ② 第一版每笔读做 32KB 影子全表比对、每次换 bank 打 8192 格标记，两盘 12000 帧要 22 分钟；
#   热点不是猜的——分档 bench（none／加钩子／加访问器）量出来访问器才是主犯，于是改成
#   "两个写手各管一片＋归属用序号法＋影子只在写后比对"，全带快 5 倍且结论一字未改；
#   ③ 两趟若共用同一进程里的同一个 ppu，短窗那趟会被上一趟留下的 dictionary 拖慢，也分不清是谁
#   拖的 ⇒ 短窗必须另起一台新鲜机器，并用每帧前缀签名自证"我是全带那条轨迹的前缀"；
#   ④ 归属窗不许拍脑袋定长：由数据算（最后一笔读所在帧）并挂断言，窗外还有读就红——抬 --rb-cap
#   或把结论范围写窄，都不许悄悄缩口径。
# 现场读数：evidence/p5c15_add21_ppudata.txt（174 行／25,569 字节，两跑逐字节相同，56 条断言全 PASS）；
#   全带耗时 bot10 110.7s／advL4 114.9s，短窗 2391 帧×2 盘各约 139s（这些只进 stderr，不进产物）。
# ★对通道决策的影响：边界不变（②只到 io 栅栏）。但 add20 那句"只缺一格缓冲"按读数二更正为
#   "一格缓冲＋CHR 内容层（带外换 bank 决定）"——$2007 这一组的字节内容不由 io 带内的状态决定，
#   想复算它必须把 mapper 的 CHR 换 bank 一起长出来，这比 add20 估的成本高。
# 下一批候选：① 手柄＋状态口两组（占 io 读 99%）做成实现②的第一批状态；② 移位计数>=8 那一支换
#   观测带才有样本；③ 名表／调色板两条分支要动态验，得找一条会把 $2007 指到 $2000-$3EFF 的观测带
#   （自然回放里没有）；④ HANDOFF 是否压缩仍由用户定。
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
OWN = "evidence/p5c15_producer_add21.py"
if HEAD_MARK in old and sha(ME) not in old:
    io.open(CHK, "a", encoding="utf-8").write(sha(ME) + "  " + OWN + "\n")
    print("已登记本生产者自己的哈希行（add21 段上一趟已落盘，这一趟不重复改注记）")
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
pp = os.path.join(W, PPU)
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
    pre.append("清单里已有 add21 段＝本件不幂等")
if pre:
    print("PASS1 拒跑：前置不成立")
    die(pre)
print("PASS1 前置成立：" + str(len(UNCHANGED)) + " 件现场哈希＝清单权威行（期望值现读，通道五件在内）；"
      "两件新产物哈希与预期一致；读数全绿（" + str(SHAPE["pass"]) + " 条断言、" + str(SHAPE["lines"])
      + " 行、" + str(SHAPE["bytes"]) + "B，无 $$／undefined／NaN）且注记引用读数 " + str(len(QUOTE))
      + " 项逐个命中；清单尚无 add21 段")

new = old.rstrip("\n") + "\n" + BLOCK.rstrip("\n") + "\n"
for rel in ["tools/io_ppudata_lifecycle.js", PPU]:
    new += sha(os.path.join(W, rel)) + "  " + rel + "\n"
io.open(CHK, "w", encoding="utf-8").write(new)
print("已追加 add21 注记与两件哈希行；再跑本件必须拒（第三趟拒）")
