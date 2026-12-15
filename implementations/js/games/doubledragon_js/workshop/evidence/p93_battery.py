#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b93 变异电池：把「干预判据有没有牙」做成可复算的格子，而不是宣称。
做法＝读同一批 A 档原始事件流，在内存里造一格变异，喂给同一个判据（evidence/p93_motion_check.py），
看它红在哪几条；红的判据号必须与预期**完全相等**，多红少红都算 BAD。
★本批新加的三条腿各有一格：BA12 抹掉「挡住路由＝挡住位移」的证人；BA13 让 Δ 与内核乘积脱钩；
  BA14 让写回失去内核来源。BA13/BA14 只改字段值不删事件——删 base 流的事件会同时挪动公共前缀，
  把 C2 一起带红＝一格测两件事，分不出谁在证明什么（P5b92 的 BA02/BA03 删的是 int 侧决策点之后的
  事件，没有这个问题，不能照抄到这里）。
分类（★只有 BAD 不为零才是交付问题）：
  BASE      不变异，必须 FAIL=0
  CAUGHT    变异必须让判据红，且红集与预期逐条相等
  REGISTER  判据按分工看不见这条，写明谁负责（本批＝带长读数由 C9 的原件 sha 负责）
  VACUOUS   故意改判据**不该读**的字段，必须整份报告逐字节不变（证明没把无关字段当证人）
  THROW     判据自身读不动输入（坏 JSON 行）＝退出码既不是 0 也不是 1
用法: python3 evidence/p93_battery.py --dir=/tmp/p93_acc
"""
import argparse, copy, glob, json, os, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
WS = os.path.dirname(HERE)   # workshop 根：tapes/ 在这里（首版多剥一层会把 --tapes 解错）
ap = argparse.ArgumentParser()
ap.add_argument("--dir", default="/tmp/p93_acc")
A = ap.parse_args()
files = sorted(glob.glob(os.path.join(A.dir, "A_*.jsonl")))
if len(files) < 4:
    sys.stderr.write("电池需要至少 4 条 A 档流（base+ctrl+int×2），实为 " + str(len(files)) + "\n")
    sys.exit(2)
SRC = {}
for fp in files:
    SRC[os.path.basename(fp)] = [json.loads(l) for l in open(fp, encoding="utf-8") if l.strip()]


def run(docs, broken=None):
    with tempfile.TemporaryDirectory() as d:
        for name, arr in docs.items():
            with open(os.path.join(d, name), "w", encoding="utf-8") as f:
                for o in arr:
                    f.write(json.dumps(o, ensure_ascii=False, sort_keys=True) + "\n")
        if broken is not None:
            with open(os.path.join(d, "A_zbroken.jsonl"), "w", encoding="utf-8") as f:
                f.write(broken)
        p = subprocess.run([sys.executable, os.path.join(HERE, "p93_motion_check.py"),
                            "--dir=" + d, "--pass=A", "--tapes=tapes"],
                           cwd=WS, capture_output=True, text=True)
        if p.returncode not in (0, 1):
            return "THROW", set(), p.stdout + p.stderr
        red = set()
        for line in p.stdout.split("\n"):
            if "[FAIL] " in line:
                red.add(line.split("[FAIL] ")[1].split(" ")[0])
        return "OK", red, p.stdout


def pick(**kw):
    for name in sorted(SRC):
        mt = next(o for o in SRC[name] if o["t"] == "meta")
        if all(str(mt.get(k)) == str(v) for k, v in kw.items()):
            return name
    raise SystemExit("电池找不到满足 " + json.dumps(kw) + " 的流（跑名册与电池预期脱节）")


def docs(name, fn):
    d = copy.deepcopy(SRC)
    fn(d[name])
    return d


def meta(arr):
    return next(o for o in arr if o["t"] == "meta")


def summ(arr):
    return next(o for o in arr if o["t"] == "sum")


F = pick(mode="int", op="clrb5", tape="tape_fuzz_long")      # 正向：清 bit5
S = pick(mode="int", op="setb5", tape="tape_fuzz_long")      # 反向：置 bit5
S2 = pick(mode="int", op="clrb5", tape="tape_advL4")   # BA13/BA14 的宿主（见下面注释）
C = pick(mode="ctrl", tape="tape_fuzz_long")
B = pick(mode="base", tape="tape_fuzz_long")
BA = pick(mode="base", tape="tape_advL4")
# ★BA13/BA14 的宿主必须同时满足两件事：① 是 int 流（不能是 base／ctrl）；② 变异点在决策拍之后。
#   ①的原因＝base 与 ctrl 的 C2/C7 都是逐条比对，改 base（或改 ctrl）里的任何字段都会同时把
#     C2/C7 带红（首跑实测红集 C12,C2,C7 / C11,C2,C7＝一格测三件事，分不出谁在证明什么）；
#     改 int 流决策点之后的记录，C2 的首差异仍停在声明那次门读、C7 压根不看 int，
#     于是红集里只剩全局腿 C12／C11。
#   ②选 clrb5 而不是 setb5 的原因（第二跑实测）＝四条 setb5 int 流在决策拍之后**一条写回都没有**
#     （advL4 s0a636：1852 条 T 全部落在 tk<=634，base 同带 tk>635 有 768 条；fuzz 同形 −28）
#     ＝这两条带里当拍抹掉槽 0 的路由之后，带内其后的坐标写回整段消失，构造不出"决策点之后的写回"。
#     clrb5/advL4 的 int 流决策拍之后有 461 条 Δ≠0 写回、377 条同拍同槽有写回的内核入口，余量够。
# 所有 int 的决策拍：BA13/BA14 要避开它们（决策拍上的字段是 C11 的证人）
DEC = set()
for nm in SRC:
    if next(o for o in SRC[nm] if o["t"] == "meta")["mode"] == "int":
        ivx = next(o for o in SRC[nm] if o["t"] == "sum")["iv"]
        DEC.add((ivx["tk"], ivx["s"]))


def copy_T_at(arr, src, iv):
    n = 0
    for o in src:
        if o["t"] == "T" and o["arm"] and o["tk"] == iv["tk"] and o["s"] == iv["s"]:
            arr.append(dict(o))
            n += 1
    if not n:
        raise SystemExit("base 侧决策拍没有 arm 写回可抄（BA12 失去构造条件）")


def zero_product_of_free_T(arr, tkmin=-1):
    """挑一条不在任何决策拍上、且在宿主决策拍之后的 arm 写回：乘积字节清零、Δ 留着不动＝Δ 与乘积脱钩。
    tkmin＝宿主自己的决策拍：变异点若落在决策拍之前，C2 的首差异会变成这条记录而不是声明的门读。"""
    for o in arr:
        if o["t"] == "T" and o["arm"] and o["tk"] > tkmin and (o["tk"], o["s"]) not in DEC and o["delta"] != 0:
            o["p2f"] = 0
            o["p30"] = 0
            o["p2b"] = 0
            o["p2c"] = 0
            return
    raise SystemExit("这条流里没有可用的非决策拍写回（BA13 失去构造条件）")


def zero_d_of_free_kernel(arr, tkmin=-1):
    """挑一条不在任何决策拍上、在宿主决策拍之后、同拍同槽有非零写回的内核入口：d 改成 0。
    只挑该 (拍,槽) 上唯一一条内核入口：判据 C11 的 kmap 按后写覆盖，同键多条时改一条仍可能被
    另一条 d>0 顶住＝变异自己没牙（P5b47 rolskip 的同类教训）。"""
    tset = set((o["tk"], o["s"]) for o in arr if o["t"] == "T" and o["arm"] and o["delta"] != 0)
    kn = {}
    for o in arr:
        if o["t"] == "k":
            kn[(o["tk"], o["s"])] = kn.get((o["tk"], o["s"]), 0) + 1
    for o in arr:
        if (o["t"] == "k" and o["d"] > 0 and o["tk"] > tkmin and kn[(o["tk"], o["s"])] == 1
                and (o["tk"], o["s"]) in tset and (o["tk"], o["s"]) not in DEC):
            o["d"] = 0
            return
    raise SystemExit("这条流里没有可用的非决策拍内核入口（BA14 失去构造条件）")


def iv_of(name):
    return summ(SRC[name])["iv"]


def find_gate(arr, iv):
    return next(o for o in arr if o["t"] == "g" and o["tk"] == iv["tk"]
                and o["s"] == iv["s"] and o["i"] == iv["i"])


def drop_route_at(arr, iv):
    i = next(i for i, o in enumerate(arr)
             if o["t"] == "r" and o["tk"] == iv["tk"] and o["s"] == iv["s"])
    del arr[i]


def drop_kernel_at(arr, iv):
    i = next(i for i, o in enumerate(arr)
             if o["t"] == "k" and o["tk"] == iv["tk"] and o["s"] == iv["s"])
    del arr[i]


cells = [
    ("BA01", "BASE", "原样交付流", B and {}, lambda d: d, set()),
]
# ── CAUGHT ──────────────────────────────────────────────────────────────────
ivF = iv_of(F)
ivS = iv_of(S)
ivS2 = iv_of(S2)
cells += [
    ("BA02", "CAUGHT", "int(clrb5) 删掉干预拍新出现的那条路由（翻转后果被抹）", F, {},
     lambda a: drop_route_at(a, ivF), {"C4"}),
    ("BA03", "CAUGHT", "int(clrb5) 删掉干预拍那条内核入口（K 跟随句柄的证人被抹）", F, {},
     lambda a: drop_kernel_at(a, ivF), {"C6"}),
    ("BA04", "CAUGHT", "int(clrb5) 把干预那次门读的读数改回 base 值（读数说谎）", F, {},
     lambda a: find_gate(a, ivF).update({"v": find_gate(SRC[B], ivF)["v"]}), {"C3"}),
    ("BA05", "CAUGHT", "int(clrb5) 谎称干预没落地（applied=false 的空干预）", F, {},
     lambda a: summ(a).update({"applied": False}), {"C3"}),
    ("BA06", "CAUGHT", "int(clrb5) 的分支腿 tya 计数 +1（腿与位读数分家）", F, {},
     lambda a: summ(a)["markers"].update({"tya": summ(a)["markers"]["tya"] + 1}), {"C10"}),
    ("BA07", "CAUGHT", "ctrl 流末尾多出一条事件（机制中性对照被污染）", C, {},
     lambda a: a.append(dict(next(o for o in a if o["t"] == "r"))), {"C7"}),
    ("BA08", "CAUGHT", "ctrl 汇总 routes.bySlot 多一键（汇总第二条腿）", C, {},
     lambda a: summ(a)["routes"]["bySlot"].update({"9": 1}), {"C7"}),
    ("BA09", "CAUGHT", "base 的录像带原件 sha 被改（换带必须红）", B, {},
     lambda a: meta(a).update({"srcSha256": "0" * 64}), {"C9"}),
    ("BA10", "CAUGHT", "ctrl 的挂点名册少一个变换件入口", C, {},
     lambda a: meta(a).update({"sites": meta(a)["sites"].replace("xp=ph$09f30,", "")}), {"C1"}),
    ("BA11", "CAUGHT", "int(setb5) 把本该消失的路由塞回干预拍", S, {},
     lambda a: a.append(dict(next(o for o in SRC[B]
                                  if o["t"] == "r" and o["tk"] == ivS["tk"] and o["s"] == ivS["s"]))),
     {"C4"}),
]
cells += [
    ("BA12", "CAUGHT", "★int(setb5) 把 base 当拍的坐标写回照抄过来（挡住路由却留住位移）", S, {},
     lambda a: copy_T_at(a, SRC[B], ivS), {"C11"}),
    ("BA13", "CAUGHT", "★int(clrb5/advL4) 一条决策点之后写回的乘积字节清零、Δ 不动（Δ 与乘积脱钩）",
     S2, {}, lambda a: zero_product_of_free_T(a, ivS2["tk"]), {"C12"}),
    ("BA14", "CAUGHT", "★int(clrb5/advL4) 一条决策点之后内核入口 d 改成 0、写回却还在（写回失去内核来源）",
     S2, {}, lambda a: zero_d_of_free_kernel(a, ivS2["tk"]), {"C11"}),
    ("BA15", "CAUGHT", "int(clrb5) 的 transform.unclosed 报 1（T 配对通道漏收口）", F, {},
     lambda a: summ(a)["transform"].update({"unclosed": 1}), {"C1"}),
]
cells.append(("BA16", "REGISTER", "base 的自报带长 -1（判据不读 framesFull；带身份由 C9 的原件 sha 逐条现算）",
              BA, {}, lambda a: meta(a).update({"framesFull": meta(a)["framesFull"] - 1}), set()))
cells.append(("BA17", "VACUOUS", "ctrl 的 sigFields／coordFields 标签改字（判据不读它们）", C, {},
              lambda a: meta(a).update({"sigFields": "$xx..$yy", "coordFields": "yy"}), set()))

base_status, base_red, base_out = run(copy.deepcopy(SRC))
rows, bad = [], 0
if base_red or base_status != "OK":
    bad += 1
    rows.append(("BA01", "BAD", "原样交付流判据不干净（红集 " + ",".join(sorted(base_red)) + "）",
                 base_red, set()))
else:
    rows.append(("BA01", "BASE", "原样交付流（不变异，判据必须 FAIL=0）", base_red, set()))
for cid, cat, desc, name, _kw, fn, want in cells[1:]:
    if cat == "THROW":
        continue
    status, red, out = run(docs(name, fn))
    ok = (red == want) if cat == "CAUGHT" else (status == "OK" and red == set())
    if cat == "VACUOUS":
        ok = ok and (out == base_out)
    if not ok:
        bad += 1
        rows.append((cid, "BAD", desc, red, want))
        continue
    rows.append((cid, cat, desc, red, want))
status, red, out = run(copy.deepcopy(SRC), broken='{"t":"meta"\n坏行\n')
if status != "THROW":
    bad += 1
    rows.append(("BA18", "BAD", "坏 JSON 行判据没崩（红集 " + ",".join(sorted(red)) + "）", red, set()))
else:
    rows.append(("BA18", "THROW", "目录里塞一条坏 JSON 行 ⇒ 判据读不动输入即崩（不静默半跑）", set(), set()))

cnt = {}
out = []
for cid, cat, desc, red, want in rows:
    cnt[cat] = cnt.get(cat, 0) + 1
    out.append("[" + cat + "] " + cid + " " + desc
               + "｜红集=" + (",".join(sorted(red)) or "空")
               + ("｜预期=" + ",".join(sorted(want)) if cat == "CAUGHT" else ""))
out.append("[总计] BASE " + str(cnt.get("BASE", 0)) + " / CAUGHT " + str(cnt.get("CAUGHT", 0))
           + " / REGISTER " + str(cnt.get("REGISTER", 0)) + " / VACUOUS " + str(cnt.get("VACUOUS", 0))
           + " / THROW " + str(cnt.get("THROW", 0)) + " / BAD " + str(bad))
sys.stdout.write("\n".join(out) + "\n")
sys.exit(1 if bad else 0)
