#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b73 分析器：角度参数（`$030F,x`）的轨迹 ＋ ★角度与距离是否成对更新。

只答一条问题：**内核每次入口用的一对 `(θ,d)` 里，θ 这一路的轨迹是怎样的——
一次 θ 装载被内核吃几次、θ 与 d 的更新是否同步（即「一段 d 轨迹内 θ 是否恒定」）。**

输入＝P5b70 已钉事件流（`<runDir>/b{N}.jsonl` ＋ `b{N}.json`），**不重跑机器**。
口径（与 P5b72 逐条对齐，便于两批互校）：
  θ 装载事件＝`V` 且 `fam=="ang"` 且非 RMW 回读；
  按事件全序 `s` 逐槽切段：第 i 段＝第 i 笔 ang 有效写（含）到下一笔同槽 ang 有效写（不含）；
  内核入口＝`K` 且 `kind=="kernel"`（`tail9` 不入账）；归属＝同槽 `s` 之前最近一笔该族有效写；
  **一律用全流切段**（含 `f<from` 预热段），发布窗（`f>=from`）只当分组维度。
本分析器刻意用 **`bisect` 二分**归属（P5b72 的分析器用线性指针、证人用 `bisect`；
本批把两种算法的角色对调，避免同一实现习惯把两批一起带进同一个坑）。
用法: python3 evidence/p5b73_theta_traj.py [runDir=/tmp/p70_run] [--json OUT] [--bands 0,1,2,3]
"""
import bisect, json, os, sys
from collections import Counter, defaultdict

ARGS = sys.argv[1:]

def argv_num(name, dflt):
    if name in ARGS:
        i = ARGS.index(name)
        return ARGS[i + 1] if i + 1 < len(ARGS) else dflt
    return dflt

RUN = sys.argv[1] if len(sys.argv) > 1 and not sys.argv[1].startswith("--") else "/tmp/p70_run"
BANDS = [int(x) for x in argv_num("--bands", os.environ.get("P73_BANDS", "0,1,2,3")).split(",") if x.strip() != ""]
JSON_OUT = argv_num("--json", None)
assert BANDS and all(0 <= b < 4 for b in BANDS), "--bands 只能是 0..3"

def kh(n):
    return str(n) if n <= 5 else ("6-10" if n <= 10 else "11+")

def top3(counter):
    """确定性的前 3 名：先按计数降序、再按值转字符串升序。
    Counter.most_common 对并列计数按插入序返回，两件遍历顺序不同会造成假 mismatch（量具自纠 54）。"""
    return sorted(counter.items(), key=lambda kv: (-kv[1], str(kv[0])))[:3]

def fmt_hist(c, key=lambda x: (x == "0", int(x) if x.isdigit() else 10 ** 9)):
    return " ".join("%s:%d" % (k, c[k]) for k in sorted(c, key=key)) or "（空）"

def tab_of(writes):
    """slot -> (升序写列表, 各笔的 s)"""
    m = defaultdict(list)
    for e in writes:
        m[e["slot"]].append(e)
    out = {}
    for sl, lst in m.items():
        lst.sort(key=lambda x: x["s"])
        out[sl] = (lst, [x["s"] for x in lst])
    return out

def owner(tb, sl, s):
    """同槽 s 之前（严格小于）最近一笔的段号；None＝该槽无写手，-1＝prehistory"""
    if sl not in tb:
        return None
    return bisect.bisect_left(tb[sl][1], s) - 1

def load(b):
    E = [json.loads(x) for x in open(os.path.join(RUN, "b%d.jsonl" % b), encoding="utf-8").read().strip().split("\n") if x.strip()]
    P = json.load(open(os.path.join(RUN, "b%d.json" % b), encoding="utf-8"))
    return E, P, P["from"]

def analyze(b):
    E, P, FROM = load(b)
    K = [e for e in E if e["t"] == "K" and e.get("kind") == "kernel"]
    A = [e for e in E if e["t"] == "V" and e["fam"] == "ang" and not e.get("rmwRead")]
    D = [e for e in E if e["t"] == "V" and e["fam"] == "dist" and not e.get("rmwRead")]
    MA, MD = tab_of(A), tab_of(D)
    aSlots = sorted(MA)
    dSlots = sorted(MD)
    kOut = [e for e in K if e["slot"] not in set(aSlots)]
    # ── θ 段表 ────────────────────────────────────────────────────────────────
    aeps = {}
    for sl, (lst, _) in MA.items():
        aeps[sl] = []
        for i, w in enumerate(lst):
            nxt = lst[i + 1] if i + 1 < len(lst) else None
            aeps[sl].append({"slot": sl, "s": w["s"], "f": w["f"], "site": w["site"], "dtxt": w.get("dtxt"),
                             "mn": w.get("mn"), "cls": w.get("cls"), "pre": w["pre"], "val": w["post"],
                             "ws": w.get("ws"), "pub": w["f"] >= FROM,
                             "nSite": None if nxt is None else nxt["site"],
                             "K": [], "dvals": set(), "bad": 0})
    # ── 内核归属：θ 段 与 d 段 各一次 ─────────────────────────────────────────
    preA = []
    preD = []
    dsegK = defaultdict(list)          # (slot, d 段号) -> [K]
    badWin = badNoWin = 0
    kWin = 0
    for e in K:
        sl = e["slot"]
        if e.get("ws") is not None:
            kWin += 1
        ia = owner(MA, sl, e["s"])
        ib = owner(MD, sl, e["s"])
        if ia is None:
            preA.append({"s": e["s"], "f": e["f"], "slot": sl, "ang": e["ang"], "d": e["d"]})
        elif ia < 0:
            preA.append({"s": e["s"], "f": e["f"], "slot": sl, "ang": e["ang"], "d": e["d"]})
        else:
            ep = aeps[sl][ia]
            ep["K"].append(e["s"])
            ep["dvals"].add(e["d"])
            if e["ang"] != ep["val"]:
                ep["bad"] += 1
                if e.get("ws") is not None: badWin += 1
                else: badNoWin += 1
        if ib is None or ib < 0:
            preD.append({"s": e["s"], "f": e["f"], "slot": sl, "ang": e["ang"], "d": e["d"]})
        else:
            dsegK[(sl, ib)].append(e)
    aSegs = [aeps[sl][i] for sl in sorted(aeps) for i in range(len(aeps[sl]))]
    withK = [ep for ep in aSegs if ep["K"]]
    kOfS = {e["s"]: e for e in K}
    uniqBad = [ep for ep in withK if len({kOfS[s]["ang"] for s in ep["K"]}) > 1]
    # ── θ 段被吃几次（按该段 K 的 d 是否>0 分组）─────────────────────────────
    hAll = Counter(); hPub = Counter(); hPos = Counter(); hIdle = Counter()
    for ep in aSegs:
        n = len(ep["K"])
        hAll[kh(n)] += 1
        if ep["pub"]: hPub[kh(n)] += 1
        pos = any(kOfS[s]["d"] > 0 for s in ep["K"])
        (hPos if pos else hIdle)[kh(n)] += 1
    # ── ★θ×d 交叉 ────────────────────────────────────────────────────────────
    def theta_per_dseg(segs):
        h = Counter(); rev = Counter(); back = 0; samples = []
        for (sl, ib), lst in segs.items():
            lst = sorted(lst, key=lambda x: x["s"])
            seq = [x["ang"] for x in lst]
            uv = len(set(seq))
            h[uv] += 1
            ch = sum(1 for i in range(1, len(seq)) if seq[i] != seq[i - 1])
            rev[kh(ch)] += 1
            seen_pairs = set()
            bk = 0
            for i in range(2, len(seq)):
                if seq[i] == seq[i - 2] and seq[i] != seq[i - 1]:
                    bk += 1
            if bk:
                back += 1
            if uv > 1 and lst[0]["d"] > 0 and len(samples) < 6:
                samples.append({"f": lst[0]["f"], "slot": sl, "d": lst[0]["d"],
                                "seq": seq[:14], "uv": uv, "ch": ch, "bk": bk})
        return h, rev, back, samples
    hT, revT, backT, sampT = theta_per_dseg(dsegK)
    hTpos, revTpos, backTpos, sampTpos = theta_per_dseg(
        {k: v for k, v in dsegK.items() if v[0]["d"] > 0})
    dperA = Counter()
    for ep in withK:
        dperA[kh(len(ep["dvals"]))] += 1
    cells = Counter((kOfS[s]["ang"], kOfS[s]["d"]) for ep in aSegs for s in ep["K"])
    both = sum(len(v) for v in dsegK.values())
    # ── 装载站分组 ────────────────────────────────────────────────────────────
    bySite = defaultdict(list)
    for ep in aSegs:
        bySite[ep["site"]].append(ep)
    siteRows = []
    for site, lst in sorted(bySite.items(), key=lambda kv: (-len(kv[1]), kv[0])):
        nk = [len(x["K"]) for x in lst]
        vals = Counter(x["val"] for x in lst)
        nxt = Counter(x["nSite"] or "（带尾）" for x in lst)
        siteRows.append({"site": site, "dtxt": lst[0].get("dtxt"), "n": len(lst),
                         "mean": round(sum(nk) / float(len(nk)), 2), "max": max(nk),
                         "withK": sum(1 for x in lst if x["K"]),
                         "vals": top3(vals), "next": top3(nxt)})
    angValsK = Counter(e["ang"] for e in K)
    angValsW = Counter(e["post"] for e in A)
    longest = sorted([{"slot": ep["slot"], "site": ep["site"], "val": ep["val"], "nk": len(ep["K"]),
                       "f0": ep["f"], "nSite": ep["nSite"]} for ep in aSegs],
                     key=lambda r: (-r["nk"], r["f0"]))[:8]
    # ── 与 p5b70 发表数交叉核对 ──────────────────────────────────────────────
    chk = {
        "K 笔数==发表 kernel.entries": len(K) == P["kernel"]["entries"],
        "K 窗内笔数==发表 kernel.win": kWin == P["kernel"]["win"],
        "K 窗外笔数==发表 kernel.noWin": len(K) - kWin == P["kernel"]["noWin"],
        # 族计数按「该族全部类」求和：RMW 的写半登在 `<fam>|RMW_HIT` 类，
        # 只核 HIT_DEF 会在带 2 假红 3 笔（量具自纠 53）
        "θ 有效写笔数==发表 writes.byFamCls 的 ang 各类之和":
            len(A) == sum(v for k, v in P["writes"]["byFamCls"].items() if k.startswith("ang|")),
        "dist 有效写笔数==发表 writes.byFamCls 的 dist 各类之和":
            len(D) == sum(v for k, v in P["writes"]["byFamCls"].items() if k.startswith("dist|")),
        "θ 段数==θ 有效写笔数": len(aSegs) == len(A),
        "d 段数==dist 有效写笔数": sum(len(v[0]) for v in MD.values()) == len(D),   # v=(升序写表, s 表)：量具自纠 52
        "θ 写手槽域==dist 写手槽域": aSlots == dSlots,
        "无 θ 段可归的索引集==越出 ang 写手域的索引集":
            set(x["slot"] for x in preA) == set(e["slot"] for e in kOut),
        "有 θ 写手的索引不会无段可归": len({x["slot"] for x in preA} & set(aSlots)) == 0,
        "Σ 每 d 段 K 数==有双段可归的 K 笔数": both == len(K) - len(preD),
        "θ 恒等违例==0（全流）": badWin + badNoWin == 0,
        "段内 θ 不唯一的段数==0": len(uniqBad) == 0,
    }
    return {"band": b, "from": FROM, "frames": P.get("frames"),
            "nK": len(K), "kWin": kWin, "kNoWin": len(K) - kWin,
            "nAngW": len(A), "nAngWPub": sum(1 for e in A if e["f"] >= FROM),
            "nDistW": len(D), "nSeg": len(aSegs), "nSegWithK": len(withK),
            "aSlots": aSlots, "dSlots": dSlots,
            "kSlots": sorted(Counter(e["slot"] for e in K).items()),
            "kOutN": len(kOut), "kOutSlots": sorted({e["slot"] for e in kOut}),
            "kOutReads": sorted(Counter((e["slot"], e["ang"], e["d"]) for e in kOut).items()),
            "preAN": len(preA), "preDN": len(preD), "preDSlots": sorted({x["slot"] for x in preD}), "preSlots": sorted({x["slot"] for x in preA}),
            "badWin": badWin, "badNoWin": badNoWin, "uniqBadN": len(uniqBad),
            "hAll": sorted(hAll.items(), key=lambda kv: kv[0]), "hPub": sorted(hPub.items(), key=lambda kv: kv[0]),
            "hPos": sorted(hPos.items(), key=lambda kv: kv[0]), "hIdle": sorted(hIdle.items(), key=lambda kv: kv[0]),
            "hThetaPerDseg": sorted(hT.items()), "revT": sorted(revT.items()),
            "hThetaPerDsegPos": sorted(hTpos.items()), "revTpos": sorted(revTpos.items()),
            "backT": backT, "backTpos": backTpos, "nSampT": len(sampT), "nSampTpos": len(sampTpos),
            "dperA": sorted(dperA.items()), "nCells": len(cells), "cells": sorted(cells.items()),
            "both": both, "siteRows": siteRows,
            "angValsK": sorted(angValsK.items()), "angValsW": sorted(angValsW.items()),
            "longest": longest, "sampT": sampT, "sampTpos": sampTpos,
            "cross": chk}

agg = {}
for b in BANDS:
    agg[b] = analyze(b)

if JSON_OUT:
    json.dump({str(k): v for k, v in agg.items()}, open(JSON_OUT, "w", encoding="utf-8"), ensure_ascii=False)
    print("[json] 已导出 %s" % JSON_OUT)

def row(label, fn):
    return "| %s | %s |" % (label, " | ".join(str(fn(agg[b])) for b in BANDS))

print("# P5b73 角度参数轨迹＋θ×d 配对；输入＝P5b70 事件流，不重跑机器")
print()
print("## U0 规模与恒等（逐带现算）")
print()
print("| 读数 | %s |" % " | ".join("带 %d" % b for b in BANDS))
print("|---|%s|" % "---|" * len(BANDS))
print(row("内核入口 `K` 笔数（全流）", lambda a: a["nK"]))
print(row("　其中窗内／窗外", lambda a: "%d／%d" % (a["kWin"], a["kNoWin"])))
print(row("θ 有效写笔数（全流）", lambda a: a["nAngW"]))
print(row("　其中发布窗", lambda a: a["nAngWPub"]))
print(row("θ 段数（==θ 写笔数）", lambda a: a["nSeg"]))
print(row("有内核入口的 θ 段数", lambda a: a["nSegWithK"]))
print(row("θ 写手槽域", lambda a: "槽 " + ",".join(str(x) for x in a["aSlots"])))
print(row("★θ 恒等违例（全流；窗内＋窗外）", lambda a: "%d＋%d" % (a["badWin"], a["badNoWin"])))
print(row("★同一段 θ 内 K 的 θ 取值不唯一的段数", lambda a: a["uniqBadN"]))
print(row("θ 无段可归（prehistory）", lambda a: "%d（槽 %s）" % (a["preAN"], ",".join(str(x) for x in a["preSlots"]))))
print(row("越出 θ 写手域的内核入口", lambda a: "%d（槽 %s）" % (a["kOutN"], ",".join(str(x) for x in a["kOutSlots"]))))
print(row("d 无段可归（对照 P5b72 的 prehistory）", lambda a: a["preDN"]))
print()
for b in BANDS:
    bad = [k for k, v in agg[b]["cross"].items() if not v]
    print("带 %d 交叉核对 %s（%d 项）" % (b, "全 True" if not bad else "★违例 " + "；".join(bad), len(agg[b]["cross"])))
print()
print("## U1 一次 θ 装载被内核吃几次（桶＝次数）")
for b in BANDS:
    a = agg[b]
    print("- 带 %d 全流 θ 段：%s" % (b, fmt_hist(dict(a["hAll"]))))
    print("        仅发布装载：%s" % fmt_hist(dict(a["hPub"])))
    print("        段内含 d>0 的内核入口：%s" % fmt_hist(dict(a["hPos"])))
    print("        段内全是 d==0（空转）：%s" % fmt_hist(dict(a["hIdle"])))
print()
print("## U2 ★θ×d 配对（本批核心）")
print()
print("| 读数 | %s |" % " | ".join("带 %d" % b for b in BANDS))
print("|---|%s|" % "---|" * len(BANDS))
print(row("每段 d 轨迹内不同 θ 值数分布（全流 d 段）", lambda a: fmt_hist({k: v for k, v in a["hThetaPerDseg"]}, key=lambda x: int(x))))
print(row("　仅 d>0 的段（真行程）", lambda a: fmt_hist({k: v for k, v in a["hThetaPerDsegPos"]}, key=lambda x: int(x))))
print(row("d 段内 θ 相邻变化次数分布（全流）", lambda a: fmt_hist(dict(a["revT"]))))
print(row("　仅 d>0 的段", lambda a: fmt_hist(dict(a["revTpos"]))))
print(row("★含 θ 回跳（A→B→A）的 d 段数（全流／真行程）", lambda a: "%d／%d" % (a["backT"], a["backTpos"])))
print(row("每段 θ 轨迹内不同 d 值数分布", lambda a: fmt_hist(dict(a["dperA"]))))
print(row("内核入口出现过的 (θ,d) 组合数", lambda a: a["nCells"]))
print(row("θ 读数取值集合（K 入口）", lambda a: " ".join("%d:%d" % kv for kv in a["angValsK"])))
print()
for b in BANDS:
    print("- 带 %d d>0 段内 θ 变化样本：%s" % (b, "  ".join(
        "[f%d 槽%d d%d θ%s%s]" % (r["f"], r["slot"], r["d"], ",".join(str(x) for x in r["seq"]),
                                  "↩%d" % r["bk"] if r["bk"] else "") for r in agg[b]["sampTpos"])))
print()
print("## U3 θ 装载站分组")
for b in BANDS:
    print()
    print("### 带 %d" % b)
    print()
    print("| 站 | def | θ 段 | 有 K 段 | 均值 | 最多 | 值 top3 | 下一站 top3 |")
    print("|---|---|---|---|---|---|---|---|")
    for r in agg[b]["siteRows"][:14]:
        print("| `%s` | `%s` | %d | %d | %s | %d | %s | %s |" % (
            r["site"], r["dtxt"], r["n"], r["withK"], r["mean"], r["max"],
            ",".join("%s:%s" % (k, v) for k, v in r["vals"]),
            ",".join("%s:%s" % (k, v) for k, v in r["next"])))
print()
print("## U4 最长的 θ 轨迹（前 8 条）")
for b in BANDS:
    print("- 带 %d：%s" % (b, "  ".join("[槽%d %s θ%d 吃%d次 f%d→下一站%s]" % (
        r["slot"], r["site"], r["val"], r["nk"], r["f0"], r["nSite"] or "带尾") for r in agg[b]["longest"][:4])))
print()
print("口径提醒：`θ 段数==θ 写笔数`、`Σ每 d 段 K 数==有双段可归的 K 笔数` 是构造恒等（核对项，不是发现）；")
print("「同一段 θ 内 θ 恒定」只是 θ 恒等的推论。本批的新事实只有 U2 一组读数。")
