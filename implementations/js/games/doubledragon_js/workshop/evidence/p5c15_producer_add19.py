#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5c15 add19 生产者：把"给 prev vs addrHi 造能开庭的现场"这件读数登记进清单。

与 add16/add17/add18 同形：不改 tools/arithgrid.js。零改动不靠口头——PASS1 从清单权威行现读期望值
逐条比对（期望值不手抄），通道或前几件被动过就拒跑。UNCHANGED 这次把 add18 那四件也一并列入。
两趟式：PASS1 前置（现场＝权威行、清单尚无 add19 段、四件新产物哈希与预期一致、两件读数各自成形）；
PASS2 形状（追加后整份清单自审失配 0）；本件自己的哈希行由第二趟补登记，再跑必须拒。
★QUOTE 沿用 add18 立下的槛：注记里引用的每个读数都以子串回产物现核，抄错一位拒跑。
"""
import hashlib, io, os, re, sys

W = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CHK = os.path.join(W, "evidence", "p5c15_checksums.txt")
ME = os.path.abspath(__file__)
PROBE = "evidence/p5c15_add19_probe.txt"
NEG = "evidence/p5c15_add19_negctl.txt"
UNCHANGED = ["tools/arithgrid.js", "tapes/dd2_arith_grid_v1.jsonl", "tapes/dd2_arith_grid_v1.gate.txt",
             "evidence/p5c15_gate.txt", "tools/openbus_lineage_falsify.js",
             "evidence/p5c15_add14_falsify.txt", "tools/io_fence_beyond_probe.js",
             "evidence/p5c15_add16_probe.txt", "evidence/p5c15_producer_add16.py",
             "evidence/p5c15_producer_add16b.py", "tools/openbus_rule_discriminate.js",
             "evidence/p5c15_add17_probe.txt", "evidence/p5c15_producer_add17.py",
             "tools/io_band_survey.js", "evidence/p5c15_add18_survey.txt",
             "evidence/p5c15_add18_shortband_fail.txt", "evidence/p5c15_producer_add18.py"]
NEW_FILES = {"tools/io_prev_disambiguate.js": "620f9b68", NEG: "497c80ca",
             PROBE: "622ac5f5", "tools/io_prev_disambiguate_negctl.js": "f2808b56"}
# 注记里出现过的读数，逐个回产物里现核（抄错一位就拒跑）
QUOTE = [
    "prev 中 20/20、addrHi 中 0/20",
    "分手样本里 addrHi 赢 0 条",
    "PPU 写只读口 18 条全部读回 openBus 锁存（其中 prev 输 15 条）",
    "DEV 组 20/24 条 prev 输",
    "$4015 那一笔返回 $00 却没驱动总线（读前读后 dataBus 同为 $5a）",
    "addrHi 赢而 prev 输 6/10 条、两条都不中 4/10 条",
    "FLOAT 组（APU 写只读口）每一条实读都必须＝读前 dataBus（实测 0/24 条例外",
    "PPUWO 组每一条实读都必须＝ppu.openBus（实测 0/18 条例外",
    "A 族必须有 prev≠addrHi 的样本（实测 65/65 条）",
    "真指令流（B 族）里 prev 与 addrHi 分手 3/7 条",
    "prev 是取指的 3 条一条都没分手",
    "形状⑵＝跨页同页 dummy 读，B 族实拿 3 条",
    "io 读的紧邻前一笔是写事务的共 0 条",
    "io 读 $4004 落在第 3 笔、取中断向量落在第 9 笔",
    "io 读 7 条；prev 是 pc−1 处取指 3 条；prev 是跨页同页 dummy 读 3 条；prev 是写事务 0 条",
    "实读低 5 位与它不一致的有 10/10 条",
]
QUOTE_NEG = [
    "[子进程退出码] 1",
    "[主件红掉的断言] 共 3 条",
    "FLOAT 组（APU 写只读口）每一条实读都必须＝读前 dataBus（实测 16/24 条例外",
    "A 族现场落点自证：每一次 prev 都必须正是我们摆下去的那一笔（实测 39 处不对",
    "rd$4015 现场里 $4015 那一笔必须做到「有返回值、但读前读后 dataBus 同值」（实测 0/13 条满足",
    "四条源码结构守卫在破坏下必须仍然 PASS（实得守卫行 4 行，其中红 0 行）",
    "除三条指定断言外还红了的] 0 条",
]
HEAD_MARK = "add19＝给 prev vs addrHi 造出能开庭的现场"

BLOCK = r'''# ── add19＝给 prev vs addrHi 造出能开庭的现场（io_prev_disambiguate＋反向验证件；通道一字未动）
# 动机＝add18 量到自然回放里 prev（上一条总线事务驱动在总线上的值）与 addrHi（本址高字节）分手 0 条，
#   机理是绝对寻址 io 读的紧邻前一笔天然就是 pc−1 处那次取指、取回的又正是本址高字节（100.0%），
#   换观测带撞不出来；并把三个候选形状写进预注册：⑴写后立即读 ⑵变址跨页 ⑶IRQ 插在取指与读之间。
#   本件就是把这三个形状逐个摆出来：不判定、不进闸门表、不碰通道、不写 tapes/、不命名 R-*。
# 两族现场分开记账（证的不是同一件事）：A 族＝总线级合成事务序（按序直接调 bus.read/bus.write，不经
#   指令流，回答 io 读回路本身有几条来源）；B 族＝真 6502 指令流（程序写进 $6000 那页 SRAM，
#   cpu.step() 逐条跑，回答形状在真程序里到底存不存在）。★两族量的都是参照实现 boards/dd2/memory.js
#   的 io 读回路，不是真机硬件；这句话不许说成"原始硬件如此"，通道的可验证范围本来就止于参照机。
# ★读数一·A 族确实能开庭：prev≠addrHi 65/65 条。FLOAT 组（$4000..$4013 APU 写只读口）prev 中 20/20、
#   addrHi 中 0/20，分手样本里 addrHi 赢 0 条＝在写只读口上"读回＝总线锁存"这一条全胜。
# ★读数二·但 prev 不是唯一来源：参照实现实际是三条来源选一＋一个按位混合——PPU 写只读口 $2001/$2003/
#   $2006 共 18 条全部读回 openBus 锁存（prev 输 15 条）；DEV 组（$2002/$2004/$2007/$4015）20/24 条
#   prev 输；$4015 那一笔返回 $00 却没驱动总线（读前读后 dataBus 同为 $5a）＝应答根本不上总线；
#   手柄口 $4016/$4017 是按位混合：高 3 位条条来自总线锁存（10/10），低 5 位条条来自设备（按 A 的现场
#   实读 $41 $41、未按键的现场 $40/$60，与总线锁存低 5 位不一致 10/10）。⇒ 顺手记下反向陷阱：PAD 组
#   addrHi 赢而 prev 输 6/10 条、两条都不中 4/10 条——$40xx 的址高字节本来就是 $40，与总线锁存的高 3 位
#   天然同值，看着像 addrHi 预测得准，其实它只是没被低 5 位打扰。
# ★读数三·预注册的三个形状只有 ⑵ 存在：B 族 io 读 7 条、分手 3/7 条，全部由跨页变址那笔同页 dummy 读
#   造成（prev 是取指的 3 条一条都没分手，与 add18 长带 100.0% 那条同向）；形状⑴（写后立即读）在真
#   指令流里造不出——io 读的紧邻前一笔是写事务的共 0 条，写完 CPU 必然先取下一条指令，写值早被取指覆盖
#   （A 族的 wr$4011 现场摆得出这个次序，但那是合成事务序，不是程序排得出的次序）；形状⑶（IRQ 插在
#   取指与读之间）也插不进——B5 里 io 读 $4004 落在第 3 笔、取中断向量落在第 9 笔，中断在指令边界响应。
# ★反向验证件（tools/io_prev_disambiguate_negctl.js）＝本批最有分量的一件：子进程里用 Module._load
#   钩子把参照实现改坏两处（_regLoad 的 APU 默认分支 dataBus→openBus；Bus.read 的 $4015 应答改成顺手
#   驱动总线），主件必须退出码 1、且恰好红在那三条动态断言上（FLOAT 读回＝读前 dataBus／A 族落点自证／
#   rd$4015 那笔没驱动总线），而四条源码结构守卫全部仍然 PASS、额外红 0 条＝静态守卫只读文本，行为被
#   换掉它不会响，能响的只有动态断言——这就是"源码守卫"与"行为断言"必须分层的原因。钩子只活在子进程，
#   主件与通道一字未改。
# ★本件自己绊了六处，前四处是新的或复发的缺陷形状：① 格式化助手叠 `$`——`"$"+$4(...)` 又叠一层，
#   输出成 `$$4000`；正向输出走不到那条分支，所以正向两跑永远看不见，是**反向验证件**先把红行里的
#   `$$4000` 照出来的 ⇒ 加末道"输出格式自检"（整份输出不许有 $$／undefined／NaN／[object），且它红
#   的时候改退出码、不再写"本件 PASS"；② opcode 记错——0xB9 是 abs,Y 不是 abs,X，抄错使跨页压根没
#   发生，而装载自检、退出码、探针址读到三项全绿，只有逐笔事务序打印能发现＝形状类自测必须打到事务序；
#   ③ 给 CPU 的步数不够（B5 只跑 1 步进不了中断），把"没发生"当成"实测不存在"⇒ 现在每条形状先断言
#   现场真的发生过（探针址读到、中断向量真取过）；④ 判读文案与断言自相矛盾（第一版写着"写后立即读
#   也造得出（prev 是写事务 0 条）"，而 0 条正是造不出）＝判读必须与断言同用一批现算值，不许事后手写；
#   ⑤ PAD 现场缺一个按键样本，低 5 位那半边根本没被测到；⑥ 落点自证只核 prev 的址与值、没核它到底
#   有没有驱动总线，$4015 那种"有返回值但不上总线"的应答会蒙混过关。
# 现场读数：evidence/p5c15_add19_probe.txt（328 行／34,488 字节，两跑逐字节相同，33 条断言全 PASS，
#   计时与 rss 走 stderr）；反向件 evidence/p5c15_add19_negctl.txt（28 行／3,933 字节，两跑相同）。
# ★对通道决策的影响：维持 add18 定的边界（②只到 io 栅栏）不变，但理由更强了——参照实现在 io 带上跑的
#   是"总线锁存／设备应答／openBus 锁存"三选一再加手柄口按位混合，prev 与 addrHi 谁单独上位都会在
#   一部分址上输；真要长出一级，先长的是"来源选择"这一层，而不是在 prev／addrHi 中间挑一个。
# 下一批候选：① io 读回值的"来源选择"能不能在自然回放里逐笔判定（比 prev／addrHi 更上一层）；
#   ② 判定加第二级、③ 实现③长出总线历史，仍排在"有一个能分开庭审的现场"之后，而这条现在只覆盖了
#   跨页变址一类形状；③ HANDOFF 是否压缩仍由用户定。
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
OWN = "evidence/p5c15_producer_add19.py"
if HEAD_MARK in old and sha(ME) not in old:
    io.open(CHK, "a", encoding="utf-8").write(sha(ME) + "  " + OWN + "\n")
    print("已登记本生产者自己的哈希行（add19 段上一趟已落盘，这一趟不重复改注记）")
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
pp = os.path.join(W, PROBE)
if os.path.exists(pp):
    raw = io.open(pp, "rb").read()
    txt = raw.decode("utf-8")
    lines = txt.split("\n")
    if "本件 PASS" not in txt:
        pre.append("探针读数里没有\"本件 PASS\"＝它自己就没通过，不能登记成结论")
    for line in lines:
        if line.startswith("  FAIL  "):
            pre.append("探针读数里有红断言：" + line.strip()[:120])
    for q in QUOTE:
        if q not in txt:
            pre.append("注记引用的读数在探针产物里找不到：" + q)
    nA = len([l for l in lines if l.startswith("  PASS  ")])
    if nA != 33 or len(lines) - 1 != 328 or len(raw) != 34488:
        pre.append("探针产物的形状与注记不符：断言 PASS 行 " + str(nA) + "（注记写 33）／行数 "
                   + str(len(lines) - 1) + "（注记写 328）／字节 " + str(len(raw)) + "（注记写 34488）")
    if "$$" in txt or "undefined" in txt or "NaN" in txt:
        pre.append("探针产物里有 $$／undefined／NaN＝格式化助手又叠了一层 $ 或某个值没取到，这份读数不能登记")
np = os.path.join(W, NEG)
if os.path.exists(np):
    raw2 = io.open(np, "rb").read()
    txt2 = raw2.decode("utf-8")
    l2 = txt2.split("\n")
    if "本件 PASS：主件的动态断言" not in txt2:
        pre.append("反向件自己没通过＝它没能证明主件有牙，不能登记成结论")
    for line in l2:
        if line.startswith("  FAIL  "):
            pre.append("反向件里有红断言（那说明主件对改坏的参照实现没反应到预期位置）：" + line.strip()[:120])
    for q in QUOTE_NEG:
        if q not in txt2:
            pre.append("注记引用的读数在反向件产物里找不到：" + q)
    if len(l2) - 1 != 28 or len(raw2) != 3933:
        pre.append("反向件形状与注记不符：行数 " + str(len(l2) - 1) + "（注记写 28）／字节 " + str(len(raw2))
                   + "（注记写 3,933）")
if HEAD_MARK in old:
    pre.append("清单里已有 add19 段＝本件不幂等")
if pre:
    print("PASS1 拒跑：前置不成立")
    die(pre)
print("PASS1 前置成立：" + str(len(UNCHANGED)) + " 件现场哈希＝清单权威行（期望值现读）；四件新产物哈希与预期一致；"
      "探针读数全绿（33 条断言、328 行、34,488B，无 $$）且注记引用读数 " + str(len(QUOTE)) + " 项逐个命中；"
      "反向件红得恰好在位置上（引用读数 " + str(len(QUOTE_NEG)) + " 项命中）；清单尚无 add19 段")

new = old.rstrip("\n") + "\n" + BLOCK.rstrip("\n") + "\n"
for rel in ["tools/io_prev_disambiguate.js", PROBE, "tools/io_prev_disambiguate_negctl.js", NEG]:
    new += sha(os.path.join(W, rel)) + "  " + rel + "\n"
io.open(CHK, "w", encoding="utf-8").write(new)
print("已追加 add19 段＋4 条哈希行；清单 " + str(len(old.encode("utf-8"))) + "B → "
      + str(len(new.encode("utf-8"))) + "B（删除行 "
      + str(len([1 for l in old.split("\n") if l and l not in new.split("\n")])) + "）")
n, mis = audit(new)
print("PASS2 自审：" + str(n) + " 条权威哈希行，失配 " + str(len(mis)))
if mis:
    die(mis)
