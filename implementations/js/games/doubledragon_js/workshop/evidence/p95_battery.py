#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b95 变异电池：把「目标槽 `$0019` 判据有没有牙」做成可复算的格子。
读同一批 A 档原始事件流，在内存里造一格变异，喂给同一个判据（evidence/p95_reg19_check.py），
红集必须与预期**完全相等**，多红少红都算 BAD。
分类（★只有 BAD 不为零才是交付问题）：
  BASE      不变异，必须 FAIL=0
  CAUGHT    变异必须让判据红，且红集与预期逐条相等
  REGISTER  判据按分工看不见这条，写明谁负责（本批＝站点→例程的调用者归属：
            由 P5b47／P5b53 的 caller 取证负责，本批只把写手归属到指令起始 PC 与宿主名）
  VACUOUS   故意改判据**不该读**的字段，整份报告必须逐字节不变
  THROW     判据自身读不动输入（坏 JSON 行）＝退出码既不是 0 也不是 1
另注（预期红集为何常带 C8）：两带组内都有 ctrl 对照腿，任何对 base 行的改动必然同时
触发「ctrl 与同组 base 事件逐条相同」(C8)。这是判据设计使然，不是变异命中了两件事。
用法: python3 evidence/p95_battery.py --dir=/tmp/p95_acc [--p93dir=DIR/p93]
"""
import argparse, copy, glob, json, os, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
WS = os.path.dirname(HERE)
ap = argparse.ArgumentParser()
ap.add_argument("--dir", default="/tmp/p95_acc")
ap.add_argument("--p93dir", default="")
A = ap.parse_args()
P93 = A.p93dir or os.path.join(A.dir, "p93")
files = sorted(glob.glob(os.path.join(A.dir, "A_*.jsonl")))
if len(files) < 6:
    sys.stderr.write("电池需要至少 6 条 A 档流（两条带 base＋int×2＋ctrl），实为 " + str(len(files)) + "\n")
    sys.exit(2)
if not glob.glob(os.path.join(P93, "A_*.jsonl")):
    sys.stderr.write("电池找不到跨批证人流 " + P93 + "/A_*.jsonl（C7 会整条红，电池没意义）\n")
    sys.exit(2)
SRC = {}
for fp in files:
    SRC[os.path.basename(fp)] = [json.loads(l) for l in open(fp, encoding="utf-8") if l.strip()]


def run(docs, broken=None):
    host = docs.pop("__host", "无变异")
    with tempfile.TemporaryDirectory() as d:
        for name, arr in docs.items():
            with open(os.path.join(d, name), "w", encoding="utf-8") as f:
                for o in arr:
                    f.write(json.dumps(o, ensure_ascii=False, sort_keys=True) + "\n")
        if broken is not None:
            with open(os.path.join(d, "A_zbroken.jsonl"), "w", encoding="utf-8") as f:
                f.write(broken)
        p = subprocess.run([sys.executable, os.path.join(HERE, "p95_reg19_check.py"),
                            "--dir=" + d, "--pass=A", "--tapes=tapes", "--p93dir=" + P93],
                           cwd=WS, capture_output=True, text=True)
        if p.returncode not in (0, 1):
            return "THROW", set(), p.stdout + p.stderr, host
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
    raise SystemExit("电池找不到满足 " + json.dumps(kw, ensure_ascii=False) + " 的流（跑名册与电池预期脱节）")


def docs(name, fn):
    d = copy.deepcopy(SRC)
    fn(d[name])
    d["__host"] = name
    return d


def summ(arr):
    return next(o for o in arr if o["t"] == "sum")


def site(arr, ph):
    return next(p for p in summ(arr)["perSite"] if p["ph"] == ph)


BF = pick(mode="base", tape="tape_fuzz_long")
BA = pick(mode="base", tape="tape_advL4")
S0 = pick(mode="int", op="movzero", tape="tape_fuzz_long")
S1 = pick(mode="int", op="movlive", tape="tape_fuzz_long")
BIG = 0x1d12e          # 最大一站（dec $19，RMW）：删/改中间一笔
ROUTE = 0x80ad

CASES = []


def case(cid, kind, expect, mk, why):
    CASES.append((cid, kind, set(expect), mk, why))


case("PB01", "BASE", [], lambda: (None, None), "不变异：整份判据必须 FAIL=0")


def del_referenced_dispatch(a):
    ks = [e for e in a if e["t"] == "k"]
    k = ks[len(ks) // 2]
    i = next(j for j, e in enumerate(a) if e["t"] == "d" and e["i"] == k["openI"])
    a.pop(i)


case("PB02", "CAUGHT", ["C5", "C8"], lambda: (docs(BF, del_referenced_dispatch), None),
     "删掉一个被内核引用的派发事件→内核 openI 与流序重算脱钩(C5)；"
     "派发站计数是登记栏对登记栏，不带 C1/C2")


def tamper_kernel(a):
    ks = [e for e in a if e["t"] == "k" and e["bd"] == 0 and e["i"] > 100]
    k = ks[len(ks) // 2]
    k["s"] = (k["s"] + 1) % 7


case("PB03", "CAUGHT", ["C5"], lambda: (docs(S0, tamper_kernel), None),
     "篡一个内核入口看到的目标槽（int 流，非干预发）→配对恒等失配(C5)")


def tamper_pre(a):
    W = [e for e in a if e["t"] == "w" and e["ph"] == BIG]
    W[len(W) // 2]["pre"] ^= 0x01


case("PB04", "CAUGHT", ["C2", "C8"], lambda: (docs(BA, tamper_pre), None),
     "篡一笔 pre→全局 pre/post 链断裂且登记里没这条(C2)；宿主选 advL4 base 不连带 ctrl")


case("PB05", "CAUGHT", ["C2", "C3"],
     lambda: (docs(BF, lambda a: site(a, "ph$1d12e").__setitem__("n", site(a, "ph$1d12e")["n"] - 1)), None),
     "Σ站.n 少记一笔→账目闭合(C2)与该站 hit×factor 恒等(C3)同时红")


def fake_mid(a):
    for e in a:
        if e.get("t") == "w" and e["ph"] == ROUTE and e["bd"] == 0:
            e["bd"] = 1
            return


case("PB06", "CAUGHT", ["C6", "C8", "C9"], lambda: (docs(BF, fake_mid), None),
     "把派发站一笔写伪造成括号内夹写→夹写笔数、逐站 wph 多重集、夹写站集三处同时对不上(C6)")


def fake_host(a):
    for e in a:
        if e.get("t") == "w" and e["bd"] > 0:
            e["host"] = "bogus_writer"
            return


case("PB07", "CAUGHT", ["C6", "C8", "C9"], lambda: (docs(BF, fake_host), None),
     "夹写宿主改成家族外的名字→越出声明家族(C6)且两带夹写宿主集不同形(C9)")


def fake_restore(a):
    IS = [e for e in a if e["t"] == "i" and e.get("ok")]
    e = IS[len(IS) // 2]
    e["restored"] = (e["saved"] ^ 0x01) & 0xff


case("PB08", "CAUGHT", ["C6", "C8"], lambda: (docs(BF, fake_restore), None),
     "save/restore 括号 saved≠restored→还回去的账不平(C6)")


def fake_lastw(a):
    ks = [e for e in a if e["t"] == "k" and e["i"] > 100]
    ks[len(ks) // 2]["lastW"] = "ph$1e2e6"


case("PB09", "CAUGHT", ["C5"], lambda: (docs(S1, fake_lastw), None),
     "篡内核入口登记的前一笔写手→流序重算不等且站集越出 {派发站,弹栈复位站}(C5)")


def swap_iv_slot(a):
    iv = summ(a)["iv"]
    iv["slot"] = (iv["slot"] + 1) % 7


case("PB10", "CAUGHT", ["C8"], lambda: (docs(S1, swap_iv_slot), None),
     "iv 目标槽与文件名/入口现场 dv 脱钩→干预自洽红(C8)")


def erase_landing(a):
    iv = summ(a)["iv"]
    for e in a:
        if e.get("t") == "T" and e["arm"] and e["tk"] == iv["tk"] and e["s"] == iv["slot"] \
                and e["delta"] != 0:
            e["delta"] = 0
            return


case("PB11", "CAUGHT", ["C8", "C12"], lambda: (docs(S1, erase_landing), None),
     "抹掉 movlive 落点那一笔的 delta→当拍目标槽没有 Δ≠0 写回(C8)"
     "＋由 x0/x1/y0/y1 重组的 Δ 与登记不等(C12)")


def fake_at(a):
    next(o for o in a if o["t"] == "meta")["at"] += 1


case("PB12", "CAUGHT", ["C8", "C10"], lambda: (docs(S0, fake_at), None),
     "文件名/at 前进一步→落点与 base 现推的 R 规则脱钩(C8)＋文件名与 meta 不符(C10)")


case("PB13", "CAUGHT", ["C10"],
     lambda: (docs(BF, lambda a: next(o for o in a if o["t"] == "meta").__setitem__(
         "srcSha256", "0" * 64)), None),
     "篡 srcSha256→带原件现算 sha 不等(C10)")


def del_kernel(a):
    ks = [e for e in a if e["t"] == "k"]
    a.pop(next(i for i, e in enumerate(a) if e is ks[len(ks) // 2]))


case("PB14", "CAUGHT", ["C5", "C7", "C8"], lambda: (docs(BF, del_kernel), None),
     "删一个内核入口事件→配对计数与登记脱钩(C5)且与 P5b93 的 K 多重集双向缺失(C7)")


case("PB15", "REGISTER", [],
     lambda: (docs(BA, lambda a: site(a, "ph$1d12e").__setitem__("host", "bogus_host")), None),
     "改站点宿主名→判据不读 perSite.host 作证人；站点→例程的调用者归属由 P5b47／P5b53 负责")


case("PB16", "VACUOUS", [],
     lambda: (docs(BA, lambda a: summ(a).__setitem__("writersActive", [])), None),
     "改 writersActive 报告清单→整份报告应逐字节不变（纯报告字段不作证人）")

rows, counts = [], {"BASE": 0, "CAUGHT": 0, "REGISTER": 0, "VACUOUS": 0, "THROW": 0, "BAD": 0}
base_out = None
for cid, kind, expect, mk, why in CASES:
    name, arg = mk()
    if name is None:
        cls, red, out, host = run(dict(SRC), arg)
    else:
        cls, red, out, host = run(name, arg)
    if cid == "PB01" and cls == "OK" and not red:
        base_out = out
    got = "THROW" if cls == "THROW" else ("EMPTY" if not red else "RED")
    if kind == "BASE":
        good = cls == "OK" and not red
    elif kind == "CAUGHT":
        good = cls == "OK" and red == expect
    elif kind in ("REGISTER", "VACUOUS"):
        good = cls == "OK" and out == base_out
    else:
        good = cls == "THROW"
    tag = kind if good else "BAD"
    counts[tag if good else "BAD"] += 1
    rows.append("[" + tag + "] " + cid + " " + kind + " 宿主=" + os.path.basename(host)
                + " 预期=" + (",".join(sorted(expect)) if expect else "无红")
                + " 实得=" + (",".join(sorted(red)) if cls == "OK" else cls)
                + "｜" + why + ("｜报告逐字节不变" if good and kind in ("REGISTER", "VACUOUS") else ""))

txt = ["[P5b95 电池] 格子=" + str(len(CASES)) + " 流=" + str(len(SRC))] + rows + \
      ["[总计] BASE " + str(counts["BASE"]) + " CAUGHT " + str(counts["CAUGHT"])
       + " REGISTER " + str(counts["REGISTER"]) + " VACUOUS " + str(counts["VACUOUS"])
       + " THROW " + str(counts["THROW"]) + " BAD " + str(counts["BAD"])]
print("\n".join(txt))
sys.exit(1 if counts["BAD"] else 0)
