#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b94 变异电池：把「写手账判据有没有牙」做成可复算的格子，而不是宣称。
做法＝读同一批 A 档原始事件流，在内存里造一格变异，喂给同一个判据（evidence/p94_ledger_check.py），
看它红在哪几条；红的判据号必须与预期**完全相等**，多红少红都算 BAD。
★红集怎么来的都写在每格的注释里：一笔变异同时动到几处账，就登记几条，不为了"一格一条"去删判据。
  删事件（BA02）与改计数（BA04/BA05）这类变异天生同时动到多个口径，照实登记。
分类（★只有 BAD 不为零才是交付问题）：
  BASE      不变异，必须 FAIL=0
  CAUGHT    变异必须让判据红，且红集与预期逐条相等
  REGISTER  判据按分工看不见这条，写明谁负责（本批＝调用者归属：由 P5b47／P5b53 的 caller
            取证与 P5b93 的 caller 读数负责，本批只把写手归属到指令起始 PC）
  VACUOUS   故意改判据**不该读**的字段，必须整份报告逐字节不变（证明没把无关字段当证人）
  THROW     判据自身读不动输入（坏 JSON 行）＝退出码既不是 0 也不是 1
用法: python3 evidence/p94_battery.py --dir=/tmp/p94_acc [--p93dir=DIR/p93]
"""
import argparse, copy, glob, json, os, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
WS = os.path.dirname(HERE)   # workshop 根：tapes/ 与 p93 证人流都在这里
ap = argparse.ArgumentParser()
ap.add_argument("--dir", default="/tmp/p94_acc")
ap.add_argument("--p93dir", default="")
A = ap.parse_args()
P93 = A.p93dir or os.path.join(A.dir, "p93")
files = sorted(glob.glob(os.path.join(A.dir, "A_*.jsonl")))
if len(files) < 4:
    sys.stderr.write("电池需要至少 4 条 A 档流（两条带 base＋int×2＋ctrl），实为 "
                     + str(len(files)) + "\n")
    sys.exit(2)
if not glob.glob(os.path.join(P93, "A_*.jsonl")):
    sys.stderr.write("电池找不到跨批证人流 " + P93 + "/A_*.jsonl（C11 会整条红，电池没意义）\n")
    sys.exit(2)
SRC = {}
for fp in files:
    SRC[os.path.basename(fp)] = [json.loads(l) for l in open(fp, encoding="utf-8") if l.strip()]


def run(docs, broken=None):
    host = docs.pop("__host", "无变异") if "__host" in docs else "无变异"
    with tempfile.TemporaryDirectory() as d:
        for name, arr in docs.items():
            with open(os.path.join(d, name), "w", encoding="utf-8") as f:
                for o in arr:
                    f.write(json.dumps(o, ensure_ascii=False, sort_keys=True) + "\n")
        if broken is not None:
            with open(os.path.join(d, "A_zbroken.jsonl"), "w", encoding="utf-8") as f:
                f.write(broken)
        p = subprocess.run([sys.executable, os.path.join(HERE, "p94_ledger_check.py"),
                            "--dir=" + d, "--pass=A", "--tapes=tapes", "--p93dir=" + P93],
                           cwd=WS, capture_output=True, text=True)
        if p.returncode not in (0, 1):
            return "THROW", set(), p.stdout + p.stderr, host, host
        red = set()
        for line in p.stdout.split("\n"):
            if "[FAIL] " in line:
                red.add(line.split("[FAIL] ")[1].split(" ")[0])
        return "OK", red, p.stdout, host


def pick(**kw):
    for name in sorted(SRC):
        mt = next(o for o in SRC[name] if o["t"] == "meta")
        if all(str(mt.get(k)) == str(v) for k, v in kw.items()):
            return name
    raise SystemExit("电池找不到满足 " + json.dumps(kw, ensure_ascii=False)
                     + " 的流（跑名册与电池预期脱节）")


def docs(name, fn):
    d = copy.deepcopy(SRC)
    fn(d[name])
    d["__host"] = name        # 记录这格改的是哪条流（报告里要打印）
    return d


def summ(arr):
    return next(o for o in arr if o["t"] == "sum")


def site(arr, ph):
    return next(p for p in summ(arr)["perSite"] if p["ph"] == ph)


BF = pick(mode="base", tape="tape_fuzz_long")          # 主 base 流（883 笔）
BA = pick(mode="base", tape="tape_advL4")
S = pick(mode="int", op="setb5", tape="tape_fuzz_long")
C6 = pick(mode="int", op="clrb5", tape="tape_fuzz_long")
CT = pick(mode="ctrl", tape="tape_fuzz_long")
BIG = "ph$1254a"       # 最大一站：恒为同值 0x81->0x81，删一笔不断链
B5S = "ph$188aa"       # bit5 唯一自然置位站


def mid_event(arr, ph=BIG, want=None):
    """取该站中间位置的一笔（不是该字节的首末写，避免连带动到 first/lastByByte）。"""
    phn = int(ph.split("$")[1], 16)
    idx = [i for i, e in enumerate(arr) if e["t"] == "w" and e["ph"] == phn
           and (want is None or want(e))]
    return idx[len(idx) // 2]


CASES = []


def case(cid, kind, expect, mk, why):
    CASES.append((cid, kind, set(expect), mk, why))


case("BA01", "BASE", [], lambda: (None, None), "不变异：整份判据必须 FAIL=0")
# 删一笔事件（不同步改任何汇总）：Σ站.n、通道B 预测、逐站位移计数三处口径同时与事件流脱钩
case("BA02", "CAUGHT", ["C2", "C3", "C5"],
     lambda: (docs(BA, lambda a: a.pop(mid_event(a))), None),
     "删一笔（宿主选 advL4 base：那组没有 ctrl，中性对照不被顺带打断）→Σ站.n≠事件数(C2)"
     "＋Σ通道B≠事件数(C3)＋该站位移计数≠重算(C5)")
# 伪造 ea（+1，slot 字段不动）：只有通道C 的重算看得见
case("BA03", "CAUGHT", ["C4"],
     lambda: (docs(BA, lambda a: a[mid_event(a, BIG, lambda e: e["ea"] == 0x3f)].__setitem__("ea", 0x3e)), None),
     "伪造 ea（0x3F 写成 0x3E）→通道C 重算不等＋slot 与 ea 不再是同一字节(C4)；"
     "该站两字节都是同值 0x81->0x81，链与转移不受影响，故只该红 C4")
# 篡一位移计数：只动 trans 值（n/b5/b7 都不动）→ 只有逐站转移重算看得见
case("BA04", "CAUGHT", ["C5"],
     lambda: (docs(BA, lambda a: site(a, BIG)["trans"].__setitem__("0x81->0x81", 824)), None),
     "篡 trans 计数→该站转移矩阵重算不等(C5)")
# 登记一条未反解（busTotal 不动）→ 只有账目闭合判据看得见
case("BA05", "CAUGHT", ["C2"],
     lambda: (docs(BA, lambda a: summ(a).__setitem__("unresolved", 1)), None),
     "unresolved=1→busTotal≠events+unresolved(C2)")
# 抹掉 bit5 唯一置位站的置位读数→位侧合计与写手集合两处同时脱钩
case("BA06", "CAUGHT", ["C5"],
     lambda: (docs(BA, lambda a: site(a, B5S)["b5"].__setitem__("01", 0)), None),
     "抹掉 bit5 置位站的 b5 读数→该站 Σb5≠n 且逐键对不上(C5)；写手集合另有一格 BA16")
case("BA16", "CAUGHT", ["C7"],
     lambda: (docs(BA, lambda a: summ(a)["bit5"].__setitem__("set", [])), None),
     "抹掉登记的 bit5 置位站清单→事件重算的写手集合不等于登记(C7)")

case("BA07", "CAUGHT", ["C8", "C11"],
     lambda: (docs(S, lambda a: summ(a)["iv"].__setitem__("after", summ(a)["iv"]["after"] ^ 0x22)), None),
     "iv.after 差两位→异或≠0x20(C8)；setb5 流没有链断裂，故不带红 C6")
# 同一伪造放在 clrb5 流上：那里有一处由干预解释的链断裂，伪造后解释失效
case("BA08", "CAUGHT", ["C6", "C8", "C11"],
     lambda: (docs(C6, lambda a: summ(a)["iv"].__setitem__("after", summ(a)["iv"]["after"] ^ 0x22)), None),
     "clrb5 流上同样伪造→链断裂不再能被干预解释(C6)＋异或≠0x20(C8)")
# 篡改「干预落地后该字节还有没有人写」的登记→只有干预自洽判据看得见
case("BA09", "CAUGHT", ["C8"],
     lambda: (docs(C6, lambda a: summ(a).__setitem__("postWindowWritesToIVByte", {})), None),
     "篡 postWindow→重算≠登记(C8)")
# 换带伪造：带身份必须现算
case("BA10", "CAUGHT", ["C10"],
     lambda: (docs(BF, lambda a: next(o for o in a if o["t"] == "meta").__setitem__(
         "srcSha256", "0" * 64)), None),
     "篡 srcSha256→带原件现算 sha 不等(C10)")
# 把数据相关变址别名族说成静态名册抓到→只有声明核对看得见
case("BA11", "CAUGHT", ["C1"],
     lambda: (docs(BA, lambda a: [site(a, "ph$1d7fb").__setitem__("inRoster", 1),
                                  site(a, "ph$1d7fb").__setitem__("inExtra", 0),
                                  [e.__setitem__("inRoster", 1) for e in a
                                   if e.get("t") == "w" and e["ph"] == 0x1d7fb],
                                  [e.__setitem__("inExtra", 0) for e in a
                                   if e.get("t") == "w" and e["ph"] == 0x1d7fb]]), None),
     "别名站标成 inRoster→别名族归属标志应为 (0,1)(C1)")
# 篡首写登记→只有逐字节时间链判据看得见
case("BA12", "CAUGHT", ["C6"],
     lambda: (docs(BA, lambda a: summ(a)["firstByByte"]["0x3c"].__setitem__("f", 5)), None),
     "篡 firstByByte.f→与事件重算不符(C6)；宿主选 advL4 base（那组没有 ctrl，不连带打断中性对照）")
# ctrl 流多写一笔（并把所有汇总同步补上一致的账）：机制中性对照必须抓住"探针自己动了机器"
# ★补账补得干净＝C2/C3/C5/C6/C7 全部保持绿，只剩 C8 的 ctrl 与 base 逐条对比能看见它
def add_write(a):
    i = mid_event(a, BIG, lambda e: e["ea"] == 0x3f and e["pre"] == e["post"])
    a.insert(i + 1, dict(a[i]))
    sm = summ(a)
    for k in ("busTotal", "events", "resolved"):
        sm[k] += 1
    p = site(a, BIG)
    for k in ("n", "bus", "exec", "hit", "pred"):
        p[k] += 1
    p["trans"]["0x81->0x81"] += 1   # 补账补到 exec/hit/n/pred/trans/b5/b7，只留「与 base 不同」这一条
    p["b5"]["00"] += 1
    p["b7"]["11"] += 1
case("BA13", "CAUGHT", ["C8"], lambda: (docs(CT, add_write), None),
     "ctrl 多一笔同值写（汇总同步补账）→只有「ctrl 与同组 base 逐条相同」这条能看见(C8)")
# REGISTER：调用者归属不在本批判据的证明范围（见文件头说明）
case("BA14", "REGISTER", [],
     lambda: (docs(BA, lambda a: site(a, BIG)["callers"].__setitem__("main_slot_scan_a1d3@a1f0", 1)), None),
     "改 callers 计数→判据不读它；调用者归属由 P5b47／P5b53 与 P5b93 的 caller 读数负责")
# VACUOUS：站级首末帧不是本批判据的证人（逐字节首末由 C6 负责）
case("BA15", "VACUOUS", [],
     lambda: (docs(BA, lambda a: site(a, BIG).__setitem__("f1", 9999)), None),
     "改 perSite.f1→整份报告应逐字节不变（站级末写帧不作证人）")

rows, counts = [], {"BASE": 0, "CAUGHT": 0, "REGISTER": 0, "VACUOUS": 0, "THROW": 0, "BAD": 0}
base_out = None
for cid, kind, expect, mk, why in CASES:
    name, arg = mk()
    if name is None:
        cls, red, out, host = run(dict(SRC))
    else:
        cls, red, out, host = run(name, arg)
    if cid == "BA01" and cls == "OK" and not red:
        base_out = out
    got = "THROW" if cls == "THROW" else ("EMPTY" if not red else "RED")
    if kind == "BASE":
        good = cls == "OK" and not red
    elif kind == "CAUGHT":
        good = cls == "OK" and red == expect
    elif kind == "REGISTER":
        good = cls == "OK" and out == base_out
    elif kind == "VACUOUS":
        good = cls == "OK" and out == base_out
    else:
        good = cls == "THROW"
    tag = kind if good else "BAD"
    counts[tag if good else "BAD"] += 1
    rows.append("[" + tag + "] " + cid + " " + kind + " 宿主="
                + os.path.basename(host)
                + " 预期=" + (",".join(sorted(expect)) if expect else "无红")
                + " 实得=" + (",".join(sorted(red)) if cls == "OK" else cls)
                + "｜" + why + ("｜报告逐字节不变" if good and kind in ("REGISTER", "VACUOUS") else ""))

txt = ["[P5b94 电池] 格子=" + str(len(CASES)) + " 流=" + str(len(SRC))] + rows + \
      ["[总计] BASE " + str(counts["BASE"]) + " CAUGHT " + str(counts["CAUGHT"])
       + " REGISTER " + str(counts["REGISTER"]) + " VACUOUS " + str(counts["VACUOUS"])
       + " THROW " + str(counts["THROW"]) + " BAD " + str(counts["BAD"])]
print("\n".join(txt))
sys.exit(1 if counts["BAD"] else 0)
