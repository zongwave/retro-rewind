#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b92 变异电池：把「干预判据有没有牙」做成可复算的格子，而不是宣称。
做法＝读同一批 A 档原始事件流，在内存里造一格变异，喂给同一个判据（evidence/p92_int_check.py），
看它红在哪几条；红的判据号必须与预期**完全相等**，多红少红都算 BAD。
分类（★只有 BAD 不为零才是交付问题）：
  BASE      不变异，必须 FAIL=0
  CAUGHT    变异必须让判据红，且红集与预期逐条相等
  REGISTER  判据按分工看不见这条，写明谁负责（本批＝带长读数由 C9 的原件 sha 负责）
  VACUOUS   故意改判据**不该读**的字段，必须整份报告逐字节不变（证明没把无关字段当证人）
  THROW     判据自身读不动输入（坏 JSON 行）＝退出码既不是 0 也不是 1
用法: python3 evidence/p92_battery.py --dir=/tmp/p92_acc
"""
import argparse, copy, glob, json, os, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
WS = os.path.dirname(HERE)   # workshop 根：tapes/ 在这里（首版多剥一层会把 --tapes 解错）
ap = argparse.ArgumentParser()
ap.add_argument("--dir", default="/tmp/p92_acc")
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
        p = subprocess.run([sys.executable, os.path.join(HERE, "p92_int_check.py"),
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
C = pick(mode="ctrl", tape="tape_fuzz_long")
B = pick(mode="base", tape="tape_fuzz_long")
BA = pick(mode="base", tape="tape_advL4")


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
    ("BA10", "CAUGHT", "ctrl 的挂点名册少一个挂点", C, {},
     lambda a: meta(a).update({"sites": meta(a)["sites"].replace("tya=ph$08063", "")}), {"C1"}),
    ("BA11", "CAUGHT", "int(setb5) 把本该消失的路由塞回干预拍", S, {},
     lambda a: a.append(dict(next(o for o in SRC[B]
                                  if o["t"] == "r" and o["tk"] == ivS["tk"] and o["s"] == ivS["s"]))),
     {"C4"}),
]
cells.append(("BA12", "REGISTER", "base 的自报带长 -1（判据不读 framesFull；带身份由 C9 的原件 sha 逐条现算）",
              BA, {}, lambda a: meta(a).update({"framesFull": meta(a)["framesFull"] - 1}), set()))
cells.append(("BA13", "VACUOUS", "ctrl 的 sigFields 标签改字（判据不读它）", C, {},
              lambda a: meta(a).update({"sigFields": "$xx..$yy"}), set()))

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
    rows.append(("BA14", "BAD", "坏 JSON 行判据没崩（红集 " + ",".join(sorted(red)) + "）", red, set()))
else:
    rows.append(("BA14", "THROW", "目录里塞一条坏 JSON 行 ⇒ 判据读不动输入即崩（不静默半跑）", set(), set()))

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
