#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5c15 add16b＝把 add16 注记里那句"零改动直证"从手抄哈希改成指针（勘误＋去复抄）。

现场：add16 的注记写"golden 167e2a63"，现场权威行是 167e2f93——同一个手抄错误在本批出现过
两次（第一次被生产者 PASS1 抓住，第二次落进了注记）。注记里的哈希是**给下一批人当依据抄的**，
抄错一位就等于留了一条追不上现场的"直证"。修法沿用 add13 的形状：注记不复抄读数，改成指向
权威行；顺带把这条勘误如实登记，不去改写已推送的历史（远端 a3db1124 的提交消息里带着同一处
笔误，本地修正后的消息是 04cd64a，两份 tree 与四个 blob 已逐字节核过相同）。

两趟式：PASS1 验锚点唯一命中＋通道六件仍＝清单权威行；PASS2 语法与形状（改后清单自审失配 0、
纯追加以外只允许那一处替换、被替换掉的错误前缀不再出现在任何注记里）。
"""
import hashlib, io, os, re, sys

W = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CHK = os.path.join(W, "evidence", "p5c15_checksums.txt")
ME = os.path.abspath(__file__)
UNCHANGED = ["tools/arithgrid.js", "tapes/dd2_arith_grid_v1.jsonl", "tapes/dd2_arith_grid_v1.gate.txt",
             "evidence/p5c15_gate.txt", "tools/openbus_lineage_falsify.js",
             "evidence/p5c15_add14_falsify.txt", "tools/io_fence_beyond_probe.js",
             "evidence/p5c15_add16_probe.txt", "evidence/p5c15_producer_add16.py"]

OLD = r'''# 零改动直证（前缀）：工具 5a579920／golden 167e2a63／闸门文本 cb13bd9f／证据闸门文本 259538ce／
#   反向验证件 aab7cd88／其读数 5b07ff29——六件跑前跑后同哈希，本批没有任何一件被改写。'''
NEW = r'''# 零改动直证：**六件哈希不在注记里复抄**（复抄过一次就错了一次，见下），以本清单的权威哈希行为准；
#   add16 的"通道一字未动"由生产者 PASS1 现读权威行逐条比对，跑前跑后各一次，六件全部相同。
# ★本段自己的勘误登记：add16 注记原先手抄"golden 167e2a63"，权威行是 167e2f93——同一个手抄错在
#   本批出现过两次（第一次被生产者 PASS1 抓住，第二次落进注记）。注记里的哈希是给下一批人当依据
#   抄的，抄错一位＝留了一条追不上现场的"直证"。已推送的远端提交 a3db1124 消息里带着同一处笔误
#   （cherry-pick 取的是修正前的对象），本地修正后的消息是 04cd64a；两份 tree 与四个 blob 已逐字节
#   核过相同，故只在记录原地更正，不改写已推送的历史。'''

def sha(p):
    return hashlib.sha256(io.open(p, "rb").read()).hexdigest()

def die(ms):
    for m in ms:
        print("  · " + m)
    sys.exit(1)

old = io.open(CHK, encoding="utf-8").read()
OWN = "evidence/p5c15_producer_add16b.py"
pre = []
if "本段自己的勘误登记" in old and sha(ME) not in old:
    # 现场 B：勘误上一趟已经落盘，本件只补自己这一行哈希（生产者是自己那行的唯一写入者）
    io.open(CHK, "a", encoding="utf-8").write(sha(ME) + "  " + OWN + "\n")
    print("已登记本生产者自己的哈希行（勘误段上一趟已落盘，这一趟不重复改注记）")
    txt = io.open(CHK, encoding="utf-8").read()
    n = 0
    mis = []
    for line in txt.split("\n"):
        m = re.match(r"^([0-9a-f]{64})  (\S+)$", line)
        if not m:
            continue
        n += 1
        pth = os.path.join(W, m.group(2))
        if not os.path.exists(pth):
            mis.append("缺席 " + m.group(2))
        elif sha(pth) != m.group(1):
            mis.append("失配 " + m.group(2))
    print("PASS2 自审：" + str(n) + " 条权威哈希行，失配 " + str(len(mis)))
    if mis:
        die(mis)
    sys.exit(0)
if old.count(OLD) != 1:
    pre.append("待勘误的锚点命中 " + str(old.count(OLD)) + " 次（注记形状变了，本件要跟着改）")
if "本段自己的勘误登记" in old:
    pre.append("勘误段已存在＝本件不幂等")
rec = {}
for line in old.split("\n"):
    m = re.match(r"^([0-9a-f]{64})  (\S+)$", line)
    if m:
        rec[m.group(2)] = m.group(1)
for rel in UNCHANGED:
    if rel not in rec:
        pre.append("不在权威行里，无从对照：" + rel)
    elif sha(os.path.join(W, rel)) != rec[rel]:
        pre.append("通道文件被动过：" + rel + " 清单 " + rec[rel][:8] + " 现场 " + sha(os.path.join(W, rel))[:8])
if pre:
    print("PASS1 拒跑")
    die(pre)
print("PASS1 前置成立：锚点唯一；九件现场哈希＝权威行（含 add16 两件新产物与它自己的生产者）")

new = old.replace(OLD, NEW)
# 勘误后错误前缀只许以"被引用的错处"这一种身份存在（勘误段要如实写清原来抄成了什么）；
# 判断依据不是"看不看得到这串字符"，而是"那行不当依据的注记还在不在"。
if new.count(OLD) != 0:
    die(["替换后原注记仍在，等于没改"])
if new.count("167e2a63") != 1 or "原先手抄" not in new:
    die(["错误前缀 167e2a63 的出现次数＝" + str(new.count("167e2a63"))
         +"（应为 1：只许出现在勘误段那句引用里），或勘误段没写清原委"])
io.open(CHK, "w", encoding="utf-8").write(new)
print("已就地更正那两行；清单 " + str(len(old.encode("utf-8"))) + "B → " + str(len(new.encode("utf-8"))) + "B")

n = 0
mis = []
for line in new.split("\n"):
    m = re.match(r"^([0-9a-f]{64})  (\S+)$", line)
    if not m:
        continue
    n += 1
    p = os.path.join(W, m.group(2))
    if not os.path.exists(p):
        mis.append("缺席 " + m.group(2))
    elif sha(p) != m.group(1):
        mis.append("失配 " + m.group(2))
# 生产者自己的哈希行指向最终落盘的那份内容：本件写盘后再跑一趟（现场 B）补上，别手抄
io.open(CHK, "a", encoding="utf-8").write(sha(ME) + "  " + OWN + "\n")
print("PASS2 自审：" + str(n) + " 条权威哈希行，失配 " + str(len(mis)))
if mis:
    die(mis)
